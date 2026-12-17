# Garage PoE bench

Rust firmware for the **Waveshare ESP32-S3-POE-ETH-M**. This first revision is for **network bring-up only**. It starts the onboard W5500 without starting Wi-Fi, acquires an IPv4 address from DHCP, and serves a read-only status page at that DHCP address. The USB serial log prints the URL. There is no relay output and no HomeKit pairing in this revision. Leave the garage opener and existing ratgdo connected as they are.

## Supported installation only

This project is for **one Waveshare ESP32-S3-POE-ETH-M (SKU 34884) controlling one Genie 7055D sectional garage door** at a time, with the existing **Seco-Larm SM-226L-3Q** as the closed-position contact if verified and a separately verified fully-open position input for full control. No other board, opener, or wiring combination is supported or claimed to be compatible.

It will expose **one native garage-door accessory paired to one Apple Home at a time**. Family members and hubs in that same Home can use it through Apple's normal sharing. Moving it to a different Apple Home requires deliberately unpairing or locally resetting the pairing first; a power cycle does not reset the pairing. This is not a multi-door bridge or general ratgdo replacement.

## W5500 pin assignments

| W5500 | GPIO |
|---|---:|
| RST | 9 |
| INT | 10 |
| MOSI | 11 |
| MISO | 12 |
| SCLK | 13 |
| CS | 14 |

Source: [Waveshare W5500 example](https://docs.waveshare.com/ESP32-S3-ETH/Development-Environment-Setup-Arduino#10_eth_dhcp). This is not the 8DI/8DO or 8DI/8RO board. No door GPIOs are assigned or driven by this bench image.

## Build and verify

1. Install Rust and the [Espressif Rust toolchain](https://github.com/esp-rs/espup) for ESP32-S3. Load the environment file that espup creates. Install `ldproxy` and `espflash` with Cargo.
2. `cargo +esp build --release --target xtensa-esp32s3-espidf -Z build-std=std,panic_abort`
3. With **only the Waveshare** connected by USB, use `espflash flash --monitor target/xtensa-esp32s3-espidf/release/garage-poe-bench` to load the bench image. For PoE operation, follow Waveshare’s power/USB documentation and use the onboard PoE module and a standards-compliant PoE source.
4. Verify that the board acquires an address over Ethernet, then open the IP from the log on the same LAN. Verify the page again after disconnecting and reconnecting Ethernet and after a PoE power cycle. If the IP changes, use the new one from the DHCP lease list or serial log. An optional DHCP reservation makes the address predictable; a named `.local` URL is not implemented yet.
5. `cargo +stable test` runs the host-side tests for the status page. Those tests do not validate the W5500 or ESP-IDF target.

To make a one-file factory image after a successful target build, export a **merged** image with a matching ESP-IDF bootloader and partition table. Confirm the 16 MB flash configuration and verify the image on the Waveshare before distributing it.

## Next milestone

Add native HomeKit Accessory Protocol over Ethernet, with an isolated simulated door state and no physical actuator output. Verify pairing, local discovery and retained pairings across reboots. Evaluate [hap-rs](https://github.com/ewilken/hap-rs) on the ESP-IDF target before committing to it: its desktop networking dependencies (interface enumeration and mDNS in particular) may need a platform adapter. Use the official [homekit-ratgdo32](https://github.com/ratgdo/homekit-ratgdo32) behavior as reference, preserve upstream attribution, and leave the status page read-only.

Later, map the actual position harness and safe relay interface. Do not connect or enable unattended movement until the existing Safe-T-Beams and all applicable warning and safety requirements have been verified. Unknown or contradictory sensor states must not trigger a door pulse.

## Project guides

- [Bench flash on Linux/macOS/Windows, UniFi and recovery](OPERATIONS.md)
- [Security threat model and verification gates](SECURITY.md)
- [Native HomeKit/Rust port requirements](PORTABILITY.md)
- [Private printable setup label utility](tools/SETUP-LABEL.md)

The Rust safety and recovery modules are tested models, not connected to live hardware. The QR utility prepares a label, not a commissioned device.
