import contextlib
import io
import json
import os
from pathlib import Path
import stat
import tempfile
import unittest
from unittest.mock import patch
from xml.etree import ElementTree

import homekit_label as m


class PayloadTests(unittest.TestCase):
    def test_public_homespan_lightbulb_vector(self):
        # Public demonstration fixture, never an installed credential.
        # https://github.com/HomeSpan/HomeSpan/issues/786
        self.assertEqual(m.setup_payload("32154876", "HSPN", 5), "X-HM://0052JQTX8HSPN")

    def test_garage_vector_and_fields(self):
        value = m.setup_payload("32154876", "AB12")
        self.assertEqual(value, "X-HM://004316SXOAB12")
        packed = int(value[7:16], 36)
        self.assertEqual((packed >> 31) & 255, 4)
        self.assertEqual((packed >> 27) & 15, 2)
        self.assertEqual(packed & ((1 << 27) - 1), 32154876)
        self.assertEqual(value[16:], "AB12")

    def test_leading_zero_and_bad_input(self):
        self.assertEqual(m.format_code("03215487"), "032-15-487")
        for bad in ("00000000", "11111111", "12345678", "87654321", "321-54-876", "３２１５４８７６"):
            with self.assertRaises(ValueError):
                m.setup_payload(bad, "AB12")
        for bad in ("0000", "ab12", "A12", "A-12", "AB123"):
            with self.assertRaises(ValueError):
                m.setup_payload("32154876", bad)


class OutputTests(unittest.TestCase):
    def test_emits_valid_svg_without_console_secrets_or_overwriting(self):
        with tempfile.TemporaryDirectory() as scratch, patch.object(
            m, "generate_credentials", return_value=("03215487", "AB12")
        ):
            output = Path(scratch) / "private"
            stdout, stderr = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
                self.assertEqual(m.main([str(output)]), 0)
                self.assertEqual(m.main([str(output), "--include-private-json"]), 1)
            self.assertNotIn("032", stdout.getvalue() + stderr.getvalue())
            self.assertNotIn("AB12", stdout.getvalue() + stderr.getvalue())
            self.assertEqual(sorted(p.name for p in output.iterdir()), [m.LABEL])
            svg = ElementTree.parse(output / m.LABEL).getroot()
            self.assertEqual(svg.tag, "{http://www.w3.org/2000/svg}svg")
            self.assertIn("032-15-487", "".join(svg.itertext()))
            self.assertNotIn("X-HM", (output / m.LABEL).read_text())
            if os.name == "posix":
                self.assertEqual(stat.S_IMODE(output.stat().st_mode), 0o700)
                self.assertEqual(stat.S_IMODE((output / m.LABEL).stat().st_mode), 0o600)

    def test_private_json_is_matching_and_opt_in(self):
        with tempfile.TemporaryDirectory() as scratch, patch.object(
            m, "generate_credentials", return_value=("03215487", "AB12")
        ):
            output = Path(scratch) / "private"
            m.generate(output, include_private_json=True)
            secret = output / m.SECRET
            record = json.loads(secret.read_text())
            self.assertEqual(record, {"schema_version": 1, "setup_code": "032-15-487", "setup_id": "AB12"})
            if os.name == "posix":
                self.assertEqual(stat.S_IMODE(secret.stat().st_mode), 0o600)


if __name__ == "__main__":
    unittest.main()
