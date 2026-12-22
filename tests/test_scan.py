import contextlib
import importlib.util
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
import zipfile

MOD = Path(__file__).resolve().parents[1] / "scanner" / "scan.py"
spec = importlib.util.spec_from_file_location("audit_scan", MOD)
scan = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = scan
spec.loader.exec_module(scan)

class AuditTests(unittest.TestCase):
    def test_benign_text(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "sample.js").write_text("const title = 'test';")
            r = scan.scan(p)
            self.assertEqual(r["scanned_source_files"], 1)
            self.assertFalse(r["findings"])

    def test_defender_indicator(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "sample.ps1").write_text("# documentation: ExclusionProcess")
            r = scan.scan(p)
            self.assertIn("AV-001", [x["rule"] for x in r["findings"]])
            self.assertEqual(r["high_indicator_groups"], 1)

    def test_secret_text_never_in_output(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            marker = "SYNTHETIC_TEST_VALUE_NOT_A_REAL_TOKEN"
            (p / "config.json").write_text('{"Authorization":"' + marker + '"}')
            r = scan.scan(p)
            self.assertNotIn(marker, json.dumps(r))
            self.assertIn("AUTH-001", [x["rule"] for x in r["findings"]])

    def test_line_numbers(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "sample.js").write_text("one\ntwo\n// Bearer reference\n")
            r = scan.scan(p)
            f = next(x for x in r["findings"] if x["rule"] == "AUTH-001")
            self.assertEqual(f["lines"], [3])

    def test_opaque_input_is_reported(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "login.spa").write_bytes(b"not a real archive")
            r = scan.scan(p)
            self.assertFalse(r["review_complete_for_supported_text"])
            self.assertEqual(r["coverage_issues"][0]["file"], "login.spa")

    def test_zip_is_not_extracted(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            z = p / "source.zip"
            with zipfile.ZipFile(z, "w") as archive:
                archive.writestr("a/main.js", "// Authorization")
                archive.writestr("../escape.ps1", "do not extract")
            r = scan.scan(z)
            self.assertEqual(r["scanned_source_files"], 1)
            self.assertFalse((p.parent / "escape.ps1").exists())
            self.assertTrue(any("unsafe archive" in i["reason"] for i in r["coverage_issues"]))

    def test_zip_duplicate(self):
        with tempfile.TemporaryDirectory() as td:
            z = Path(td) / "source.zip"
            with zipfile.ZipFile(z, "w") as archive:
                archive.writestr("a.js", "1")
                archive.writestr("A.js", "2")
            r = scan.scan(z)
            self.assertEqual(r["scanned_source_files"], 1)
            self.assertTrue(any("duplicate" in x["reason"] for x in r["coverage_issues"]))

    def test_source_size_limit(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "huge.js").write_bytes(b"x" * (scan.MAX_FILE_BYTES + 1))
            r = scan.scan(p)
            self.assertEqual(r["scanned_source_files"], 0)
            self.assertTrue(r["coverage_issues"])

    def test_utf16_source(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "source.ps1").write_bytes("# ExclusionPath".encode("utf-16"))
            self.assertTrue(scan.scan(p)["findings"])

    def test_symlink_not_followed(self):
        with tempfile.TemporaryDirectory() as td:
            p = Path(td)
            (p / "target.txt").write_text("Bearer reference")
            try:
                (p / "link.js").symlink_to(p / "target.txt")
            except OSError:
                self.skipTest("symlink creation unavailable")
            r = scan.scan(p)
            self.assertEqual(r["scanned_source_files"], 0)
            self.assertTrue(r["coverage_issues"])

if __name__ == "__main__":
    unittest.main()
