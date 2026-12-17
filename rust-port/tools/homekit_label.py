#!/usr/bin/env python3
"""Create a private HomeKit IP garage-door setup label without network requests."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import re
import secrets
import sys

ALPHABET = "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"
GARAGE_DOOR = 4
IP_FLAG = 1 << 28
FORBIDDEN = {str(digit) * 8 for digit in range(10)} | {"12345678", "87654321"}
LABEL = "apple-home-setup.svg"
SECRET = "setup-private.json"


def valid_code(digits: str) -> bool:
    return re.fullmatch(r"[0-9]{8}", digits) is not None and digits not in FORBIDDEN


def generate_credentials() -> tuple[str, str]:
    while True:
        digits = f"{secrets.randbelow(100_000_000):08d}"
        if valid_code(digits):
            break
    while True:
        setup_id = "".join(secrets.choice(ALPHABET) for _ in range(4))
        if setup_id != "0000":
            return digits, setup_id


def format_code(digits: str) -> str:
    if not valid_code(digits):
        raise ValueError("Invalid HomeKit setup code")
    return f"{digits[:3]}-{digits[3:5]}-{digits[5:]}"


def setup_payload(digits: str, setup_id: str, category: int = GARAGE_DOOR) -> str:
    # HAPAccessorySetupGetSetupPayload: zero reserved/version/BLE/paired
    # fields, 8-bit accessory category, IP pairing, and 27-bit decimal code.
    format_code(digits)
    if re.fullmatch(r"[0-9A-Z]{4}", setup_id) is None or setup_id == "0000":
        raise ValueError("Invalid HomeKit setup ID")
    if not 1 <= category <= 255:
        raise ValueError("Invalid HomeKit accessory category")
    packed = (category << 31) | IP_FLAG | int(digits)
    encoded = []
    for _ in range(9):
        packed, remainder = divmod(packed, 36)
        encoded.append(ALPHABET[remainder])
    return "X-HM://" + "".join(reversed(encoded)) + setup_id


def render_svg(digits: str, setup_id: str) -> str:
    import qrcode
    from qrcode.constants import ERROR_CORRECT_M

    qr = qrcode.QRCode(error_correction=ERROR_CORRECT_M, border=4)
    qr.add_data(setup_payload(digits, setup_id))
    qr.make(fit=True)
    matrix = qr.get_matrix()
    edge = len(matrix)
    # Rectangular PVC/label stock or plain paper; 44 by 52 mm, vector output.
    # Four-module quiet zone comes from the QR matrix's border.
    width = edge + 4
    path = "".join(
        f"M{x + 2} {y + 6}h1v1h-1z"
        for y, row in enumerate(matrix)
        for x, dark in enumerate(row)
        if dark
    )
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="44mm" height="52mm" '
        f'viewBox="0 0 {width} {edge + 12}" role="img" aria-label="Apple Home setup label">\n'
        '<rect width="100%" height="100%" fill="white"/>\n'
        f'<text x="{width / 2}" y="5" text-anchor="middle" fill="black" '
        'font-family="sans-serif" font-size="3">Apple Home setup</text>\n'
        f'<path fill="black" shape-rendering="crispEdges" d="{path}"/>\n'
        f'<text x="{width / 2}" y="{edge + 9}" text-anchor="middle" fill="black" '
        f'font-family="monospace" font-size="3.1">{format_code(digits)}</text>\n'
        '</svg>\n'
    )


def write_new_private_file(path: Path, contents: str) -> None:
    descriptor = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    with os.fdopen(descriptor, "w", encoding="utf-8", newline="\n") as file:
        file.write(contents)


def generate(output: Path, *, include_private_json: bool) -> None:
    digits, setup_id = generate_credentials()
    svg = render_svg(digits, setup_id)
    # Refuse to overwrite/reuse a directory or silently replace a label.
    output.mkdir(mode=0o700)
    try:
        write_new_private_file(output / LABEL, svg)
        if include_private_json:
            record = {"schema_version": 1, "setup_code": format_code(digits), "setup_id": setup_id}
            write_new_private_file(output / SECRET, json.dumps(record, separators=(",", ":")) + "\n")
    except OSError:
        for name in (LABEL, SECRET):
            (output / name).unlink(missing_ok=True)
        output.rmdir()
        raise


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output_dir", type=Path, help="new directory under a private, unshared parent")
    parser.add_argument(
        "--include-private-json", action="store_true",
        help="also save the setup credentials for future firmware provisioning; never commit this file",
    )
    args = parser.parse_args(argv)
    try:
        generate(args.output_dir, include_private_json=args.include_private_json)
    except FileExistsError:
        print("Output directory exists; no existing files were replaced.", file=sys.stderr)
        return 1
    except ModuleNotFoundError:
        print("Install the pinned QR dependency; see the setup label guide.", file=sys.stderr)
        return 1
    except OSError:
        print("Could not write the setup files. Choose a new directory in a private, writable location.", file=sys.stderr)
        return 1
    print("Setup files created locally. Treat the printed label like a password.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
