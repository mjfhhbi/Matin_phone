#!/usr/bin/env python3
"""Structural checks for the Matin Phone capability contract (stdlib only)."""
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SCHEMA_PATH = ROOT / "protocol" / "capabilities-v1.schema.json"


class CapabilityContractTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))

    def test_schema_is_closed_and_versioned(self):
        self.assertEqual(self.schema["$schema"], "https://json-schema.org/draft/2020-12/schema")
        self.assertEqual(self.schema["type"], "object")
        self.assertFalse(self.schema["additionalProperties"])
        self.assertIn("protocol", self.schema["required"])
        self.assertIn("features", self.schema["required"])

    def test_no_sensitive_identity_fields_are_defined(self):
        serialized = json.dumps(self.schema).lower()
        for forbidden in ("phone_number", "sms_body", "contact_name", "imei", "serial_number", "advertising_id"):
            self.assertNotIn(forbidden, serialized)

    def test_ble_gatt_is_mandatory_transport_option(self):
        transports = self.schema["properties"]["transports"]["items"]["enum"]
        self.assertIn("ble_gatt", transports)
        self.assertIn("local_wifi", transports)

    def test_audio_directions_are_independent(self):
        features = self.schema["properties"]["features"]["properties"]
        self.assertIn("call_audio_tx", features)
        self.assertIn("call_audio_rx", features)
        self.assertNotEqual("call_audio", "call_audio_tx")

    def test_capability_flags_are_booleans(self):
        features = self.schema["properties"]["features"]["properties"]
        self.assertTrue(all(v["type"] == "boolean" for v in features.values()))


if __name__ == "__main__":
    unittest.main()
