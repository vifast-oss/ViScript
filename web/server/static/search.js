// SPDX-License-Identifier: MIT OR Apache-2.0
// search.js - tìm kiếm tài liệu client-side trên chỉ mục tĩnh /search-index.json
// (ST-1298/VD-952). Nguồn dữ liệu duy nhất là docs/**/*.md do bin/vis-web-build sinh.
// Không gọi API máy chủ, không nội suy HTML: mọi dữ liệu chỉ đi qua textContent /
// createElement để chống XSS. Nhãn giao diện lấy từ bảng i18n server đã nhúng.

import { t, pageLang, DEFAULT_LANG, LANGS } from "./i18n.js";

const FOLD_MARKS = /[\u0300-\u036f]/g;

function formatLabel(key, ...args) {
  let out = t(key);
  for (const arg of args) out = out.replace("%s", () => String(arg));
  return out;
}

/** Chuẩn hoá chữ để tìm không phân biệt hoa/thường và dấu tiếng Việt. */
export function foldText(input) {
  const src = String(input ?? "");
  let text = "";
  const map = [];
  for (let i = 0; i < src.length; ) {
    const cp = src.codePointAt(i);
    const ch = String.fromCodePoint(cp);
    const len = ch.length;
    const folded = ch
      .normalize("NFD")
      .replace(FOLD_MARKS, "")
      .toLowerCase()
      .replace(/đ/g, "d");
    for (let k = 0; k < folded.length; k++) map.push(i);
    text += folded;
    i += len;
  }
  map.push(src.length);
  return { text, map };
}

function foldString(input) {
  return foldText(input).text;
}

function isWordChar(ch) {
  return typeof ch === "string" && ch.length > 0 && /[a-z0-9_]/.test(ch);
}

function isLatinTerm(term) {
  return /^[a-z0-9_]+$/.test(term);
}

// Từ Latin: bắt đầu ở ranh giới từ; từ ngắn (<4) phải kết thúc ở ranh giới từ
// (giảm nhiễu "don" khớp "dòng"), từ dài cho phép tiền tố (unit -> units,
// sqlite -> sqlite.transaction). Chữ CJK/Hangul giữ khớp chuỗi con.
function validMatch(haystack, idx, term) {
  if (!isLatinTerm(term)) return true;
  if (isWordChar(idx > 0 ? haystack[idx - 1] : "")) return false;
  if (term.length < 4) {
    const after = idx + term.length < haystack.length ? haystack[idx + term.length] : "";
    if (isWordChar(after)) return false;
  }
  return true;
}

function findNextMatch(haystack, term, from) {
  let idx = haystack.indexOf(term, from);
  while (idx !== -1 && !validMatch(haystack, idx, term)) {
    idx = haystack.indexOf(term, idx + 1);
  }
  return idx;
}

function countOccurrences(haystack, needle) {
  if (!needle) return 0;
  let count = 0;
  let from = 0;
  while (true) {
    const idx = findNextMatch(haystack, needle, from);
    if (idx === -1) break;
    count += 1;
    from = idx + needle.length;
  }
  return count;
}

export function localizeRoute(route, lang) {
  if (typeof route !== "string" || !route.startsWith("/")) return route;
  if (lang === DEFAULT_LANG || !lang) return route;
  return "/" + lang + route;
}

/**
 * Chọn tài liệu hiển thị cho ngôn ngữ trang `lang`: bản dịch đúng ngôn ngữ, và
 * fallback `default` (vi) cho tài liệu chưa có bản dịch ở ngôn ngữ đó. Mỗi bản
 * ghi nguồn chỉ có một route canonical; route fallback được thêm tiền tố ngôn ngữ.
 */
export function prepareSearchData(index, lang) {
  const docs = Array.isArray(index && index.docs) ? index.docs : [];
  const defaultLang =
    typeof (index && index.default) === "string" && index.default ? index.default : DEFAULT_LANG;
  const langList = Array.isArray(index && index.languages) ? index.languages : LANGS;
  const target = langList.includes(lang) ? lang : defaultLang;
  const byKey = new Map();
  for (const doc of docs) {
    if (!doc || typeof doc.key !== "string" || typeof doc.lang !== "string") continue;
    let set = byKey.get(doc.key);
    if (!set) {
      set = new Set();
      byKey.set(doc.key, set);
    }
    set.add(doc.lang);
  }
  const prepared = [];
  for (const doc of docs) {
    if (!doc || typeof doc.route !== "string" || typeof doc.lang !== "string") continue;
    let route = doc.route;
    let fallback = false;
    if (doc.lang === target) {
      route = doc.route;
    } else if (
      doc.lang === defaultLang &&
      target !== defaultLang &&
      !(byKey.get(doc.key) && byKey.get(doc.key).has(target))
    ) {
      fallback = true;
      route = localizeRoute(doc.route, target);
    } else {
      continue;
    }
    if (!route.startsWith("/") || route.startsWith("//")) continue;
    const title = String(doc.title ?? "");
    const headings = Array.isArray(doc.headings) ? doc.headings.map((h) => String(h)) : [];
    const snippet = String(doc.snippet ?? "");
    const body = String(doc.body ?? "");
    prepared.push({
      doc,
      route,
      fallback,
      title,
      titleFold: foldString(title),
      headingsFold: headings.map(foldString),
      snippetFold: foldString(snippet),
      body,
      bodyFold: foldString(body),
    });
  }
  return { lang: target, defaultLang, docs: prepared };
}

/** Tìm theo tên + tiêu đề mục + nội dung; mọi từ khoá phải khớp (AND). */
export function runSearch(data, query) {
  const raw = String(query ?? "").trim();
  if (!raw) return { query: "", terms: [], results: [], total: 0 };
  const foldedQuery = foldString(raw);
  const terms = [...new Set(foldedQuery.split(/\s+/).filter(Boolean))];
  if (terms.length === 0) return { query: raw, terms: [], results: [], total: 0 };
  const out = [];
  for (const item of data.docs) {
    let score = 0;
    let matchedAll = true;
    for (const term of terms) {
      let termScore = countOccurrences(item.titleFold, term) * 24;
      for (const heading of item.headingsFold) {
        termScore += countOccurrences(heading, term) * 6;
      }
      termScore += countOccurrences(item.snippetFold, term) * 4;
      const bodyCount = countOccurrences(item.bodyFold, term);
      if (bodyCount > 0) termScore += Math.min(bodyCount, 15) * 2;
      if (termScore === 0) {
        matchedAll = false;
        break;
      }
      score += termScore;
    }
    if (!matchedAll) continue;
    if (foldedQuery.length >= 2) {
      if (item.titleFold.includes(foldedQuery)) score += 60;
      if (item.bodyFold.includes(foldedQuery)) score += 12;
    }
    out.push({ item, score });
  }
  out.sort((a, b) => {
    const aa = a.item.doc.archive ? 1 : 0;
    const bb = b.item.doc.archive ? 1 : 0;
    if (aa !== bb) return aa - bb;
    // Bản dịch đúng ngôn ngữ trang đứng trước fallback cùng độ khớp.
    const fa = a.item.fallback ? 1 : 0;
    const fb = b.item.fallback ? 1 : 0;
    if (fa !== fb) return fa - fb;
    if (b.score !== a.score) return b.score - a.score;
    return a.item.title.localeCompare(b.item.title, data.lang);
  });
  return { query: raw, terms, results: out.map((x) => x.item), total: out.length };
}

/** Trích ngữ cảnh quanh từ khoá đầu tiên trong nội dung (dùng index gốc, an toàn). */
export function makeSnippet(item, terms, maxLen = 220) {
  const body = item.body || "";
  if (!body) return String(item.doc.snippet || "");
  const folded = foldText(body);
  let best = -1;
  for (const term of terms) {
    const idx = findNextMatch(folded.text, term, 0);
    if (idx !== -1 && (best === -1 || idx < best)) best = idx;
  }
  if (best === -1) {
    const base = String(item.doc.snippet || body);
    return base.length > maxLen ? base.slice(0, maxLen - 1).trimEnd() + "…" : base;
  }
  const origStart = folded.map[best] ?? 0;
  let start = Math.max(0, origStart - 60);
  if (start > 0) {
    const sp = body.lastIndexOf(" ", origStart);
    if (sp >= start) start = sp + 1;
  }
  if (start > 0 && /[\uDC00-\uDFFF]/.test(body[start])) start -= 1;
  let end = Math.min(body.length, start + maxLen);
  if (end < body.length && /[\uD800-\uDBFF]/.test(body[end - 1])) end -= 1;
  const prefix = start > 0 ? "…" : "";
  const suffix = end < body.length ? "…" : "";
  return prefix + body.slice(start, end).trim() + suffix;
}

function collectRanges(foldedText, map, terms) {
  const ranges = [];
  for (const term of terms) {
    if (!term) continue;
    let from = 0;
    let found = 0;
    while (found < 40) {
      const idx = findNextMatch(foldedText, term, from);
      if (idx === -1) break;
      const start = map[idx];
      const end = map[idx + term.length] ?? map[map.length - 1];
      if (typeof start === "number" && typeof end === "number" && end > start) {
        ranges.push([start, end]);
      }
      from = idx + term.length;
      found += 1;
    }
  }
  ranges.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const merged = [];
  for (const r of ranges) {
    const last = merged[merged.length - 1];
    if (last && r[0] <= last[1]) last[1] = Math.max(last[1], r[1]);
    else merged.push([r[0], r[1]]);
  }
  return merged;
}

function appendHighlighted(parent, text, terms) {
  const folded = foldText(text);
  const ranges = collectRanges(folded.text, folded.map, terms);
  let pos = 0;
  for (const [start, end] of ranges) {
    const s = Math.max(pos, Math.min(start, text.length));
    const e = Math.max(s, Math.min(end, text.length));
    if (s > pos) parent.append(document.createTextNode(text.slice(pos, s)));
    if (e > s) {
      const mark = document.createElement("mark");
      mark.textContent = text.slice(s, e);
      parent.append(mark);
    }
    pos = e;
  }
  if (pos < text.length) parent.append(document.createTextNode(text.slice(pos)));
}

function boot() {
  const form = document.getElementById("searchForm");
  const input = document.getElementById("searchInput");
  const statusEl = document.getElementById("searchStatus");
  const listEl = document.getElementById("searchResults");
  if (!form || !input || !statusEl || !listEl) return;

  let data = null;

  const syncUrl = (value) => {
    if (!window.history || typeof window.history.replaceState !== "function") return;
    const url = new URL(window.location.href);
    const q = String(value || "").trim();
    if (q) url.searchParams.set("q", q);
    else url.searchParams.delete("q");
    window.history.replaceState(null, "", url.pathname + url.search + url.hash);
  };

  const renderResults = () => {
    if (!data) return;
    const query = input.value;
    syncUrl(query);
    const out = runSearch(data, query);
    listEl.replaceChildren();
    if (!out.query) {
      statusEl.textContent = t("searchPrompt");
      return;
    }
    if (out.total === 0) {
      statusEl.textContent = formatLabel("searchEmpty", out.query);
      return;
    }
    statusEl.textContent = formatLabel("searchResultCount", out.total, out.query);
    const frag = document.createDocumentFragment();
    for (const item of out.results) {
      const li = document.createElement("li");
      li.className = "search-result" + (item.doc.archive ? " is-archive" : "");
      const meta = document.createElement("p");
      meta.className = "search-result-meta";
      const routeEl = document.createElement("span");
      routeEl.className = "search-result-route";
      routeEl.textContent = item.route;
      meta.append(routeEl);
      if (item.fallback) {
        const badge = document.createElement("span");
        badge.className = "search-badge search-badge--fallback";
        badge.textContent = t("searchFallback");
        meta.append(badge);
      }
      if (item.doc.archive) {
        const badge = document.createElement("span");
        badge.className = "search-badge";
        badge.textContent = t("searchArchive");
        meta.append(badge);
      }
      const heading = document.createElement("h2");
      heading.className = "search-result-title";
      const link = document.createElement("a");
      link.href = item.route;
      link.textContent = item.title;
      heading.append(link);
      const snippet = document.createElement("p");
      snippet.className = "search-result-snippet";
      appendHighlighted(snippet, makeSnippet(item, out.terms), out.terms);
      li.append(meta, heading, snippet);
      frag.append(li);
    }
    listEl.append(frag);
  };

  form.addEventListener("submit", (ev) => {
    ev.preventDefault();
    if (data) renderResults();
    else syncUrl(input.value);
  });
  input.addEventListener("input", () => {
    if (data) renderResults();
  });

  const params = new URLSearchParams(window.location.search);
  const initial = params.get("q") || "";
  if (initial) input.value = initial;
  statusEl.textContent = t("searchLoading");

  fetch("/search-index.json", { credentials: "same-origin" })
    .then((res) => {
      if (!res.ok) throw new Error("HTTP " + res.status);
      return res.json();
    })
    .then((index) => {
      data = prepareSearchData(index, pageLang());
      renderResults();
    })
    .catch(() => {
      statusEl.textContent = t("searchError");
    });
}

if (typeof document !== "undefined") {
  if (document.readyState === "loading" && typeof document.addEventListener === "function") {
    document.addEventListener("DOMContentLoaded", boot, { once: true });
  } else {
    boot();
  }
}
