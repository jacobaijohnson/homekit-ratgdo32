# Private Apple Home setup sticker

**Not a firmware installer.** This tool generates a valid HomeKit-format QR and manual PIN locally. The current Ethernet bench firmware cannot use the credential yet. Generate your real label only when the matching firmware provisioning steps are implemented and verified. A new run creates a different code; it does not update or re-pair the board.

1. On a trusted computer, use Python 3.10+ and a terminal in the repo. Create a virtual environment (`python3 -m venv .label-venv` on macOS/Linux, or `py -3 -m venv .label-venv` on Windows).
2. macOS/Linux: run `.label-venv/bin/python -m pip install --no-deps --only-binary=:all: --require-hashes -r tools/requirements-label.txt` and `.label-venv/bin/python tools/homekit_label.py "$HOME/garage-homekit-private"`.
3. Windows PowerShell: run `& .\.label-venv\Scripts\python.exe -m pip install --no-deps --only-binary=:all: --require-hashes -r tools/requirements-label.txt` and `& .\.label-venv\Scripts\python.exe tools/homekit_label.py (Join-Path $env:USERPROFILE 'garage-homekit-private')`.
4. The output directory must not exist. Choose a private, unsynced home directory (on Windows, use a folder with a user-only inherited ACL). Add `--include-private-json` only when the device provisioning procedure explicitly needs the matching private `setup-private.json` credentials. The label includes the eight-digit PIN so both files must be treated as passwords. No PIN or QR payload is printed to the console.
5. Open `apple-home-setup.svg` locally and print at actual size from a trusted printer or on matte adhesive stock. Don't trim the white border around the QR. Put the label inside the controller enclosure or somewhere not visible to visitors. Do not send the label to an online QR generator, publish it, or save it to Git/cloud sync. Keep the factory access method working.
6. Once the device has matching provisioned credentials, use **Home → Add Accessory** on the same LAN; scan or enter the printed PIN. This has not been tested on an iPhone or hardware yet.

The generator uses the OS random source, rejects Apple's invalid PIN patterns, and follows the [Apple ADK packing](https://github.com/apple/HomeKitADK/blob/master/HAP/HAPAccessorySetup.c) and [HomeSpan QR format](https://github.com/HomeSpan/HomeSpan/blob/master/docs/QRCodes.md). It creates no Apple authorization, keys, or certification. The short pairing PIN is not a replacement for encrypted sessions, persistent pairing limits, physical commissioning protection or the firmware's key storage.

Tests: `python -m unittest discover -s tools -p 'test_homekit_label.py'` using the same virtual environment.
