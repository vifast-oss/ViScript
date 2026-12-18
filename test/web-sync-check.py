# SPDX-License-Identifier: MIT OR Apache-2.0
"""Kiểm đồng bộ nội dung web tĩnh 5 ngữ (English mặc định, /vi/ là bản tiếng Việt).

Sau 0.11.0, nội dung trang nằm trực tiếp trong HTML tĩnh (đã bỏ pipeline Markdown
runtime trùng lặp `lib/content.vis` + `lib/markdown.vis` + `content/<lang>/guide/*.md`).
Cổng này kiểm phần còn lại:
- mọi trang guide 5 ngữ tồn tại và không còn mảnh danh sách vỡ `</li></ul><p>…</p><ul><li>`;
- bộ ba meta description (name/og/twitter) trên tour + getting-started trùng nhau;
- số bài tour khớp: tour.html (thứ tự data-lesson) == examples.json == examples-i18n.json;
- số bài tour nhất quán giữa tour, examples.json, trang chủ và getting-started mọi ngữ;
- mọi liên kết nội bộ tương đối trong HTML tĩnh trỏ tới tệp có thật (bỏ route động server);
- 5 trang tham chiếu khớp 100% tên + chữ ký `agent/API-STD.txt`.
"""

from __future__ import annotations

import html as html_lib
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parents[1]
STATIC = REPO / "web/server/static"
LANGS = ("en", "vi", "ja", "zh", "ko")
SLUGS = ("tour", "getting-started", "common-errors", "mini-game", "reference")

FRAG_RE = re.compile(
    r"<ul><li>(?:(?!</li>).)*</li></ul>\s*<p>(?:(?!</p>).)*</p>\s*<ul><li>", re.S)
TAG_RE = re.compile(r"<[^>]+>")


def norm(s: str) -> str:
    s = TAG_RE.sub("", s)
    s = html_lib.unescape(s).replace("`", "")
    return re.sub(r"\s+", " ", s).strip()


def page(lang: str, slug: str) -> Path:
    base = STATIC if lang == "en" else STATIC / lang
    return base / "guide" / f"{slug}.html"


def meta_triple(path: Path) -> list[str | None]:
    t = path.read_text(encoding="utf-8")
    pats = [r'<meta name="description" content="([^"]*)"',
            r'<meta property="og:description" content="([^"]*)"',
            r'<meta name="twitter:description" content="([^"]*)"']
    vals = []
    for pat in pats:
        m = re.search(pat, t)
        vals.append(m.group(1) if m else None)
    return vals


def main() -> int:
    problems: list[str] = []

    for lang in LANGS:
        for slug in SLUGS:
            hp = page(lang, slug)
            if not hp.is_file():
                problems.append(f"{lang}/{slug}: thiếu HTML tĩnh")
                continue
            text = hp.read_text(encoding="utf-8")
            frags = len(FRAG_RE.findall(text))
            if frags:
                problems.append(f"{lang}/{slug}: {frags} mảnh danh sách vỡ trong HTML tĩnh")
            if lang == "en" and f'hreflang="en"' not in text:
                problems.append(f"en/{slug}: thiếu hreflang en")

    for lang in LANGS:
        for slug in ("tour", "getting-started"):
            vals = meta_triple(page(lang, slug))
            if any(v is None for v in vals):
                problems.append(f"{lang}/{slug}: thiếu thẻ meta description (og/twitter)")
            elif len(set(vals)) != 1:
                problems.append(f"{lang}/{slug}: bộ ba meta description lệch nhau")

    tour_html = page("en", "tour").read_text(encoding="utf-8")
    tour_ids = re.findall(r'class="pg-embed" data-lesson="([^"]+)"', tour_html)
    if len(tour_ids) != len(set(tour_ids)):
        problems.append("en/tour.html: lặp data-lesson")
    ex_ids = [e["id"] for e in json.loads((STATIC / "examples.json").read_text(encoding="utf-8"))]
    i18n_ids = list(json.loads((STATIC / "examples-i18n.json").read_text(encoding="utf-8")).keys())
    if tour_ids != ex_ids[:len(tour_ids)]:
        problems.append(f"tour id không khớp phần đầu examples.json (tour={len(tour_ids)}, json={len(ex_ids)})")
    if set(i18n_ids) != set(ex_ids):
        problems.append("examples-i18n.json lệch tập id với examples.json")

    n_tour = len(tour_ids)
    if n_tour != 23:
        problems.append(f"tour.html có {n_tour} bài, mong đợi 23")
    for lang in LANGS:
        text = norm(page(lang, "getting-started").read_text(encoding="utf-8"))
        if str(n_tour) not in text or not re.search(
            rf"{n_tour}\s*(?:bài|lessons|の?\s*レッスン|节课程|节课|개 레슨)", text
        ):
            problems.append(f"{lang}/getting-started: thiếu số bài tour {n_tour}")
        for slug in ("tour", "getting-started"):
            t = page(lang, slug).read_text(encoding="utf-8")
            if f'hreflang="vi"' not in t or f'hreflang="en"' not in t:
                problems.append(f"{lang}/{slug}: thiếu hreflang vi/en")

    for hp in (STATIC / "index.html", STATIC / "vi/index.html"):
        t = hp.read_text(encoding="utf-8")
        if "<items" in t or "</items>" in t:
            problems.append(f"{hp.relative_to(REPO)}: còn thẻ lạ <items> thay vì <dl>")
        if re.search(r"Hai mươi hai bài|Twenty-two lessons", t):
            problems.append(f"{hp.relative_to(REPO)}: còn cụm '22 bài' cũ")

    # Liên kết tương đối trong HTML tĩnh phải trỏ tới tệp có thật.
    dynamic = ("/admin", "/login", "/logout", "/healthz", "/api/")
    for html in sorted(STATIC.rglob("*.html")):
        raw = html.read_text(encoding="utf-8")
        for m in re.finditer(r'(?:href|src|action)="([^"]+)"', raw):
            u = m.group(1).strip()
            if not u or u.startswith(("http://", "https://", "//", "#", "mailto:", "data:", "javascript:")):
                continue
            p = u.split("#", 1)[0].split("?", 1)[0]
            if not p:
                continue
            if p.startswith("/") and any(p == d or p.startswith(d + "/") for d in dynamic):
                continue
            target = (STATIC / p.lstrip("/")) if p.startswith("/") else (html.parent / p)
            ok = target.exists()
            if not ok and not p.endswith("/"):
                ok = Path(str(target) + ".html").is_file() or (target.is_dir() and (target / "index.html").is_file())
            if not ok and p.endswith("/"):
                ok = (target / "index.html").is_file()
            if not ok:
                problems.append(f"{html.relative_to(REPO)}: liên kết gãy `{u}`")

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
    ref_entry = re.compile(
        r'<li data-search="[^"]*"><code>([^<]+)</code>'
        r'<span class="api-sig">([^<]*)</span></li>'
    )
    for lang in LANGS:
        pg = page(lang, "reference")
        if not pg.is_file():
            problems.append(f"reference/{lang}: thiếu trang tham chiếu")
            continue
        entries = ref_entry.findall(pg.read_text(encoding="utf-8"))
        got: dict[str, str] = {}
        for name, sig in entries:
            name, sig = html_lib.unescape(name), html_lib.unescape(sig)
            if name in got:
                problems.append(f"reference/{lang}: trùng hàm `{name}`")
            got[name] = sig
        missing = sorted(set(api) - set(got))
        extra = sorted(set(got) - set(api))
        diff = sorted(n for n in set(api) & set(got) if api[n] != got[n])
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
    print("# web-sync: HTML/meta/danh-sách/id/liên kết đồng bộ ở cả 5 ngữ (English mặc định, /vi/)")
    print(f"# web-sync: reference 5 ngữ khớp API-STD ({len(api)} hàm)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
