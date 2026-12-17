# SPDX-License-Identifier: MIT OR Apache-2.0
"""Kiểm đồng bộ hai đường phục vụ web tĩnh (đợt rà soát VD-511/web):

Đường động (server ViScript render từ content/<lang>/guide/*.md) và đường
tĩnh (dist chép nguyên HTML) phải là một nội dung. Kiểm:
- dãy heading trong <main> của HTML tĩnh khớp heading của .md nguồn
  (tour/getting-started/common-errors × 5 ngữ, chuẩn hoá backtick/thẻ);
- không còn mảnh danh sách vỡ `</li></ul><p>…</p><ul><li>` trong HTML tĩnh
  và không còn bullet .md bị ngắt bởi dòng trống ở mọi guide/*.md;
- số bài tour nhất quán (tour.md == examples.json == getting-started mọi ngữ),
  không còn thẻ lạ `<items>` hay cụm "22 bài" cũ ở trang chủ;
- mọi liên kết tương đối trong content/**/*.md trỏ tới tệp có thật (trừ route ../playground);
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
    """Bullet bị ngắt giữa danh sách: `- ý` · dòng trống · dòng nối · (… ) · `- ý khác`.

    Đoạn văn hợp lệ sau khi kết thúc danh sách (dòng trống rồi paragraph thường,
    tiếp theo là heading/EOF) không bị tính.
    """
    lines = path.read_text(encoding="utf-8").split("\n")
    n = 0
    i = 0
    while i < len(lines):
        if (lines[i].startswith("- ") and i + 2 < len(lines) and lines[i + 1] == ""
                and lines[i + 2].strip()
                and not lines[i + 2].startswith(("- ", "##", "---", "```", ">"))):
            j = i + 3
            while j < len(lines) and not lines[j].strip():
                j += 1
            if j < len(lines) and lines[j].startswith("- "):
                n += 1
                i = j
                continue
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
        for md in sorted((STATIC / "content" / lang / "guide").glob("*.md")):
            n = broken_bullets_md(md)
            if n:
                problems.append(f"{lang}/{md.name}: {n} bullet bị ngắt bởi dòng trống")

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

    # Số bài tour nhất quán giữa tour.md, examples.json, trang chủ và getting-started.
    n_tour = len(tour_ids)
    if n_tour != 23:
        problems.append(f"tour.md có {n_tour} bài, mong đợi 23")
    for lang in LANGS:
        gs = (STATIC / "content" / lang / "guide" / "getting-started.md").read_text(encoding="utf-8")
        pat = rf"{n_tour}\s*(?:bài|lessons|レッスン|节课|개 레슨)"
        if not re.search(pat, gs):
            problems.append(f"{lang}/getting-started.md: thiếu số bài tour {n_tour}")
    for hp in (STATIC / "index.html", STATIC / "en/index.html"):
        t = hp.read_text(encoding="utf-8")
        if "<items" in t or "</items>" in t:
            problems.append(f"{hp.relative_to(REPO)}: còn thẻ lạ <items> thay vì <dl>")
        if re.search(r"Hai mươi hai bài|Twenty-two lessons", t):
            problems.append(f"{hp.relative_to(REPO)}: còn cụm '22 bài' cũ")

    # Liên kết tương đối trong content/**/*.md phải trỏ tới đích có thật.
    for md in sorted((STATIC / "content").rglob("*.md")):
        raw = md.read_text(encoding="utf-8")
        raw = re.sub(r"```.*?```", "", raw, flags=re.S)
        raw = re.sub(r"`[^`]*`", "", raw)
        for m in re.finditer(r"\[[^\]]*\]\(([^)]+)\)", raw):
            u = m.group(1).strip()
            if u.startswith(("http://", "https://", "#", "mailto:", "../playground")):
                continue
            target = (md.parent / u.split("#", 1)[0].split("?", 1)[0]).resolve()
            if not target.exists():
                problems.append(f"{md.relative_to(REPO)}: liên kết tương đối gãy `{u}`")

    # **ST-1245** — trang tham chiếu web 5 ngữ là dữ liệu sinh từ một nguồn `agent/API-STD.txt`:
    # mọi tên + chữ ký trong API-STD phải xuất hiện đúng một lần, khớp từng byte (sau unescape)
    # trên cả 5 trang; lệch/sót/trùng ⇒ đỏ ngay trong `vis-dev check`.
    api_path = REPO / "agent/API-STD.txt"
    api: dict[str, str] = {}
    if not api_path.is_file():
        problems.append("thiếu agent/API-STD.txt")
    else:
        for line in api_path.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            if "\t" not in line:
                problems.append(f"API-STD.txt: dòng thiếu TAB: {line[:80]!r}")
                continue
            name, sig = line.split("\t", 1)
            name = name.strip()
            if name in api:
                problems.append(f"API-STD.txt: trùng hàm `{name}`")
            api[name] = sig.strip()
    ref_pages = {
        "vi": STATIC / "guide/reference.html",
        "en": STATIC / "en/guide/reference.html",
        "ja": STATIC / "ja/guide/reference.html",
        "zh": STATIC / "zh/guide/reference.html",
        "ko": STATIC / "ko/guide/reference.html",
    }
    ref_entry = re.compile(
        r'<li data-search="[^"]*"><code>([^<]+)</code>'
        r'<span class="api-sig">([^<]*)</span></li>'
    )
    for lang, page in ref_pages.items():
        if not page.is_file():
            problems.append(f"reference/{lang}: thiếu trang tham chiếu")
            continue
        entries = ref_entry.findall(page.read_text(encoding="utf-8"))
        got: dict[str, str] = {}
        for name, sig in entries:
            name, sig = html_lib.unescape(name), html_lib.unescape(sig)
            if name in got:
                problems.append(f"reference/{lang}: trùng hàm `{name}`")
            got[name] = sig
        missing = sorted(set(api) - set(got))
        extra = sorted(set(got) - set(api))
        diff = sorted(
            n for n in set(api) & set(got) if api[n] != got[n]
        )
        if missing or extra or diff:
            problems.append(
                f"reference/{lang}: lệch API-STD — thiếu {len(missing)} {missing[:3]}, "
                f"thừa {len(extra)} {extra[:3]}, khác chữ ký {len(diff)} {diff[:3]}"
            )

    if problems:
        for p in problems:
            print(f"not ok - {p}", file=sys.stderr)
        print(f"# web-sync: {len(problems)} vấn đề", file=sys.stderr)
        return 1
    print("# web-sync: heading/meta/danh-sách/id đồng bộ ở cả 5 ngữ")
    print(f"# web-sync: reference 5 ngữ khớp API-STD ({len(api)} hàm)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
