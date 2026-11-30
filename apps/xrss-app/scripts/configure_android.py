#!/usr/bin/env python3
"""Enables android:usesCleartextTraffic="true" on Tauri's generated AndroidManifest.xml
without re-serializing XML namespaces (preserving xmlns:tools etc.).
"""

from __future__ import annotations

import pathlib
import re


def main() -> None:
    manifest = pathlib.Path("gen/android/app/src/main/AndroidManifest.xml")
    if not manifest.is_file():
        raise SystemExit(f"AndroidManifest.xml not found at {manifest}")

    content = manifest.read_text(encoding="utf-8")
    if "android:usesCleartextTraffic" in content:
        updated = re.sub(
            r'android:usesCleartextTraffic="[^"]*"',
            'android:usesCleartextTraffic="true"',
            content,
            count=1,
        )
    else:
        updated, count = re.subn(
            r"<application\b",
            '<application\n        android:usesCleartextTraffic="true"',
            content,
            count=1,
        )
        if count != 1:
            raise SystemExit(f"<application> element missing in {manifest}")

    manifest.write_text(updated, encoding="utf-8")
    print(f"Updated {manifest}: android:usesCleartextTraffic=true")


if __name__ == "__main__":
    main()
