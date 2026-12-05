# TV <-> PC link: capturing the TV remote and making it TV-agnostic

Research date: 2026-12-05. Scope: how the sofa TV app talks to the sofa engine on the PC, what an LG webOS app can and cannot do for us, what the equivalents are on other TVs, and the protocol we should design. Starting point: the MagicRemoteService prototype (upstream at commit [`36cbec1`](https://github.com/Cathwyler/MagicRemoteService/tree/36cbec15b6eeeebb13b0f2dcebe906c818135b6a), GPL-3.0).

Convention: in each section, **Verified** lists facts backed by the linked source; **Inference** lists conclusions drawn from those facts that have not been tested or found stated anywhere.

## Recommendation

**Split the link into two planes, put one adapter per TV platform behind each, and terminate everything in the engine.**

1. **Control plane, PC to TV (no sofa code on the TV needed).** The engine drives the TV through the platform's own remote-control API: power on (Wake-on-LAN), launch the sofa TV app, switch input, power off or blank the screen. On LG this is the webOS "second screen" WebSocket API (SSAP, `wss://<tv>:3001`, one pairing prompt on the TV). Samsung, Android TV and HDMI-CEC have equivalents. This plane is what makes "start sofa from the TV" and "PC sleeps, TV follows" work.
2. **Input plane, TV to PC (sofa TV app).** A small TV app captures remote keys, pointer and motion, and streams them to the engine as raw, timestamped events. All mapping from raw events to sofa actions lives in the engine, once, not in each TV app.

**Protocol outline ("sofa-link"):**

- **Transport:** one WebSocket opened by the TV web app straight to the engine (binary frames). No UDP and no WebRTC: a webOS web app cannot open UDP sockets, LG forum staff say WebRTC is reserved to partner apps, and routing through the TV's Node service adds a bus hop that upstream found much slower. TCP head-of-line blocking is acceptable on a LAN if pointer samples are coalesced (latest value wins).
- **Security:** Noise protocol inside the WebSocket (pure-JS X25519 / ChaCha20-Poly1305), not TLS: the TV web engine would reject a self-signed `wss://` certificate on a LAN IP, and we cannot install a CA on the TV. First pairing uses **Noise XX plus a 6-digit short authentication string (SAS)** derived from the handshake hash: the engine shows it in the hub (the HDMI picture is a physically trusted channel from the PC to the viewer), the TV app shows it in its overlay, the user presses OK. Both sides then pin each other's static key; later sessions use Noise IK (one round trip, TV knows the engine key). A PIN-based PAKE (CPace or SPAKE2, RFC 9382) is the alternative if numeric comparison proves awkward. A raw PIN must not be used as a Noise PSK (PSKs must carry 256 bits of entropy).
- **Discovery and bootstrap:** the engine already needs SSAP to launch the TV app; it passes `{engine address, engine public key, protocol version}` as launch parameters. The TV app therefore never has to discover anything. mDNS/DNS-SD (`_sofa._tcp`) is kept for the engine to find TVs and for platforms without a launch-parameter channel.
- **Messages:** a `Hello` with protocol version and a capability descriptor (which keys, pointer, motion, keyboard, platform), then a stream of input events (`key down/up` with platform code and normalized sofa key, `pointer abs x/y` in a normalized space, `motion` samples, `wheel`, `text`, `cursor visible`, `app visibility`) and a few engine-to-TV commands (show the TV keyboard, hide the cursor, show a message, keepalive). Schema-defined binary encoding (Protocol Buffers or CBOR), versioned by field numbers, with a JSON debug mode.
- **Session lifecycle:** explicit states (TV app hidden, connecting, paired, active, PC asleep, TV off) with heartbeats both ways; the engine is the source of truth for power coupling (TV off when the PC sleeps, Wake-on-LAN both ways).
- **Generic fallback:** an HDMI-CEC adapter on the PC side gives a TV-agnostic, app-free path for the basic keys (arrows, OK, back, playback) and for power/input control, at the cost of a USB-CEC dongle and partial key coverage.

**First LG adapter:** keep the upstream "overlay" design (a transparent floating sofa app over the TV's native HDMI app), rebuilt on the documented `sensor2` motion API, and prototype the alternative "embed" design (`<video>` of `ext://hdmi:N` inside a full-screen sofa app) side by side, because the choice hinges on picture-path behaviour we have not measured (see Risks).

### Constraints that most affect the design

1. **No official way to auto-start an app at TV power-on** on webOS; the engine has to launch it (SSAP) or the user does.
2. **The Home key is never available to apps** (webOS documents Home as "Returns to Home Screen"; Android documents `KEYCODE_HOME` as never delivered). The hub's "home" must be another key.
3. **Distribution:** an app that overlays the HDMI picture and uses undocumented APIs is a poor fit for the LG Content Store. Realistic channels for an open-source project are Developer Mode (expires, apps are removed on expiry) and the Homebrew Channel (rooted TVs, model and firmware dependent).
4. **PC GPUs essentially lack CEC;** the CEC fallback needs extra hardware, and an inline USB-CEC adapter caps video at 4K60 4:2:0 8-bit unless wired outside the video path.
5. **The remote's capabilities differ per TV** (pointer and motion on LG; colour keys only on some remotes), so the protocol must announce capabilities instead of assuming a key set.

## 1. LG webOS: what a web app can do

### 1.1 Keys

**Verified**

- Key codes a web app receives: arrows 37/38/39/40, OK 13, Back 461 on all remotes; Red/Green/Yellow/Blue 403/404/405/406 "MR26GB only"; Play 415, Pause 19, Fast-forward 417, Rewind 412, Stop 413 "conventional remote only" (media keys "do not exist on Magic Remote"). Channel +/- are "N/A" for apps. Number keys enter characters, no key codes listed. Smart Home "Returns to Home Screen". Power, volume, mute and the AI key are "general system functions". ([Magic Remote guide](https://webostv.developer.lge.com/develop/guides/magic-remote))
- Back: short press goes back; long press means "Exit to Home". Setting `disableBackHistoryAPI: true` in `appinfo.json` delivers Back as a `keydown` with keyCode 461 that the app handles itself. ([Magic Remote guide](https://webostv.developer.lge.com/develop/guides/magic-remote), [Back Button guide](https://webostv.developer.lge.com/develop/guides/back-button), [appinfo.json](https://webostv.developer.lge.com/develop/references/appinfo-json))
- Long press on other keys performs "the alternate key function"; the guide gives no API for detecting it, so it has to be timed from keydown/keyup. ([Magic Remote guide](https://webostv.developer.lge.com/develop/guides/magic-remote))
- Some keys report `key: "Unidentified"` while `keyCode` is correct, so match on `keyCode`. ([LG developer forum](https://forum.webostv.developer.lge.com/t/some-of-the-keys-in-magic-remote-are-giving-key-parameter-as-unidentified/3961))
- Store QA rule (webOS 23 to 25): "A click on the Back button on the entry page of the app must display the Home screen." ([App Self Checklist](https://webostv.developer.lge.com/distribute/app-self-checklist))

**Inference**

- Usable keys for sofa on a Magic Remote: arrows, OK, Back (short), numbers, colour keys on remotes that have them. Home, volume, channel, power and long-press Back are not ours. This matches the prototype's observation that Home is reserved.
- Back must be forwarded to the hub, which conflicts with the store QA rule above; another reason the store is not our channel.

### 1.2 Pointer and motion

**Verified**

- Pointer mode uses standard mouse events; pressing an arrow switches to 5-way mode and hides the cursor; shaking the remote returns to pointer mode. While system overlays (Launcher, Settings) are shown, apps "cannot receive the pointer events"; `focus`/`blur` signal this. ([Magic Remote guide](https://webostv.developer.lge.com/develop/guides/magic-remote))
- `cursorStateChange` (webOS 2.x+) reports cursor visibility in `event.detail.visibility`. ([System UI Visibility](https://webostv.developer.lge.com/develop/guides/system-ui-visibility))
- `luna://com.webos.service.mrcu`: `sensor/getSensorData` (what the prototype uses, up to 100 packets/s with `callbackInterval: 1`) is "likely to be deprecated soon". The replacement `sensor2/*` (webOS 24+) offers `getSensorEventData` with `sensorType` `coordinate`, `gyroscope`, `acceleration`, `gameRotationVector`, etc., and `setSensorInterval` from 10 to 1000 ms (default 1000 ms). The `coordinate` output gives the cursor's screen x/y directly. ([Magic Remote reference](https://webostv.developer.lge.com/develop/references/magic-remote), [Sensor Data for Motion Sensor](https://webostv.developer.lge.com/develop/guides/motion-sensor-sensor-data))
- The remote's sensor sleeps when the remote is idle. ([search summary of LG Motion Sensor guide](https://webostv.developer.lge.com/develop/guides/motion-sensor-implementation), not read in full)
- The prototype computes its own pointer from gyroscope data, hides the system cursor with `webOSSystem.setCursor(<transparent png>)` and sends absolute and relative positions. ([upstream main.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/MagicRemoteService/main.js))

**Inference**

- On webOS 24+, `sensor2` `coordinate` at 10 ms lets the TV report the platform's own pointer position (same feel as the native cursor) instead of re-deriving it from the gyroscope. Keep gyroscope/quaternion as a capability for older TVs and for motion uses (air-mouse in games).
- Pointer events stop when a system overlay is open; the engine must treat `blur` as "pointer lost", not as "pointer still at last position".

### 1.3 Running over the HDMI input

**Verified**

- Two documented-by-community ways exist:
  - **Embed:** a `<video>` with `<source type="service/webos-external" src="ext://hdmi:1">` shows an input inside the app. webOSBrew calls it undocumented and notes that "only a single external input can be displayed at the same time". ([webOSBrew web app guide](https://www.webosbrew.org/develop/guides/web-app))
  - **Overlay:** the upstream app declares `"transparent": true`, `"defaultWindowType": "floating"`, `"noSplashOnLaunch": true` and launches the native input app (`com.webos.app.hdmiN`); its JS service watches the foreground app over the TV's local SSAP socket and relaunches the floating overlay whenever the HDMI app comes to the front. ([upstream appinfo.json](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/MagicRemoteService/appinfo.json), [upstream service.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/Service/service.js)). Both modes exist in upstream code behind a `bOverlay` flag ([main.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/MagicRemoteService/main.js)).
- The official `appinfo.json` reference documents `transparent` but not `defaultWindowType` or `noSplashOnLaunch`. ([appinfo.json](https://webostv.developer.lge.com/develop/references/appinfo-json))
- Web apps render at 1920x1080 or 1280x720: "UHD is not supported for web apps". ([appinfo.json](https://webostv.developer.lge.com/develop/references/appinfo-json))
- The upstream app watches `luna://com.webos.service.eim/getAllInputStatus` to know whether the PC's HDMI signal is present, and answers screen-saver requests through `luna://com.webos.service.tvpower` to keep the screen saver away while connected. ([main.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/MagicRemoteService/main.js))

**Inference**

- Overlay keeps the TV's native HDMI pipeline (picture modes, game mode, VRR, 4K HDR) untouched, since the PC picture is shown by LG's own input app. Embed routes the picture through a media element inside a 1080p web app; whether game mode, ALLM, VRR, HDR and low latency survive is unknown and must be measured. Embed in exchange gives a single app that owns the screen and the keys, without the relaunch loop.
- The overlay relies on several undocumented behaviours (floating window type, localhost SSAP). It is the most fragile part of the LG adapter across firmware updates.

### 1.4 Lifecycle, start at power-on, keeping alive

**Verified**

- App states: launched (foreground), suspended (hidden, after `visibilitychange`), terminated. `handlesRelaunch` lets a running app handle `webOSRelaunch` in the background. ([App Lifecycle Management](https://webostv.developer.lge.com/develop/guides/app-lifecycle-management), [appinfo.json](https://webostv.developer.lge.com/develop/references/appinfo-json))
- LG forum staff: "no APIs for launching an app automatically when the TV is turned on are provided". The built-in Power On Screen setting can open Home or the last input, not an app. ([forum](https://forum.webostv.developer.lge.com/t/how-to-make-the-app-launch-automatically-after-power-on/28121), [LG support](https://www.lg.com/us/support/help-library/how-to-set-the-startup-screen-on-your-lg-tv--20155412183664))
- JS services: "they don't stay running all of the time"; no C/C++ add-ons; Node.js v16.20.2 on webOS 25, v20.12.2 on webOS 26. ([JS Service Basics](https://webostv.developer.lge.com/develop/guides/js-service-basics))
- The `webos-service` library has "a 5-second timer" that stops a service with no pending message or subscription; LG recommends an ActivityManager activity kept "live" for as long as the service must run, and `service.activityManager.idleTimeout` can be raised. ([JS Service FAQ](https://webostv.developer.lge.com/develop/guides/js-service-faq))
- Upstream keeps its service alive with an ActivityManager activity, and re-arms a persistent activity every 5 seconds to relaunch the overlay. It also schedules an activity every 28 days that launches `com.palmdts.devmode` with `{extend: true}` to extend Developer Mode. ([service.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/Service/service.js))

**Inference**

- The webOS 25 behaviour seen in the prototype (service exits before its first call unless a timer is pending) is consistent with the 5-second idle timer; the documented fix is an ActivityManager activity rather than a dangling timer. To verify on webOS 25.
- "Start sofa from the TV" means either the user launches the sofa tile, or the engine launches the app over SSAP after Wake-on-LAN. Both should exist.

### 1.5 Wake and power coupling

**Verified**

- The TV JS service can send Wake-on-LAN with Node `dgram` (upstream does it). ([upstream README](https://github.com/Cathwyler/MagicRemoteService), [service.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/Service/service.js))
- The PC can wake an LG TV by Wake-on-LAN if "Turn on via Wi-Fi" is enabled, "regardless of using WiFI or Ethernet"; some setups also need Quickstart+ / "Always ready"; same subnet only; some OLEDs cannot be woken during pixel refresh. LGTV Companion (MIT) couples TV power to PC shutdown, sleep and idle this way, after accepting a pairing dialog on the TV. ([LGTV Companion](https://github.com/JPersson77/LGTVCompanion))
- SSAP endpoints used by Home Assistant's client include `system.launcher/launch`, `tv/switchInput`, `system/turnOff`, `com.webos.service.tvpower/power/turnOffScreen`, and it prefers `wss://` on port 3001 over `ws://` 3000 because newer firmware may reject `ws://`. ([aiowebostv endpoints.py](https://github.com/home-assistant-libs/aiowebostv/blob/4a9f06b5fcac21d7c2b3637d8b9dd04ada22d117/aiowebostv/endpoints.py), [webos_client.py](https://github.com/home-assistant-libs/aiowebostv/blob/4a9f06b5fcac21d7c2b3637d8b9dd04ada22d117/aiowebostv/webos_client.py), [Home Assistant docs](https://www.home-assistant.io/integrations/webostv))
- Upstream's TV service talks to SSAP on `127.0.0.1:3000` from inside the TV. ([service.js](https://github.com/Cathwyler/MagicRemoteService/blob/36cbec15b6eeeebb13b0f2dcebe906c818135b6a/MagicRemoteService/Resources/TV/Service/service.js))

**Inference**

- The engine can own the whole power story from the PC: WoL the TV, SSAP-launch the sofa app with bootstrap parameters, `turnOff` or `turnOffScreen` on PC sleep. The TV-side WoL to the PC stays useful when the user starts from the TV.
- If LG removes plain `ws://3000` on localhost too, upstream's overlay relaunch loop breaks; our TV service should use 3001.

### 1.6 Other webOS capabilities

**Verified**

- `appinfo.json` has `cloudgame_active` (webOS 23+) for apps that read gamepad HID input directly. Icon 80x80 PNG (mandatory), `largeIcon` 130x130, splash 1920x1080; the LG store uses a separately uploaded 400x400 icon. ([appinfo.json](https://webostv.developer.lge.com/develop/references/appinfo-json))
- Web engine: Chromium 108 (webOS 24), 120 (webOS 25), 132 (webOS 26); 87 on webOS 22, 79 on webOS 6. ([Web API and Web Engine](https://webostv.developer.lge.com/develop/specifications/web-api-and-web-engine))
- WebRTC: LG forum staff answer that WebRTC "is only available on contracted partner apps". ([forum](https://forum.webostv.developer.lge.com/t/inquiry-regarding-webrtc-support-on-webos-tv/28059))

**Inference**

- Controllers should stay connected to the PC (see [isolation.md](isolation.md)); `cloudgame_active` only matters if a controller is plugged into the TV.

### 1.7 Distribution

**Verified**

- Developer Mode: requires an LG Developer account; a session runs for a limited time and can be extended with EXTEND, but "If the session time runs out, you cannot extend the session time"; on expiry the installed apps are uninstalled; Developer Mode is also disabled after ten reboots without network. The Key Server button serves the SSH key once to `ares-novacom --getkey`. ([Developer Mode App](https://webostv.developer.lge.com/develop/getting-started/developer-mode-app))
- LG Content Store: individual or corporate seller registration in LG Seller Lounge; submission needs the IPK, images, a UX scenario document and the self-checklist; LG tests "pretest, function test, and content test". ([App Ecosystem](https://webostv.developer.lge.com/distribute/app-ecosystem), [search summary of App Approval Process](https://webostv.developer.lge.com/distribute/app-approval-process))
- Homebrew Channel (MIT): installs IPKs from independent repositories without root; root unlocks a root exec service, boot-time `init.d` hooks, SSH. ([webos-homebrew-channel](https://github.com/webosbrew/webos-homebrew-channel))
- Rooting webOS 25 is model and firmware dependent, with both success and failure reports in 2026 and a webOS 26 report of Homebrew Channel install failing. ([HBC issue 262](https://github.com/webosbrew/webos-homebrew-channel/issues/262), [slopbro issue 22](https://github.com/throwaway96/slopbro/issues/22), [dev-manager-desktop issue 467](https://github.com/webosbrew/dev-manager-desktop/issues/467))
- Upstream MagicRemoteService is GPL-3.0. ([repository](https://github.com/Cathwyler/MagicRemoteService))

**Inference**

- For users of an open-source project: Developer Mode works on any TV but asks each user for an LG developer account, a CLI install, and a keep-extended session (automated by the 28-day trick, which itself is undocumented). Homebrew Channel gives the best experience (persistent install, boot hooks) but only on rootable firmware. The store would remove all friction but our design (overlay over HDMI, Back forwarded, undocumented APIs) is unlikely to pass QA; a store build would need the embed mode and documented APIs only, and even then is uncertain.
- Code copied from the fork carries GPL-3.0 obligations. A clean-room TV app keeps sofa's licence choice open.

## 2. Other TVs and the adapter model

### 2.1 Samsung Tizen

**Verified**

- Arrows, Enter (13) and Back (10009) arrive without registration; other keys (digits, colour 403 to 406, media, channel, volume, Exit 10182, etc.) must be registered with `tizen.tvinputdevice.registerKey`; `getSupportedKeys()` gives the device's list. Home and Power are not in the tables. ([Samsung Remote Control guide](https://developer.samsung.com/smarttv/develop/guides/user-interaction/remote-control.html))
- TVWindow API (privilege `http://tizen.org/privilege/tv.window`, level public) shows a TV source such as HDMI inside the app, full screen if no rectangle is set, in front of or behind the web app. ([TVWindow API](https://developer.samsung.com/tv/develop/api-references/tizen-web-device-api-references/tvwindow-api))
- Sideloading needs Developer Mode and a distributor certificate tied to the specific TV (DUID); firmware updates may require a new certificate. ([Samsung forum](https://forum.developer.samsung.com/t/how-to-extend-the-validity-of-the-certificate-for-smart-tv/15415), [Samsung forum](https://forum.developer.samsung.com/t/smart-tv-certificaate-issue/22914?page=2))
- PC-to-TV control exists through Samsung's TV WebSocket API (keys, app launch, power, WoL) with an on-TV authorization prompt, used by community libraries. ([samsung-tv-ws-api](https://github.com/xchwarze/samsung-tv-ws-api))

**Inference**

- A Tizen adapter maps closely to the webOS embed mode: one full-screen app with TVWindow showing the PC's HDMI input and the app capturing keys. No pointer/motion capability is assumed.

### 2.2 Android TV / Google TV

**Verified**

- `KEYCODE_HOME`: "This key is handled by the framework and is never delivered to applications." ([KeyEvent](https://developer.android.com/reference/android/view/KeyEvent#KEYCODE_HOME))
- HDMI inputs are system TV inputs only; third-party apps can still tune passthrough inputs through `TvContract.buildChannelUriForPassthroughInput`. Android implements HDMI-CEC as the HDMI Control Service. ([Android TV Input Framework](https://source.android.com/docs/devices/tv))
- An accessibility service can observe key events "before they are passed to the rest of the system" (`onKeyEvent`). Google Play restricts this API to accessibility tools and requires a declaration. ([AccessibilityService](https://developer.android.com/reference/android/accessibilityservice/AccessibilityService), [Play policy](https://support.google.com/googleplay/android-developer/answer/10964491))
- The Android TV Remote protocol v2 (used by the Google TV phone app) controls the TV from another device without ADB. ([androidtvremote2](https://github.com/tronikos/androidtvremote2))

**Inference**

- On TVs running Google TV with HDMI inputs (Sony, TCL, etc.), a sofa app can show the PC input through a passthrough `TvView` and capture keys while in the foreground. Whether a third-party app can overlay the HDMI input like the webOS overlay mode is not verified. Streaming sticks (no HDMI input) are out of scope for the input plane, but the PC can still be controlled from them.

### 2.3 HDMI-CEC as the TV-agnostic fallback

**Verified**

- CEC lets the TV forward remote keys to the active source, and lets a source power the TV on/off and switch the active input. A User Control Pressed frame carries header, opcode 0x44 and a key operand. Bit timings: start bit about 4.5 ms, data bit about 2.4 ms. ([Wikipedia, CEC](https://en.wikipedia.org/wiki/Consumer_Electronics_Control), [STM32 CEC reference](https://stm32.dirba.io/rm0390-stm32f446/32-hdmi-cec-controller-cec/))
- "almost no PC GPU has hardware support for CEC". Linux can tunnel CEC through some DP-to-HDMI adapters, but "most adapters do not support the CEC Tunneling feature". ([Arch Wiki](https://wiki.archlinux.org/title/HDMI-CEC), [Phoronix](https://www.phoronix.com/news/AMDGPU-Nouveau-CEC-Tunnel), [kernel docs](https://docs.kernel.org/7.2/_sources/admin-guide/media/cec.rst.txt))
- Pulse-Eight USB-CEC adapter (about EUR 44): Windows, Linux, macOS via libCEC; passive, inline in the HDMI path; "Does not support resolutions and colour spaces greater than 4k60 4:2:0 8-bit colour"; for 4K the vendor suggests connecting it outside the video path. ([Pulse-Eight](https://www.pulse-eight.com/p/104/usb-hdmi-cec-adapter))
- Key coverage is decided by the TV. LG users report that numbers and often colour keys are not forwarded; forwarded keys are usually arrows, OK, Back and transport keys. ([OSMC forum](https://discourse.osmc.tv/t/cec-compatibility-with-lg-oled55b7v-or-similar-new-2017-lgs-tv/38566), [Kodi forum](https://forum.kodi.tv/printthread.php?tid=348267))

**Inference**

- One key press is roughly 4.5 ms + 3 blocks x 10 bits x 2.4 ms = about 77 ms on the wire before the release frame, plus bus arbitration. Fine for menu navigation, too slow for pointer or games; no pointer or motion at all.
- CEC only routes keys to the PC while the TV shows the PC's input natively (no TV app), which makes it a clean fallback: no install on the TV, any brand, basic hub navigation and power coupling.

### 2.4 Adapter interface

**Inference**

Each TV platform is two adapters, both owned by the engine's link layer:

| Adapter | Responsibilities | LG webOS | Samsung Tizen | Android TV | CEC |
|---|---|---|---|---|---|
| **Control** (PC side) | discover TV, pair, power on/off, launch app with bootstrap params, switch input, blank screen | SSAP wss:3001 + WoL | TV WebSocket API + WoL | Android TV Remote v2 / ADB | libCEC (Image View On, Active Source, Standby) |
| **Input** (TV app or bus) | emit raw events + capability descriptor over sofa-link | web app (overlay or embed) + JS service | web app + TVWindow | APK + TvView | PC-side CEC listener, no sofa-link |

The engine sees a uniform `InputSource` (capabilities + event stream) and a uniform `TvControl` (power, launch, input, screen). The CEC input adapter produces the same events as a TV app, minus pointer/motion, so the hub works identically.

## 3. Protocol design

### 3.1 Transport

**Verified**

- The prototype uses a WebSocket from the TV web app to the PC; upstream tried Node `net` in the TV service instead and found "really poor performance compared to WebSockets"; there is "no encryption". ([upstream README](https://github.com/Cathwyler/MagicRemoteService))
- Moonlight sends all input over an ENet (reliable UDP) control stream, AES-GCM encrypted with the sequence number as IV. ([Wolf input data](https://games-on-whales.github.io/wolf/stable/protocols/input-data.html), [Wolf control specs](https://games-on-whales.github.io/wolf/stable/protocols/control-specs.html))
- WebRTC on webOS is described by LG staff as partner-only (see 1.6).

**Inference**

- WebSocket from the web app is the only transport that is both available and fast on webOS. UDP would need the JS service and the luna bus hop. Design the framing so it can later ride on UDP (QUIC or ENet-like) on platforms that allow it: self-contained messages, sequence numbers, timestamps, no reliance on TCP ordering for pointer samples.
- Coalesce pointer samples on the TV side to one per send tick (latest wins) and send keys immediately; disable Nagle on the PC socket.

### 3.2 Latency budget

**Verified**

- At 225 ms of lag, pointing movement time rose 64% and error rate 214% versus no lag. ([MacKenzie and Ware 1993](https://www.yorku.ca/mack/CHI93b.html))
- `sensor2` can deliver samples every 10 ms; Apple's Companion protocol sends touch slides as events "about 20ms between each". ([Magic Remote reference](https://webostv.developer.lge.com/develop/references/magic-remote), [pyatv protocols](https://pyatv.dev/documentation/protocols/))

**Inference**

- Target for pointer, remote motion to PC cursor update: under 30 ms p95 for the link itself (sample interval 10 ms + TV JS + LAN). The PC render frame and the TV's display latency come on top and are outside the link. Keys: under 50 ms. These targets are design choices to be validated by measurement, not sourced numbers.
- Measure with timestamps in every event and a clock-offset estimate from the heartbeat (NTP-style round trip).

### 3.3 Discovery

**Verified**

- DIAL discovers devices through SSDP (`urn:dial-multiscreen-org:service:dial:1`) and launches registered apps through a REST URL. ([Amazon DIAL integration](https://developer.amazon.com/docs/fire-tv/dial-integration.html))
- Apple TV advertises `_companion-link._tcp` over Zeroconf. ([pyatv protocols](https://pyatv.dev/documentation/protocols/))

**Inference**

- A webOS web app cannot do multicast; a Node JS service might (pure-JS `dgram` multicast), not verified on webOS 25. The cleanest path is to avoid TV-side discovery: the engine discovers the TV (SSDP/mDNS, or the user picks it once), pairs over SSAP, and passes the engine's address and key as launch parameters. The engine still advertises `_sofa._tcp` for platforms that need it.
- DIAL is not useful for us: it launches allow-listed apps, and SSAP already launches ours.

### 3.4 Pairing and authentication

**Verified**

- Noise: XX "supports mutual authentication and transmission of static public keys"; IK sends the initiator's static key immediately when the responder's key is known; PSKs must be "secret values with 256 bits of entropy"; parties can "sign the handshake hash, or hash it along with their password" for channel binding. ([Noise spec](https://noiseprotocol.org/noise.html))
- Android TV Remote v2 pairing: TLS with self-signed certificates both ways; the TV shows a 6-hex-digit code; the client sends SHA-256(client modulus, client exponent, server modulus, server exponent, code[2:]) and the first code byte checks the hash. ([androidtvremote2 pairing.py](https://github.com/tronikos/androidtvremote2/blob/387de891bd7d0cacf44ede7841470db153c53009/src/androidtvremote2/pairing.py), [kud/androidtv-remote](https://github.com/kud/androidtv-remote))
- Apple's Companion protocol pairs "according to HAP (HomeKit)" with a PIN displayed on the TV and encrypts with ChaCha20-Poly1305 and per-direction counters. ([pyatv protocols](https://pyatv.dev/documentation/protocols/))
- Moonlight pairing derives an AES key from SHA-256(salt + PIN) and exchanges certificates. ([Wolf HTTP pairing](https://games-on-whales.github.io/wolf/stable/protocols/http-pairing.html))
- SPAKE2 is RFC 9382, SPAKE2+ is RFC 9383 (both informational). ([RFC 9382](https://www.rfc-editor.org/rfc/rfc9382.html), [RFC 9383](https://www.rfc-editor.org/rfc/rfc9383.html))

**Inference**

- Recommended: Noise_XX_25519_ChaChaPoly_BLAKE2s for first contact; SAS = 6 decimal digits from the handshake hash `h`, shown by the engine on the HDMI picture and by the TV app in its overlay; OK on the remote confirms. A man in the middle has one chance in a million per attempt. Then pin keys and reconnect with Noise IK. This reuses the one trusted channel we have for free (the PC's own picture on that TV).
- Android TV and Apple both bind a short code to the session keys; Moonlight's SHA-256(salt + PIN) is weaker (offline-guessable from a captured exchange). Avoid Moonlight's pattern.
- Implement crypto in pure JS (for example the audited `@noble` libraries), because WebCrypto X25519 is newer than the Chromium versions on most webOS TVs. Not verified on webOS: whether `crypto.getRandomValues` is available in a `file://` app (expected yes).

### 3.5 Message model

**Verified**

- Moonlight's input messages are raw device events (relative and absolute mouse with viewport size, key down/up with modifiers, controller state with an active mask, controller arrival with capabilities). ([Wolf input data](https://games-on-whales.github.io/wolf/stable/protocols/input-data.html))
- Apple's Companion protocol mixes HID button down/up commands (Up, Menu, Select, Home...) and normalized touch coordinates 0 to 1000. ([pyatv protocols](https://pyatv.dev/documentation/protocols/))

**Inference**

- Send raw events, not semantic actions: TV apps stay dumb, mappings evolve in one place (the engine), and the same event stream feeds the hub, a browser over CDP (see [isolation.md](isolation.md)) or a game. Each key event carries both the platform code and a normalized `sofa key` enum so the engine can map unknown keys later.
- Normalize pointer to a fixed virtual space (for example 0..65535 on each axis) plus the source resolution, like Moonlight's absolute mode.
- Capability descriptor at `Hello`: key set, pointer (absolute, relative, none), motion sensors and rate, text input, platform and version. CEC and Tizen simply announce fewer capabilities.

### 3.6 Versioning

**Inference**

- `Hello` carries `protocol: major.minor` and the capability descriptor; major mismatch closes with a readable error the TV app displays ("update sofa on the TV"), minor differences are absorbed by unknown-field skipping (Protocol Buffers or CBOR maps with integer keys). The engine should support at least the previous major for one release, because TV apps update less often (Developer Mode reinstall, Homebrew repo lag).

### 3.7 Session lifecycle

**Inference** (built on the verified platform facts above)

| Event | TV side | Engine side |
|---|---|---|
| User opens the sofa tile | app connects with pinned key (IK), sends `Hello` | marks TV active, shows hub |
| Engine wakes the TV | (none) | WoL, wait for SSAP, `launch` with bootstrap params, optional `switchInput` |
| TV app hidden (`visibilitychange`, Home) | sends `visibility: hidden`, keeps socket if allowed | stops expecting pointer, keeps session |
| System overlay over app (`blur`) | sends `pointer lost` | hides hub cursor |
| PC HDMI signal lost (`eim` status) | shows "PC not on HDMI", offers WoL | (none) |
| PC goes to sleep | socket drops; JS service can WoL the PC on user request | before sleep: `turnOffScreen` or `turnOff` per user setting |
| TV turns off | socket drops | heartbeat timeout (for example 3 missed beats of 1 s); session suspended, not closed |
| Reconnect | exponential backoff, IK resume | accepts same static key, replays nothing |

## 4. Existing protocols: what to reuse or learn

| Protocol | Lesson for sofa | Source |
|---|---|---|
| Android TV Remote v2 | Short code bound to both certificates; protobuf messages; separate pairing and remote ports. Good model for pairing UX. | [androidtvremote2](https://github.com/tronikos/androidtvremote2), [Google pairing protocol source](https://android.googlesource.com/platform/external/google-tv-pairing-protocol/+/450c5ad6a6efc16de0383f5aecdfdeac2736ca30/proto?autodive=0) |
| Apple Companion | HAP pairing with on-screen PIN, then ChaCha20-Poly1305 with counters; HID-style buttons plus normalized touch. | [pyatv](https://pyatv.dev/documentation/protocols/) |
| Moonlight / GameStream | Raw input events, absolute pointer with viewport, controller arrival with capabilities; encrypted reliable UDP. Avoid its PIN-to-key derivation. | [Wolf docs](https://games-on-whales.github.io/wolf/stable/protocols/input-data.html) |
| LG SSAP | The control plane for LG, with a TV-side pairing prompt and stored client key. | [aiowebostv](https://github.com/home-assistant-libs/aiowebostv) |
| LGTV Companion | Proven PC-side power coupling on Windows (service + WoL + SSAP). | [LGTV Companion](https://github.com/JPersson77/LGTVCompanion) |
| DIAL | Discovery and launch of allow-listed apps; not needed given SSAP. | [Amazon DIAL](https://developer.amazon.com/docs/fire-tv/dial-integration.html) |
| Steam Link, Chromecast | Not researched in this pass. | (none) |

## 5. Risks and what to prototype first

### Risks

1. **Picture path in embed mode** (game mode, VRR, HDR, 4K, latency through `ext://hdmi` in a 1080p web app) is unknown. If it degrades the picture, we are bound to the fragile overlay mode on LG.
2. **Overlay mode fragility:** undocumented `floating` window type, localhost SSAP, relaunch loop; any firmware update can break it.
3. **Developer Mode as the main channel:** expiry removes the app; the auto-extend trick is undocumented; each user needs an LG developer account.
4. **`sensor/getSensorData` deprecation:** the prototype's motion path may disappear; `sensor2` exists only on webOS 24+.
5. **SSAP evolution:** `ws://3000` already rejected by some firmware; LG may tighten SSAP further (pairing prompts, permissions for launch params).
6. **Back and Home:** Back long press exits; Home is unavailable on every platform. The hub needs a "home" gesture that survives (colour key, Back short press at the root of the hub).
7. **CEC fallback cost:** extra dongle, video bandwidth cap when inline, partial and vendor-specific key forwarding.
8. **Pure-JS crypto performance on old TVs** (webOS 4-6 class CPUs): handshake cost is negligible, per-message ChaCha20 at 100 Hz should be fine; to measure.

### Prototype order

1. **Picture-path comparison on the reference TV (webOS 25):** overlay vs embed, measure input lag (photo of a timer or a latency tester), check VRR/HDR/ALLM state in each. Decides the LG adapter design.
2. **`sensor2` coordinate stream:** subscribe at 10 ms, log real rate and jitter, compare with the gyroscope-derived pointer.
3. **End-to-end latency harness:** timestamped events TV to engine over WebSocket, clock offset from heartbeats, p50/p95 over Wi-Fi and Ethernet.
4. **Noise XX + SAS in the webOS web engine:** pure-JS library bundle, handshake time, per-message cost.
5. **SSAP bootstrap:** engine pairs over `wss://3001`, launches the TV app with parameters, receives them via `webOSLaunch`/`webOSRelaunch`; plus WoL and `turnOffScreen` on PC sleep.
6. **JS service lifetime on webOS 25** with an ActivityManager activity instead of a pending timer.
7. **CEC adapter** (USB-CEC on a spare HDMI port, outside the video path): key coverage on the LG remote, round-trip latency.

## 6. Unverified claims and open questions

- Whether embed mode (`ext://hdmi`) keeps game mode, VRR, HDR and low latency. Not found anywhere.
- Whether a webOS JS service can do multicast (mDNS) with `dgram` on webOS 24 to 26.
- Whether `crypto.getRandomValues` and enough performance for pure-JS ChaCha20 are available in a packaged webOS web app (expected, not checked).
- Whether LG QA would accept any form of sofa's TV app; the full QA criteria are in a downloadable archive not reviewed here.
- How to publish to the Homebrew Channel's main repository (process not documented on the HBC README).
- Android TV: whether a third-party app can overlay a passthrough HDMI input; Samsung: exact WebSocket API ports and whether TVWindow works on every recent model.
- The exact meaning of the 5-second activity in upstream (keep-alive vs relaunch watchdog) was read from code, not tested.
- The webOS 25 "pending timer keeps the service alive" behaviour is a prototype observation, consistent with but not confirmed by the documented 5-second idle timer.
- Latency targets in 3.2 are design choices, not measured or sourced figures.
