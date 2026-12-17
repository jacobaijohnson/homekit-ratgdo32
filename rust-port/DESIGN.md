# Standalone wired Apple Home garage controller

Target: Waveshare ESP32-S3-POE-ETH-M and Genie 7055D. The Rust firmware is a standalone application, not a runtime extension or port of the full ratgdo firmware. The fork preserves upstream history only. No cameras, Wi-Fi, cloud service, Home Assistant, Homebridge, or browser motion controls.

## Supported installation only

This project is for **one Waveshare ESP32-S3-POE-ETH-M (SKU 34884) controlling one Genie 7055D sectional garage door** at a time, with the existing **Seco-Larm SM-226L-3Q** as the closed-position contact if verified and a separately verified fully-open position input for full control. No other board, opener, or wiring combination is supported or claimed to be compatible.

It will expose **one native garage-door accessory paired to one Apple Home at a time**. Family members and hubs in that same Home can use it through Apple's normal sharing. Moving it to a different Apple Home requires deliberately unpairing or locally resetting the pairing first; a power cycle does not reset the pairing. This is not a multi-door bridge or general ratgdo replacement.

## Installation experience

1. Flash an image to the new Waveshare over USB-C at the bench. Provision a unique, randomly generated, valid eight-digit HomeKit setup code and matching four-character setup ID. Use a cryptographically secure random source, not the MAC address or a shared default. An initial host provisioning utility can generate the code and print the matching HomeKit QR payload on a printable label, along with the manual digits.
2. The board boots on a standard PoE Ethernet connection, requests an address by DHCP, and advertises one native HAP/IP garage-door accessory via Bonjour/mDNS. The iPhone should be on the same local network during setup; no Wi-Fi credentials are supplied to the controller.
3. Scan the QR in Apple Home or type the code. Use a proven accessory-side HAP library for encrypted pairing and sessions, rather than inventing the cryptography. Persist accessory identity, keys and pairings across reboots. Keep the code out of Git, LAN status pages and routine logs; never expose private pairing keys.
4. Have a deliberate local recovery action to remove pairings without invalidating the printed label. Secure factory erase and reprovisioning are a separate action and may require a new label. Pairing and restart behavior must be proven on a Waveshare and an iPhone before claiming plug-and-play.
5. Keep the browser page read-only. Report Ethernet/link uptime and, once wired and validated, position and fault status. Add a per-device .local hostname after mDNS has been validated. Do not expose commands, configuration, pairing material, or OTA uploads to an unauthenticated browser.

## Wiring boundary and state

- On the Genie 7055D, the factory wall-console connection is a momentary button input, not a position/status bus. A normally-open, isolated, default-off relay can mimic that button; never inject GPIO voltage into Genie terminals. Keep the original console and Safe-T-Beam safety circuit intact.
- Reuse the Seco-Larm dry contact as the closed endpoint if it is aligned there. Its alternate throw indicates the opposite contact state at the same point, not fully open. Map the existing ratgdo harness before assigning application GPIOs. If it does not already provide a reliable open endpoint, add an independent open contact or compatible position sensor before allowing directional control.
- Read inputs through appropriate isolated/protected interfaces; do not connect a powered opener or sensor line to an ESP32 input. Both inactive after boot means unknown/between endpoints; both active means fault. Neither may cause a toggle. Do not infer endpoints from time alone or repeatedly pulse on an uncertain result.
- Leave relay output unimplemented in the pairing bench. For a live installation, require deterministic expected direction, de-energized defaults through reset/fault, intact entrapment protection, and verified audible/visual warning and local-control cancellation for unattended closing. Confirm these against [16 CFR 1211.14](https://www.govinfo.gov/content/pkg/CFR-2024-title16-vol2/xhtml/CFR-2024-title16-vol2-sec1211-14.html); a software delay alone is not enough.

## Header and relay map (planned, not enabled in bench firmware)

| From | Destination | Notes |
|---|---|---|
| Seco-Larm SM-226L-3Q closed contact | Protected dry-contact input channel, 3.3 V logic output to Waveshare GPIO15 | At the isolated, disconnected sensor, use COM and the throw that has continuity with the door fully shut. On the factory leads these are normally black (COM) and green (NO); cap the unused red separately. Verify with a meter before making up the harness; do not infer extension-cable colors. Never connect a powered alarm loop to the header. |
| Independent fully-open dry contact (if present) | Second protected dry-contact input channel, 3.3 V logic output to GPIO16 | The unused throw of the closed-end switch is not this input. Leave unpopulated if there is no measured open position. |
| Waveshare GPIO17 | 3.3 V-compatible, default-off relay driver input | Relay supply and logic reference depend on the exact isolated module. A GPIO must not power a relay coil. |
| Genie wall-button terminals 3 and 4 | Relay dry contacts COM and NO, one wire per contact | Connect in parallel with the factory wall console, not to Waveshare power or ground. Leave the factory safety beams and their wiring unchanged. |

Source pinout: [Waveshare board header](https://docs.waveshare.com/ESP32-S3-ETH#pinout-definition). Source model: [Genie 7055D](https://www.geniecompany.com/garage-door-opener-/model-7055d). Disconnect opener AC and battery backup before changing low-voltage terminal wiring. Keep the relay disconnected from the opener until the bench firmware, interlocks and safety requirements are verified. Locking/keyed connections with separate sensor, logic and opener-side connectors are preferable to loose jumper leads in a permanent installation.

## Milestones

1. Ethernet and read-only status: ESP32-S3 cross-build and board test (code in this branch; hardware still unverified).
2. Native pairing with a simulated door: verify QR and manual code, incorrect-code rejection, encrypted control, reconnect after power/link loss, and local unpair/re-pair. No relay present.
3. Sensor-only dry run: confirm both endpoint semantics, off-nominal behavior and boot states with the actual harness.
4. Controlled install: verify the isolated output, physical safety system and warnings before enabling live movement.

References: [Apple Home setup](https://support.apple.com/guide/iphone/set-up-accessories-iph125110541/ios), [Apple HAP accessory setup generator](https://github.com/apple/HomeKitADK/tree/master/Tools/AccessorySetupGenerator), [Genie Series II console](https://store.geniecompany.com/products/wall-console-for-series-ii-product), [Seco-Larm contact manual](https://www.seco-larm.com/wp-content/uploads/2021/11/MI_SM-226Lseries_201222_ML.pdf).
