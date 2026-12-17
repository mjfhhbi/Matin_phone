#!/usr/bin/env python3
"""Prepare the upstream iOS main app for a free, reduced Matin Phone build."""
from __future__ import annotations

import argparse
from pathlib import Path


def replace_block(text: str, start_marker: str, end_marker: str,
                  old: str, new: str, label: str) -> str:
    start = text.find(start_marker)
    if start < 0:
        raise RuntimeError(f"{label}: start marker not found")
    end = text.find(end_marker, start + len(start_marker))
    if end < 0:
        raise RuntimeError(f"{label}: end marker not found")
    block = text[start:end]
    if old in block:
        if block.count(old) != 1:
            raise RuntimeError(f"{label}: expected one original block, found {block.count(old)}")
        block = block.replace(old, new, 1)
    elif new not in block:
        raise RuntimeError(f"{label}: neither original nor prepared block found")
    return text[:start] + block + text[end:]


def replace_once(text: str, old: str, new: str, label: str) -> str:
    count = text.count(old)
    if count == 1:
        return text.replace(old, new, 1)
    if count == 0 and new in text:
        return text
    raise RuntimeError(f"{label}: expected one original match, found {count}")


def prepare(root: Path) -> None:
    project_path = root / "ezcall.xcodeproj" / "project.pbxproj"
    info_path = root / "ezcall" / "Info.plist"
    passcode_path = root / "ezcall" / "RelayPasscode.swift"
    entitlements_path = root / "MatinPhoneFree.entitlements"

    for path in (project_path, info_path, passcode_path):
        if not path.is_file():
            raise FileNotFoundError(path)

    project = project_path.read_text(encoding="utf-8")
    old_target = """            buildPhases = (
                AA0000000000000000000020 /* Sources */,
                AA0000000000000000000021 /* Frameworks */,
                AA0000000000000000000022 /* Resources */,
                FEA200000000000000000006 /* Embed Frameworks */,
                AA0000000000000000000080 /* Embed App Extensions */,
            );
            buildRules = ();
            dependencies = (AA0000000000000000000082 /* PBXTargetDependency */, AF110000000000000000000C /* PBXTargetDependency */,);
"""
    new_target = """            buildPhases = (
                AA0000000000000000000020 /* Sources */,
                AA0000000000000000000021 /* Frameworks */,
                AA0000000000000000000022 /* Resources */,
                FEA200000000000000000006 /* Embed Frameworks */,
            );
            buildRules = ();
            dependencies = ();
"""
    project = replace_block(
        project,
        "        AA0000000000000000000040 /* ezcall */ = {",
        "        AA0000000000000000000081 /* ezcallWidgets */ = {",
        old_target,
        new_target,
        "remove optional iOS app extensions from main target",
    )

    project = replace_block(
        project,
        "        AA0000000000000000000052 /* Debug */ = {",
        "        AA0000000000000000000053 /* Release */ = {",
        "                IPHONEOS_DEPLOYMENT_TARGET = 16.0;",
        "                IPHONEOS_DEPLOYMENT_TARGET = 15.0;",
        "set iOS main-app minimum to 15 in Debug",
    )
    project = replace_block(
        project,
        "        AA0000000000000000000052 /* Debug */ = {",
        "        AA0000000000000000000053 /* Release */ = {",
        "                EZCALL_CALLING_APP_ENTITLEMENTS = Ezcall.entitlements;",
        "                EZCALL_CALLING_APP_ENTITLEMENTS = MatinPhoneFree.entitlements;",
        "use unrestricted-free-sideload entitlements in Debug",
    )
    project = replace_block(
        project,
        "        AA0000000000000000000053 /* Release */ = {",
        "        AA0000000000000000000086 /* Debug */ = {",
        "                IPHONEOS_DEPLOYMENT_TARGET = 16.0;",
        "                IPHONEOS_DEPLOYMENT_TARGET = 15.0;",
        "set iOS main-app minimum to 15 in Release",
    )
    project = replace_block(
        project,
        "        AA0000000000000000000053 /* Release */ = {",
        "        AA0000000000000000000086 /* Debug */ = {",
        "                EZCALL_CALLING_APP_ENTITLEMENTS = EzcallDefaultCalling.entitlements;",
        "                EZCALL_CALLING_APP_ENTITLEMENTS = MatinPhoneFree.entitlements;",
        "use unrestricted-free-sideload entitlements in Release",
    )
    project_path.write_text(project, encoding="utf-8")

    info = info_path.read_text(encoding="utf-8")
    info = replace_once(
        info,
        "<key>CFBundleDisplayName</key>\n    <string>EasyCall</string>",
        "<key>CFBundleDisplayName</key>\n    <string>Matin Phone</string>",
        "set iOS display name",
    )
    info = replace_once(
        info,
        "<key>CFBundleName</key>\n    <string>EasyCall</string>",
        "<key>CFBundleName</key>\n    <string>Matin Phone</string>",
        "set iOS bundle name",
    )
    info = info.replace("        <string>voip</string>\n", "")
    info = info.replace("EasyCall CarPlay", "Matin Phone CarPlay")
    info = info.replace("EasyCall group", "Matin Phone")
    info_path.write_text(info, encoding="utf-8")

    passcodes = passcode_path.read_text(encoding="utf-8")
    old_file_block = """    private static var file: URL? {
        let bundle = Bundle.main
        let candidates = groupIdentifiers(bundleID: bundle.bundleIdentifier,
                                          configured: bundle.object(forInfoDictionaryKey: "EzcallWidgetGroup") as? String)
        return candidates.lazy.compactMap { FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: $0) }.first?
            .appendingPathComponent("recent-relay-passcodes.json")
    }
"""
    new_file_block = """    private static var file: URL? {
        let bundle = Bundle.main
        let candidates = groupIdentifiers(bundleID: bundle.bundleIdentifier,
                                          configured: bundle.object(forInfoDictionaryKey: "EzcallWidgetGroup") as? String)
        if let shared = candidates.lazy.compactMap({
            FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: $0)
        }).first {
            return shared.appendingPathComponent("recent-relay-passcodes.json")
        }
        let manager = FileManager.default
        guard let base = manager.urls(for: .applicationSupportDirectory, in: .userDomainMask).first else { return nil }
        let directory = base.appendingPathComponent("MatinPhone", isDirectory: true)
        try? manager.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory.appendingPathComponent("recent-relay-passcodes.json")
    }
"""
    passcodes = replace_once(passcodes, old_file_block, new_file_block,
                             "add app-container fallback for relay passcode cache")
    passcode_path.write_text(passcodes, encoding="utf-8")

    entitlements = """<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict/>
</plist>
"""
    entitlements_path.write_text(entitlements, encoding="utf-8")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True,
                        help="Path to vendor/EZcall/ios")
    args = parser.parse_args()
    prepare(args.root)
    print("Prepared Matin Phone iOS main app: iOS 15 target, no embedded extensions, free entitlements, local passcode storage.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
