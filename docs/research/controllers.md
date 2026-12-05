# DualSense controllers next to a PS5: pairing, wake and identity

Research date: 2026-12-05. Scope: using Sony DualSense and DualSense Edge controllers with sofa (hub navigation and games) in a room that also has a PS5, without the two hosts fighting over the controllers, and ideally starting sofa from the controller. Windows first, Linux later, as in [isolation.md](isolation.md).

Convention: in each section, **Verified** lists facts backed by the linked source; **Inference** lists conclusions drawn from those facts that have not been tested or found stated anywhere.

## Conclusion

**The old "one host per controller" problem is gone.** Since PS5 system software 25.06-12.00.00 (September 2025), which also updated the controller firmware, a DualSense or DualSense Edge stores up to four Bluetooth pairings in numbered slots and switches between them from the controller (hold PS plus Triangle, Circle, Cross or Square for about 3 seconds), without a cable, even when the controller is off. A plain PS press reconnects to the last host used. So one controller can serve the PS5 and the sofa PC.

**What this means for sofa:**

1. **Hosts are chosen on the controller, not by sofa.** Pick a fixed slot for the PC (for example Cross, slot 3) and teach "hold PS + Cross" as the way to bring a controller to sofa. A plain PS press goes to whichever host was used last, which may be the PS5.
2. **Recognise controllers by their Bluetooth address.** The DualSense reports its own MAC through HID feature report 0x09, over USB and over Bluetooth; Linux uses it as `uniq` and SDL as the gamepad serial. sofa can keep an allow-list of "sofa controllers" by MAC and ignore the rest. A controller that is in a PS5 slot never connects to the PC over Bluetooth, so there is nothing to ignore on that path; the real case is a PS5 controller plugged into the PC by USB to charge.
3. **Waking the PC from the controller is possible in principle, not guaranteed.** Windows can arm a Bluetooth radio to wake the system from modern standby, S3 and S4 for paired HID devices, as an optional capability; S5 (shut down) is not covered. Whether a given desktop's Bluetooth module stays powered and wakes the machine is hardware and firmware dependent, and we found no primary source showing a DualSense waking Windows. Treat controller wake as a best-effort feature to test per machine, and keep the TV-side Wake-on-LAN path from [tv-link.md](tv-link.md) as the reliable way to start sofa.
4. **Bluetooth gives navigation, buttons, sticks, touchpad, gyro and rumble; full haptics need USB on PC** according to Sony. Third-party USB adapters (8BitDo) strip the DualSense features down to a generic pad. Use the PC's own Bluetooth, not a dongle that emulates another controller.

**Practical recommendation:** use the built-in multi-slot pairing with a fixed PC slot, identify sofa's controllers by MAC (allow-list built from a pairing screen in sofa), never auto-adopt an unknown DualSense that shows up on USB, and offer controller wake as an opt-in feature with a per-machine self-test, with Wake-on-LAN from the TV as the default start path.

## 1. How a DualSense pairs with several hosts

### Verified

- Up to four pairings per controller, each in a slot. "You can have up to four different pairings registered to one controller, and each pairing is assigned a slot." The first pairing goes to slot one, the second to slot two, and so on. ([Sony support, DualSense on PC/Mac/mobile](https://www.playstation.com/en-us/support/hardware/pair-dualsense-controller-bluetooth/))
- Slot buttons: PS + Triangle is slot 1, PS + Circle slot 2, PS + Cross slot 3, PS + Square slot 4; the player indicator shows the slot number. ([Sony support](https://www.playstation.com/en-gb/support/hardware/pair-dualsense-controller-bluetooth/), [PlayStation Blog](https://blog.playstation.com/2025/07/23/new-ps5-system-update-beta-previews-dualsense-wireless-controller-pairing-across-multiple-devices))
- Registering a host: with no USB cable and the lights off, "press and hold one of the action buttons and the PS button for over 5 seconds", then pair from the host's Bluetooth menu. Alternative: hold Create then PS for at least 3 seconds to take a slot automatically; "If all slots are in use, the slot you haven't connected to for the longest time gets replaced." ([Sony support](https://www.playstation.com/en-us/support/hardware/pair-dualsense-controller-bluetooth/))
- Switching: "Press and hold one of the action buttons and the PS button for about 3 seconds." "You can do this when the controller is turned on or off." The page says to turn on the target device first. ([Sony support](https://www.playstation.com/en-us/support/hardware/pair-dualsense-controller-bluetooth/))
- Plain PS press: "If you press the PS button while your controller is turned off, it connects to the device you last connected to." ([Sony support](https://www.playstation.com/en-us/support/hardware/pair-dualsense-controller-bluetooth/))
- Switching from a Mac or mobile device is possible, "However, if your controller is connected to a PS5 console, switching connections from the Mac or mobile devices is unavailable." ([Sony support](https://www.playstation.com/en-us/support/hardware/pair-dualsense-controller-bluetooth/))
- The feature covers "DualSense wireless controllers and DualSense Edge wireless controllers"; the blog post was published 2025-07-23 (beta) and updated 2025-09-16. ([PlayStation Blog](https://blog.playstation.com/2025/07/23/new-ps5-system-update-beta-previews-dualsense-wireless-controller-pairing-across-multiple-devices)) The DualSense Edge support page documents the same four slots and button mapping. ([Sony support, DualSense Edge](https://www.playstation.com/en-ca/support/hardware/dualsense-edge-other-devices/))
- PS5 release notes for 25.06-12.00.00: the controller can be paired with several devices, up to 4, switched from the controller; the same release updated the DualSense and DualSense Edge controller software. ([PS5 system software notes](https://www.playstation.com/support/hardware/ps5/system-software-info/), served in Spanish when fetched)
- The controller firmware can also be updated from a PC with the PlayStation Accessories app. ([Sony support](https://www.playstation.com/en-gb/support/hardware/pair-dualsense-controller-bluetooth/))
- Returning to the PS5 by cable still works: connect with a USB cable and press PS, then unplug. ([Sony support](https://www.playstation.com/en-gb/support/hardware/pair-dualsense-controller-bluetooth/))
- Before this update, moving a controller between devices meant pairing it again each time, and on Windows removing and re-adding it. ([PC Gamer](https://www.pcgamer.com/hardware/controllers/sony-finally-acknowledges-the-minor-but-annoying-part-of-using-a-ps5-controller-on-pc-with-an-update-that-will-make-my-life-easier/), [Microsoft Q&A, community answer](https://learn.microsoft.com/en-us/answers/a/6710952))
- Sony's pages do not say whether the PS5 must use a particular slot, and give no way to clear a slot other than overwriting it. ([Sony support](https://www.playstation.com/en-us/support/hardware/pair-dualsense-controller-bluetooth/))

### Inference

- The question "how many hosts" now has two answers: one for controllers on firmware older than the 25.06 controller update (pairing to a PC replaced the PS5 pairing), four for updated controllers. sofa's setup guide should ask the user to update the controller first (PS5 or PlayStation Accessories).
- When both hosts are on and in range, there is no race: the controller connects to one host, the last one used or the slot explicitly chosen. Pressing PS alone can therefore wake the PS5 when the user meant sofa, if the PS5 was the last host.
- The auto-slot gesture (Create + PS) can silently evict the PS5's slot when all four are used. sofa's pairing guide should use the explicit slot gesture.
- Press coverage gives inconsistent slot-to-device examples (one article puts the PC on Cross as slot 4). The Sony support page is the reference: Cross is slot 3.
- Plugging a controller into the PS5 by USB is documented as a way back to the PS5; whether it reuses its existing slot or takes a new one is not documented.

## 2. Setups people use with a PS5 and a PC

### Verified

- **Bluetooth to the PC's own radio.** Officially supported on Windows 10 (64 bit) and Windows 11. Haptic feedback "is available when supported by the game and requires a USB connection on PC"; adaptive triggers are available "when supported by the game". ([Sony support](https://www.playstation.com/en-gb/support/hardware/pair-dualsense-controller-bluetooth/)) The DualSense Edge page says haptics "may require a USB connection on PC", and the headset jack needs a wired connection. ([Sony support, DualSense Edge](https://www.playstation.com/en-ca/support/hardware/dualsense-edge-other-devices/))
- **The Linux driver** supports Bluetooth for the DualSense but notes "Bluetooth audio is currently not supported"; Bluetooth output reports carry a CRC32. ([hid-playstation.c](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c))
- **SDL** reads Bluetooth DualSense controllers through its HIDAPI driver. Rumble and effects over Bluetooth need "enhanced reports"; the SDL3 hint `SDL_HINT_JOYSTICK_ENHANCED_REPORTS` defaults to enabled, with an "auto" mode that only switches the report mode when the application uses those features. ([SDL3 wiki](https://wiki.libsdl.org/SDL3/SDL_HINT_JOYSTICK_ENHANCED_REPORTS)) The older SDL2 hint notes that extended reports "break DirectInput handling for applications that don't use SDL" and cannot be disabled without power cycling the controller. ([SDL2 wiki](https://wiki.libsdl.org/SDL2/SDL_HINT_JOYSTICK_HIDAPI_PS5_RUMBLE))
- **Bluetooth haptics through third-party software.** DSX added routing of native DualSense audio haptics over Bluetooth or USB through a virtual DualSense in a beta; the reviewer had not tested quality. ([PC Gamer](https://www.pcgamer.com/hardware/controllers/dualsense-pc-gamers-have-been-vindicated-at-last-as-haptic-support-is-finally-here-though-no-thanks-to-sony/))
- **8BitDo USB Wireless Adapter 2.** Pairs a DualSense and presents it in X-input, D-input, Mac, Switch and other modes. On Windows, "Touch pad, motion control, adaptive triggers, haptic feedback, audio jack are not supported." The controller "will auto reconnect with the press of PS once it has been paired." ([8BitDo manual, DualSense on Windows](https://support.8bitdo.com/Manual/USB-Adapter-2/ps5-windows.html))
- **Sony DualShock 4 USB Wireless Adaptor (CUH-ZWA1).** Sold for the DualShock 4, one controller per adaptor, now listed as no longer available by retailers. ([PlayStation Blog, 2016](https://blog.playstation.com/archive/2016/08/22/introducing-the-dualshock-4-usb-wireless-adaptor), [Scan listing](https://www.scan.co.uk/products/sony-dualshock-4-usb-wireless-adaptor-for-windows-pc-mac))
- **Dedicated controllers per host / USB to the PC.** Not documented by a primary source as a "setup"; the facts above (USB for haptics, single-host pairing before 2025) are what drove it.

### Inference

- With multi-slot pairing, a dongle is only worth it if the PC has no usable Bluetooth or a weak one. A dongle that emulates another controller (8BitDo) removes the touchpad, gyro and triggers that sofa may want for navigation, and sofa would see an Xbox-style pad instead of a DualSense, losing the MAC-based identity of section 3.
- The only cable-free host switch we found is Sony's slot switch. No adapter we found lets one controller hop between PS5 and PC on its own.
- Spoofing the PC's Bluetooth address and link key to match the PS5 (the trick used for older Sony controllers) is not needed any more and would put both hosts on the same identity. Not recommended.
- "Dedicated controllers per host" remains a valid, simpler setup for a household that does not want to learn the slot gesture; sofa's allow-list (section 4) supports it without changes.

## 3. Waking the PC, and ignoring PS5 controllers

### Verified: wake

- Windows, modern standby: "To support wake from modern standby on Bluetooth-attached HID input devices, the radio stays in the Sleep (D2) state and is armed for wake. Only paired Bluetooth HID device are allowed to wake the system during modern standby." A USB Bluetooth radio must advertise remote wake and be self-powered for this. ([Microsoft Learn, Bluetooth power management for modern standby](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/bluetooth-power-management-for-modern-standby-platforms))
- Windows, Sx states: the Bluetooth core driver table lists D2 "Sleep if armed for wake" for S3 and S4, and only "Can be powered off" for S5. The "System remote wake-able (Sx/D2)" state "is used to enable waking the system from a HID device" and "This capability is optional." ([Microsoft Learn, Bluetooth core driver power transitions](https://learn.microsoft.com/en-us/windows-hardware/drivers/bluetooth/bluetooth-core-driver-layer-and-supported-power-transitions))
- Linux: BlueZ exposes a per-device `WakeAllowed` property: "If set to true this device will be allowed to wake the host from system suspend." ([BlueZ org.bluez.Device](https://github.com/bluez/bluez/blob/master/doc/org.bluez.Device.rst)) The kernel design behind it loads the controller's event filter with the wake-capable Classic devices and enables page scan only for them during suspend. ([kernel patch RFC, 2020](https://lkml.iu.edu/hypermail/linux/kernel/2001.2/04150.html))
- Bluetooth controller wake on SteamOS (Steam Deck LCD) has been enabled and disabled several times across 2025 to 2026 builds because of spurious wake-ups. ([GamingOnLinux, SteamOS 3.7.17 beta](https://www.gamingonlinux.com/2025/10/steamos-3-7-17-beta-disables-wake-on-bluetooth-for-steam-deck-lcd-again/page=1/), secondary source)
- No primary source found that shows a DualSense waking a Windows PC. A Microsoft Q&A thread about Xbox controllers waking a PC has only community answers saying the radio is often off in sleep. ([Microsoft Q&A](https://learn.microsoft.com/en-us/answers/questions/4030464/allow-xbox-controller-integrated-bluetooth-to-wake))
- The 8BitDo manual does not mention waking the PC. ([8BitDo manual](https://support.8bitdo.com/Manual/USB-Adapter-2/ps5-windows.html))

### Verified: identity

- The DualSense exposes its own Bluetooth MAC through feature report 0x09 (`DS_FEATURE_REPORT_PAIRING_INFO`, 20 bytes); hid-playstation reads it and sets `hdev->uniq` to it, so the same identifier appears over USB and Bluetooth. The DualShock 4 equivalent is report 0x12. ([hid-playstation.c](https://github.com/torvalds/linux/blob/master/drivers/hid/hid-playstation.c))
- SDL reads the same report ("Bluetooth address in reverse byte order") as the gamepad serial, and prefers the USB device over the Bluetooth one when both have the same serial. ([SDL_hidapi_ps5.c](https://github.com/libsdl-org/SDL/blob/main/src/joystick/hidapi/SDL_hidapi_ps5.c))
- A community reverse-engineering note labels DualSense feature report 0x0A "Perform Easy Pair (Set Link Key)" (host address plus 16-byte link key), the DualSense counterpart of the DS4's USB pairing report. ([dogtopus gist](https://gist.github.com/dogtopus/894da226d73afb3bdd195df41b3a26aa), community source)
- Hiding a controller from other applications on Windows: HidHide hides devices one by one and allows listed executables by full path. ([HidHide setup guide](https://docs.nefarius.at/projects/HidHide/Simple-Setup-Guide/)) DS4Windows' "exclusive mode" fails if another process already has the controller open. ([DS4Windows wiki](https://github.com/Ryochan7/DS4Windows/wiki/Exclusive-Mode-(Hide-DS4-Controller-config-option)-tips-and-issues))

### Inference

- **Pressing PS can start sofa only if all of these hold:** the controller's last host (or the chosen slot) is the PC; the PC is in modern standby, S3 or S4, not shut down; its Bluetooth radio stays powered and armed for wake (BIOS keeps USB powered in sleep, "allow this device to wake the computer" set on the radio in Windows); and the radio accepts the controller's reconnection page while suspended. Each link is plausible from the sources, none is proven for a DualSense on a desktop PC.
- **S5 is out of reach** for Bluetooth on typical hardware. A powered-off PC is started by Wake-on-LAN from the TV app (see [tv-link.md](tv-link.md)) or by its power button.
- **USB wake** of a cabled controller from S3 is plausible (USB remote wake is a general mechanism) but we found no source on DualSense USB remote wake. Not relied on.
- **A dongle as the wake path**: no documentation either way.
- **Ignoring PS5 controllers.** Over Bluetooth a controller in a PS5 slot does not page the PC, so the PC never sees it. The PC sees a PS5 controller when it is plugged into a PC USB port (charging) or when its owner switches it to the PC slot. The MAC from report 0x09 is available in both cases, so an allow-list in sofa decides. Hiding non-allowed controllers from games as well needs HidHide on Windows or a grab on Linux, already planned in [isolation.md](isolation.md).
- **Wake filtering on Linux maps directly to this need:** set `WakeAllowed` only on sofa's controllers. Windows has no per-device Bluetooth wake filter that we found; every paired HID device can wake.
- Writing a link key through report 0x0A could in theory let sofa pair a controller over USB without the Bluetooth pairing dance. How that interacts with the new four-slot firmware is unknown; too risky to ship.

## 4. Recommendations for sofa

1. **Identity: allow-list by controller MAC.** Read the MAC through SDL's gamepad serial or HID feature report 0x09 (Linux: `uniq`). Store sofa's controllers in sofa's config with a user-facing name. Only allow-listed controllers drive the hub; unknown DualSense controllers are ignored, and on USB never adopted silently.
2. **Pairing UX inside sofa.** A "Add a controller" screen that: asks the user to update the controller first; shows the gesture for a fixed PC slot (recommend PS + Cross, slot 3, matching Sony's own example of a Windows PC in slot 3); drives the OS Bluetooth pairing (Windows Bluetooth APIs, BlueZ D-Bus) so the user never leaves the TV; then records the MAC. Also show "hold PS + Cross for 3 seconds to come back to sofa" wherever sofa explains how to start.
3. **Start path, layered.**
   - Default: the TV starts sofa through Wake-on-LAN (tv-link.md).
   - Opt-in: controller wake. sofa runs a self-test (sleep the PC, ask the user to hold PS + Cross, check the wake reason) and enables the feature only where it works. On Linux, set `WakeAllowed` on sofa's controllers and nothing else.
   - When the PC wakes from a controller, sofa opens the hub; the PS button while in sofa means "home".
4. **Feature expectations.** Hub navigation over Bluetooth needs only buttons, sticks, touchpad and rumble, all available. Advertise full haptics only on USB. Keep SDL's enhanced reports in "auto" mode so sofa does not switch report modes behind games that use DirectInput.
5. **Avoid dongles that emulate other controllers.** If the PC lacks Bluetooth, recommend a standard Bluetooth USB radio known to support remote wake, not a controller adapter.

## Risks and open questions

- **Wrong host on a plain PS press.** If the PS5 was last used, PS wakes the PS5, and with HDMI-CEC enabled on the PS5 the TV may switch input away from the PC. HDMI Device Link's One-Touch Play turns the TV on and selects the PS5 input when the PS5 starts. ([Tom's Guide](https://www.tomsguide.com/tvs/heres-how-to-stop-your-tv-from-turning-on-your-xbox-or-ps5), secondary source) Mitigation: teach the slot gesture; optionally tell users they can disable One-Touch Play.
- **Slot eviction** by the auto-slot gesture when four slots are used.
- **Spurious wakes** from Bluetooth peripherals (SteamOS history above). An opt-in with a self-test limits the blast radius.
- **Desktop Bluetooth wake is hardware lottery**: radio wake capability, BIOS power to USB in sleep, OEM firmware. Untested on the reference machine.
- **Older controller firmware** behaves as single-host: pairing to the PC unpairs the PS5.
- **Windows Bluetooth stack quirks** with DualSense (pairing succeeds but no input, controller appearing as an audio device on USB) are reported by users. ([Tom's Hardware forum](https://forums.tomshardware.com/threads/how-to-properly-pair-ps5-dualsense-to-pc-win-11.3841747), [Microsoft Q&A](https://answers.microsoft.com/en-us/windows/forum/all/dualsense-controllers-not-disconnecting-from/c29df4d2-2f7b-4574-92d1-7edd9db1a774), community sources)
- **To test on the reference machine:** (1) pair one updated DualSense in slot 1 to the PS5 and slot 3 to the PC, switch both ways with PS + button, controller on and off; (2) S3 or modern standby wake by PS + Cross with the radio armed; (3) whether a USB connection to the PS5 keeps the PC slot; (4) SDL serial equals the MAC over USB and Bluetooth on Windows.
