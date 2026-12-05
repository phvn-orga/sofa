# Sessions: running the hub as "another computer" on the same machine

Research date: 2026-12-05. Scope: how sofa can run outside the desktop user's session and own the TV, so that opening the sofa TV app wakes the PC and lands on the hub without unlocking or touching the desktop session; and whether that can coexist with someone using the desktop monitor at the same time. Windows 11 first (single NVIDIA GPU, no integrated GPU), Linux later. This document supersedes the session part of [isolation.md](isolation.md), whose recommendation (sofa inside the logged-in user's session) does not meet the new requirement.

Convention: in each section, **Verified** lists facts backed by the linked source; **Inference** lists conclusions drawn from those facts that have not been tested or found stated anywhere.

## Conclusion

**On Windows, "no unlock, independent of the desktop session" is achievable, and it excludes simultaneous use.** The only way to run the hub without touching the desktop session is a second Windows session: a dedicated local standard account for sofa, signed in automatically at boot, plus a SYSTEM service that moves the physical console between the sofa session and the desktop session. That is Fast User Switching driven by sofa. It works on every Windows 11 edition with documented APIs, but Windows attaches *all* local monitors, keyboards and mice to the one session that owns the console. When sofa owns the console, the desktop monitor shows the sofa session too, and the desktop session is disconnected: its apps keep running, but they stop presenting frames and their audio streams are closed.

**"No unlock" and "simultaneous use" therefore cannot coexist on client Windows in a single mode.** Simultaneous use needs both people in the same console session, which is the in-session virtual seat of isolation.md, and that session is by definition the desktop user's unlocked session. Windows offers no supported way to give two sessions two physical monitors at the same time on a client edition (MultiPoint is discontinued, multi-session is Azure-only, ASTER is a commercial kernel-level product).

**Recommended shape for sofa:**

1. **Own-session mode (default, model A).** A `sofa` local standard account with automatic logon at boot; a SYSTEM service (the engine's privileged half) that attaches the sofa session to the console when the TV app "sofa" opens, and disconnects it when the TV app "PC" opens, which puts Windows' own sign-in screen on the console. The desktop user signs in as usual and gets their running session back.
2. **Shared mode (optional, the secondary wish).** Only when the desktop session is already unlocked and in use, and only with consent from the person at the desk: the hub runs inside that session on the TV output, as designed in isolation.md. The engine treats it as an explicit mode, never as a fallback it takes silently, because it is precisely "touching the user's session".
3. **Linux later.** The same model A exists natively (several sessions on `seat0`, switched with logind `ActivateSession`). True simultaneous seats are what logind multiseat is built for, but logind assigns seats per graphics card, so it needs **one GPU per seat**. Splitting one GPU's outputs between two seats needs DRM leases from a lease manager, which mainstream compositors do not document support for and which NVIDIA drivers have open failure reports on. Browser DRM on Linux is software Widevine only (Netflix: 1080p at most).

### Hard limits

1. **One console per machine on Windows.** "There is only one active console terminal on a given machine, and all the local input/output devices are attached to that terminal"; local monitors on a WDDM GPU "will only display the console terminal, hence the current console session" ([Remote and console terminal differences](https://learn.microsoft.com/en-us/windows/win32/termserv/consoles-vs-terminals)). This confirms the belief stated in the brief: the console session owns every monitor.
2. **Switching sessions interrupts whoever was on the console.** The disconnected session's DWM is turned off, its rendering is "unnecessary" (occluded) and its audio streams are closed (sources in [What happens to the disconnected session](#what-happens-to-the-disconnected-session)). A game on the desk monitor cannot keep running visibly while sofa takes the console.
3. **Hardware DRM still couples the TV to every active display** (isolation.md, hard limit 1). In model A the desktop monitor stays an active display of the sofa session unless sofa changes the display topology.
4. **Linux: one GPU per logind seat, and software DRM only.**

### Not verified, to prototype first

- Switching the console from a SYSTEM service on Windows 11 with `WTSConnectSession` and the sofa account's password (see [Switching the console](#switching-the-console-between-sessions)). Documented API, but the exact caller constraints are ambiguous and no Windows 11 report was found.
- PlayReady SL3000 playback in a session that reached the console through switching (expected to behave like a normal sign-in; no source found).
- Whether the display topology set in the sofa session (TV only) persists per session or leaks into the desktop session.
- Wake-on-LAN from sleep while the desktop session held the console: how long its lock screen shows before sofa's switch.

## Comparison of models

| | (A) Windows: sofa's own session, console switching | (A + shared) A, plus in-session virtual seat when the desk is in use | (B) Windows: true simultaneous seats | (C1) Linux multiseat, one GPU per seat | (C2) Linux multiseat, one GPU split by DRM leases |
|---|---|---|---|---|---|
| **No unlock, independent of the desktop session** | Yes. The desktop session is only disconnected; returning to it goes through Windows' normal sign-in. | Yes in own-session mode; shared mode runs inside the desktop session by design. | Only with third-party products (ASTER) or server-class multi-session; nothing supported on client Windows. | Yes: separate seat, separate session, autologin on the TV seat. | Yes in principle, same as C1. |
| **Simultaneous use** | No. The console (all monitors and local input) belongs to one session at a time. | Yes, in shared mode only. | Yes (ASTER: separate monitors of one card per workplace, per vendor). | Yes. | Yes in principle. |
| **DRM** | Hardware PlayReady expected, as in any console session (not verified after switching). All-monitors HDCP rule applies to the desk monitor if active. | Same; in shared mode the desk monitor is necessarily active, so the HDCP rule applies. | ASTER with hardware DRM: no information found. Remote/RDS sessions: no path to local hardware DRM (inference). | Software Widevine only; Netflix up to 1080p on Linux. | Same as C1. |
| **Effort** | Medium: account provisioning, autologon, SYSTEM service, switch logic, a hub shell for the sofa account. | Medium + isolation.md's in-session adapter (focus, input, audio). | Not buildable by us; licensing and kernel drivers. | Low to medium (udev seat rules, autologin unit), but requires a second GPU. | High: lease manager plus compositors that run on a lease; no mainstream compositor documents it. |
| **Main risks** | Autologon credential exposure; autologon broken by the desk user's sign-in (`DefaultUserName`); switching code resembles a known attack technique (security tools); desk keyboard and mouse can reach the sofa session; wake shows the desktop lock screen briefly. | All of A, plus isolation.md's risks (focus, cursor bleed, audio routing). | Unsupported, untested with DRM. | Hardware cost; NVIDIA + multiseat maturity. | NVIDIA lease failures reported on both kernel module flavours; compositor support. |

Verdict: build (A) on Windows; add shared mode only if the secondary wish proves worth its complexity. Reject (B). On Linux, offer (A) on `seat0` first, (C1) for users with two GPUs, and keep (C2) as a research spike.

## Windows: the console and its sessions

### Verified

- A terminal is a group of input/output devices; a session holds the user's processes and "runs its own win32k instance". "There is only one active console terminal on a given machine, and all the local input/output devices are attached to that terminal." When no local user is present, the console terminal "is attached to an empty session with the login screen" ([Remote and console terminal differences](https://learn.microsoft.com/en-us/windows/win32/termserv/consoles-vs-terminals)).
- "The display capacities of a WDDM GPU are always associated with the console terminal. This means a local monitor exposed through full WDDM driver, console WDDM Indirect Display Driver, or WDDM Display Only driver will only display the console terminal, hence the current console session." Even on multi-session SKUs "there is still only a single console terminal/session but multiple remote terminals/sessions" (same page).
- `WTSGetActiveConsoleSessionId` returns "the session that is currently attached to the physical console", or `0xFFFFFFFF` while it is being attached or detached ([WTSGetActiveConsoleSessionId](https://learn.microsoft.com/en-us/windows/win32/api/winbase/nf-winbase-wtsgetactiveconsolesessionid)).
- Session changes are signalled with `WM_WTSSESSION_CHANGE` (`WTS_CONSOLE_CONNECT`, `WTS_CONSOLE_DISCONNECT`, `WTS_SESSION_LOCK`, ...) after `WTSRegisterSessionNotification` ([Fast User Switching and Remote Desktop](https://learn.microsoft.com/en-us/windows/win32/shell/fastuserswitching)).
- Windows Enterprise multi-session may not be used in production outside Azure Virtual Desktop ([AVD multi-session FAQ](https://learn.microsoft.com/azure/virtual-desktop/windows-multisession-faq)). Microsoft is "no longer developing the MultiPoint Services role as part of Windows Server" ([Features removed in Windows Server 2019](https://learn.microsoft.com/en-us/windows-server/get-started/removed-deprecated-features-windows-server-2019)). ASTER claims separate monitors of a single card per workplace on Windows 11 ([ASTER configuration](https://www.dokwiki.ibik.ru/en/v2/core/ugd/ugd_config)); no information was found on DRM playback under ASTER.

### Inference

- Two interactive sessions cannot each drive a physical monitor at the same time on client Windows. The only supported multi-session mechanisms put the extra sessions on *remote* terminals (indirect display drivers feeding a network client), which have no path to HDCP or the GPU's hardware DRM on a local output.
- Model A is therefore "one machine, two sessions, one console". The switch is all-or-nothing across monitors and local input devices.

## Switching the console between sessions

### Verified

- `WTSConnectSession(LogonId, TargetLogonId, pPassword, bWait)` routes the output of session `LogonId` to session `TargetLogonId`; `pPassword` is the password of the `LogonId` user and "can be an empty string if the caller is logged on using the same domain name and user name"; it "cannot be NULL". Minimum client: Windows Vista SP1 ([WTSConnectSessionW](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsconnectsessionw)).
- The underlying protocol method requires the caller to hold Disconnect permission on the source and Connect + Disconnect on the target; the source session "MUST be the same as ClientLogonId" (the caller's own session), and the password "MAY be NULL if the same user is making the call as the user logged on to TargetLogonId's session" ([MS-TSTS RpcWinStationConnect](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-tsts/88a127d1-80de-407a-a95b-9fb9d45e29d4)).
- `WTSDisconnectSession` disconnects a session without closing it; "if the user subsequently logs on ... the user is reconnected to the same session"; disconnecting another user's session needs the Disconnect permission ([WTSDisconnectSession](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsdisconnectsession), [RDS permissions](https://learn.microsoft.com/en-us/windows/win32/termserv/terminal-services-permissions)).
- A SYSTEM service can start processes in another session: `WTSQueryUserToken` requires LocalSystem with `SE_TCB_NAME` ([WTSQueryUserToken](https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsqueryusertoken)); setting a duplicated token's session ID needs `SE_TCB_PRIVILEGE`, "only as a service running in NT AUTHORITY\SYSTEM" ([Fast User Switching and Remote Desktop](https://learn.microsoft.com/en-us/windows/win32/shell/fastuserswitching)).
- `tscon` connects sessions; the password "is required when the connecting user does not own the session"; the reference page also says "You can't connect to the console session" ([tscon](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/tscon)).
- Security literature documents `tscon` run as SYSTEM attaching another user's session "without the need for credentials" as technique T1563.002 ([MITRE ATT&CK](https://attack.mitre.org/techniques/T1563/002/)). A 2019 write-up of the console variant carries an editor's note that it "no longer works after 2019-11 windows update" ([nbailey.ca](https://nbailey.ca/post/stealing-windows-sessions/)). Detection rules flag services created with `tscon` ([Splunk](https://research.splunk.com/endpoint/c13b3d74-6b63-4db5-a841-4206f0370077)).
- Observed on a Windows 11 Home machine (EditionID `Core`, build 26300): `tscon.exe`, `qwinsta.exe` and `tsdiscon.exe` are absent from `System32`, while `wtsapi32.dll` exports `WTSConnectSessionW`, `WTSDisconnectSession` and `WTSEnumerateSessionsW` (local check, 2026-12-05).
- A credential provider can trigger an automatic logon: `GetCredentialCount` returns `pbAutoLogonWithDefault`, and the Logon UI then "will immediately call GetSerialization on the provider's default tile" ([GetCredentialCount](https://learn.microsoft.com/en-us/windows/win32/api/credentialprovider/nf-credentialprovider-icredentialprovider-getcredentialcount)).

### Inference

- **Do not build on `tscon` or on passwordless SYSTEM switching.** `tscon` is missing on Home, its documentation excludes the console, and the passwordless path is an attack technique that may already be closed and is watched by security tools. sofa should call the API with the **sofa account's own password**, which it provisions and stores anyway for autologon.
- **Switch to sofa** (TV app "sofa" opened): the engine service starts a short-lived SYSTEM helper *in the current console session* (token session ID set to `WTSGetActiveConsoleSessionId()`), which calls `WTSConnectSession(sofaSession, LOGONID_CURRENT, sofaPassword, TRUE)`. Running the call from the console session satisfies the protocol's "caller's own session" rule. Whether a plain session 0 call also works is untested.
- **Switch back** (TV app "PC" opened): the service calls `WTSDisconnectSession(sofaSession)`. Per the console page, the console then attaches to an empty session with the sign-in screen; the desktop user signs in with their usual method (PIN, Hello, password) and is reconnected to their running session. That is the "normal lock screen" behaviour asked for, provided by Windows, with no sofa code on the path to the user's credentials.
- **Alternative switch to sofa**: disconnect the desktop session, then let a sofa credential provider auto-logon the sofa account at the sign-in screen, which reconnects the existing sofa session. Fully documented building blocks, but a credential provider is a DLL loaded by LogonUI as SYSTEM: a heavier, more sensitive component. Keep as fallback if `WTSConnectSession` proves unreliable.
- The engine must refuse or confirm a switch when the desktop session is on the console and unlocked (`WTS_SESSION_UNLOCK` last seen, recent input), because switching would interrupt the person at the desk.

## What happens to the disconnected session

### Verified

- "A particular user's desktop and any running applications persist from that user's logon session to their next session" ([Fast User Switching, display driver archive](https://learn.microsoft.com/en-us/previous-versions/windows/drivers/display/fast-user-switching)). Software in an inactive session "can still perform different processing tasks"; "Audio is redirected on every session switch; therefore a reinitialization delay may occur" ([Fast User Switching: Issues for Assistive Technology Vendors](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/dnacc/fast-user-switching--issues-for-assistive-technology-vendors), Windows XP era).
- "When you switch away from a user via Fast User Switching, the Desktop Window Manager for that session is turned off"; on return DWM asks visible windows to repaint ([The Old New Thing](https://devblogs.microsoft.com/oldnewthing/20121112-00/?p=6123)).
- DXGI lists "The session that the app runs in is disconnected" among the cases where rendering is unnecessary and apps can wait for an occlusion event ([Waiting when occluded](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/waiting-when-occluded)); `DXGI_ERROR_SESSION_DISCONNECTED` exists ([DXGI_ERROR](https://learn.microsoft.com/en-us/windows/win32/direct3ddxgi/dxgi-error)).
- Audio: `DisconnectReasonSessionDisconnected` means "The WTS session that the audio session was running in was disconnected"; the session manager "closes the streams that belong to that session", and later calls return `AUDCLNT_E_DEVICE_INVALIDATED` ([OnSessionDisconnected](https://learn.microsoft.com/en-us/windows/win32/api/audiopolicy/nf-audiopolicy-iaudiosessionevents-onsessiondisconnected)).
- Community reports say Windows 11 mutes audio devices when no user session is active on the console ([Microsoft Tech Community](https://techcommunity.microsoft.com/discussions/windows11/windows-11-mutes-all-audio-devices-if-there-is-no-active-user-session/3860131)). Not an official statement.

### Inference

- Apps and games in the desktop session keep running while sofa holds the console, but they render nothing visible and lose their audio streams; each app must recover (most media players and games handle device invalidation, some do not). A game is effectively paused or broken for the person at the desk, which confirms that model A cannot serve two people at once.
- GPU contention while the desktop session is disconnected should be small for well-behaved apps (occlusion), but a game that keeps simulating still uses CPU and possibly GPU compute. To measure.
- The sofa session must expect the same when it is disconnected: the engine pauses playback on `WTS_CONSOLE_DISCONNECT` and rebuilds its audio route on `WTS_CONSOLE_CONNECT`.

## Automatic logon, boot and wake

### Verified

- Autologon via the registry stores the password "in plain text", in a key that "can be remotely read by the Authenticated Users group"; Microsoft recommends it only when the computer is physically secured. Holding Shift bypasses it. It fails when a logon banner policy or Exchange ActiveSync password restrictions are active. "An interactive console logon that has a different user ... changes the DefaultUserName registry entry", so AutoAdminLogon "may fail"; Microsoft suggests a shutdown script that resets it ([Configure Windows to automate logon](https://learn.microsoft.com/en-us/troubleshoot/windows-server/user-profiles-and-logon/turn-on-automatic-logon)).
- Sysinternals Autologon stores the password as an LSA secret, but "a user with administrative rights can easily retrieve and decrypt it" ([Autologon](https://learn.microsoft.com/en-us/sysinternals/downloads/autologon)). The secret is named `DefaultPassword` and written with `LsaStorePrivateData` ([Protecting the Automatic Logon Password](https://learn.microsoft.com/en-us/windows/win32/secauthn/protecting-the-automatic-logon-password)).
- Community sources report that the Windows Hello passwordless option hides the automatic sign-in checkbox in `netplwiz` until a `PasswordLess\Device` registry value is changed; no Microsoft page documents that value ([WinHelpOnline](https://www.winhelponline.com/blog/users-must-enter-user-name-and-password-missing/)).

### Inference

- **Boot / Wake-on-LAN from off**: autologon signs in the sofa account; the desktop user is not signed in at all, so their lock screen never appears. This is the cleanest path and should be the documented power state for sofa ("shut down or hibernate, not sleep").
- **Wake from sleep**: Windows resumes with whichever session held the console. If it was the desktop session, its lock screen shows until the engine service (notified of resume) switches to sofa; expect a visible flash. If sofa disconnected the desktop session before sleeping (when the TV app triggered sleep), wake lands on sofa directly. To measure.
- **Autologon breaks after the desktop user signs in** (the `DefaultUserName` rule). The service must rewrite `DefaultUserName` to the sofa account at shutdown, as Microsoft suggests.
- **Credential exposure**: the sofa password is readable by any administrator, and with autologon anyone with physical access gets the sofa session. Acceptable only if the sofa account is a standard user with nothing worth stealing: random long password generated by the installer, never shown, LSA-secret storage only (never the plain registry value), no admin rights, its own profile. It can still read whatever the machine grants to all authenticated users (for example permissive ACLs on secondary data drives); the installer should warn about this.
- **Desk input reaches the sofa session.** While sofa holds the console, the desk keyboard and mouse belong to the sofa session. The hub shell should show a "sofa is using this PC, return to desktop" screen on the desk monitor, and must not expose anything beyond the hub.

## The sofa session's shell and kiosk features

### Verified

- Assigned Access (kiosk: a single UWP app or Microsoft Edge "in full screen, above the lock screen"; restricted user experience: a list of allowed apps) supports Pro, Enterprise, Education and IoT Enterprise, and requires signing in from the console ([Assigned Access](https://learn.microsoft.com/en-us/windows/configuration/assigned-access/)).
- Shell Launcher (replace `Explorer.exe` with a desktop or UWP app, per user or group; v2 since Windows 10 1809) supports Enterprise, Education and IoT Enterprise only ([Shell Launcher](https://learn.microsoft.com/en-us/windows/configuration/shell-launcher/)).
- A per-user `Shell` value under `HKCU\...\Winlogon` is described by community and vendor sources but not by Microsoft Learn; reports conflict ([Ivanti](https://help.ivanti.com/res/help/en_US/IWC/2022/Help/Content/49795.htm), [MITRE CAR](https://car.mitre.org/analytics/CAR-2021-11-002/)).

### Inference

- Home has neither Assigned Access nor Shell Launcher, so the portable baseline is: the sofa account keeps Explorer, and sofa's hub starts at sign-in, full screen on the TV, with Explorer's surfaces minimized by policy where possible. Shell Launcher becomes an optional hardening on Enterprise/Education; the per-user Winlogon shell is worth one test on Home and Pro.
- Assigned Access's Edge kiosk runs above the lock screen, but it allows a single app; sofa needs its engine plus a browser, so the restricted user experience (Pro+) is the closer fit if used at all.

## DRM in the sofa session

### Verified

- PlayReady hardware DRM enforces output protection "on all monitors based on the least capable monitor" ([Hardware DRM](https://learn.microsoft.com/en-us/windows/uwp/audio-video-camera/hardware-drm)); Netflix 4K requires every active display to meet 4K60 + HDCP 2.2 ([Netflix on Windows](https://help.netflix.com/en/node/23931)).

### Inference

- After a switch, the sofa session *is* the console session with local WDDM outputs, so Edge or Chrome 140+ should get PlayReady SL3000 as in any local sign-in. No source confirms behaviour across Fast User Switching specifically; it is the first thing to measure.
- Model A offers a lever the shared mode lacks: while the sofa session owns the console, nobody uses the desk monitor, so sofa could set the topology to "TV only" and escape the least-capable-monitor rule. Whether a topology change made in one session is restored when the desktop session returns is unknown (Windows' display configuration database may be machine-wide). To test before relying on it.

## Linux

### Verified

- A seat "consists of all hardware devices assigned to a specific workplace", with "at least one graphics device"; a seat exists only once a device tagged `master-of-seat` is assigned; unassigned devices go to `seat0`; multi-seat means seats "individually and simultaneously used by different users" ([sd-login(3)](https://www.freedesktop.org/software/systemd/man/latest/sd-login.html)). "A device can be assigned to only one seat at a time"; assignment uses udev `ID_SEAT` or `loginctl attach` ([freedesktop multiseat](https://wiki.freedesktop.org/Software/systemd/multiseat/)).
- systemd tags DRM cards, not connectors: `SUBSYSTEM=="drm", KERNEL=="card[0-9]*", TAG+="seat", TAG+="master-of-seat"`, with no rule for connector devices ([71-seat.rules.in](https://github.com/systemd/systemd/blob/main/rules.d/71-seat.rules.in)). Community documentation states one GPU's outputs cannot be split across seats ([Arch Wiki: Multiseat](https://wiki.archlinux.org/title/Multiseat)).
- "Only the special seat seat0 actually knows kernel VTs"; display managers start greeters on seats whose `CanGraphical` is true and set `XDG_SEAT`, with `XDG_VTNR` only on `seat0` ([Writing Display Managers](https://systemd.io/WRITING_DISPLAY_MANAGERS/)).
- logind `ActivateSession()` "brings the session with the specified ID into the foreground"; `LockSession()` asks a session to lock; a session controller obtains device fds through `TakeDevice()` ([org.freedesktop.login1](https://www.freedesktop.org/software/systemd/man/latest/org.freedesktop.login1.html)).
- "Only one drm_master can be the current master for a drm_device"; a lessor can lease objects to another master, which then controls them "until the owner revokes the lease", and the same object cannot go to several lessees ([DRM uAPI](https://docs.kernel.org/gpu/drm-uapi.html)).
- AGL's DRM Lease Manager allocates "display controller outputs to different processes"; it "must be the only process to directly open the DRM device"; documented clients are Weston (`--drm-lease=<name>`) and agl-compositor ([AGL DRM Lease Manager](https://docs.automotivelinux.org/en/trout/06_Component_Documentation/05_drm_lease_manager/)). The Wayland lease protocol is implemented by KWin, Mutter, Sway, Hyprland, COSMIC and niri, and marked not implemented by gamescope ([wayland.app drm-lease-v1](https://wayland.app/protocols/drm-lease-v1)).
- NVIDIA: users report DRM lease acquisition failing on the proprietary modules from 470 to 580; one report says the open modules work, a later one sees the same failure on both; open modules need Turing or newer; no NVIDIA reply as of September 2026 ([NVIDIA forum](https://forums.developer.nvidia.com/t/nvidia-proprietary-non-open-modules-completely-unable-to-acquire-a-drm-lease-on-any-display-server-all-known-nvidia-drivers-any-hardware/341244)).
- gamescope runs embedded on DRM/KMS and needs NVIDIA 515.43.04+ with `nvidia-drm.modeset=1` ([gamescope](https://github.com/ValveSoftware/gamescope)). Cage documents autologin through a systemd unit with `PAMName` (registering a logind session) and a VT (`TTYPath`) ([Cage wiki](https://github.com/cage-kiosk/cage/wiki/Starting-Cage-on-boot-with-systemd)). Sway supports several input seats inside one compositor, each with its own focus and cursor ([sway-input(5)](https://man.archlinux.org/man/sway-input.5)).
- DRM: Netflix lists Linux browsers up to 1080p with no support guarantee ([Netflix](https://help.netflix.com/en/node/30081)), some localized pages say 720p ([Czech page](https://help.netflix.com/cs/node/30081)); Prime Video limits other OSes than Windows and macOS to SD ([Prime Video](https://primevideo.com/supported-browsers)); users report the NVIDIA Linux driver does not implement HDCP ([NVIDIA forum](https://forums.developer.nvidia.com/t/hdcp-ok-in-windows-nok-in-linux/275594)).

### Inference

- **Model A on Linux** is native: sofa autologs a session on `seat0`, the desktop user has another, and the engine switches with `ActivateSession`, locking the desktop session with `LockSession` first. Same trade-off as Windows (one active session per seat).
- **C1 (two GPUs)** is the only robust simultaneous setup: the TV seat gets its own card (which can be modest, since DRM is software anyway; it needs HDMI 2.0+ and hardware decode), tagged `ID_SEAT=seat1` with the controller; a systemd unit or a multiseat display manager starts gamescope or cage with `XDG_SEAT=seat1` and no VT. The cage unit above assumes a VT, so it needs adapting for a non-`seat0` seat.
- **C2 (one GPU, leases)** requires a lease manager as sole DRM master and *both* compositors running on lease fds. Only Weston/agl-compositor document that. The desktop seat would lose the standard logind device path, and NVIDIA lease reports are failing. Research spike only.
- Sway's in-compositor seats are the Linux version of shared mode: two input groups with separate focus, one session, one user.

## What to prototype first

1. **Console switching on Windows 11 Home and Pro**: create a test standard account, sign it in, and from a SYSTEM service switch the console with `WTSConnectSession` (helper in console session, with password) and back with `WTSDisconnectSession`. Record: does the desktop session show the normal sign-in on return, time to switch, events seen, security product alerts.
2. **DRM after switching**: in the sofa session reached by switching, probe `com.microsoft.playready.recommendation.3000` in Edge and Chrome, and read Netflix playback resolution; repeat with the desk monitor disabled from the sofa session, then check the desktop session's topology on return.
3. **Disconnected desktop session**: a game and a music player running in the desktop session while sofa holds the console; check that they survive, their audio recovery, and GPU load.
4. **Boot, wake and autologon**: Wake-on-LAN from off, hibernate and sleep; autologon after the desktop user has signed in (the `DefaultUserName` reset); Windows Hello passwordless setting on.
5. **Linux, later**: `ActivateSession` switching on `seat0`; a two-GPU seat with gamescope on `seat1`.
