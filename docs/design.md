# sofa design

sofa turns a PC connected to a TV into a TV device of its own. The user opens the "sofa" app on the TV: the PC wakes up and the TV shows the sofa hub, driven by the TV remote or a game controller, without unlocking or touching the desktop user's session. The user opens the "PC" app on the TV and gets the normal desktop back, with its apps still running. The hub runs DRM streaming services (Netflix, Disney+, YouTube, Crunchyroll, HBO Max) with TV-style navigation, and later native apps and games.

The design rests on four decisions:

1. **sofa runs in its own OS session**, like another computer sharing the machine: a dedicated session on Windows, a separate seat or session on Linux.
2. **A portable core and narrow per-OS adapters.** The core (protocol, navigation, hub, session logic) is identical on every host; display, input, audio, browser and session control are adapters. This is the container model: same image everywhere, a different runtime per host.
3. **Our own TV link**, split into a control plane (PC to TV, through the TV's own API) and an input plane (TV to PC, an encrypted channel from a small sofa TV app).
4. **One generic navigation engine** that makes any web interface usable with arrows, OK and Back, with rules per *situation*, never per *site*.

The evidence behind this document is in [docs/research](research/). This file states decisions and links to the research instead of repeating it.

## Goals and non-goals

### Goals

- Start from the TV: one TV app opens the hub, waking the PC if needed. Switching between "PC" and "sofa" is seamless in both directions.
- Independence from the desktop session: no unlock, no change to the desktop user's apps, preferences or windows. Apps, settings and data of sofa live in the sofa session and are written by the hub.
- TV-grade control with a TV remote or a game controller: arrows, OK and Back work the same way in every app; an on-screen keyboard opens when a text field takes focus; the mouse pointer stays hidden unless the user turns it on from the remote.
- Generic navigation: when an app works poorly, it is a situation the engine does not handle yet, never a site without its own rules.
- Portability: Windows first, Linux through adapters, other TV brands through adapters.
- Reusable by anyone on their own TV: no personal paths, accounts or settings in the repository.

### Non-goals for the first version

- A marketplace of apps. App manifests keep it possible later, including native apps that replace a website (a native Disney+ app instead of the browser).
- Games. The architecture leaves room for them (launch, controller hand-off, return to the hub).
- Simultaneous use of the TV and a desk monitor by two people on Windows. It is a possible later "shared mode" (see [Hard limits](#hard-limits)).
- Better video quality than browsers allow. Accepted limits: Disney+ is capped at 720p in desktop browsers, and Netflix quality is capped by the least capable active display.

## Architecture

```text
 TV (LG webOS first)                    PC
+-----------------------+      +---------------------------------------------------+
| "PC" app              |      | sofa service (privileged, always running)         |
|   shows HDMI input    |      |   - TV control plane (power, launch, input switch)|
|   tells engine: PC    |      |   - session switch: desktop <-> sofa session      |
|                       |      |   - pairing keys, configuration                   |
| "sofa" app            |      |                                                   |
|   shows HDMI input    | ---> | sofa session (dedicated account, auto logon)      |
|   captures remote     | link |   engine (portable core)                          |
|   keys, pointer,      | <--- |     input router: remote + controllers -> actions |
|   motion              |      |     navigation engine                             |
+-----------------------+      |     app runtime: browser over CDP, later native   |
        ^                      |     overlay: keyboard, pointer, home menu         |
        | control plane        |   hub UI (home screen, settings)                  |
        +--------------------- |   per-OS adapters: display, input, audio,         |
          (TV's own API)       |     browser, session                              |
                               +---------------------------------------------------+
```

### Components

**sofa service.** A privileged background service, running before any user signs in. It owns the TV control plane and the session switch, stores pairing keys, and supervises the engine. On Windows it is a SYSTEM service; on Linux, a system daemon talking to logind.

**sofa session.** A dedicated standard local account, signed in automatically at boot, whose only program is the engine. Its preferences, browser profiles and installed apps stay inside it. See [sessions.md](research/sessions.md).

**Engine (portable core).** Runs in the sofa session.
- *Input router*: receives raw events from the TV link and from controllers, maps them to semantic actions (`up`, `down`, `left`, `right`, `ok`, `back`, `home`, `menu`, `keyboard`, `pointer`), and dispatches them to whatever is in front: the hub, an app, the overlay.
- *Navigation engine*: makes web interfaces navigable (see [Navigation](#navigation)).
- *App runtime*: starts and stops apps from their manifests. Web apps run in a Chromium-based browser with a hardware CDM (Edge, or Chrome 140+ on Windows), driven entirely over the Chrome DevTools Protocol (CDP).
- *Overlay*: on-screen keyboard, pointer, home menu, notifications, drawn above apps without taking OS focus.

**Hub UI.** The home screen and settings, built for the 10-foot experience with its own spatial navigation. It is one more client of the input router.

**Adapters.** The only OS-specific code: display (which output is the TV, topology in the sofa session), input (controller access and hiding), audio (TV HDMI endpoint), browser (locating and launching the browser), session (switching). Linux gets its own set: logind sessions or seats, evdev, PipeWire.

**TV apps and link.** Two apps on the TV, both from sofa, both showing the same HDMI input. The PC decides what that input shows, so each app tells the engine which mode the user chose. Details in [TV link](#tv-link).

### Data flows

**Open sofa from the TV.**
1. The user opens "sofa" on the TV.
2. The TV app sends Wake-on-LAN if the PC sleeps, then connects to the engine over the input plane (address and key known from pairing).
3. The service attaches the sofa session to the console. The desktop session is disconnected: its apps keep running, without presenting frames or audio.
4. The hub appears on the TV.

The engine can also start this flow itself through the control plane (power on the TV, launch the sofa app, switch input), since no TV API starts an app at power-on.

**Switch to PC and back.** Opening "PC" makes the service disconnect the sofa session. Windows shows its own sign-in screen and the desktop user gets their session back. Opening "sofa" again reattaches the sofa session where it was.

**A key press, end to end.**
1. The TV app captures the key with a timestamp and sends it raw over the encrypted link.
2. The input router maps it to an action.
3. If an app is in front, the router forwards the action to the page as a key first, through CDP. The navigation engine acts only if the page did not consume it.
4. The engine moves focus or clicks, through CDP, without any OS window focus involved.

## Decisions

### Own session, not the desktop session

The hub runs in a dedicated session because the core requirement is independence from the desktop user: no unlock, nothing changed in their session. The Windows console belongs to one session at a time, so a service moves it between the desktop session and the sofa session with documented APIs (`WTSConnectSession` with the sofa account's password). This works on every Windows 11 edition, Home included ([sessions.md](research/sessions.md)).

Rejected:
- *A virtual seat inside the desktop session* ([isolation.md](research/isolation.md)): it requires an unlocked desktop session. It remains the basis of a possible later shared mode.
- *A VM*: no hardware DRM in a guest, and a single GPU cannot be given to it.
- *Rendering to a virtual display and streaming it to the TV*: DRM video turns black when captured.

Only the TV is active in the sofa session: the desk monitor is off there, so it neither shows the hub nor lowers the output protection level of DRM video.

On Linux, the same model exists with several logind sessions on one seat. True simultaneous seats need one GPU per seat ([sessions.md](research/sessions.md#linux)).

### TV link

Two planes, one adapter per TV platform behind each ([tv-link.md](research/tv-link.md)).

- **Control plane (PC to TV)**: the TV's own remote-control API. On LG, SSAP over `wss://3001` plus Wake-on-LAN: power, launch the sofa app with bootstrap parameters, switch input, blank the screen.
- **Input plane (TV to PC)**: the sofa TV app sends raw, timestamped events (keys, pointer, motion) over one WebSocket, with a capability descriptor at connection. All mapping happens in the engine, once.
- **Security**: the Noise protocol inside the WebSocket. First pairing uses Noise XX and a 6-digit code shown both in the hub and on the TV, confirmed with OK; keys are then pinned and later sessions use Noise IK.
- **Fallback**: an HDMI-CEC adapter for TVs without an adapter, with partial key coverage.

The LG TV app starts in overlay mode (the app floats over the HDMI picture); the embed mode (HDMI shown inside the app) is prototyped in parallel, to compare game mode, VRR, HDR and latency.

This replaces the MagicRemoteService prototype, whose keys end in `SendInput` (wherever OS focus is), unencrypted, and which only emulates a mouse. The TV app gets sofa's own name and icon.

### Navigation

Three layers ([navigation.md](research/navigation.md)):

1. **What is actionable**: accessibility semantics (role, name, state, editable, modal), plus pointer affordance (`cursor: pointer`), visibility and hit-testing. The accessibility tree alone misses clickable `div`s.
2. **Geometry**: spatial navigation with the W3C scoring. Chromium's built-in implementation (`--enable-spatial-navigation`) is the baseline to measure first. An engine-side scorer is the target, because sofa needs control over candidates, iframes and, later, native apps.
3. **Situation rules**: a control that appears over a playing video takes focus, so OK presses "Skip intro"; a focused text field opens the keyboard; an open dialog is closed by Back; a fullscreen player reveals its controls.

Keys go to the page first; the engine acts only when the page did not consume them. This gives a *browse* state, where the engine owns the arrows, and a *pass-through* state (text field, slider, player), where the page does.

During playback, Netflix and Disney+ bind the arrows to seek and volume. Who owns the arrows then (the player, or the engine revealing and moving through the controls) is settled by the spike, which tests both on Netflix and Disney+.

Back follows the HTML close-request sequence: exit fullscreen, cancelable Escape, close watchers and dialogs, history back, and finally the sofa home. The button that always returns to the hub is the TV's Home key if the spike shows apps receive it, a colour key otherwise.

Inside the page, an observer runs in an isolated world (focus, mutations, video state, rectangles) and reports through a CDP binding. Input goes through CDP `Input.*`; semantics are read through CDP `Accessibility.*` on demand.

### Browser runtime

Web apps run in Edge or Chrome on Windows, because only they have hardware DRM there, in app windows on persistent profiles of the sofa session. Edge's kiosk mode signs Netflix out ([prior-art.md](research/prior-art.md)). Embedding the services in sofa's own WebView or in Electron is not the path: DRM support there is absent or unproven.

YouTube runs through its official TV interface in Chromium. Since Chromium no longer runs full content blockers, the engine blocks ads itself by filtering the browser's network requests through CDP against standard filter lists. This is to prototype: its effectiveness on YouTube is unverified.

### Controllers

Read natively through SDL3, never through the browser. sofa adopts only controllers on its allow-list, identified by Bluetooth address (HID feature report 0x09), filled from a pairing screen in the hub. A DualSense on current firmware keeps four hosts and switches with PS + a shape button: sofa documents one slot as "go to sofa", so the same controller serves a PS5 and sofa ([controllers.md](research/controllers.md)). Wake-on-LAN from the TV is the default way to start; waking the PC from a controller is an opt-in with a self-test.

### App manifests

Every app is a manifest: identity, name, icon, kind (`web` now; `native` and `game` later), launch data (URL, executable, store link), and runtime hints. The manifest is the extension point for a future catalogue or marketplace, and for replacing a website by a native app.

### Technology and licence

- **Engine and core**: Rust, for a long-running daemon close to the OS (sessions, input devices, network) with a portable core.
- **Hub**: Tauri (a web UI in the system WebView, driven by the Rust core), light compared with Electron.
- **TV app**: a webOS web app with its JS service; other TV platforms get their own app behind the same protocol.
- **Licence**: MIT. sofa does not reuse MagicRemoteService code (GPL-3.0); the link is rewritten.

## Hard limits

- **One console per Windows machine.** When sofa holds the console, the desk monitor shows sofa too, and the desktop session draws nothing. Simultaneous use by two people needs the shared mode or Linux multiseat with one GPU per seat.
- **Hardware DRM couples displays.** Output protection follows the least capable active monitor, and Netflix 4K needs every active display to support 4K60 with HDCP 2.2 ([isolation.md](research/isolation.md#drm)).
- **Browser caps.** Disney+ is limited to 720p in every desktop browser. Linux browsers only have software Widevine (Netflix 1080p at most).
- **The TV keeps some keys.** LG's documentation gives the Home key no key code, so apps likely never receive it. The spike checks it on a real TV; a colour key is the fallback.
- **No auto-start at TV power-on.** The engine or the user launches the TV app.
- **Distribution of the TV app.** Developer Mode needs a developer account per user and periodic extension (apps are removed when it expires). The Homebrew Channel needs a rooted TV.

## Open risks

- Switching the console from a SYSTEM service on Windows 11, and hardware DRM playback after such a switch: documented, not yet observed.
- Hardware DRM with CDP attached, and in a window that never takes focus.
- Whether CDP input counts as a user gesture (fullscreen, playback with sound).
- Quality of the actionable-element detection on catalogues built with React, and carousels that build tiles only when scrolled.
- The autologon password is readable by any administrator; session switching resembles a known attack technique and may be flagged by security tools.
- On LG, the overlay design relies on undocumented behaviour; the embed design (HDMI shown inside the app) may lose game mode, VRR or HDR. Developer Mode JS services on webOS 25 need a keep-alive timer.

## Prototype plan

Each step answers one risk before the design builds on it.

1. **Session switch**: a SYSTEM service on Windows 11 Home attaches a dedicated autologon session to the console and back; Netflix plays with hardware DRM in the sofa session after the switch.
2. **DRM and input without focus**: Edge or Chrome with CDP attached plays Netflix and Disney+; CDP input works while the window never takes OS focus; fullscreen and sound accept CDP input.
3. **Baseline navigation**: Chromium's built-in spatial navigation on Netflix and Disney+, measured against accessibility-only and accessibility-plus-heuristics candidate sets.
4. **Player arrows**: both arrow-ownership options during playback, on Netflix and Disney+.
5. **TV keys**: on a real LG TV, which keys reach a web app, including Home and Back.
6. **Link**: the sofa TV app in overlay and embed modes, `sensor2` motion, the control plane over SSAP, and Noise pairing.
7. **YouTube**: the TV interface in Chromium, with ad blocking by network request filtering.

## Glossary

- **Console**: on Windows, the session attached to the physical monitors, keyboard and mouse.
- **CDP**: Chrome DevTools Protocol, used to drive the browser.
- **CDM**: content decryption module (Widevine, PlayReady).
- **Seat**: on Linux, a set of devices (displays, inputs) bound to one user session.
