#!/usr/bin/env python3
"""Configures Tauri's generated iOS project for XRSS:
1. Enables NSAppTransportSecurity.NSAllowsLocalNetworking for the loopback gateway.
2. Copies alternate app icon PNGs (porcelain, obsidian, amber) into the iOS app bundle resources.
3. Declares CFBundleIcons / CFBundleIcons~ipad CFBundleAlternateIcons in Info.plist.
4. Ensures project.yml includes the alternate icon resource folder and regenerates the Xcode project.
"""

from __future__ import annotations

import pathlib
import plistlib
import shutil
import subprocess

ALTERNATE_VARIANTS = [
    ("porcelain", "AppIconPorcelain"),
    ("obsidian", "AppIconObsidian"),
    ("amber", "AppIconAmber"),
]


def copy_alternate_icons(apple_dir: pathlib.Path, icons_dir: pathlib.Path) -> pathlib.Path:
    src_dir = icons_dir / "variants" / "ios"
    dst_dir = apple_dir / "AlternateIcons"
    dst_dir.mkdir(parents=True, exist_ok=True)

    for _, base_name in ALTERNATE_VARIANTS:
        for suffix in ("@2x", "@3x"):
            filename = f"{base_name}{suffix}.png"
            src = src_dir / filename
            if not src.is_file():
                raise FileNotFoundError(f"Missing iOS alternate icon PNG: {src}")
            shutil.copyfile(src, dst_dir / filename)
    return dst_dir


def patch_info_plist(plist_path: pathlib.Path) -> None:
    with plist_path.open("rb") as f:
        plist = plistlib.load(f)

    ats = plist.get("NSAppTransportSecurity")
    if not isinstance(ats, dict):
        ats = {}
    ats["NSAllowsLocalNetworking"] = True
    plist["NSAppTransportSecurity"] = ats

    alt_dict = {
        variant: {
            "CFBundleIconFiles": [base_name],
            "UIPrerenderedIcon": False,
        }
        for variant, base_name in ALTERNATE_VARIANTS
    }

    for icons_key in ("CFBundleIcons", "CFBundleIcons~ipad"):
        icons_section = plist.get(icons_key)
        if not isinstance(icons_section, dict):
            icons_section = {}
        icons_section["CFBundleAlternateIcons"] = alt_dict
        plist[icons_key] = icons_section

    with plist_path.open("wb") as f:
        plistlib.dump(plist, f, sort_keys=False)
    print(f"Updated {plist_path}: NSAllowsLocalNetworking=true + 3 CFBundleAlternateIcons")


def patch_project_yml(project_yml: pathlib.Path) -> None:
    text = project_yml.read_text(encoding="utf-8")
    if "AlternateIcons" in text:
        return

    # Tauri's generated project.yml contains a `sources:` list under the iOS target
    # with entries such as `- path: Assets.xcassets`. Insert our AlternateIcons resource
    # directory alongside Assets.xcassets so every PNG is copied flat into the app bundle root.
    lines = text.splitlines(keepends=True)
    out: list[str] = []
    inserted = False
    for line in lines:
        out.append(line)
        if not inserted and "Assets.xcassets" in line:
            indent = line[: len(line) - len(line.lstrip(" "))]
            out.append(f"{indent}- path: AlternateIcons\n")
            out.append(f"{indent}  buildPhase: resources\n")
            out.append(f"{indent}  type: group\n")
            inserted = True

    if not inserted:
        raise SystemExit(f"Could not find Assets.xcassets entry in {project_yml}")

    project_yml.write_text("".join(out), encoding="utf-8")
    print(f"Updated {project_yml}: added AlternateIcons resource group")


def regenerate_xcodeproj(apple_dir: pathlib.Path) -> None:
    if shutil.which("xcodegen") is None:
        print("xcodegen not found on PATH; skipping Xcode project regeneration")
        return
    subprocess.run(["xcodegen", "generate"], cwd=apple_dir, check=True)
    print("Regenerated Xcode project via xcodegen")


def main() -> None:
    apple_dir = pathlib.Path("gen/apple")
    if not apple_dir.is_dir():
        raise SystemExit(f"iOS project directory not found at {apple_dir}")

    copy_alternate_icons(apple_dir, pathlib.Path("icons"))

    plists = sorted(apple_dir.glob("*/Info.plist"))
    if not plists:
        raise SystemExit(f"No Info.plist found under {apple_dir}")
    for plist_path in plists:
        patch_info_plist(plist_path)

    project_yml = apple_dir / "project.yml"
    if project_yml.is_file():
        patch_project_yml(project_yml)
        regenerate_xcodeproj(apple_dir)


if __name__ == "__main__":
    main()
