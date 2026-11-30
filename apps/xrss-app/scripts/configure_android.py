#!/usr/bin/env python3
"""Configures Tauri's generated Android project for XRSS:
1. Enables android:usesCleartextTraffic="true" for loopback/LAN servers.
2. Copies all 4 curated icon variants (cobalt, porcelain, obsidian, amber) into mipmap-xxxhdpi.
3. Replaces .MainActivity's LAUNCHER intent-filter with 4 <activity-alias> entries.
4. Patches MainActivity.kt to apply the persisted `<filesDir>/app_icon` variant on `onStop()`.
"""

from __future__ import annotations

import pathlib
import re
import shutil
import xml.etree.ElementTree as ET

ANDROID_NS = "http://schemas.android.com/apk/res/android"
TOOLS_NS = "http://schemas.android.com/tools"
ET.register_namespace("android", ANDROID_NS)
ET.register_namespace("tools", TOOLS_NS)

VARIANTS = [
    ("cobalt", ".LauncherCobalt", True),
    ("porcelain", ".LauncherPorcelain", False),
    ("obsidian", ".LauncherObsidian", False),
    ("amber", ".LauncherAmber", False),
]


def attr_key(name: str) -> str:
    return f"{{{ANDROID_NS}}}{name}"


def copy_icon_variants(main_dir: pathlib.Path, icons_dir: pathlib.Path) -> None:
    mipmap_mdpi = main_dir / "res" / "mipmap-mdpi"
    mipmap_xxxhdpi = main_dir / "res" / "mipmap-xxxhdpi"
    mipmap_mdpi.mkdir(parents=True, exist_ok=True)
    mipmap_xxxhdpi.mkdir(parents=True, exist_ok=True)

    for variant, _, _ in VARIANTS:
        src = icons_dir / "variants" / f"{variant}-128.png"
        if not src.is_file():
            raise FileNotFoundError(f"Missing icon variant PNG: {src}")
        for target_dir in (mipmap_mdpi, mipmap_xxxhdpi):
            shutil.copyfile(src, target_dir / f"ic_launcher_{variant}.png")
            shutil.copyfile(src, target_dir / f"ic_launcher_{variant}_round.png")


def is_launcher_intent_filter(elem: ET.Element) -> bool:
    if elem.tag != "intent-filter":
        return False
    categories = {
        c.attrib.get(attr_key("name"), "") for c in elem.findall("category")
    }
    return (
        "android.intent.category.LAUNCHER" in categories
        or "android.intent.category.LEANBACK_LAUNCHER" in categories
    )


def patch_android_manifest(manifest: pathlib.Path) -> None:
    tree = ET.parse(manifest)
    root = tree.getroot()
    app = root.find("application")
    if app is None:
        raise SystemExit(f"<application> element missing in {manifest}")

    app.set(attr_key("usesCleartextTraffic"), "true")
    app.set(attr_key("icon"), "@mipmap/ic_launcher_cobalt")
    app.set(attr_key("roundIcon"), "@mipmap/ic_launcher_cobalt_round")

    main_activity = None
    main_idx = 0
    for idx, child in enumerate(list(app)):
        if child.tag == "activity" and child.attrib.get(attr_key("name"), "").endswith(
            "MainActivity"
        ):
            main_activity = child
            main_idx = idx
            break

    if main_activity is not None:
        main_target = main_activity.attrib[attr_key("name")]
        label_attr = main_activity.attrib.get(attr_key("label"), "@string/app_name")
        main_activity.set(attr_key("exported"), "true")

        for child in list(main_activity):
            if is_launcher_intent_filter(child):
                main_activity.remove(child)

        alias_names = {suffix for _, suffix, _ in VARIANTS}
        for existing in list(app):
            if (
                existing.tag == "activity-alias"
                and existing.attrib.get(attr_key("name")) in alias_names
            ):
                app.remove(existing)

        insert_pos = main_idx + 1
        for offset, (variant, alias_suffix, default_enabled) in enumerate(VARIANTS):
            alias_el = ET.Element(
                "activity-alias",
                {
                    attr_key("name"): alias_suffix,
                    attr_key("targetActivity"): main_target,
                    attr_key("exported"): "true",
                    attr_key("enabled"): "true" if default_enabled else "false",
                    attr_key("label"): label_attr,
                    attr_key("icon"): f"@mipmap/ic_launcher_{variant}",
                    attr_key("roundIcon"): f"@mipmap/ic_launcher_{variant}_round",
                },
            )
            intent_filter = ET.SubElement(alias_el, "intent-filter")
            ET.SubElement(
                intent_filter,
                "action",
                {attr_key("name"): "android.intent.action.MAIN"},
            )
            ET.SubElement(
                intent_filter,
                "category",
                {attr_key("name"): "android.intent.category.LAUNCHER"},
            )
            app.insert(insert_pos + offset, alias_el)

    ET.indent(tree, space="    ")
    tree.write(manifest, encoding="utf-8", xml_declaration=True)
    print(f"Updated {manifest}: usesCleartextTraffic=true + 4 launcher aliases")


def patch_main_activity(main_dir: pathlib.Path) -> None:
    candidates = list(main_dir.glob("**/MainActivity.kt"))
    if not candidates:
        raise FileNotFoundError(f"Could not find MainActivity.kt under {main_dir}")
    kt_path = candidates[0]
    existing = kt_path.read_text(encoding="utf-8")
    m = re.search(r"^\s*package\s+([\w.]+)", existing, re.MULTILINE)
    pkg_name = m.group(1) if m else "app.xrss.client"

    kotlin_src = f"""package {pkg_name}

import android.content.ComponentName
import android.content.pm.PackageManager
import android.os.Bundle
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import java.io.File

class MainActivity : TauriActivity() {{
    private var activeWebView: WebView? = null
    private val webBackCallback = object : OnBackPressedCallback(false) {{
        override fun handleOnBackPressed() {{
            val wv = activeWebView
            if (wv != null && wv.canGoBack()) {{
                wv.goBack()
            }} else {{
                isEnabled = false
                onBackPressedDispatcher.onBackPressed()
            }}
        }}
    }}

    override fun onCreate(savedInstanceState: Bundle?) {{
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this, webBackCallback)
    }}

    override fun onWebViewCreate(webView: WebView) {{
        super.onWebViewCreate(webView)
        activeWebView = webView
        webBackCallback.isEnabled = webView.canGoBack()
    }}

    override fun onWebViewHistoryChanged(webView: WebView) {{
        super.onWebViewHistoryChanged(webView)
        activeWebView = webView
        webBackCallback.isEnabled = webView.canGoBack()
    }}

    override fun onStop() {{
        super.onStop()
        syncLauncherIconFromDisk()
    }}

    private fun syncLauncherIconFromDisk() {{
        val desired = try {{
            val f = File(filesDir, "app_icon")
            if (f.isFile) f.readText().trim().lowercase() else "cobalt"
        }} catch (_: Throwable) {{
            "cobalt"
        }}
        val targetId = if (ALIAS_SPECS.any {{ it.first == desired }}) desired else "cobalt"
        val pm = packageManager
        for ((id, suffix) in ALIAS_SPECS) {{
            val component = ComponentName(packageName, packageName + suffix)
            val newState = if (id == targetId) {{
                PackageManager.COMPONENT_ENABLED_STATE_ENABLED
            }} else {{
                PackageManager.COMPONENT_ENABLED_STATE_DISABLED
            }}
            try {{
                if (pm.getComponentEnabledSetting(component) != newState) {{
                    pm.setComponentEnabledSetting(
                        component,
                        newState,
                        PackageManager.DONT_KILL_APP,
                    )
                }}
            }} catch (_: Throwable) {{
                // ignore launcher toggle failure
            }}
        }}
    }}

    companion object {{
        private val ALIAS_SPECS = listOf(
            "cobalt" to ".LauncherCobalt",
            "porcelain" to ".LauncherPorcelain",
            "obsidian" to ".LauncherObsidian",
            "amber" to ".LauncherAmber",
        )
    }}
}}
"""
    kt_path.write_text(kotlin_src, encoding="utf-8")
    print(f"Patched {kt_path} with runtime launcher icon switching")


def main() -> None:
    main_dir = pathlib.Path("gen/android/app/src/main")
    manifest = main_dir / "AndroidManifest.xml"
    if not manifest.is_file():
        raise SystemExit(f"AndroidManifest.xml not found at {manifest}")

    copy_icon_variants(main_dir, pathlib.Path("icons"))
    patch_android_manifest(manifest)
    patch_main_activity(main_dir)


if __name__ == "__main__":
    main()
