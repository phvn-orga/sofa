# Prior art: TV experiences on a PC

Research date: 2026-12-05. Scope: the products and projects closest to sofa (a TV experience on a PC connected by HDMI, started from the TV, driven by a TV remote or a game controller, isolated from a desktop user on another monitor, opening DRM streaming services with TV-style navigation and an on-screen keyboard, later launching games). For each: what it does, how it is built, what it solves, where it falls short for sofa, licence and activity.

Convention: in each section, **Verified** lists facts backed by the linked sources (read on the research date); **Inference** lists conclusions drawn from those facts that were not tested or found stated anywhere. Activity dates are the last push to the default repository as reported by the GitHub API on the research date, unless stated otherwise. Isolation and DRM mechanics are covered in depth in [isolation.md](isolation.md); this document only cites them where a project depends on them.

## Synthesis

### The closest projects

No existing project covers sofa's full scope. The closest, each on one axis:

| Axis | Closest prior art | Gap for sofa |
|---|---|---|
| Separate TV session with its own compositor | SteamOS gaming mode (gamescope session), Bazzite, ChimeraOS | Linux only; takes over the whole machine (seat); built for games, not streaming services |
| TV shell for streaming websites, remote-driven, on Windows | Hobby launchers from 2025-2026: tv-os, CouchTV, couch-launcher, PC-Launcher | All assume a dedicated PC: global keyboard hooks, `SendInput`, or Explorer replaced as the shell; small, very young, single-author |
| TV remote as the PC's input, started from the TV | MagicRemoteService (LG webOS app + Windows service) | Mouse emulation only, no TV navigation; unencrypted; injects into whatever window has focus |
| Controller-first full-screen mode on Windows | Xbox mode (Windows 11), Steam Big Picture, Playnite fullscreen | Games only; take over the user's session or are just a full-screen window; no DRM streaming apps |
| TV desktop environment with web apps | Plasma Bigscreen (KDE, in Plasma since 6.7) | Linux only; web apps run in QtWebEngine with a desktop Linux user agent (software Widevine at best); no navigable on-screen keyboard as of mid-2025 |

### Reuse versus build

Pieces sofa can reuse:

- **Controller input: SDL3** (Zlib). Plasma Bigscreen and Playnite both read controllers through SDL; it covers DualSense. Map controller buttons to a small set of TV actions, as Bigscreen does (D-pad to arrows, South to Enter, East to Back/Escape, Guide to Home).
- **HDMI-CEC: libcec plus a Pulse-Eight USB-CEC adapter** (or a CEC-capable DisplayPort-to-HDMI adapter). PC GPUs almost never expose CEC, so CEC on a desktop PC needs this extra hardware. Bigscreen's `inputhandler` is a working reference of libcec mapped to keys.
- **Hiding the TV's controller from the desktop on Windows: HidHide** (MIT, active). Avoid ViGEmBus for virtual controllers: it is archived.
- **LG TV link: the MagicRemoteService pattern.** A webOS web app shows the PC's HDMI input full screen in a `<video>` element whose source is `ext://hdmi:N`, catches Magic Remote events over it, and sends them to the PC over a WebSocket. The code is GPL-3.0, so reuse the design (or the protocol) rather than the code unless sofa adopts a compatible licence.
- **Spatial navigation for sofa's own UI: Norigin Spatial Navigation** (MIT, active, React hooks) or js-spatial-navigation (MPL-2.0, quiet since 2024). The WICG polyfill and BBC LRUD are archived. Chromium still carries an `--enable-spatial-navigation` switch.
- **YouTube: the TV interface (Leanback, `youtube.com/tv`)**, which YouTube serves only to TV user agents. VacuumTube (MIT, Electron) shows it works on desktop with controller support. It removes the need to make youtube.com navigable.
- **DRM playback: a system browser engine rather than a bundled one.** Edge or Chrome launched with a dedicated persistent profile and driven over the Chrome DevTools Protocol (CDP), or WebView2, which uses Edge's runtime and its CDMs. Electron needs castLabs' ECS fork plus EVS signing for production Widevine. Details in isolation.md.
- **Game library: Playnite** (MIT) as a source of library integrations, or plain `steam://` launches. Playnite 11 is a private rewrite until its beta, so its APIs are a moving target.
- **Linux later: gamescope and gamescope-session** (separate session with its own compositor), **InputPlumber** (input routing, GPL-3.0), and Plasma Bigscreen as a reference shell.
- **Optional alternate path: Sunshine or Apollo plus Moonlight** (GPL-3.0). Apollo creates a per-client virtual display on Windows; moonlight-tv runs on webOS. Useful for games without an HDMI cable, but frame capture does not carry hardware-DRM video (see isolation.md), so it cannot serve the streaming services.

What nobody does, and sofa must build:

1. **A TV experience that coexists with a desktop user on the same Windows machine.** Every Windows project surveyed assumes the PC belongs to the TV while it is in use: Xbox mode shows one window at a time across the session, CouchTV replaces Explorer, tv-os and couch-launcher hook the keyboard globally, MagicRemoteService injects with `SendInput`. Nothing routes the TV's input exclusively to the TV's surface.
2. **One input router across a TV remote, a controller and CEC**, producing TV actions (Home, Back, OK, arrows, Menu) that mean the same thing in every app, including third-party websites.
3. **Per-service adapters for DRM websites**: arrow navigation where the site has none, Back and Home semantics, pausing on Home, hiding unreachable elements. tv-os and CouchTV prove the approach works (a configuration entry per service, scripts injected over CDP) but they are config files in one-person projects, not a maintained layer.
4. **An on-screen keyboard that opens by itself when a text field takes focus**, across sofa's UI and the streaming sites. MagicRemoteService lists automatic keyboard pop-up as unsolved; Steam's keyboard is unreliable on desktop; Bigscreen had none with arrow navigation.
5. **Start from the TV**: a TV app that wakes the PC, switches the input and opens sofa. MagicRemoteService does the wake and the HDMI display for LG; nobody ties it to a TV shell.

### Design lessons

Navigation:

- **Home always goes home, from anywhere, fast.** Every successful shell has one escape hatch: Bigscreen's home button opens an overlay from anywhere, Xbox mode has Task View on a long press of the Xbox button, tv-os pauses the app and returns home in well under a second. tv-os found that pausing through the site's own player (pressing Space or its pause button) is safe, while pausing the `<video>` element directly wedged Disney+'s player.
- **Back is per app.** tv-os needed a per-service setting: walk the site's history and then go home (Disney+), stay inside the app (YouTube), close the player overlay with Escape (Prime Video).
- **Geometric focus movement with explicit overrides.** Kodi skins declare every neighbour by control ID (`onup`, `ondown`...), which is precise but laborious; UWP's XY focus navigation and the web libraries compute neighbours from geometry. CouchTV's injected `tv.js` moves "from card to card by where they sit on screen", which is the only practical model for third-party sites.
- **Microsoft's 10-foot guidance still applies**: at most six presses edge to edge, a clear focus visual, essential UI kept out of the outer 5% (TV-safe area), dark theme, a double-row media transport, and the on-screen keyboard already open when search opens. It also keeps a **mouse mode** for content XY navigation cannot reach. A pointer fallback is necessary: LG's Magic Remote makes it pleasant, while Steam's 2012 "first person" crosshair browser was the part reviewers found hardest to use.
- **Use the TV interface a service already has.** YouTube's Leanback is built for a remote; making youtube.com navigable is wasted effort. No equivalent exists for Netflix or Disney+ in a browser, hence the per-service adapters.

Sessions:

- **A separate compositor session is the robust model where the OS allows it.** SteamOS runs Steam inside gamescope as its own session, and "Switch to desktop" changes session; Bazzite's HTPC image boots straight into it. On Windows, Steam Big Picture is only a full-screen window and Xbox mode is a shell mode over the same user session; neither isolates anything.
- **Replacing the shell is the Windows hobbyist's answer** (CouchTV sets itself as the user's shell so Explorer never loads, and keeps an uninstall path for the black-screen case). It is incompatible with a concurrent desktop user.
- **Third-party apps break inside a game-oriented compositor.** ChimeraOS warns that many Flathub apps have compatibility issues with its compositor and need testing.

Controllers and remotes:

- **Map everything to a few keys first**: it works in every app without per-app integration. Bigscreen's input daemon turns controllers and CEC remotes into evdev keys; Flirc presents itself to the OS as a keyboard; LG's Magic Remote over MagicRemoteService becomes mouse and keyboard.
- **Per-app controller layouts (Steam Input) are powerful but heavy**: Desktop, Big Picture and per-game configurations, Guide-button chords as the only way to bind Guide. Users report confusion and conflicts.
- **Remotes misbehave in practice**: the air mouse on cheap RF remotes comes back on by itself (tv-os parks the pointer and treats clicks as OK/Back); Windows marks remote media keys as injected input. Make key codes configurable and ship a key-test mode, as tv-os does.

Keyboards:

- **A QWERTY grid wins over clever layouts.** Valve's Daisywheel (2012) did not survive into the current Steam keyboard.
- **The phone is the best keyboard when one is at hand.** CouchTV and tv-os open the phone's own keyboard when a TV text field takes focus; Unified Remote's commercial success rests on the same idea. The TV's own keyboard is the next option (MagicRemoteService opens the webOS keyboard on the blue key).
- **Knowing that a text field has focus is the hard part.** Inside a browser driven over CDP, sofa can observe focus directly. For arbitrary Windows apps it is an open problem even for MagicRemoteService.

DRM and streaming:

- **Native 10-foot PC apps keep dying; the browser is the only durable path.** Windows Media Center was removed from Windows 10 for low usage (2015); Emby Theater's Electron app was discontinued in 2025; Plex HTPC has had no update for months according to its users; the Kodi Netflix add-on's development is suspended and playback is broken.
- **Android-on-PC is not a path to the official TV apps in HD.** Generic x86 Android builds can only get Widevine L3, and Netflix on Android plays HD only with L1. Android-x86 is dormant; Bliss OS and Waydroid Android TV builds ship L3 only.
- **Resolution depends on the service and the browser** (from the services' help pages): Netflix gives up to 2160p in Edge and Chrome on Windows (with extra hardware requirements), 1080p in Firefox and on Linux; Disney+ caps every computer browser at 720p.
- **Kiosk modes can sign users out.** CouchTV avoids Edge's kiosk mode because it browses privately and logs out of Netflix every time; it uses `--app` windows on a persistent dedicated profile instead.

### Unverified claims

- Whether Netflix and Disney+ play inside Plasma Bigscreen's webapp-viewer (QtWebEngine), and at what resolution.
- Whether Xbox mode accepts a non-Microsoft "gaming home app" on desktop PCs (a registry value exists; no source confirms Steam or Playnite work), and how it behaves with several monitors.
- How WebView2 handles PlayReady for Netflix: one hobby project (tv-os) has a `HidePlayReady` option to force Widevine, which suggests PlayReady is exposed but problematic for some sites; not documented by Microsoft.
- Steam Machine HDMI-CEC support (a single secondary source).
- Current state of Steam's on-screen keyboard over arbitrary desktop apps on Windows (only community reports, mostly negative).
- Whether Plex HTPC is officially deprecated (only community statements).
- Whether CEC works through SteamOS on third-party hardware without extra adapters.

## Valve

### Steam Big Picture (Windows) and Steam Input

**What and how.** Big Picture is Steam's controller-driven full-screen interface. Since a late-2022 beta it is the Steam Deck interface brought to desktop (originally behind `-gamepadui`), with a home screen, universal search and a controller-optimised store. Steam's whole UI has been rendered with the Chromium Embedded Framework (CEF) since June 2023. Steam Input remaps controllers per context: a Desktop configuration (navigating the desktop with a controller), a Big Picture configuration, per-game configurations, and Guide-button chords.

**Verified**
- The new Big Picture is the Steam Deck UI on desktop, with home screen, universal search, controller-optimised store ([Windows Central](https://www.windowscentral.com/gaming/pc-gaming/valve-is-finally-replacing-big-picture-mode-on-desktops-with-the-steam-deck-ui), [Neowin](https://www.neowin.net/news/steam-big-picture-modes-steam-deck-ui-update-is-now-available-in-beta/)). A September 2026 beta added a "Big Art Mode" home screen ([GamingOnLinux](https://www.gamingonlinux.com/2026/09/steam-beta-for-sept-9th-has-huge-changes-big-art-mode-screensaver-proton-option-changes-desktop-mode-toggle-for-steamos/)).
- Steam Input has Desktop, Big Picture and per-game configurations; Guide-button chords are "the only way you can set bindings for the Guide button in any configuration"; with DS4Windows-style remappers, Steam sees the emulated Xbox 360 pad instead of the real controller ([Steamworks docs](https://partner.steamgames.com/doc/features/steam_controller/getting_started_for_players?l=english)).
- Steam's UI moved to CEF in June 2023 ([Valve Developer Community](https://developer.valvesoftware.com/wiki/Chromium_Embedded_Framework)).
- The 2012 Big Picture beta shipped a "first person web browser" with a crosshair moved by the stick, and the Daisywheel text entry (letters in eight groups of four, picked with the stick and face buttons). Reviewers found the browser the hardest part to use ([Engadget](https://www.engadget.com/2012/09/11/steam-big-picture-beta-hands-on/), [PC Gamer](https://www.pcgamer.com/steam-big-picture-mode-we-kick-the-tyres-of-valves-tv-friendly-refit)).

**Inference**
- Big Picture on Windows is a full-screen window of the Steam client in the user's desktop session; it does not isolate input or focus from a desktop user. Steam Input's desktop layout acts on the focused window, which would fight a concurrent desktop user.
- No general web browser with TV navigation appears in the current Big Picture; streaming services are reached by adding a browser as a non-Steam shortcut (community guides).
- **Fit for sofa:** a model for the home screen and for per-context controller layouts; not reusable as a component (proprietary, game-centred).

Licence: proprietary. Activity: active.

### SteamOS gaming mode and gamescope

**What and how.** SteamOS boots into "gaming mode": Steam's Big Picture running inside gamescope, Valve's micro-compositor, as its own login session. "Switch to desktop" changes to a Plasma desktop session (via `steamos-session-select`). gamescope can also run nested inside another desktop.

**Verified**
- gamescope describes itself as the "SteamOS session compositing window manager" ([ValveSoftware/gamescope](https://github.com/ValveSoftware/gamescope)). Last push 2026-12-05, about 5.3k stars; GitHub reports no SPDX licence match (check the repository's licence file).
- ChimeraOS's gamescope-session provides the shared files for real sessions such as gamescope-session-steam or OpenGamepadUI-session; gamescope's embedded mode is tightly integrated with Steam, so a third-party client must imitate what Steam does ([ChimeraOS/gamescope-session](https://github.com/ChimeraOS/gamescope-session), MIT, last push 2026-01-06).
- On SteamOS-like systems, `steamos-session-select gamescope` switches sessions and Steam's "Switch to desktop" calls `/usr/bin/steamos-session-select` ([Fedora discussion](https://discussion.fedoraproject.org/t/how-to-switch-between-gamescope-and-gnome-sessions-without-login-screen-on-fedora-42/162250)).
- SteamOS 3.6 (2024) added HDMI-CEC features on the official dock: TV remote input, wake TV, input switching ([GamingOnLinux](https://www.gamingonlinux.com/2024/05/steamos-36-preview-for-steam-deck-brings-numerous-big-new-features)). A GitHub issue reports OK on the TV remote does nothing when Steam's search bar has focus ([steam-for-linux #10872](https://www.github.com/ValveSoftware/steam-for-linux/issues/10872)).
- Valve announced the Steam Machine, Steam Frame and a new Steam Controller in November 2025 for 2026; the Steam Machine has a built-in Steam Controller radio ([Engadget](https://www.engadget.com/gaming/pc/valve-announces-new-steam-machine-and-steam-controller-182836847.html)).

**Inference**
- The gamescope session model (a separate session with its own compositor, input and display ownership) is the cleanest isolation available, but on Linux it owns the whole seat. Combining it with a concurrent desktop user would need logind multi-seat or DRM leases (see isolation.md).
- **Fit for sofa:** the reference architecture for the Linux port; reusable components (gamescope, gamescope-session) once sofa targets Linux.

### Steam on-screen keyboard

**Verified**
- On Steam Deck desktop mode, Steam + X opens Steam's keyboard, and only while Steam is running and online; users report it is limited (no Ctrl, Alt, arrows) and unreliable, with many switching to third-party keyboards ([pimylifeup](https://pimylifeup.com/steam-deck-desktop-mode-keyboard/), [Windows Central](https://www.windowscentral.com/gaming/pc-gaming/how-to-bring-up-the-keyboard-on-steam-deck)).
- On Windows, the keyboard is reached through the Steam Input desktop configuration according to community posts ([Steam forum](https://steamcommunity.com/discussions/forum/10/3839928078018295950/?l=french)).

**Inference**
- Valve's own keyboard is excellent inside Steam's UI and weak outside it; sofa should own its keyboard rather than rely on Steam's.

## Windows

### Xbox mode (Xbox full screen experience, Windows 11)

**What and how.** A controller-first full-screen mode that starts a "gaming home app" (the Xbox app) as the launcher after sign-in. It shipped on Windows 11 handhelds in November 2025 and began rolling out to desktops, laptops and tablets on 2026-04-30. Entered and left with Win + F11, Task View or Game Bar.

**Verified**
- Requires Windows 11 24H2 or later, supported markets; Windows starts the gaming home app as a launcher; only one window is shown at a time and apps go full screen when possible; apps that open several windows may show only the most recent; minimise and maximise do nothing; some desktop shortcuts are disabled; on handhelds, "Enter Xbox mode on startup" limits background processes; Task View is opened with Win + Tab or a long press on the Xbox button ([Microsoft support](https://support.microsoft.com/en-US/servicing/os/windows/docs/2025/10/windows-gaming-full-screen-experience)).
- Rollout to Windows 11 PCs started 2026-04-30, gradually; the library aggregates Game Pass and installed games from major PC stores ([Xbox Wire](https://news.xbox.com/en-us/2026/04/30/xbox-mode-pc-windows-11/), [Windows blog, 2025-11-24](https://blogs.windows.com/windowsexperience/2025/11/24/xbox-full-screen-gaming-experience-now-available-for-windows-11-handhelds-and-in-preview-for-pcs/)).
- A forum post shows the home app stored as `GamingHomeApp` under `HKCU\Software\Microsoft\Windows\CurrentVersion\GamingConfiguration` ([Eleven Forum post](https://www.elevenforum.com/posts/676158/), seen through a search summary only); no source confirms a non-Microsoft launcher works.

**Inference**
- Xbox mode applies to the whole user session ("one window at a time"), so it cannot host a TV experience while someone works on another monitor. Its multi-monitor behaviour is undocumented.
- It shows that Microsoft now supports a shell-level "TV/console mode" inside the normal session; a future public home-app API would be worth watching as an entry point for sofa.

Licence: proprietary. Activity: active.

### Playnite (fullscreen mode)

**What and how.** An open-source game library manager (C#/WPF) integrating many stores and emulators, with a desktop mode and a controller-driven fullscreen mode with themes.

**Verified**
- Controller support exists only in fullscreen mode and uses SDL; full button customisation is deferred to Playnite 11 ([Playnite manual](https://api.playnite.link/docs/manual/gettingStarted/playniteFullscreenMode.html)).
- Playnite 11 is a from-scratch rewrite in a private repository until its beta; the official alpha FAQ says Playnite 11 will not support Linux (search summary of [Playnite docs](https://api.playnite.link/docs/wpfdevel11/manual/intro.html)).
- [JosefNemec/Playnite](https://github.com/JosefNemec/Playnite): MIT, about 14.7k stars, last push 2026-12-03.

**Inference**
- **Fit for sofa:** a candidate data source for the "games" part (library integrations), not a shell. Its rewrite makes the extension API unstable for now.

### Windows Media Center (legacy)

**Verified**
- Removed from Windows 10 in 2015 "due to decreased usage"; Microsoft said the main scenario was DVD playback and shipped a DVD Player app instead ([The Register](https://www.theregister.com/2015/05/05/no_windows_media_center_win_10/), [Thurrott](https://www.thurrott.com/windows/3319/confirmed-media-center-is-dead)).
- Its SDK guidance: the remote gives coarse positioning, selection and text entry; keep the interface simple and sparse; focus always on a single element; every focusable element reachable by remote, mouse and keyboard; no on-screen Back item because the remote has one ([Designing Applications for Windows Media Center](https://msdn.microsoft.com/en-us/library/bb189062(v=msdn.10)), [Reviewing Your Windows Media Center Application](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/windows-media-center-sdk/aa468482(v=msdn.10))).
- Its successor guidance for Xbox/TV UWP apps: XY focus navigation, mouse mode, focus visual, six presses maximum edge to edge, 5% TV-safe margin, 32 epx minimum control height, keyboard open when search opens ([Designing for Xbox and TV](https://learn.microsoft.com/en-us/windows/apps/design/devices/designing-for-tv)).

**Inference**
- The design rules are a free, field-tested checklist for sofa's UI. The product itself shows how little demand Microsoft saw for a PC media shell once TV and streaming moved to the web.

### MediaPortal

**Verified**
- MediaPortal 1 is a home theatre and DVR solution for Windows (GPL-3.0, last push 2026-12-04, about 270 stars); MediaPortal 2 is its successor (no SPDX licence reported, last push 2026-11-12) ([MediaPortal-1](https://github.com/MediaPortal/MediaPortal-1), [MediaPortal-2](https://github.com/MediaPortal/MediaPortal-2)).

**Inference**
- Still maintained but centred on local media and live TV; no relevance to DRM streaming services.

## Media centres and media clients

### Kodi

**What and how.** The reference open-source media centre (C++), with a skinning engine, keymaps that turn any input into actions, and add-ons. DRM streams go through the `inputstream.adaptive` add-on with a Widevine CDM.

**Verified**
- [xbmc/xbmc](https://github.com/xbmc/xbmc): GPL-2.0, about 21.6k stars, last push 2026-12-05. [xbmc/inputstream.adaptive](https://github.com/xbmc/inputstream.adaptive): last push 2026-11-30.
- Skins declare focus movement explicitly: `onup`, `ondown`, `onleft`, `onright` name the control (or group, which remembers its last focused item) that receives focus; `defaultcontrol` sets the initial focus ([Kodi wiki: Default control tags](https://kodi.wiki/view/Default_control_tags), via search summary; the wiki blocks automated fetches).
- The Netflix add-on's README states development is suspended because Netflix website changes prevent proper playback; when it worked, it was limited to SD on some Linux and Android devices; 4K needs Netflix certification, Widevine L1 and HDCP 2.2 ([CastagnaIT/plugin.video.netflix](https://github.com/CastagnaIT/plugin.video.netflix), MIT, last push 2026-07-10).
- A LibreELEC forum thread from February 2026 reports Widevine playback errors on x86-64 ([LibreELEC forum](https://forum.libreelec.tv/thread/30327-x86-64-netflix-errors-with-widevine/)).

**Inference**
- Kodi solves local media and navigation superbly, but third-party DRM services through scraping add-ons are a dead end: unofficial, fragile and capped at low resolution. Sofa can launch Kodi as one "app" but should not route streaming services through it.

### LibreELEC

**Verified**
- "Just enough OS for Kodi": read-only system partition; latest release 12.2.1 (2025-11-03, Kodi 21.3), 13.0 beta 1 on 2026-11-21 (Kodi 22 RC2); HDMI-CEC out of the box; generic PC, Raspberry Pi, Amlogic, Rockchip, Allwinner builds ([libreelec.tv](https://libreelec.tv/)). [LibreELEC.tv repo](https://github.com/LibreELEC/LibreELEC.tv) last push 2026-12-05.

**Inference**
- A dedicated-appliance model (the whole machine is the media centre); only the CEC integration is relevant to sofa.

### Plex HTPC

**Verified**
- Plex HTPC combines the app framework of the Plex desktop apps with the UI of Plex's TV and console apps; features include remote and controller support, refresh-rate switching, multichannel audio; playback uses mpv; the UI is a fixed 16:9 frame ([Plex forum announcement](https://forums.plex.tv/t/introducing-plex-htpc/703075), [Plex support](https://support.plex.tv/articles/htpc-settings/)).
- Users report no update since mid-2025 and speculate the legacy Qt/C++ code base will not be renovated ([Plex forum](https://forums.plex.tv/t/are-the-desktop-apps-dead/935518)).

**Inference**
- The pattern (desktop app shell embedding the vendor's TV web UI plus a native player) is exactly what sofa would want from every service, but only the service owner can do it. Licence: proprietary.

### Jellyfin Desktop (formerly Jellyfin Media Player)

**Verified**
- Desktop client built with Qt WebEngine and libmpv: UI in the web engine, playback in mpv with passthrough and hardware decoding ([jellyfin/jellyfin-desktop](https://github.com/jellyfin/jellyfin-desktop), GPL-2.0, about 6.1k stars, last push 2026-12-05; the old `jellyfin-media-player` repository redirects there).

**Inference**
- A clean, open example of "web UI plus native player" for a service sofa does not need DRM for; launchable as an app.

### Emby Theater

**Verified**
- The Electron-based Emby Theater desktop app was discontinued in 2025, superseded by a new Windows app that no longer uses Electron ([Emby Windows FAQ](https://emby.media/support/articles/apps/windows/Emby-Windows-FAQ.html), [Emby forum](https://emby.media/community/topic/137514-please-provide-a-windows-emby-theatre-legacy-version)).

**Inference**
- Another vendor 10-foot desktop app retired; reinforces the "browser is the durable path" lesson.

## Linux couch distributions and shells

### Plasma Bigscreen (KDE)

**What and how.** A Plasma shell for TVs: a Wayland desktop environment on KWin, Qt and Kirigami, with a row-based home screen, a sidebar overlay on the home button, and its own settings app. Revived in 2025 after the Mycroft era, it is part of Plasma releases again since Plasma 6.7 (2026-06-16) and was tagged 6.8.4 on 2026-12-01.

**Verified**
- README: "Plasma shell for TVs"; components include `inputhandler` ("a daemon that interprets controllers and TV remotes as keyboard input"; CEC through libcec, controllers through SDL), `webapp-viewer` (opens web apps added from settings), `uvcviewer` (shows a console through a UVC capture adapter) ([invent.kde.org/plasma/plasma-bigscreen](https://invent.kde.org/plasma/plasma-bigscreen)).
- The input daemon maps controller buttons to evdev keys: Guide to Meta, South to Enter, East to Cancel/Escape, West to Menu, shoulders to Shift+Tab/Tab, Back to Back, D-pad to arrows; a 2026 addition injects through the XDG RemoteDesktop portal (`inputhandler/sdlcontroller.cpp`, `inputhandler/xdgremotedesktopsystem.cpp` in the repository).
- `webapp-viewer` is a QtWebEngine app (`Qt::WebEngineQuick`) whose default user agent is a desktop Linux Chrome string (`webapp-viewer/useragent.cpp`).
- Home button from anywhere opens a sidebar to search, open settings, go home or switch running apps; inputs: CEC remote, controller, keyboard and mouse, phone via KDE Connect; listed apps include YouTube via VacuumTube, Jellyfin and Kodi ([plasma-bigscreen.org](https://plasma-bigscreen.org/)).
- A July 2025 developer write-up: designed for arrow-key navigation; search through KRunner; no virtual keyboard supports arrow navigation yet (planned in Plasma Keyboard); an app to swap sessions from Plasma Desktop; Meta goes home; open questions on goals and the lack of a TV UI framework in KDE; Kodi works well with arrows, Jellyfin probably lacks arrow navigation ([Devin Lin, Planet KDE](https://planet.kde.org/devin-lin-espidev-2025-07-10-diving-into-plasma-bigscreen/)).
- "Plasma Bigscreen: New in this release" appears in the Plasma 6.7.0 changelog ([changelog](https://kde.org/announcements/changelogs/plasma/6/6.6.5-6.7.0/)).
- Licences: mixed per file (LGPL-2.0-or-later, GPL-2.0/3.0 as seen in source headers; REUSE-compliant).

**Inference**
- Bigscreen is the closest open design to sofa's shell (home overlay, everything mapped to keys, web apps as first-class tiles) and a good code reference for CEC and controller handling. Its web apps run in QtWebEngine on Linux, so DRM services would get software Widevine at best (unverified whether they play at all). It is a full session, not a coexisting seat.

### Bazzite (HTPC / Deck image)

**Verified**
- The Deck/HTPC image boots into Steam Gaming Mode (gamescope); Desktop Mode is reached from the power menu; modern AMD GPU recommended, Nvidia in beta with major caveats ([Bazzite docs: HTPC install](https://docs.bazzite.gg/uk/General/Installation_Guide/Installing_Bazzite_for_HTPC_Setups/), [Steam Gaming Mode overview](https://docs.bazzite.gg/uk/Handheld_and_HTPC_edition/Steam_Gaming_Mode/)).
- [ublue-os/bazzite](https://github.com/ublue-os/bazzite): Apache-2.0, about 9.4k stars, last push 2026-12-05.

**Inference**
- A packaging of SteamOS's model on generic hardware; the Nvidia caveat matters for a reference machine with an Nvidia GPU.

### ChimeraOS

**Verified**
- "A Steam Big Picture based couch gaming OS" ([ChimeraOS/chimeraos](https://github.com/ChimeraOS/chimeraos), MIT, about 2k stars, last push 2026-08-02). Games and Flathub apps are installed through a "Chimera" web app reachable from a phone; many Flathub apps have compatibility issues with the ChimeraOS compositor ([ChimeraOS wiki: Feature Details](https://github.com/ChimeraOS/chimeraos/wiki/Feature-Details)).

**Inference**
- The phone-as-admin-console idea (manage the TV box from a browser on the phone) is worth borrowing for sofa's configuration.

### OpenGamepadUI and InputPlumber (ShadowBlip)

**Verified**
- OpenGamepadUI: open-source gamepad-native launcher and overlay built on Godot 4, with plugins and per-game gamepad profiles; "very early stages of development" (GPL-3.0, about 1k stars, last push 2026-11-12) ([OpenGamepadUI](https://github.com/ShadowBlip/OpenGamepadUI)).
- InputPlumber: "input router and remapper daemon for Linux" (GPL-3.0, last push 2026-11-20) ([InputPlumber](https://github.com/ShadowBlip/InputPlumber)).

**Inference**
- InputPlumber is the Linux counterpart of the input router sofa needs; a reuse candidate for the Linux port.

### Batocera

**Verified**
- Retro-gaming distribution with EmulationStation and a bundled Kodi; v43 released 2026-05-08 ([Batocera wiki: Kodi](https://wiki.batocera.org/en:kodi), [batocera.org changelog](https://batocera.org/changelog)); [repo](https://github.com/batocera-linux/batocera.linux) last push 2026-12-05.

**Inference**
- Appliance model for emulation; no streaming-service story. Not relevant beyond EmulationStation as a possible "games" app.

### webOS Open Source Edition

**Verified**
- LG's open-source webOS for Raspberry Pi 4 and QEMU; release 2.28.0 on 2025-03-27 (Qt 6.8.1, Enact CLI 6.1.3); Enact (React-based) is its web app framework ([webOS OSE 2.28.0 release](https://www.webosose.org/blog/2025/03/27/webos-ose-2-28-0-release/)). [build-webos](https://github.com/webosose/build-webos) last push 2025-04-01.

**Inference**
- No streaming-service DRM path on a PC; relevant only as a source of TV UI patterns (Enact has spatial navigation built in, not verified here) and because sofa's TV-side app on LG TVs is a webOS app.

### Android TV on a PC (Android-x86, Bliss OS, Waydroid)

**Verified**
- Generic Android x86 builds can only get Widevine L3, since certification is per device ([Waydroid issue](https://www.github.com/waydroid/waydroid/issues/1408)); Waydroid Android TV 13 builds (LineageOS 20) ship Widevine L3 on x86-64 only ([waydroid-androidtv-builds](https://github.com/supechicken/waydroid-androidtv-builds), GPL-3.0).
- Netflix on Android plays HD only with Widevine L1; L3 devices stay at SD ([XDA](https://www.xda-developers.com/google-pixel-face-issues-hd-netflix-playback/), [ASUS FAQ](https://www.asus.com/support/faq/1044946/)).
- Android-x86 is considered inactive as of 2025; Bliss OS continues the x86 line (Bliss OS 18 on Android 15 in its sources) ([Wikipedia: Android-x86](https://en.wikipedia.org/wiki/Android-x86), [BlissOS on GitHub](https://github.com/BlissOS)).

**Inference**
- Running the official Android TV apps on a PC yields SD Netflix at best, plus Play Integrity and certification hurdles; not viable for sofa's quality goals.

## Remote control and link solutions

### MagicRemoteService (LG webOS)

**What and how.** A webOS web app on the TV plus a C# Windows program running as a service. The TV app displays the PC's HDMI input full screen, captures Magic Remote input (pointer, gyroscope, keys) and sends it over a WebSocket; the PC side reproduces mouse and keyboard with `SendInput`. Optional Wake-on-LAN from the TV.

**Verified**
- Architecture: TV app uses the webOS API and DOM events, WebSockets for data, Node.js UDP for Wake-on-LAN; PC app uses `System.Net.Sockets` and `SendInput`; plain TCP from the TV performed worse than WebSockets; no encryption, so not for untrusted networks; requires developer mode and the webOS CLI; the TV app must be reinstalled after most updates; automatic webOS keyboard pop-up on text focus is listed as unsolved; the blue key opens the webOS keyboard ([README](https://github.com/Cathwyler/MagicRemoteService)).
- The TV app plays `ext://hdmi` in a `<video>` element, watches the input through `luna://com.webos.service.eim`, reads the remote's motion sensor through `luna://com.webos.service.mrcu`, and is declared `"transparent": true`, `"defaultWindowType": "floating"` (`Resources/TV/MagicRemoteService/main.js` and `appinfo.json` in the repository).
- GPL-3.0, about 190 stars, latest release 1.2.5.5 (2025-07-30), last push 2026-08-05. Tested on webOS 6.0 and Windows 10.
- Related: [magic4pc](https://github.com/Wouterdek/magic4pc) (MIT, inactive since 2022); [webOS Homebrew Channel](https://github.com/webosbrew/webos-homebrew-channel) (MIT, active) for sideloading.

**Inference**
- This is the proven way to "start sofa from the TV" on LG: a TV app that shows the HDMI input and forwards input over the network. Sofa needs the same transport but delivering TV actions to sofa's input router (not `SendInput` into the focused window), with authentication and encryption.

### Moonlight, Sunshine and Apollo

**Verified**
- Sunshine: self-hosted game-stream host for Moonlight (GPL-3.0, about 44k stars, last push 2026-12-05; the LizardByte repository now resolves to [SunshineStream/Sunshine](https://github.com/SunshineStream/Sunshine)).
- Apollo: a Sunshine fork with a built-in virtual display on Windows (SudoVDA) matching the client's resolution and frame rate, created when a stream starts and removed when it ends, a fixed display identity per client, a per-client permission system, clipboard sync; Windows-only virtual display; the author says Apollo/Artemis will eventually stop being compatible with upstream (GPL-3.0, about 11.9k stars, last push 2026-05-21) ([ClassicOldSong/Apollo](https://github.com/ClassicOldSong/Apollo)).
- Moonlight-qt (GPL-3.0, last push 2026-12-04) and moonlight-tv for LG webOS and Raspberry Pi, TV-remote UI, up to four controllers, installed through dev-manager-desktop or an IPK (GPL-3.0, last push 2026-11-21) ([moonlight-tv](https://github.com/mariotaku/moonlight-tv)).

**Inference**
- Apollo's per-client virtual display is a working example of giving a remote viewer its own display without touching the desktop user's monitors. It solves games and non-DRM content only: captured frames do not include hardware-protected video (isolation.md). Worth keeping as an optional "no cable" mode for games.

### Unified Remote

**Verified**
- Commercial phone app (Android, iOS) plus a computer server (Windows, macOS, Linux, Raspberry Pi), "100+ app remotes", custom keyboards, Wake-on-LAN, by Unified Intents AB since 2010 ([unifiedremote.com](https://www.unifiedremote.com/)).

**Inference**
- Confirms demand for a phone as keyboard and remote; closed source, so only the idea is reusable. Sofa's phone path could reuse its own TV-link protocol.

### HDMI-CEC adapters (Pulse-Eight)

**Verified**
- The Pulse-Eight USB-CEC adapter sits inline on the HDMI cable and connects the PC to the CEC bus over USB, for power on/off, input switching and remote keys; libcec is the open-source library behind it, supported on Windows 10/11; inline passthrough up to 4K60, not 4K120 ([Pulse-Eight manual](https://support.pulse-eight.com/support/solutions/articles/30000048842-usb-cec-adapter-user-manual), [What is libcec](https://support.pulse-eight.com/support/solutions/articles/30000053002-what-is-the-pulse-eight-cec-adapter-and-libcec-)).
- Almost no PC GPU supports CEC in hardware; Club3D CAC-1080 (DisplayPort to HDMI) is an alternative with CEC ([Arch wiki: HDMI-CEC](https://wiki.archlinux.org/title/HDMI-CEC)).
- [Pulse-Eight/libcec](https://github.com/Pulse-Eight/libcec): last push 2026-11-25.

**Inference**
- CEC is the only way to use the TV's own remote without a TV-side app, but it costs extra hardware and caps passthrough at 4K60 for the Pulse-Eight model. Sofa should treat CEC as one optional input source behind its router.

### Flirc

**Verified**
- A USB IR receiver that pairs with any IR remote and presents itself to the OS as a keyboard; built-in profiles (Kodi, Windows MCE, keyboard, media keys) and any-button-to-any-key mapping ([flirc.tv](https://flirc.tv/flirc-usb), [Kodi wiki: FLIRC](https://kodi.wiki/view/FLIRC)).

**Inference**
- Keyboard emulation makes it work everywhere but gives the receiving software no way to tell it apart from a real keyboard (unless it reads the device identity, as raw input allows). Sofa should accept such devices as an input source identified by device, not by key codes alone.

## Browser-based TV shells

### Google Cobalt and YouTube Leanback

**Verified**
- Cobalt: "a lightweight HTML5 application container" (BSD-3-Clause, last push 2026-12-05); the repository now has a Chromium-style tree with a `starboard` directory ([youtube/cobalt](https://github.com/youtube/cobalt)).
- YouTube's TV interface (Leanback) is an HTML5 app at `youtube.com/tv` that YouTube blocks from regular browsers; VacuumTube wraps it in Electron "pretending to be the YouTube app", adds controller support and an ad blocker (MIT, about 1.3k stars, last push 2026-11-19) ([shy1132/VacuumTube](https://github.com/shy1132/VacuumTube)). Plasma Bigscreen recommends VacuumTube for YouTube.

**Inference**
- Cobalt is built for device makers porting YouTube to TV hardware, not a general shell for third-party sites. The useful lesson is Leanback itself: sofa should open YouTube's TV UI with a TV user agent rather than adapt youtube.com.

### Hobby TV launchers for Windows (2025-2026)

A wave of small launchers appeared in 2025-2026 with the same goal as sofa's first spike. All are single-author, low-star, and very recent.

**Verified**
- **tv-os** (C# .NET 10, WPF, MIT, created 2026-11-08, last push 2026-12-05): each service runs in its own WebView2 control inside the launcher's window, with its own sign-in; YouTube in its TV interface; per-service configuration (`ArrowNav` to move focus on arrows for mouse-built sites, `Back` strategy, `HidePlayReady` to make the page use Widevine, `HideElements`, `PauseButton`, `NextButton`, `PlayerEscape`); a low-level keyboard hook catches Home and Back system-wide; pausing via DevTools key presses because pausing the `<video>` directly wedged Disney+; Netflix and Prime Video not yet checked at the TV ([gelleby-hash/tv-os](https://github.com/gelleby-hash/tv-os)).
- **CouchTV** (C#, WPF, created 2026-10-03): sets itself as the user's Windows shell so Explorer never loads; paid services open in Edge `--app` windows on a dedicated profile, free sites in Brave; avoids Edge kiosk mode because it browses privately and logs out of Netflix; injects scripts through Edge's DevTools connection (`tv.js` moves focus geometrically); the phone's keyboard pops up when a TV text field takes focus ([charan-mudiraj/CouchTV](https://github.com/charan-mudiraj/CouchTV)).
- **couch-launcher** (Electron, created 2026-10-13): non-DRM services embedded, DRM services opened in Chrome or Edge because Electron lacks a VMP-signed Widevine; a gamepad reader and the launcher's keyboard are injected into Chrome over CDP; the Chrome window closes itself when the user leaves full screen ([lcorb10/couch-launcher](https://github.com/lcorb10/couch-launcher), README in Spanish).
- **PC-Launcher** (C#, MIT, 2025, about 10 stars): Windows launcher for web streaming with gamepad mapping ([PC-Launcher](https://github.com/PC-Launcher/PC-Launcher)). Others: Couch-TV (phone remote, kiosk windows), KokeshiTV (Tauri), stream_launcher (Gecko), pwntv (scope only, "none of the above is implemented yet").

**Inference**
- These projects independently converge on the same architecture: a native home screen, a system Chromium (Edge, Chrome or WebView2) for DRM, CDP to inject navigation scripts and keys, a per-service adapter table, and a global key hook for Home. That convergence validates sofa's spike direction. None handles a concurrent desktop user, and none is a maintained base to build on.

### Spatial navigation libraries

**Verified**
- [Norigin Spatial Navigation](https://github.com/NoriginMedia/Norigin-Spatial-Navigation): React hooks for key and remote navigation on browsers and smart TVs (MIT, about 500 stars, last push 2026-11-17).
- [js-spatial-navigation](https://github.com/luke-chang/js-spatial-navigation): MPL-2.0, last push 2024-05-23.
- [WICG spatial-navigation polyfill](https://github.com/WICG/spatial-navigation): archived (last push 2026-03-23). [BBC LRUD](https://github.com/bbc/lrud) and [BBC TAL](https://github.com/bbc/tal): archived.
- Chromium's `content_switches.cc` on `main` still defines `kEnableSpatialNavigation = "enable-spatial-navigation"` ([source](https://chromium.googlesource.com/chromium/src/+/main/content/public/common/content_switches.cc)).

**Inference**
- For sofa's own UI, Norigin is the maintained option. For third-party sites, a library cannot be assumed to fit their DOM; geometric navigation injected per site (as CouchTV and tv-os do), possibly backed by Chromium's built-in switch, needs testing.

## DRM reference points used above

These are the figures the lessons rely on; isolation.md holds the full DRM analysis.

- Netflix maximum resolution by browser on Windows: Edge 2160p, Chrome 2160p (both with extra Ultra HD requirements), Firefox and Opera 1080p; on Linux, Edge, Chrome, Firefox and Opera 1080p with no support guarantee ([Netflix help 23742](https://help.netflix.com/en/node/23742)).
- Disney+: "4K streaming is not available on computer browsers, which are limited to 720p" ([Disney+ help](https://help.disneyplus.com/en-GB/article/disneyplus-en-nl-video-quality)).
- WebView2: a Microsoft Teams engineer states WebView2 supports Widevine out of the box because it uses the Edge runtime, unlike Electron, which bundles its own Chromium ([microsoft/live-share-sdk #14](https://github.com/microsoft/live-share-sdk/issues/14)).
- Electron: castLabs ECS ships development-signed Widevine builds; production needs VMP signing through the free EVS service (Windows and macOS; Linux has no VMP) ([castlabs/electron-releases](https://github.com/castlabs/electron-releases), [EVS wiki](https://github.com/castlabs/electron-releases/wiki/EVS)).
