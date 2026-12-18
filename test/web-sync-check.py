# SPDX-License-Identifier: MIT OR Apache-2.0
"""Kiểm đồng bộ tài liệu web đa ngữ (tiếng Việt mặc định tại `/`, bản dịch `/en/ /ja/ /zh/ /ko/`).

Từ 0.11.0 (VD-944), nội dung guide (tour/getting-started/common-errors) là
Markdown trong `docs/<lang>/guide/*.md` — nguồn chung cho GitHub và website;
server render động qua `web/server/lib/{content,markdown,ssr}.vis` + shell
`web/server/static/templates/guide.html`. Từ ST-1287 (0.12), toàn bộ tài liệu
`docs/` cũng được render động tại `/docs[/<rel>]` và `/<lang>/docs[/<rel>]`
(fallback `vi`, canonical/hreflang/sitemap động). Không còn HTML nội dung tĩnh
trùng lặp.

Cổng này kiểm:
- manifest `web/server/i18n/languages.json` khớp bộ dữ liệu ngôn ngữ và tài liệu guide;
- 15 trang guide Markdown tồn tại, không còn directive `:::example` thô;
- 23 bài tour trong `docs/*/guide/tour.md` khớp thứ tự `examples.json`;
- mọi tài liệu `docs/**/*.md` có route web canonical (docs/guide) và liên kết .md
  nội bộ đều trỏ tới route render được; không có HTML tài liệu tĩnh trùng lặp;
- HTML nội dung guide tĩnh đã bị xoá; template shell đủ placeholder;
- tìm kiếm tài liệu (ST-1298): trang `/search` + `/<lang>/search` 5 ngữ, nav
  `search` trong manifest/HTML, khóa i18n tìm kiếm đồng bộ, `search.js` an toàn XSS
  (không innerHTML), `bin/vis-web-build` sinh `search-index.json` từ `docs/`;
- liên kết nội bộ trong HTML tĩnh còn lại trỏ tới tệp có thật hoặc route động;
- 5 trang tham chiếu khớp 100% tên + chữ ký `agent/API-STD.txt`.
"""

from __future__ import annotations

import html as html_lib
import json
import posixpath
import re
import sys
from pathlib import Path
from urllib.parse import urljoin, urlsplit

REPO = Path(__file__).resolve().parents[1]
STATIC = REPO / "web/server/static"
DOCS = REPO / "docs"
LANGS_JSON = REPO / "web/server/i18n/languages.json"
SLUGS = ("tour", "getting-started", "common-errors")
STATIC_APP_SLUGS = ("mini-game", "reference")
EXAMPLE_RE = re.compile(r'<!--\s*vis:example\s+id="([^"]+)"\s*-->')
EMBED_RE = re.compile(r'<!--\s*vis:embed\b|```vis embed\b')


def page_html(lang: str, slug: str, default: str) -> Path:
    base = STATIC if lang == default else STATIC / lang
    return base / "guide" / f"{slug}.html"


def url_tai_lieu(lang: str, rel: str, default: str) -> str:
    if rel == "":
        return "/docs" if lang == default else f"/{lang}/docs"
    return f"/docs/{rel}" if lang == default else f"/{lang}/docs/{rel}"


def docs_source_rel(lang: str, rel: str, default: str) -> str | None:
    """Đường dẫn tương đối trong docs/ của nguồn thực dùng (bản dịch -> default -> gốc)."""
    if rel == "":
        cands = ([f"{lang}/README.md"] if lang != default else []) + [
            f"{default}/README.md", "README.md"]
    else:
        cands = ([f"{lang}/{rel}.md"] if lang != default else []) + [
            f"{default}/{rel}.md", f"{rel}.md"]
    for c in cands:
        if (DOCS / c).is_file():
            return c
    return None


def docs_route_for_source(rel: str, langs: list[str], default: str) -> str | None:
    """Đổi đường dẫn docs-relative (.md) thành route web; None nếu không map được."""
    if not rel.endswith(".md"):
        return None
    key = rel[:-3]
    parts = key.split("/")
    file_lang = default
    if len(parts) >= 2 and parts[0] in langs:
        file_lang = parts[0]
        leaf = "/".join(parts[1:])
    else:
        leaf = key
    if leaf.startswith("guide/"):
        slug = leaf[6:]
        if not slug or "/" in slug:
            return None
        return f"/guide/{slug}" if file_lang == default else f"/{file_lang}/guide/{slug}"
    if not leaf:
        return None
    rel_route = "" if leaf == "README" else leaf
    return url_tai_lieu(file_lang, rel_route, default)


def docs_route_exists(url_path: str, langs: list[str], default: str) -> bool:
    """Route tài liệu `/docs...` / `/<lang>/docs...` có nguồn Markdown thật không."""
    lang = default
    rest = url_path
    for l in langs:
        if l == default:
            continue
        if url_path == f"/{l}/docs" or url_path.startswith(f"/{l}/docs/"):
            lang = l
            rest = url_path[len(l) + 1:]
            break
    if rest == "/docs" or rest == "/docs/":
        rel = ""
    elif rest.startswith("/docs/"):
        rel = rest[6:]
        if rel.endswith("/"):
            rel = rel[:-1]
        if rel.endswith(".md"):
            rel = rel[:-3]
        if not rel or ".." in rel or "\\" in rel or "//" in rel:
            return False
        segs = rel.split("/")
        if any(s in ("", ".", "..") or not re.fullmatch(r"[A-Za-z0-9._-]+", s) for s in segs):
            return False
        if segs[0] in langs:
            return False
        if rel == "guide" or rel.startswith("guide/"):
            return False
    else:
        return False
    return docs_source_rel(lang, rel, default) is not None


def markdown_lines(text: str) -> list[str]:
    """Bỏ code fence (giữ nguyên dòng, không tính là liên kết)."""
    out: list[str] = []
    fence: str | None = None
    for line in text.splitlines():
        s = line.lstrip()
        if fence is None and (s.startswith("```") or s.startswith("~~~")):
            fence = s[:3]
            continue
        if fence is not None:
            if s.startswith(fence):
                fence = None
            continue
        out.append(line)
    return out


def main() -> int:
    problems: list[str] = []

    # 1. Manifest ngôn ngữ
    try:
        manifest = json.loads(LANGS_JSON.read_text(encoding="utf-8"))
    except Exception as e:  # noqa: BLE001
        print(f"not ok - cannot read {LANGS_JSON}: {e}", file=sys.stderr)
        return 1
    default = manifest.get("default", "vi")
    entries = manifest.get("languages", [])
    if not isinstance(entries, list) or not entries:
        print("not ok - languages.json thiếu languages[]", file=sys.stderr)
        return 1
    langs: list[str] = []
    for e in entries:
        code = e.get("code", "") if isinstance(e, dict) else ""
        if not re.fullmatch(r"[a-z]{2,3}(?:-[A-Za-z]{2,4})?", code or ""):
            problems.append(f"languages.json: mã ngôn ngữ sai `{code!r}`")
            continue
        if code in langs:
            problems.append(f"languages.json: trùng mã `{code}`")
        langs.append(code)
        for key in ("htmlLang", "hreflang", "ogLocale", "name", "short", "flag",
                    "githubUrl", "skip", "brandAria", "navAria", "languageAria",
                    "menuOpen", "menuClose", "langBanner", "langBannerClose", "siteSuffix"):
            if not str(e.get(key, "")).strip():
                problems.append(f"languages.json[{code}]: thiếu trường `{key}`")
        countries = e.get("countries")
        if not isinstance(countries, list) or not countries or not all(
            isinstance(c, str) and re.fullmatch(r"[A-Z]{2}", c) for c in countries
        ):
            problems.append(f"languages.json[{code}]: countries phải là list mã quốc gia ISO 2 chữ")
        gh = str(e.get("githubUrl", ""))
        repo = "https://github.com/vifast-oss/ViScript"
        if not gh.startswith(repo):
            problems.append(f"languages.json[{code}]: githubUrl phải trỏ repo ViScript")
        elif code != default:
            m = re.match(re.escape(repo) + r"/blob/main/(.+)$", gh)
            if not m or not (REPO / m.group(1)).is_file():
                problems.append(f"languages.json[{code}]: githubUrl không trỏ tới tệp có thật trong repo")
        nav = e.get("nav") if isinstance(e.get("nav"), dict) else {}
        for key in ("home", "playground", "docs", "search", "tour", "gettingStarted",
                    "commonErrors", "miniGame", "reference"):
            if not str(nav.get(key, "")).strip():
                problems.append(f"languages.json[{code}].nav: thiếu `{key}`")
    if default not in langs:
        problems.append(f"languages.json: ngôn ngữ mặc định `{default}` không có trong languages[]")
    for lang in langs:
        if not (REPO / f"web/server/i18n/{lang}.json").is_file():
            problems.append(f"thiếu web/server/i18n/{lang}.json")
        if not (DOCS / lang).is_dir():
            problems.append(f"thiếu thư mục docs/{lang}/")

    # 2. Tài liệu guide Markdown — nguồn duy nhất
    for lang in langs:
        for slug in SLUGS:
            md = DOCS / lang / "guide" / f"{slug}.md"
            if not md.is_file():
                problems.append(f"{lang}/guide/{slug}: thiếu Markdown nguồn {md.relative_to(REPO)}")
                continue
            text = md.read_text(encoding="utf-8")
            if len(text.strip()) < 100:
                problems.append(f"{md.relative_to(REPO)}: nội dung quá ngắn")
            if ":example{" in text or ":embed{" in text:
                problems.append(f"{md.relative_to(REPO)}: còn directive :::… thô (không thân thiện GitHub)")

    # 2b. Toàn bộ tài liệu docs/**/*.md có route web canonical + liên kết .md hợp lệ
    route_files: dict[str, str] = {}
    for md in sorted(DOCS.rglob("*.md")):
        rel = md.relative_to(DOCS).as_posix()
        route = docs_route_for_source(rel, langs, default)
        if not route:
            problems.append(f"docs/{rel}: không map được sang route web docs/guide")
            continue
        if route in route_files:
            problems.append(f"docs/{rel}: trùng route {route} với docs/{route_files[route]}")
        route_files[route] = rel
        if re.fullmatch(r"(?:/[a-z]{2,3}(?:-[A-Za-z]{2,4})?)?/guide/[a-z0-9-]+", route):
            pass
        elif route == "/docs" or route.endswith("/docs") or "/docs/" in route:
            if not docs_route_exists(route, langs, default):
                problems.append(f"docs/{rel}: route {route} không resolve được nguồn Markdown")
        else:
            problems.append(f"docs/{rel}: route docs không hợp lệ {route}")
        # Liên kết .md tương đối trong tài liệu phải trỏ tới route docs/guide render được.
        for line in markdown_lines(md.read_text(encoding="utf-8")):
            clean = re.sub(r"`[^`]*`", "", line)
            for m in re.finditer(r"!?\[[^\]]*\]\(([^)]+)\)", clean):
                u = m.group(1).strip()
                if not u or u.startswith(("#", "/")) or re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", u):
                    continue
                u = u.split()[0].split("#", 1)[0].split("?", 1)[0]
                if not u:
                    continue
                target = posixpath.normpath(posixpath.join(posixpath.dirname(rel), u))
                if target.startswith("../") or not target.endswith(".md"):
                    continue
                if not (DOCS / target).is_file():
                    problems.append(f"docs/{rel}: liên kết Markdown nội bộ không tồn tại `{u}`")
                    continue
                target_route = docs_route_for_source(target, langs, default)
                if not target_route:
                    problems.append(f"docs/{rel}: liên kết `{u}` không có route web")
                elif target_route == "/docs" or target_route.endswith("/docs") or "/docs/" in target_route:
                    if not docs_route_exists(target_route, langs, default):
                        problems.append(f"docs/{rel}: liên kết `{u}` -> {target_route} không render được")
                elif not re.search(r"/guide/[a-z0-9-]+$", target_route):
                    problems.append(f"docs/{rel}: liên kết `{u}` -> route lạ {target_route}")

    # 3. HTML nội dung guide tĩnh đã gỡ; ứng dụng tĩnh vẫn còn; docs không có HTML tĩnh
    for lang in langs:
        for slug in SLUGS:
            if page_html(lang, slug, default).exists():
                problems.append(f"{lang}/guide/{slug}.html: còn HTML nội dung tĩnh trùng lặp")
        for slug in STATIC_APP_SLUGS:
            if not page_html(lang, slug, default).is_file():
                problems.append(f"{lang}/guide/{slug}.html: thiếu trang ứng dụng tĩnh")
        for base in (STATIC / "docs", STATIC / lang / "docs"):
            if base.exists() and any(base.rglob("*.html")):
                problems.append(f"{base.relative_to(REPO)}: không được tạo HTML tài liệu tĩnh trùng lặp")
    if (STATIC / "docs").exists():
        problems.append("web/server/static/docs: nội dung docs phải render động từ docs/, không tạo tĩnh")

    # 4. Template shell đủ placeholder và không chứa nội dung tĩnh
    tpl = STATIC / "templates/guide.html"
    if not tpl.is_file():
        problems.append("thiếu web/server/static/templates/guide.html")
    else:
        t = tpl.read_text(encoding="utf-8")
        for key in ("HTML_LANG", "TITLE", "DESCRIPTION", "CANONICAL", "HREFLANG",
                    "OG_LOCALE", "OG_ALT", "SKIP", "NAV_ARIA", "NAV", "LANG_SWITCH",
                    "JSONLD", "BODY"):
            if f"%%{key}%%" not in t:
                problems.append(f"templates/guide.html: thiếu placeholder %%{key}%%")
        if "aria-current=\"page\"" in t:
            problems.append("templates/guide.html: còn nav aria-current tĩnh (phải do SSR sinh)")
        if "%%GITHUB_URL%%" not in t:
            problems.append("templates/guide.html: thiếu placeholder %%GITHUB_URL%%")
        if "%%LANG_SWITCH%%" not in t:
            problems.append("templates/guide.html: thiếu placeholder %%LANG_SWITCH%% (SSR ngôn ngữ)")
        if "lang-detect.js" in t:
            problems.append("templates/guide.html: còn nạp lang-detect.js phía client")

    # 4b. Nút GitHub theo ngôn ngữ + JS không hardcode danh sách 5 ngôn ngữ
    repo = "https://github.com/vifast-oss/ViScript"
    manifest_by_code = {
        e.get("code"): e for e in entries if isinstance(e, dict) and e.get("code")
    }
    for lang, entry in manifest_by_code.items():
        gh = str(entry.get("githubUrl", ""))
        if lang == default:
            sample = STATIC / "index.html"
            if gh not in sample.read_text(encoding="utf-8"):
                problems.append(f"{lang}/index.html: thiếu GitHub URL mặc định theo manifest")
        else:
            for html in sorted((STATIC / lang).rglob("*.html")):
                text = html.read_text(encoding="utf-8")
                if f'href="{repo}"' in text:
                    problems.append(f"{html.relative_to(REPO)}: còn link GitHub repo gốc thay vì README ngôn ngữ")
                if f'href="{gh}"' not in text:
                    problems.append(f"{html.relative_to(REPO)}: thiếu link GitHub theo ngôn ngữ `{gh}`")
    for name in ("i18n.js", "nav.js"):
        js = (STATIC / name).read_text(encoding="utf-8")
        if '["vi", "en", "ja", "zh", "ko"]' in js:
            problems.append(f"static/{name}: còn hardcode danh sách 5 ngôn ngữ")
    if (STATIC / "lang-detect.js").exists():
        problems.append("static/lang-detect.js: chuyển hướng ngôn ngữ phải ở SSR/server, không chạy client")
    for html in sorted(STATIC.rglob("*.html")):
        rel = html.relative_to(STATIC)
        if rel.parts and rel.parts[0] == "templates":
            continue
        text = html.read_text(encoding="utf-8")
        if "lang-detect.js" in text:
            problems.append(f"static/{rel}: còn nạp lang-detect.js")
        if 'class="lang-switch"' not in text:
            problems.append(f"static/{rel}: thiếu language switcher SSR trong HTML")

    # 4c. Tìm kiếm tài liệu (ST-1298): trang 5 ngữ, nav theo manifest, i18n + JS an toàn.
    search_keys = (
        "searchTitle", "searchIntro", "searchLabel", "searchPlaceholder",
        "searchSubmit", "searchLoading", "searchPrompt", "searchResultCount",
        "searchEmpty", "searchError", "searchArchive", "searchFallback",
        "searchScope", "searchDocsUnit",
    )
    search_tables: dict[str, dict[str, str]] = {}
    for lang in langs:
        p = REPO / f"web/server/i18n/{lang}.json"
        if not p.is_file():
            continue
        table = json.loads(p.read_text(encoding="utf-8"))
        if not isinstance(table, dict):
            problems.append(f"web/server/i18n/{lang}.json: phải là object")
            continue
        search_tables[lang] = table
        for key in search_keys:
            val = table.get(key)
            if not isinstance(val, str) or not val.strip():
                problems.append(f"web/server/i18n/{lang}.json: thiếu chuỗi `{key}`")
    if default in search_tables:
        for key in search_keys:
            ref = str(search_tables[default].get(key, ""))
            for lang, table in search_tables.items():
                val = str(table.get(key, ""))
                if val and val.count("%s") != ref.count("%s"):
                    problems.append(
                        f"web/server/i18n/{lang}.json: `{key}` có {val.count('%s')} %s khác {default} ({ref.count('%s')})"
                    )
    search_js_rel = "web/server/static/search.js"
    search_js = REPO / search_js_rel
    if not search_js.is_file():
        problems.append(f"thiếu {search_js_rel}")
    else:
        js = search_js.read_text(encoding="utf-8")
        for sink in ("innerHTML", "outerHTML", "insertAdjacentHTML", "document.write"):
            if sink in js:
                problems.append(f"{search_js_rel}: không dùng {sink} với dữ liệu chỉ mục (XSS)")
        if "textContent" not in js:
            problems.append(f"{search_js_rel}: thiếu render bằng textContent an toàn")
        if "/search-index.json" not in js:
            problems.append(f"{search_js_rel}: không tải /search-index.json")
    build_txt = (REPO / "bin/vis-web-build").read_text(encoding="utf-8")
    if "search-index.json" not in build_txt:
        problems.append("bin/vis-web-build: chưa sinh search-index.json")
    for lang in langs:
        entry = manifest_by_code.get(lang, {})
        label = str((entry.get("nav") or {}).get("search", ""))
        search_html = STATIC / ("search.html" if lang == default else f"{lang}/search.html")
        if not search_html.is_file():
            problems.append(f"{search_html.relative_to(REPO)}: thiếu trang tìm kiếm tài liệu")
        else:
            text = search_html.read_text(encoding="utf-8")
            for needle in ('id="searchForm"', 'id="searchInput"', 'id="searchStatus"',
                           'id="searchResults"', "search.js", "search.css",
                           'class="lang-switch"', f">{label}</a>"):
                if needle not in text:
                    problems.append(f"{search_html.relative_to(REPO)}: thiếu `{needle}`")
            if "aria-current=\"page\"" not in text:
                problems.append(f"{search_html.relative_to(REPO)}: thiếu aria-current cho mục Tìm kiếm")
    for html in sorted(STATIC.rglob("*.html")):
        rel = html.relative_to(STATIC)
        if rel.parts and rel.parts[0] == "templates":
            continue
        lang = rel.parts[0] if len(rel.parts) > 1 and rel.parts[0] in manifest_by_code else default
        label = str((manifest_by_code.get(lang, {}).get("nav") or {}).get("search", ""))
        text = html.read_text(encoding="utf-8")
        if not re.search(r'href="(?:\.\./|\./)*search"', text):
            problems.append(f"static/{rel}: nav thiếu liên kết search")
        if label and f">{label}</a>" not in text:
            problems.append(f"static/{rel}: nav thiếu nhãn search `{label}`")

    # 5. Tour 23 bài khớp examples.json + examples-i18n.json
    ex = json.loads((STATIC / "examples.json").read_text(encoding="utf-8"))
    ex_ids = [e["id"] for e in ex]
    i18n_ids = list(json.loads((STATIC / "examples-i18n.json").read_text(encoding="utf-8")).keys())
    if set(i18n_ids) != set(ex_ids):
        problems.append("examples-i18n.json lệch tập id với examples.json")
    base_ids: list[str] | None = None
    for lang in langs:
        md = DOCS / lang / "guide/tour.md"
        if not md.is_file():
            continue
        ids = EXAMPLE_RE.findall(md.read_text(encoding="utf-8"))
        if len(ids) != len(set(ids)):
            problems.append(f"{lang}/guide/tour.md: lặp marker vis:example")
        if len(ids) != 23:
            problems.append(f"{lang}/guide/tour.md: có {len(ids)} bài, mong đợi 23")
        if ids != ex_ids[:len(ids)]:
            problems.append(f"{lang}/guide/tour.md: thứ tự id không khớp examples.json")
        if base_ids is None:
            base_ids = ids
        elif ids != base_ids:
            problems.append(f"{lang}/guide/tour.md: tập/thứ tự bài khác {default}")
        ce = DOCS / lang / "guide/common-errors.md"
        if ce.is_file() and not EMBED_RE.search(ce.read_text(encoding="utf-8")):
            problems.append(f"{lang}/guide/common-errors.md: thiếu ví dụ embed")

    # 6. Liên kết nội bộ trong HTML tĩnh (trừ template shell do SSR điền)
    dynamic = ("/admin", "/login", "/logout", "/healthz", "/api/")
    for html in sorted(STATIC.rglob("*.html")):
        rel = html.relative_to(STATIC)
        if rel.parts and rel.parts[0] == "templates":
            continue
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
            url_path = urlsplit(urljoin("https://x/" + rel.as_posix(), u)).path
            doc_route = False
            for lang in langs:
                pref = "" if lang == default else f"/{lang}"
                mm = re.fullmatch(re.escape(pref) + r"/guide/([a-z0-9-]+)", url_path)
                if mm:
                    slug = mm.group(1)
                    cand = DOCS / lang / "guide" / f"{slug}.md"
                    if not cand.is_file():
                        cand = DOCS / default / "guide" / f"{slug}.md"
                    doc_route = cand.is_file()
                    if doc_route:
                        break
            if not doc_route and docs_route_exists(url_path, langs, default):
                doc_route = True
            ok = doc_route or target.exists()
            if not ok and not p.endswith("/"):
                ok = Path(str(target) + ".html").is_file() or (target.is_dir() and (target / "index.html").is_file())
            if not ok and p.endswith("/"):
                ok = (target / "index.html").is_file()
            if not ok:
                problems.append(f"{html.relative_to(REPO)}: liên kết gãy `{u}`")

    # 7. Reference khớp API-STD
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
    for lang in langs:
        pg = page_html(lang, "reference", default)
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
    print(f"# web-sync: {len(langs)} ngôn ngữ × {len(SLUGS)} guide Markdown động, {len(route_files)} tài liệu docs động, tour 23 bài, link/template đồng bộ")
    print(f"# web-sync: tìm kiếm {len(langs)} ngữ × {len(search_keys)} khóa i18n, 5 trang /search, JS an toàn XSS, build sinh search-index.json")
    print(f"# web-sync: reference {len(langs)} ngữ khớp API-STD ({len(api)} hàm)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
