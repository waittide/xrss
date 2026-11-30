#!/usr/bin/env python3
"""Enables android:usesCleartextTraffic="true" on Tauri's generated AndroidManifest.xml
so Android WebView can communicate with XRSS's embedded local loopback gateway (127.0.0.1).
"""

from __future__ import annotations

import pathlib
import xml.etree.ElementTree as ET

ANDROID_NS = "http://schemas.android.com/apk/res/android"
ET.register_namespace("android", ANDROID_NS)


def main() -> None:
    manifest = pathlib.Path("gen/android/app/src/main/AndroidManifest.xml")
    if not manifest.is_file():
        raise SystemExit(f"AndroidManifest.xml not found at {manifest}")

    tree = ET.parse(manifest)
    root = tree.getroot()
    app = root.find("application")
    if app is None:
        raise SystemExit("<application> element missing in AndroidManifest.xml")

    app.set(f"{{{ANDROID_NS}}}usesCleartextTraffic", "true")
    tree.write(manifest, encoding="utf-8", xml_declaration=True)
    print(f"Updated {manifest}: android:usesCleartextTraffic=true")


if __name__ == "__main__":
    main()
