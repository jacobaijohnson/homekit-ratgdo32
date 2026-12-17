# Power, recovery and USB installation

**Current status: source and bench models only. Do not connect a live relay or burn eFuses. No verified merged firmware image or HomeKit pairing yet.** This is one Waveshare ESP32-S3-POE-ETH-M and one Genie 7055D, not a general product.

## UniFi Ethernet and power

- Use the supplied Waveshare PoE daughterboard on an enabled **active IEEE 802.3af** switch port, or an active 802.3at (PoE+) port that supports negotiating 802.3af devices. Do not force passive 24 V or 48 V PoE. In UniFi verify the specific port supports PoE, is enabled, and that the switch has remaining power budget; a link LED alone doesn't prove adequate power. [Waveshare](https://docs.waveshare.com/ESP32-S3-ETH) · [UniFi PoE modes](https://help.ui.com/hc/en-us/articles/115000263008-PoE-Availability-and-Modes)
- For first commissioning, put the controller, Apple Home hub (if any), and phone on the same LAN/VLAN. The phone can be on Wi-Fi elsewhere on that LAN; the board does not use Wi-Fi. Avoid an isolated guest network. Use a DHCP reservation in UniFi if a predictable address is helpful. A small dedicated IoT VLAN is optional only after verifying discovery and Home hub traffic; don't turn off firewall controls broadly just to get Bonjour working. No inbound port forwarding or UPnP rule.
- Power-cycle the PoE port locally in UniFi if the board genuinely hangs. That is a power cycle, not an unpair or factory erase. Keep the manufacturer's wall control usable even with the switch, router or Waveshare completely off.
- Do not connect USB power and live PoE at the same time until the exact board revision and Waveshare power-path guidance permit it. Use USB power alone for first flash, then PoE alone to test.

## Recovery behavior to implement and verify

| Condition | Expected behavior |
|---|---|
| No link / switch boot / unplug | Disarm and discard all pending actions. Keep pairing and credentials. Wait for link; no Wi-Fi fallback, no watchdog reboot merely for being offline. |
| Link but no DHCP / lease expires | Invalidate old sessions and withdraw stale discovery. Retry DHCP with bounded exponential backoff; restart only the network subsystem for persistent driver faults. No guessed static address or automatic erase. |
| DHCP renewal unchanged / change | Keep a healthy same-link lease; if the IP or interface epoch changes, invalidate old sessions, bind again and re-advertise with the same accessory identity. No command resumes. |
| Rapid flapping / PoE brownout | Default hardware output off across all resets. Log nonsecret reset reason; use bounded restarts and degrade to safe/offline rather than a tight restart loop. |
| Task stall / expired local monotonic time | Cancel outstanding work. A watchdog should supervise actual task progress, not Internet reachability. Never restore a queued action after restart. |
| Sensor open circuit, short, stale or contradictory | Do not infer position or toggle. Report unavailable/fault and preserve local Genie operation. A later green state does not resume the old command. |
| Flash/auth/pairing corruption | Fail closed and stop commissioning unless explicitly recovered locally. Do not fall back to unauthenticated actions, blank keys or shared setup codes. |
| New firmware does not pass self-test | On a future signed A/B build, roll back automatically. Judge the new image on self-test, not whether DHCP happens to be available. Never trial an update while output could be energized. |
| Physical damage / hardware locked without recovery | No automatic recovery possible. Keep a known-good signed service path or a spare board; preserve original wall control. |

## Three distinct physical operations

1. **Restart:** Tap RESET or cycle PoE. Pairing and the sticker stay valid. The firmware must never move the door after boot or restore a pending command.
2. **Unpair / factory reset:** Proposed production UX: remove the accessory in Apple Home when possible. Use a dedicated internal service control (not a remote URL): an intentional hold-and-confirm gesture to enter local unpairing, with a distinct confirmation for full factory reset. Unpair removes controller pairings but preserves the accessory's provisioned label. Full reset clears credentials and regenerates identity on reprovisioning, so print a new sticker. Clear commissioning on timeout; fail closed if the service switch is held at boot, damaged or stuck. The proposed gesture is modeled and host-tested: release a 5–12 second hold to request unpairing, or a 12–20 second hold to request full reset; a separate brief tap within 8 seconds confirms. An overlong/stuck button cancels. This is a model only; no physical service pin, erase action, or indication is hooked up in current firmware.
3. **ROM download mode:** On a disconnected bench, use a data USB-C cable. Hold BOOT, tap and release RESET, then release BOOT. Reselect the enumerated serial port. Entering download mode does not itself erase anything. A deliberate full flash erase deletes firmware and settings on an unlocked bench board. Never use an unsigned bench erase/reflash procedure on a production board after security eFuses are set; ROM recovery depends on which interfaces have been locked. [Waveshare recovery instructions](https://docs.waveshare.com/ESP32-S3-ETH/Firmware-Flashing)

## Flash on Linux, macOS or Windows (bench only, once an image exists)

Install [Espressif esptool](https://docs.espressif.com/projects/esptool/en/latest/esp32s3/installation.html) into a Python virtual environment. macOS/Linux: `python3 -m venv .flash` then `.flash/bin/python -m pip install esptool`. Windows PowerShell: `py -3 -m venv .flash` then `& .\.flash\Scripts\python.exe -m pip install esptool`. Use the release-pinned tool version when published.

| OS | Find the port | Run esptool inside the virtual environment |
|---|---|---|
| Linux | `/dev/ttyACM*`; inspect the port that appears after plugging in. Use the OS serial-device group if required; don't run the flasher as root by default. | `.flash/bin/python -m esptool` |
| macOS | `ls /dev/cu.usbmodem*` | `.flash/bin/python -m esptool` |
| Windows | Device Manager → Ports (COM & LPT), e.g. COM5 | `& .\.flash\Scripts\python.exe -m esptool` |

With **only the Waveshare on the bench** and **no relay on the live opener**, verify the image and SHA-256 against a trusted release manifest first (`sha256sum` on Linux, `shasum -a 256` on macOS, `Get-FileHash -Algorithm SHA256` on Windows). Append the following to your OS's invocation **only for a merged bench image whose manifest explicitly specifies offset 0x0**:

```text
--chip esp32s3 --port <PORT> write-flash 0x0 <MERGED_BENCH_IMAGE.bin>
```

Do not use this for an app-only .bin, another board, a fused device, or an unverified build. Close your serial monitor if the port is busy. Confirm successful flash verification, disconnect USB, power over PoE, verify DHCP, and check a power cycle with the relay still absent. Pairing/setup and signed production provisioning are later release gates. [Espressif flashing commands](https://docs.espressif.com/projects/esptool/en/latest/esp32s3/esptool/basic-commands.html)

## Startup and long-term evidence

Separate boot milestones in local, secret-free diagnostics: reset reason, firmware verified, safe hardware initialized, persisted state examined, Ethernet link, first valid DHCP address, HAP service available. Track cold-start and warm-restart distributions separately: power-to-safe, link-to-address, address-to-discovery, and reconnect after a lease change. Aim for no firmware-added wait before LINK or after a valid lease; PoE negotiation, switch forwarding, DHCP and Apple Home rediscovery are external and not instantaneous. Never gate the whole application on an Internet check. Avoid constant flash writes: counters in RAM, persistent writes only on necessary pairing/config changes, and bounded nonsecret diagnostics.

Before any production sign-off, record board revision, build hash, UniFi port settings and results. Run a multi-day PoE/LAN soak and repeated unplug/PoE cycles on the bench, including router/switch restart, DHCP outage and changed lease, flaky cable, brownout, link while booting, full queue, bad sensor, and corrupted/replaced or interrupted firmware update. Check there are zero spurious pulses, no unbounded memory growth/reset loop, no pairing loss, and no manual reboot needed to regain service on a healthy LAN. Test the original wall control with the Waveshare disconnected. For operation *during* a power outage rather than after it, the PoE switch and LAN equipment need backup power too; the Genie's battery backup does not power them.
