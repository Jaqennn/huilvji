#!/usr/bin/env python3
"""Extract a version section from a Chinese CHANGELOG.md and render GitHub Release notes.

Designed as a reusable, zero-dependency Python 3 script for any open-source project.
Copy into your repository (e.g. `tools/extract_changelog.py`) and invoke from CI.
"""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path


def extract_section(changelog_text: str, version: str) -> str:
    """Return the markdown body under `## <version>` (without the heading line)."""
    escaped = re.escape(version)
    header_re = re.compile(
        rf"^##\s+(?:\[?v?{escaped}\]?)(?:\s|$|—|-|\()",
        re.IGNORECASE,
    )
    lines = changelog_text.splitlines()
    start_idx = None
    for idx, line in enumerate(lines):
        if header_re.match(line.strip()):
            start_idx = idx + 1
            break
    if start_idx is None:
        raise ValueError(f'Section "## {version}" not found in CHANGELOG.md')

    end_idx = len(lines)
    for idx in range(start_idx, len(lines)):
        if re.match(r"^##\s+", lines[idx]):
            end_idx = idx
            break

    body = "\n".join(lines[start_idx:end_idx]).strip()
    if not body:
        raise ValueError(f'Section "## {version}" in CHANGELOG.md is empty')
    return body


def render_release_notes(
    changelog_text: str,
    version: str,
    *,
    app_name: str = "",
    repo: str = "",
    asset: str = "",
    tag_prefix: str = "v",
    version_code: str = "",
    upgrade_note: str = "",
    sha256: str = "",
) -> str:
    section = extract_section(changelog_text, version)
    parts: list[str] = []

    title = f"# {app_name} {version}".strip() if app_name else f"# {tag_prefix}{version}"
    parts.append(title)

    if repo and asset:
        tag = f"{tag_prefix}{version}"
        parts.append(
            f"**[下载 {asset}](https://github.com/{repo}/releases/download/{tag}/{asset})**"
        )

    meta_bits: list[str] = []
    if version_code:
        meta_bits.append(f"内部版本号 {version_code}")
    if upgrade_note:
        meta_bits.append(upgrade_note)
    if meta_bits:
        parts.append("，".join(meta_bits))

    parts.append(section)

    if sha256:
        label = f"SHA-256（{asset}）" if asset else "SHA-256"
        parts.append(f"{label}：`{sha256.strip()}`")

    return "\n\n".join(parts) + "\n"


def _self_test() -> None:
    sample = (
        "# 更新日志\n\n"
        "<!-- 模板注释：\n"
        "## x.y.z\n"
        "- **问题现象**：占位\n"
        "-->\n\n"
        "## 1.2.0\n\n"
        "### 1. 修复高并发导出卡死\n\n"
        "- **问题现象**：批量导出超过 500 条记录时界面无响应。\n"
        "- **涉及环境与版本**：Windows 11 x64，v1.1.0。\n"
        "- **解决方式**：将导出任务移至后台工作线程并增加进度取消机制。\n\n"
        "## 1.1.0\n\n"
        "- 旧版本说明\n"
    )
    extracted = extract_section(sample, "1.2.0")
    assert "批量导出超过 500 条记录" in extracted
    assert "旧版本说明" not in extracted
    assert "模板注释" not in extracted

    rendered = render_release_notes(
        sample,
        "1.2.0",
        app_name="MyTool",
        repo="owner/MyTool",
        asset="MyTool.zip",
        version_code="12",
        upgrade_note="可直接覆盖旧版，保留配置。",
        sha256="abcdef0123456789",
    )
    assert "# MyTool 1.2.0" in rendered
    assert "https://github.com/owner/MyTool/releases/download/v1.2.0/MyTool.zip" in rendered
    assert "内部版本号 12，可直接覆盖旧版，保留配置。" in rendered
    assert "SHA-256（MyTool.zip）：`abcdef0123456789`" in rendered

    try:
        extract_section(sample, "9.9.9")
    except ValueError:
        pass
    else:
        raise AssertionError("Expected ValueError for missing version")

    try:
        extract_section("## 2.0.0\n\n## 1.0.0\n- ok\n", "2.0.0")
    except ValueError:
        pass
    else:
        raise AssertionError("Expected ValueError for empty version section")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("changelog", nargs="?", default="CHANGELOG.md", help="Path to CHANGELOG.md")
    parser.add_argument("version", nargs="?", help="Version string matching `## <version>`")
    parser.add_argument("--app-name", default="", help="Display name used in heading (e.g. '轻投')")
    parser.add_argument("--repo", default="", help="GitHub owner/repo for direct asset download link")
    parser.add_argument("--asset", default="", help="Primary release asset filename (e.g. 'App.zip')")
    parser.add_argument("--tag-prefix", default="v", help="Git tag prefix (default: 'v')")
    parser.add_argument("--version-code", default="", help="Optional numeric build/version code")
    parser.add_argument("--upgrade-note", default="", help="Optional one-line compatibility/upgrade note")
    parser.add_argument("--sha256", default="", help="Optional SHA-256 checksum to append")
    parser.add_argument("--sha256-file", default="", help="Optional file containing the SHA-256 checksum")
    parser.add_argument("--output", "-o", help="Write rendered release notes to file instead of stdout")
    parser.add_argument("--self-test", action="store_true", help="Run built-in unit checks")
    args = parser.parse_args()

    if args.self_test:
        _self_test()
        print("extract_changelog.py self-test OK")
        return 0

    if not args.version:
        parser.error("version is required unless --self-test is given")

    sha256 = args.sha256
    if not sha256 and args.sha256_file:
        sha256 = Path(args.sha256_file).read_text(encoding="utf-8").strip().split()[0]

    text = Path(args.changelog).read_text(encoding="utf-8")
    try:
        rendered = render_release_notes(
            text,
            args.version,
            app_name=args.app_name,
            repo=args.repo,
            asset=args.asset,
            tag_prefix=args.tag_prefix,
            version_code=args.version_code,
            upgrade_note=args.upgrade_note,
            sha256=sha256,
        )
    except ValueError as exc:
        print(f"::error::{exc}", file=sys.stderr)
        return 1

    if args.output:
        Path(args.output).write_text(rendered, encoding="utf-8")
    else:
        sys.stdout.write(rendered)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
