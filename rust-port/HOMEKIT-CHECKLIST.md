# Apple Home integration acceptance tests

This is the release contract for one native HomeKit garage door, not a claim that the Ethernet bench firmware implements HAP or qualifies for Apple certification.

| Test | Pass condition |
|---|---|
| Commissioning | A correctly provisioned QR and the manual code each pair directly over Ethernet. Outside a deliberate local commissioning window, a fresh controller cannot pair. Incorrect attempts rate-limit without wiping an existing pairing. Commissioning credentials never appear in DNS or HTTP. |
| Authorization and privacy | Only authenticated encrypted HAP sessions can read or change protected state and subscribe. Verify stale, revoked, malformed and unauthorized requests do not reach the relay. Pairing management requires the HAP-defined privileges; removing the Home invalidates former sessions. Preserve Apple's shared-Home support. |
| State reporting | One garage-door service. Report Open/Closed from confirmed endpoints, Opening/Closing/Stopped only if independent sensing actually establishes that state, and flag stale or contradictory data as unavailable. Do not invent a lock, position, successful arrival, or clear obstruction. A single closed contact cannot prove fully open, movement, or obstruction. |
| Event delivery | Verify changes from the existing wall button, Genie remote, and authorized Home requests. Send event notifications on fresh measured changes to authorized subscribers. On reconnect, refresh current values rather than replaying notifications or commands. |
| Command handling | Open/Close are explicit requests; only valid values accepted. Already-at-target is an idempotent no-op. Busy, stale, unknown or unsafe requests do not queue a retry. Door remains disarmed if a reboot, link outage, IP change, loss of authenticated session or local override interrupts pending work. |
| Local network recovery | Pull cable, bounce the UniFi switch, interrupt DHCP, and force a changed address. Active sessions are invalidated and rediscovery binds to the new usable interface. Identity/accessory and characteristic IDs remain stable across recovery; no duplicate accessory or spurious motion. |
| Power and updates | For actual hardware, verify that a cold start, interrupted write, update rollback, and repeated PoE brownouts do not erase valid pairing or expose motion. Preserve schema and key storage across upgrades. A corrupted pairing store must fail closed, with deliberate physical recovery. |
| Unpair / reset | Reboot keeps pairing and label. Local unpair removes old controller credentials and reopens time-limited commissioning without changing the label. Factory reprovisioning deliberately rotates identity/credentials; old saved sessions and old label no longer work. |
| Long-running use | Run bench soak with repeated Apple Home reads/subscriptions and normal power/network events, measure recovery time and resource growth, and verify local controls work with controller dead or absent. |
| Production hardware | Make no closure/reliability/security claims until actual Genie, Waveshare, isolated relay, all local cancellation paths, safety system and warning devices pass independent review and testing. |

Only the pure reporting and command model has been unit-tested. Full HAP pairing, encrypted event delivery, ESP32-S3 startup behavior and recovery must still be verified on-device with Apple Home. For live testing use an isolated bench load until the physical gates in [SECURITY.md](SECURITY.md) pass.

Primary references: [Apple ADK characteristics](https://github.com/apple/HomeKitADK/blob/master/HAP/HAPCharacteristicTypes.h), [Apple ADK session and event APIs](https://github.com/apple/HomeKitADK/blob/master/HAP/HAP.h), [Apple ADK HAP/IP operation results](https://github.com/apple/HomeKitADK/blob/master/HAP/HAPIPAccessoryServer.c).
