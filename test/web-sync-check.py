# SPDX-License-Identifier: MIT OR Apache-2.0
"""Kiểm đồng bộ hai đường phục vụ web tĩnh (đợt rà soát VD-511/web):

Đường động (server ViScript render từ content/<lang>/guide/*.md) và đường
tĩnh (dist chép nguyên HTML) phải là một nội dung. Kiểm:
- dãy heading trong <main> của HTML tĩnh khớp heading của .md nguồn
  (tour/getting-started/common-errors × 5 ngữ, chuẩn hoá backtick/thẻ);
- không còn mảnh danh sách vỡ `</li></ul><p>…</p><ul><li>` trong HTML tĩnh
  và không còn bullet .md bị ngắt bởi dòng trống ở common-errors;
- bộ ba meta description (name/og/twitter) trên tour + getting-started
  phải trùng nhau trong cùng trang;
- tập id bài học ở tour.md == examples.json == examples-i18n.json.

Thuần python, không cần binary nên nằm trong `vis-dev check`.
"""

from __future__ import annotations

import html as html_lib
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
STATIC = REPO / "web/server/static"
LANGS = ("vi", "en", "ja", "zh", "ko")
SLUGS = ("tour", "getting-started", "common-errors")

# Dấu hiệu mảnh vỡ: <ul> đúng một <li> rồi </ul>, đoạn <p> tiếp nối, rồi lại
# <ul><li> mới. Token "tự cản" (tempering) để không bắt nhầm danh sách hoàn
# chỉnh nhiều <li> đứng trước một đoạn văn bình thường.
FRAG_RE = re.compile(
    r"<ul><li>(?:(?!</li>).)*</li></ul>\s*<p>(?:(?!</p>).)*</p>\s*<ul><li>", re.S)
HEAD_MD = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
HEAD_HTML = re.compile(r"<h([1-6])[^>]*>(.*?)</h\1>", re.S)
TAG_RE = re.compile(r"<[^>]+>")


def norm(s: str) -> str:
    s = TAG_RE.sub("", s)
    s = html_lib.unescape(s).replace("`", "")
    return re.sub(r"\s+", " ", s).strip()


def md_headings(path: Path) -> list[str]:
    out = []
    in_fence = False
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        m = HEAD_MD.match(line)
        if m:
            out.append(norm(m.group(2)))
    return out


def html_headings(path: Path) -> list[str]:
    t = path.read_text(encoding="utf-8")
    m = re.search(r"<main.*?</main>", t, re.S)
    body = m.group(0) if m else t
    return [norm(x) for _lvl, x in HEAD_HTML.findall(body)]


def meta_triple(path: Path) -> list[str]:
    t = path.read_text(encoding="utf-8")
    pats = [r'<meta name="description" content="([^"]*)"',
            r'<meta property="og:description" content="([^"]*)"',
            r'<meta name="twitter:description" content="([^"]*)"']
    vals = []
    for pat in pats:
        m = re.search(pat, t)
        vals.append(m.group(1) if m else None)
    return vals


def broken_bullets_md(path: Path) -> int:
    lines = path.read_text(encoding="utf-8").split("\n")
    n = 0
    i = 0
    while i < len(lines):
        if (lines[i].startswith("- ") and i + 2 < len(lines) and lines[i + 1] == ""
                and lines[i + 2].strip()
                and not lines[i + 2].startswith(("- ", "##", "---", "```", ">"))):
            n += 1
            i += 3
        else:
            i += 1
    return n


def main() -> int:
    problems: list[str] = []

    def html_path(lang: str, slug: str) -> Path:
        base = STATIC if lang == "vi" else STATIC / lang
        return base / "guide" / f"{slug}.html"

    for lang in LANGS:
        for slug in SLUGS:
            md = STATIC / "content" / lang / "guide" / f"{slug}.md"
            hp = html_path(lang, slug)
            if not md.is_file() or not hp.is_file():
                problems.append(f"{lang}/{slug}: thiếu .md hoặc .html tĩnh")
                continue
            mh, hh = md_headings(md), html_headings(hp)
            if mh != hh:
                detail = ""
                for i, (a, b) in enumerate(zip(mh, hh)):
                    if a != b:
                        detail = f"vị trí {i}: md={a[:60]!r} html={b[:60]!r}"
                        break
                if not detail:
                    detail = f"số heading md={len(mh)} html={len(hh)}"
                problems.append(f"{lang}/{slug}: heading lệch — {detail}")
            frags = len(FRAG_RE.findall(hp.read_text(encoding="utf-8")))
            if frags:
                problems.append(f"{lang}/{slug}: {frags} mảnh danh sách vỡ trong HTML tĩnh")

    for lang in LANGS:
        md = STATIC / "content" / lang / "guide" / "common-errors.md"
        n = broken_bullets_md(md)
        if n:
            problems.append(f"{lang}/common-errors.md: {n} bullet bị ngắt bởi dòng trống")

    for lang in LANGS:
        for slug in ("tour", "getting-started"):
            vals = meta_triple(html_path(lang, slug))
            if any(v is None for v in vals):
                problems.append(f"{lang}/{slug}: thiếu thẻ meta description (og/twitter)")
            elif len(set(vals)) != 1:
                problems.append(f"{lang}/{slug}: bộ ba meta description lệch nhau")

    tour_md = (STATIC / "content/vi/guide/tour.md").read_text(encoding="utf-8")
    tour_ids = re.findall(r':::example\{id="([^"]+)"\}', tour_md)
    ex_ids = [e["id"] for e in json.loads((STATIC / "examples.json").read_text(encoding="utf-8"))]
    i18n_ids = list(json.loads((STATIC / "examples-i18n.json").read_text(encoding="utf-8")).keys())
    # Bài ngoài tour (chỉ có trên sân chơi) nằm SAU các bài tour trong
    # examples.json nên thứ tự tour phải khớp đúng phần đầu của danh sách.
    if tour_ids != ex_ids[:len(tour_ids)]:
        problems.append(f"tour.md id không khớp phần đầu examples.json (tour={len(tour_ids)}, json={len(ex_ids)})")
    if set(i18n_ids) != set(ex_ids):
        problems.append("examples-i18n.json lệch tập id với examples.json")

    if problems:
        for p in problems:
            print(f"not ok - {p}", file=sys.stderr)
        print(f"# web-sync: {len(problems)} vấn đề", file=sys.stderr)
        return 1
    print("# web-sync: heading/meta/danh-sách/id đồng bộ ở cả 5 ngữ")
    return 0


if __name__ == "__main__":
    sys.exit(main())
