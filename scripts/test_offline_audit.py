#!/usr/bin/env python3
"""Unit tests for the offline source scanner."""
import importlib.util
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("audit_offline", HERE / "audit_offline.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class OfflineAuditTests(unittest.TestCase):
    def make_tree(self, root: Path) -> None:
        for _, relative, _ in MODULE.RULES:
            path = root / relative
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("", encoding="utf-8")

    def test_known_push_endpoint_is_detected(self) -> None:
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            self.make_tree(root)
            target = root / MODULE.RULES[0][1]
            target.write_text(
                'URL("https://ezcall-push.chbkn.dev/v1/ring")\\n',
                encoding="utf-8",
            )
            findings = MODULE.scan(root)
            self.assertTrue(any(x["rule"] == "android_voip_push" for x in findings))

    def test_missing_required_source_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as temp:
            findings = MODULE.scan(Path(temp))
            self.assertEqual(len(findings), len(MODULE.RULES))
            self.assertTrue(all(x["kind"] == "required_source_missing" for x in findings))

    def test_local_only_text_does_not_match_remote_rules(self) -> None:
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            self.make_tree(root)
            local = root / MODULE.RULES[0][1]
            local.write_text(
                'val peer = "192.168.1.8"\\nval loopback = "127.0.0.1"\\n',
                encoding="utf-8",
            )
            self.assertEqual(MODULE.scan(root), [])


if __name__ == "__main__":
    unittest.main()
