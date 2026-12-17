#!/usr/bin/env python3
"""Static readiness gate for Matin Phone's strict-offline fork.

This conservative scanner detects known upstream internet-only code paths.
A clean report is necessary, not sufficient: packet-capture and on-device
tests are still required.
"""
from __future__ import annotations

import argparse
import json
import re
from pathlib import Path

RULES = (
    ("android_voip_push", "android/app/src/main/java/app/ezcall/android/VoipPush.kt",
     (r"ezcall-push\\.chbkn\\.dev", r"v1/ring")),
    ("android_internet_signaling", "android/shared/src/main/java/app/ezcall/android/InternetRoutes.kt",
     (r"signal\\.nian\\.trade", r"connect\\.nian\\.trade", r"connect-backup\\.nian\\.trade", r"turn\\.nian\\.trade")),
    ("android_internet_link", "android/shared/src/main/java/app/ezcall/android/InternetLink.kt",
     (r"WebSocket", r"wss?://", r"InternetRoutes\\.hosts")),
    ("android_relay_attestation", "android/shared/src/main/java/app/ezcall/android/RelayProof.kt",
     (r"signal\\.nian\\.trade", r"/v2/(challenge|proof)")),
    ("android_remote_diagnostics", "android/shared/src/main/java/app/ezcall/android/ConnectionCheck.kt",
     (r"ezcall-push\\.chbkn\\.dev", r"uploadDiagnosticReport")),
    ("ios_internet_link", "ios/ezcall/InternetLink.swift",
     (r"URLSessionWebSocketTask", r"signal\\.nian\\.trade", r"connect-backup\\.nian\\.trade")),
    ("ios_remote_push", "ios/ezcall/RelayController.swift",
     (r"postPushRoute", r"syncPushRoutes", r"ezcall-push\\.chbkn\\.dev")),
    ("ios_voip_background_mode", "ios/ezcall/Info.plist",
     (r"<string>voip</string>",)),
    ("ios_apns_entitlement", "ios/Ezcall.entitlements",
     (r"aps-environment",)),
    ("ios_app_attest_entitlement", "ios/Ezcall.entitlements",
     (r"com\\.apple\\.developer\\.devicecheck\\.appattest-environment",)),
)


def scan(source_root: Path) -> list[dict]:
    findings: list[dict] = []
    for rule_id, relative, patterns in RULES:
        path = source_root / relative
        if not path.is_file():
            findings.append({
                "rule": rule_id,
                "file": relative,
                "line": None,
                "pattern": None,
                "kind": "required_source_missing",
            })
            continue
        lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
        for pattern in patterns:
            regex = re.compile(pattern, re.IGNORECASE)
            for number, line in enumerate(lines, start=1):
                if regex.search(line):
                    findings.append({
                        "rule": rule_id,
                        "file": relative,
                        "line": number,
                        "pattern": pattern,
                        "kind": "known_remote_path",
                    })
    return findings


def main() -> int:
    project_root = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=project_root / "vendor" / "EZcall",
                        help="Path to the checked-out upstream source tree")
    parser.add_argument("--strict", action="store_true",
                        help="Exit non-zero if any known remote path remains")
    parser.add_argument("--output", type=Path,
                        help="Also write the JSON report to this path")
    args = parser.parse_args()

    findings = scan(args.root)
    report = {
        "schema_version": 1,
        "source_root": str(args.root),
        "strict_offline_candidate": not findings,
        "finding_count": len(findings),
        "findings": findings,
        "note": "Static scan only. A clean report does not replace packet-capture and device tests.",
    }
    rendered = json.dumps(report, indent=2, sort_keys=True)
    print(rendered)
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered + "\\n", encoding="utf-8")
    return 1 if args.strict and findings else 0


if __name__ == "__main__":
    raise SystemExit(main())
