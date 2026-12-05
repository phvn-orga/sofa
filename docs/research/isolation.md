# Isolation: a "PC inside the PC" for the TV experience

Research date: 2026-12-05. Scope: how far sofa can isolate the TV experience (display, input, audio, focus, GPU, DRM, process/session) from the desktop on the same machine, on Windows first and Linux later. Reference machine: Windows 11, one NVIDIA RTX 4070 Ti SUPER, no integrated GPU, TV on HDMI plus at least one desktop monitor.

Convention: in each section, **Verified** lists facts backed by the linked source; **Inference** lists conclusions drawn from those facts that have not been tested or found stated anywhere.

## Conclusion and recommended architecture

**Recommendation: build sofa as a user-space "virtual seat" (architecture a), not as a VM or a streamed display.** The sofa engine claims a set of host resources and drives everything through them, without ever relying on OS focus or OS input injection:

- one display output (the TV), with sofa's windows pinned there and never activated;
- a set of input devices it opens exclusively (its controller, its remote over sofa's own network protocol);
- one audio endpoint (the TV's HDMI audio) for its own processes;
- a Chromium-based browser with a hardware CDM (Edge, or Chrome 140+), in its own profile and process tree, driven entirely through the Chrome DevTools Protocol (CDP).

The container analogy holds at the level of the *contract*, not of the OS mechanism: a portable engine talks to a small host-integration interface (display, input, audio, browser, DRM probe), and each host implements it. On Windows the boundary is enforced in user space plus one filter driver (HidHide). On Linux the same interface can later be backed by real OS isolation (a DRM-leased connector, evdev grabs or a logind seat, a PipeWire route, namespaces).

Why not deeper:

- **VM (d) and streaming (e) both lose hardware DRM.** PlayReady hardware DRM keeps keys and decrypted frames in a hardware trusted environment and enforces HDCP on the physical outputs; a guest or a capture pipeline does not reach that path. Windows blanks protected video in capture, and browsers mark DRM video swap chains display-only. HD/4K streaming would fall back to software DRM tiers at best.
- **A second OS session on Windows is not available natively.** Windows client editions allow one interactive session at a time, and only one desktop of the interactive window station receives input and is visible, across all monitors. Multi-session is licensed only inside Azure Virtual Desktop. Commercial multiseat (ASTER) exists but is a kernel-level product we cannot build on or ship.
- **Owning the TV output outright (Windows.Devices.Display.Core) blocks DRM video**, because the browser cannot render protected content into a surface that sofa composites itself; that API also requires Enterprise / Pro for Workstations / IoT Enterprise.

### Hard limits

1. **Hardware DRM couples the TV to every other active display.** Microsoft: with PlayReady hardware DRM, "output protections are enforced on all monitors based on the least capable monitor". Netflix: for 4K, "every active display must also meet these requirements" (4K60, HDCP 2.2). A desktop monitor without HDCP 2.2, or an active virtual display that does not report HDCP, can cap or block the TV's HD/4K playback. Full independence between the two seats is therefore impossible for premium DRM video on Windows; it is a hardware/DRM rule, not an OS gap.
2. **No protected video through capture, VMs or virtual displays** on Windows (see DRM section). Anything that copies frames (streaming to the TV, a custom compositor, a VM display) only works for non-DRM or software-DRM content.
3. **Linux browsers get only software Widevine.** Netflix lists Linux browsers at 1080p at most (some localized pages say 720p) and gives no support guarantee. A Linux host will be a lower-quality streaming host whatever the isolation design; in exchange, DRM stops constraining the isolation architecture there.
4. **Windows has one keyboard focus and one foreground window per session.** sofa cannot have its "own" focus; it can only avoid needing one.

### Findings that most affect the design

1. The DRM "least capable monitor" rule: a hardware compatibility matrix (HDCP level of every connected display) becomes part of sofa's diagnostics, and the isolation promise must be worded around it.
2. Remote input must not go through OS input injection. The current prototype path (MagicRemoteService) reproduces the remote with `SendInput`, which lands in whatever window has focus, i.e. possibly the other person's game. sofa needs its own remote protocol terminated in the engine and forwarded over CDP.
3. CDP makes focus optional: input can be dispatched to the page, and `Emulation.setFocusEmulationEnabled` (experimental) makes the page behave as focused. Combined with `WS_EX_NOACTIVATE` windows, sofa can run without ever taking the foreground from a game.
4. Controllers must be read natively, not through the browser: the Gamepad API and Windows.Gaming.Input deliver input only to the focused app, whereas raw HID, raw input with `RIDEV_INPUTSINK` and GameInput with background input work unfocused. Hiding sofa's controller from other apps needs a filter driver on Windows (HidHide) and a grab or seat assignment on Linux.
5. Chrome now has PlayReady SL3000 on Windows 11 (140+), alongside Edge. Both are Chromium and both speak CDP, so the browser adapter can stay generic.

### Open risks

- Whether hardware-DRM playback keeps running in a window that never becomes foreground, and whether CDP-dispatched input counts as a user gesture for the services' fullscreen and playback logic (not verified).
- Whether the desktop monitor(s) on the target machine meet HDCP 2.2; whether an IddCx virtual display (used by game-streaming tools) degrades DRM on the TV.
- Per-app audio routing on Windows has no public API (only the Settings page, and undocumented COM interfaces used by tools like EarTrumpet); the preference is likely keyed per executable, so sofa's browser and the user's own browser might share it.
- HidHide is MIT-licensed and maintained, but its README states there is currently no capacity for major work on it.
- The desktop user's mouse cursor can still wander onto the TV; Windows offers no per-monitor cursor exclusion.
- On Linux with NVIDIA, DRM leasing (the clean way to give sofa its own connector) has open bug reports on the proprietary driver.

## Comparison of architectures

| | (a) App-level virtual seat | (b) Separate OS session / desktop / seat | (c) sofa as its own compositor/shell | (d) VM or container with GPU partitioning | (e) Render to a virtual display, stream to the TV |
|---|---|---|---|---|---|
| **Isolation achieved** | Resource ownership enforced by sofa: TV output, exclusive controller, audio endpoint, no focus taken. Shared session, shared cursor, shared GPU. | Windows: not achievable natively (one interactive session; one input desktop across all monitors). Linux: real seat, but logind needs one GPU per seat. | Linux: full output ownership (embedded gamescope-style) on a leased connector or a whole GPU. Windows: Display.Core custom compositor or Shell Launcher (whole session). | Strongest process isolation. Display, input and audio must be bridged back to the host. | Rendering isolated in a virtual display; TV receives a video stream. |
| **DRM (Windows)** | Hardware DRM works (Edge, Chrome 140+), subject to the all-monitors HDCP rule. | n/a natively; ASTER-type products untested with DRM. | Display.Core: protected browser content cannot be composited by sofa. Shell Launcher: unchanged DRM but takes the whole machine. | No hardware DRM in a guest (inference); GPU-P not supported on client Windows or GeForce. | Hardware-DRM video is blanked in capture; only software-DRM tiers survive. |
| **DRM (Linux)** | Software Widevine only (≤1080p, possibly 720p). | Same. | Same. | Same or worse. | Same (software DRM frames are capturable). |
| **Performance** | Native; video decode and scan-out on the host GPU. | Native. | Native, potentially best latency (direct scan-out). | GPU-P overhead; display needs a streaming hop. | Encode + network + decode latency; TV-side decoder limits. |
| **Portability** | Same engine; per-OS adapters. | Linux only. | Linux only in practice. | Hypervisor-specific. | Portable (Sunshine/Moonlight exist on both). |
| **Effort** | Medium. | High (Windows: impossible without a commercial kernel product). | High (own compositor), Linux only. | Very high, unsupported on target hardware. | Medium, but solves the wrong problem for DRM. |
| **Main risks** | Focus edge cases, HDCP of other monitors, audio routing API, cursor bleed. | Licensing, kernel drivers. | NVIDIA DRM-lease bugs; no Windows equivalent. | Unsupported configuration; no DRM. | DRM black screen; latency. |

Verdict: (a) on Windows now; on Linux, (a) first with the same adapters, then optionally (c) on a DRM-leased connector once the NVIDIA lease path is proven. (d) and (e) are rejected for video. (e) stays worth remembering for a later feature: streaming *games* (non-DRM) from the PC to the TV, which is what Sunshine/Moonlight are built for.

## Display

### Verified

- **Windows, desktop path.** The TV is one monitor of the extended desktop; windows are placed on it like any monitor. `WS_EX_TOPMOST` keeps a window above non-topmost windows "even when the window is deactivated", and `WS_EX_NOACTIVATE` stops a window from becoming foreground when clicked ([Extended Window Styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)).
- **Windows, owning a physical output.** `Windows.Devices.Display.Core` lets a "custom compositor" acquire a display target, set its mode and scan out its own surfaces, for HMDs and "appliance" scenarios such as a dedicated video monitor. Only displays designated as specialized (EDID extension, or the "Remove display from desktop" toggle) can be acquired; it requires Windows 10 2004+ Enterprise, Pro for Workstations or IoT Enterprise; it cannot address indirect (virtual) displays; apps "still use DXGI" for normal windows ([Custom compositor for specialized monitors](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/specialized-monitors-compositor)). Vulkan exposes the same acquisition through `VK_NV_acquire_winrt_display` ([Khronos](https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VK_NV_acquire_winrt_display.html)).
- **Windows, virtual displays.** Indirect display drivers (IddCx) are user-mode UMDF drivers for remote displays, virtual monitors and USB adapters; the OS hands the driver the desktop image as a DirectX surface; the driver can "support... protected content" ([IddCx overview](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/indirect-display-driver-model-overview)), with OPM callbacks and an HDCP SRM hook in the DDI ([IddCx reference](https://learn.microsoft.com/pl-pl/windows-hardware/drivers/ddi/iddcx)). Apollo (a Sunshine fork) ships a virtual display through the SudoVDA driver, with per-client identity and HDR ([Apollo](https://github.com/ClassicOldSong/Apollo)).
- **Linux.** A logind seat "consists of at least one graphics device"; devices are assigned to seats with udev `ID_SEAT` or `loginctl attach`, and a device belongs to one seat ([freedesktop multiseat](https://wiki.freedesktop.org/Software/systemd/multiseat/)). Community documentation states one GPU's outputs cannot be split across seats ([Arch Wiki: Multiseat](https://wiki.archlinux.org/title/Multiseat)). DRM leasing lets the DRM master lease connectors to another client; the Wayland `wp_drm_lease_device_v1` protocol (staging) is implemented by KWin, Mutter, Sway, Hyprland, COSMIC and niri, and is marked not implemented by gamescope ([wayland.app](https://wayland.app/protocols/drm-lease-v1)). EVDI ([DisplayLink/evdi](https://github.com/DisplayLink/evdi)) and VKMS ([kernel docs](https://docs.kernel.org/gpu/vkms.html)) create virtual KMS displays.
- **gamescope** runs nested in a desktop or embedded on DRM/KMS, gives each game its own Xwayland, and supports the NVIDIA proprietary driver 515.43.04+ with `nvidia-drm.modeset=1` ([gamescope](https://github.com/ValveSoftware/gamescope)).
- On the NVIDIA proprietary kernel modules, users report DRM lease acquisition failing across driver versions 555 to 580, with no NVIDIA reply in the thread as of September 2026 ([NVIDIA forum](https://forums.developer.nvidia.com/t/nvidia-proprietary-non-open-modules-completely-unable-to-acquire-a-drm-lease-on-any-display-server-all-known-nvidia-drivers-any-hardware/341244)).

### Inference

- On Windows, the only display option compatible with hardware DRM is "the TV stays a desktop monitor and sofa's windows live on it". Display.Core ownership would require compositing the browser's output, which protected content forbids (see DRM).
- A virtual display is useless for the TV seat (the TV is a physical output), and potentially harmful to DRM if active (least-capable-monitor rule, unless the driver reports HDCP, which an honest virtual driver cannot do).
- On a single-GPU Linux host, the clean "own output" path is a DRM lease from the desktop compositor to a sofa compositor. It depends on driver support, which is shaky on NVIDIA today.
- Windows lets the desktop user's cursor reach the TV. Mitigations (layout placement, a cursor-fence helper) are partial; this is a residual leak of approach (a).

## Input

### Verified

- **Raw input on Windows** goes to the focused window by default; `RIDEV_INPUTSINK` delivers it "even when the caller is not in the foreground". Raw input does not stop other apps from receiving the same input ([RAWINPUTDEVICE](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-rawinputdevice)).
- **GameInput** does not deliver background input by default; background input is opt-in (`EnableBackgroundInput` in v4, formerly a focus policy) and exclusive-foreground flags only apply while focused ([GameInputFocusPolicy](https://learn.microsoft.com/en-in/gaming/gdk/docs/reference/input/gameinput-v2/enums/gameinputfocuspolicy-v2)). Windows.Gaming.Input requires focus, per developer reports quoting Microsoft's remarks ([Unity issue](https://issuetracker.unity3d.com/issues/background-input-is-not-working-with-xbox-controller), [Dolphin](https://bugs.dolphin-emu.org/issues/13034)).
- **Browser Gamepad API**: gamepads are exposed only after a gamepad gesture in a document whose top-level traversable has "user attention" ([W3C Gamepad](https://w3c.github.io/gamepad/)).
- **Hiding devices on Windows**: HidHide is a kernel filter driver that hides game controllers from all applications except an allow-list; MIT-licensed; its README states there is "currently no capacity for any major works" ([nefarius/HidHide](https://github.com/nefarius/HidHide)).
- **Linux**: `EVIOCGRAB` (via `libevdev_grab`) "prevents other clients (including kernel-internal ones such as rfkill) from receiving events from this device" ([libevdev](https://www.freedesktop.org/software/libevdev/doc/latest/group__init.html)); seats assign input devices to one seat ([freedesktop multiseat](https://wiki.freedesktop.org/Software/systemd/multiseat/)).
- **Current remote path**: MagicRemoteService receives the TV remote over a socket and reproduces it with the Win32 `SendInput` API; its traffic is unencrypted ([MagicRemoteService](https://github.com/Cathwyler/MagicRemoteService)). magic4linux does the same through `/dev/uinput` ([magic4linux](https://www.github.com/mafredri/magic4linux)).
- **CDP**: `Emulation.setFocusEmulationEnabled` (experimental) emulates a focused, active page ([CDP Emulation](https://chromedevtools.github.io/devtools-protocol/tot/Emulation)); Edge exposes the same protocol ([Edge DevTools Protocol](https://learn.microsoft.com/en-us/microsoft-edge/devtools/protocol/)).

### Inference

- `SendInput` injects into the foreground window, so the current remote path breaks isolation by construction. sofa should own the remote protocol end to end (TV app to engine, authenticated), and turn it into CDP input on its own browser.
- sofa should read its controller natively (hidapi on the DualSense HID interface, raw input sink, or GameInput with background input), never through the browser, and hide it from other apps (HidHide on Windows; grab or seat on Linux). Steam Input, if running, will also try to open the controller; the HidHide allow-list or a grab is what keeps the game side from seeing it.
- Keyboard and mouse belong to the desktop user. Isolating a second keyboard per device on Windows would need a filter driver (raw input can identify the device but not withhold its input from the foreground app).

## Audio

### Verified

- Windows 10+ supports a per-application preferred endpoint, set by the user on the "App volume and device preferences" page; the endpoint selection algorithm checks it first ([Default audio endpoint selection](https://learn.microsoft.com/en-us/windows-hardware/drivers/audio/default-audio-endpoint-selection)). No public API to set it is documented there. EarTrumpet sets it through an undocumented `IAudioPolicyConfigFactory` interface, with separate implementations for 21H2+ and earlier builds ([EarTrumpet source](https://github.com/File-New-Project/EarTrumpet/tree/master/EarTrumpet/Interop/MMDeviceAPI)).
- PipeWire/WirePlumber route streams with `target.object`, and rules can match on stream properties such as `application.name` ([WirePlumber linking policy](https://pipewire.pages.freedesktop.org/wireplumber/policies/linking.html), [stream configuration](https://pipewire.pages.freedesktop.org/wireplumber/daemon/configuration/stream.html)).

### Inference

- On Windows, routing sofa's browser to the TV's HDMI audio is feasible but relies on an undocumented interface that has already changed once (21H2). Mitigation: keep it in the Windows adapter, detect failure, and fall back to telling the user to set it in Settings.
- If the preference is keyed per executable, sofa should run its own browser binary (a separate Chrome or Edge channel) so that routing does not drag the desktop user's browser to the TV. Not verified.
- On Linux, per-stream routing is native and stable; this layer is easy there.

## Focus and window management

### Verified

- Only one desktop of the interactive window station is active at a time: the input desktop, "currently visible to the user and that receives user input". `SwitchDesktop` changes it ([Desktops](https://learn.microsoft.com/en-us/windows/win32/winstation/desktops)). It is a session-wide switch, not per monitor.
- `WS_EX_NOACTIVATE` windows do not become foreground on click and are not activated through keyboard navigation ([Extended Window Styles](https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles)).
- Shell Launcher (custom shell replacing explorer.exe) is limited to Enterprise and Education editions, plus IoT Enterprise per its reference page ([Shell Launcher](https://learn.microsoft.com/en-us/windows/configuration/shell-launcher)).

### Inference

- `CreateDesktop` cannot host sofa next to a game: switching desktops hides the game on every monitor.
- The workable model is "sofa never holds focus": its windows are `WS_EX_NOACTIVATE` + topmost on the TV, all input arrives over CDP, and the page is told it is focused through focus emulation. Things to check: services that pause on `blur` or `visibilitychange`, fullscreen requests needing a user gesture, and Chromium's own window activation when a page calls `focus()`.
- When nobody uses the desktop, sofa may take focus freely (for example to use the browser's native fullscreen). The engine should treat "desktop in use" as a mode, not assume it.

## GPU and rendering

### Verified

- Hyper-V DDA and GPU-P "aren't supported on desktop-class hardware or client operating systems such as Windows 10 or 11 Pro"; GPU-P needs a Windows Server 2025 host and is listed for NVIDIA data-center GPUs only (A2 to L40S) with vGPU licensing ([Hyper-V GPU troubleshooting](https://learn.microsoft.com/en-us/troubleshoot/windows-server/virtualization/troubleshoot-hyper-v-gpu-assignment-partitioning-passthrough-issues)).
- PlayReady hardware DRM binds persistent licenses to a specific GPU's keys, with a separate store per GPU ([Hardware DRM](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/hardware-drm)).

### Inference

- With a single GPU, sofa and the game share the 3D engine, VRAM and the display engine. Streaming video uses the dedicated decode block, so contention should stay small; a heavy game could still starve sofa's UI rendering. Windows GPU scheduling priority is an optional knob for the Windows adapter, to measure before using.
- Mixed refresh rates (a high-refresh game monitor next to a 60 Hz or 24 Hz TV) are handled by DWM today, but this should be part of the prototype measurements.

## DRM

### Verified

- PlayReady SL3000 ("hardware DRM") runs its core in a hardware trusted execution environment ([PlayReady security levels](https://learn.microsoft.com/en-us/playready/overview/security-level)). With hardware DRM on Windows, output protection is enforced from inside the TEE, HDCP must be engaged (no down-resolution), and protections apply "on all monitors based on the least capable monitor": two monitors where only one supports HDCP make playback fail if the license requires HDCP, "even if the content is only being rendered on the monitor that supports HDCP" ([Hardware DRM](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/hardware-drm)).
- **Netflix on Windows** (help pages fetched 2026-12-05): Edge 118+ and Chrome 117+ up to 2160p, Firefox and Opera up to 1080p ([browsers](https://help.netflix.com/en/node/23742)). 4K needs Windows 11, a GTX 1050 or newer, the HEVC extension on some devices, a 4K60 display with an HDCP 2.2 connection, and "for multiple connected displays, every active display must also meet these requirements" ([Netflix on Windows](https://help.netflix.com/en/node/23931)).
- **Netflix on Linux**: no support guarantee; the English page lists Chrome 117+ and Firefox 129+ up to 1080p ([Netflix](https://help.netflix.com/en/node/30081)), while some localized pages list Chrome on Linux at 720p ([Czech page](https://help.netflix.com/cs/node/30081)).
- **Chrome on Windows** supports PlayReady SL3000 from 140.0.7339.0 on Windows 11 21H2+, native x64 only, key system `com.microsoft.playready.recommendation.3000` (vendor guide: [DoveRunner](https://docs.doverunner.com/content-security/multi-drm/advanced-guides/playready-sl3000-windows-chrome/)).
- **Disney+** officially lists Chrome, Firefox, Edge and Opera on Windows 10+, without resolution details on that page ([Disney+](https://help.disneyplus.com/en-GB/article/disneyplus-computer-browser-requirements)). **Prime Video** restricts other OSes than Windows and macOS to SD ([Prime Video](https://primevideo.com/supported-browsers)).
- **Capture**: the Desktop Duplication API "provides protection against accessing protected video content" ([Desktop Duplication](https://learn.microsoft.com/en-us/windows-hardware/drivers/display/desktop-duplication-api)). Sunshine reports "Windows is currently blocking DRM-protected content from capture" and Moonlight clients see black; Firefox sets the DXGI display-only flag on DRM video swap chains by design, matching other browsers ([Mozilla bug 1866638](https://bugzilla.mozilla.org/show_bug.cgi?id=1866638)).
- **Linux kernel** exposes HDCP as connector properties ("Content Protection", "HDCP Content Type") ([DRM KMS docs](https://docs.kernel.org/gpu/drm-kms.html)); users report the NVIDIA Linux driver does not implement HDCP ([NVIDIA forum](https://forums.developer.nvidia.com/t/hdcp-ok-in-windows-nok-in-linux/275594)).

### Inference

- A VM guest has no path to the host GPU's TEE keys or to HDCP on the physical output, so hardware DRM inside a VM is not expected to work. No source states it explicitly; the GPU-P support limits make it moot on this hardware anyway.
- Streaming the TV seat (architecture e) can carry only software-DRM content, which services already cap (1080p or lower depending on service and browser), and doing it deliberately by disabling hardware acceleration would work against the services' intent.
- Because the least-capable-monitor rule ties the TV to all other displays, sofa should probe and report: hardware DRM availability (`PlayReadyStatics` or an EME key-system query), HDCP status per output where obtainable, and active virtual displays.
- Alternative worth keeping in mind (out of scope here): the TV itself is a certified DRM endpoint. Handing playback to the TV's native apps sidesteps every PC-side DRM limit, at the cost of the "everything in sofa" experience.

## Process and session isolation

### Verified

- Windows client editions run one interactive session at a time; Enterprise multi-session allows several but may not be used in production outside Azure Virtual Desktop ([AVD multi-session FAQ](https://learn.microsoft.com/azure/virtual-desktop/windows-multisession-faq)).
- ASTER creates up to 12 workplaces on one PC, can use separate monitors of a single graphics card for separate workplaces, and lists Windows 11 builds 26100/26200 ([ASTER configuration](https://www.dokwiki.ibik.ru/en/v2/core/ugd/ugd_config), [ASTER](https://ibik.ru)). Windows MultiPoint Server is no longer offered (not re-verified here).

### Inference

- On Windows, process isolation for sofa means: its own browser profile (`--user-data-dir`), its own browser binary if audio routing requires it, a Job Object to contain and clean up its process tree, and optionally a dedicated low-privilege local account for the engine. This isolates state and lifecycle, not the display or input stack.
- On Linux, the same engine can run inside namespaces (Flatpak or a systemd unit with device allow-lists), given only the leased DRM fd, the grabbed evdev nodes and a PipeWire node. That is the closest thing to "sofa as a container" and needs no change to the core.

## Portable core and per-OS adapters

| Portable core (same code on every host) | Host adapter (one per OS) |
|---|---|
| Remote protocol (TV app to engine), pairing, authentication | Network service registration, firewall, autostart |
| Navigation engine, app catalog, per-service automation scripts over CDP | Browser discovery and launch (Edge/Chrome on Windows, Chrome on Linux), CDM capability probe |
| UI (web), state machine, settings | Display: find the TV output, place and pin windows (Windows), or obtain a leased connector / output (Linux) |
| Controller mapping, input model, focus emulation via CDP | Input: open the controller (hidapi, raw input sink, GameInput / evdev), hide it from others (HidHide / grab or seat) |
| Diagnostics model (DRM tier, HDCP matrix, audio route) | Audio: route sofa's processes to the TV endpoint (undocumented Windows API / PipeWire rules) |
| | Process containment (Job Object / namespaces), power and HDMI-CEC if added later |

The host interface should be narrow and capability-based, so a host can answer "not supported" (for example, no hardware DRM on Linux) and the core degrades instead of branching on the OS.

## What to prototype first

1. **DRM with two displays** on the target machine: Edge and Chrome 140+ on the TV (HDCP 2.2) with the desktop monitor active. Probe `com.microsoft.playready.recommendation.3000`, read Netflix's playback stats, then repeat with a non-HDCP 2.2 monitor and with an IddCx virtual display enabled. This validates or bounds the whole isolation promise.
2. **Playing without focus**: a game fullscreen with focus on the desktop monitor, sofa's browser on the TV as a `WS_EX_NOACTIVATE` topmost window, all control through CDP input plus focus emulation. Check that the game never loses focus, and that Netflix, Disney+ and YouTube accept the keys, start playback and enter fullscreen.
3. **Exclusive controller**: DualSense read by the engine in the background, hidden through HidHide, with Steam running. Check that neither Steam nor a game sees it.
4. **Audio route**: sofa's browser on TV HDMI audio while the system default is another device; check whether the preference follows the executable path.
5. **Linux spike, later**: KWin or Mutter leasing the TV connector to a minimal sofa compositor on the NVIDIA driver, and the Widevine tier actually obtained per service.
