// highlight.js - scanner tô cú pháp dùng chung cho trang chính, widget nhúng
// và các khối mã tĩnh trong guide.
// Scanner ký tự theo đúng lexer thật (`crates/vis-syntax/src/lex/script.rs` +
// `quoted.rs` + bảng KEYWORDS trong `lex/token.rs`), không dùng một regex lớn:
// chuỗi thường/đa dòng/thô/bytes/path, nội suy `{expr}` (đệ quy vào trong),
// ký tự `'a'`, số (hex/bin/float/số mũ/đơn vị/pct/dải `..`), định danh Unicode
// nguyên khối (kể cả tiếng Việt có dấu và dạng NFD). Mọi đoạn đều qua escHtml
// trước khi vào innerHTML; class là cố định theo loại token.

import { t } from "./i18n.js";

// Chuỗi nút "sao chép khối mã" lấy từ bộ nạp đa ngôn ngữ chung (web/i18n/<lang>.js);
// không khai báo bảng riêng ở đây để tránh trộn ngôn ngữ.
const COPY_BLOCK = ["copyBlock", "copiedBlock", "copyFailedBlock"].map((k) => t(k));

const escHtml = (s) =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

const span = (cls, s) => `<span class="${cls}">${escHtml(s)}</span>`;

// 40 từ khoá của lexer thật (token.rs KEYWORDS). `test` không nằm ở đây: nó là
// định danh theo ngữ cảnh (`test fn`), xử lý riêng bên dưới.
const KEYWORDS = new Set([
  "alias", "and", "async", "await", "break", "cmd", "const", "continue", "derives", "dyn",
  "elif", "else", "enum", "extern", "false", "fn", "for", "has", "if", "impl", "in", "let",
  "loop", "match", "newtype", "none", "not", "or", "pub", "ref", "return", "scope", "self",
  "trait", "true", "type", "use", "var", "while", "with",
]);

// Tên kiểu dựng sẵn chữ thường: chỉ tô kiểu khi đứng ở vị trí kiểu (sau
// `:` `->` `[` `,` `<` `(` `=` của khai báo kiểu, hoặc sau `is`) và không phải
// đang gọi hàm/chọn trường - tránh tô nhầm module `str.`/`list.` dùng làm hàm.
const PRIMITIVE_TYPES = new Set([
  "int", "float", "bool", "str", "bytes", "path", "char", "list", "map", "set",
]);
const TYPE_CONTEXT_PREV = new Set([":", "->", "[", ",", "<", "(", "=", "is"]);

// Đơn vị measurement/duration - khớp lit.rs (SIZE dài trước theo kiểu find của Rust).
const SIZE_UNITS = ["kib", "mib", "gib", "tib", "kb", "mb", "gb", "tb", "b"];
const DURATION_UNITS = [
  ["ns", 0], ["us", 1], ["ms", 2], ["s", 3], ["m", 4], ["h", 5], ["d", 6], ["w", 7],
];

const IDENT_RE = /[\p{XID_Start}_][\p{XID_Continue}]*/uy;
const UPPER_RE = /\p{Lu}/u;

const isDigit = (c) => c >= "0" && c <= "9";
const cpLen = (s, i) => (s.codePointAt(i) > 0xffff ? 2 : 1);
const isHexDigit = (c) =>
  isDigit(c) || (c >= "a" && c <= "f") || (c >= "A" && c <= "F");

// ---- Chuỗi: nhận diện đầu chuỗi theo quoted.rs ----
function parseStringOpen(src, i) {
  if (src.startsWith('r"""', i)) return { len: 4, close: '"""', escapes: false, interp: false, multiline: true };
  if (src.startsWith('r"', i)) return { len: 2, close: '"', escapes: false, interp: false, multiline: false };
  if (src.startsWith('b"', i)) return { len: 2, close: '"', escapes: true, interp: false, multiline: false };
  if (src.startsWith('p"', i)) return { len: 2, close: '"', escapes: false, interp: true, multiline: false };
  if (src.startsWith('"""', i)) return { len: 3, close: '"""', escapes: true, interp: true, multiline: true };
  if (src[i] === '"') return { len: 1, close: '"', escapes: true, interp: true, multiline: false };
  return null;
}

/** Biên cuối của ký tự `'a'` (đúng một scalar, không escape như lexer thật); -1 nếu không đóng. */
function scanCharEnd(src, i) {
  let j = i + 1;
  while (j < src.length) {
    const c = src[j];
    if (c === "'") return j + 1;
    if (c === "\n" || c === "\r") return -1;
    j += cpLen(src, j);
  }
  return -1;
}

/** Tìm `}` đóng nội suy bắt đầu tại src[i]=='{' (đếm độ sâu, bỏ qua chuỗi/con trong). */
function findInterpEnd(src, i, multiline, nest = 0) {
  if (nest > 80) {
    // Nội suy lồng quá sâu (chỉ khi dán mã lạ): đếm ngoặc thô, không đệ quy -
    // thà lệch biên một chút còn hơn tràn ngăn xếp làm hỏng cả ô soạn.
    let d = 0;
    while (i < src.length) {
      if (src[i] === "{") d++;
      else if (src[i] === "}") { d--; if (d === 0) return i + 1; }
      i++;
    }
    return -1;
  }
  let depth = 0;
  while (i < src.length) {
    const open = parseStringOpen(src, i);
    if (open) { i = scanQuotedEnd(src, i, nest + 1); continue; }
    const c = src[i];
    if (c === "'") {
      const e = scanCharEnd(src, i);
      i = e > 0 ? e : i + 1;
      continue;
    }
    if (c === "#") {
      while (i < src.length && src[i] !== "\n") i++;
      continue;
    }
    if (!multiline && c === "\n") return -1;
    if (c === "{") depth++;
    else if (c === "}") {
      depth--;
      if (depth === 0) return i + 1;
    } else if (c === "\\") {
      i++;
      if (i < src.length) i += cpLen(src, i);
      continue;
    }
    i += cpLen(src, i);
  }
  return -1;
}

/** Biên cuối (đã đóng hoặc tới cuối dòng/tệp) của chuỗi bắt đầu tại `start`. */
function scanQuotedEnd(src, start, nest = 0) {
  const info = parseStringOpen(src, start);
  if (!info) return start + 1;
  let i = start + info.len;
  while (i < src.length) {
    if (src.startsWith(info.close, i)) return i + info.close.length;
    const c = src[i];
    if (!info.multiline && c === "\n") return i;
    if (info.escapes && c === "\\") {
      i++;
      if (i < src.length) i += cpLen(src, i);
      continue;
    }
    if (info.interp && c === "{") {
      if (src[i + 1] === "{") { i += 2; continue; }
      const e = findInterpEnd(src, i, info.multiline, nest);
      if (e < 0) return info.multiline ? src.length : i;
      i = e;
      continue;
    }
    i += cpLen(src, i);
  }
  return src.length;
}

/** HTML cho một chuỗi: phần văn bản màu chuỗi, `{expr}` nội suy được tô như mã thường. */
function highlightString(src, start, nest = 0) {
  const info = parseStringOpen(src, start);
  const end = scanQuotedEnd(src, start);
  let html = span("tok-str", src.slice(start, start + info.len));
  let buf = ""; // đoạn chữ liên tục cùng màu chuỗi - gộp lại thay vì một span mỗi ký tự
  const flush = () => { if (buf) { html += span("tok-str", buf); buf = ""; } };
  let i = start + info.len;
  while (i < end) {
    if (src.startsWith(info.close, i)) {
      buf += info.close;
      i += info.close.length;
      break;
    }
    const c = src[i];
    if (info.escapes && c === "\\") {
      const j = Math.min(i + 1 + (i + 1 < end ? cpLen(src, i + 1) : 0), end);
      buf += src.slice(i, j);
      i = j;
      continue;
    }
    if (info.interp && c === "{") {
      if (src[i + 1] === "{") {
        buf += "{{";
        i += 2;
        continue;
      }
      const e = findInterpEnd(src, i, info.multiline, nest);
      if (e < 0 || e > end) {
        buf += src.slice(i, end);
        i = end;
        break;
      }
      flush();
      html += span("tok-interp", "{");
      html += highlightCode(src.slice(i + 1, e - 1), nest + 1);
      html += span("tok-interp", "}");
      i = e;
      continue;
    }
    const j = i + cpLen(src, i);
    buf += src.slice(i, j);
    i = j;
  }
  flush();
  return { html, end };
}

// ---- Số: khớp scan_number của lexer thật ----
function scanDurationLen(src, pos) {
  let rel = 0;
  let lastRank = null;
  for (;;) {
    const found = DURATION_UNITS.find(([u]) => src.startsWith(u, pos + rel));
    if (!found) return 0;
    const [unit, rank] = found;
    if (lastRank !== null && rank >= lastRank) return rel;
    rel += unit.length;
    lastRank = rank;
    const digitStart = rel;
    while (isDigit(src[pos + rel])) rel++;
    if (rel === digitStart) return rel;
    const nextOk = DURATION_UNITS.some(([u, r]) => r < lastRank && src.startsWith(u, pos + rel));
    if (!nextOk) return digitStart;
  }
}

function scanNumberEnd(src, start) {
  let j = start;
  let radix = 10;
  if (src.startsWith("0x", j) && isHexDigit(src[j + 2])) {
    radix = 16;
    j += 2;
    while (isHexDigit(src[j]) || src[j] === "_") j++;
  } else if (src.startsWith("0b", j) && (src[j + 2] === "0" || src[j + 2] === "1")) {
    radix = 2;
    j += 2;
    while (src[j] === "0" || src[j] === "1" || src[j] === "_") j++;
  } else {
    while (isDigit(src[j]) || src[j] === "_") j++;
  }

  let isFloat = false;
  if (radix === 10) {
    // `.` là thập phân chỉ khi ngay sau là chữ số (`1..2` không phải float,
    // `5.bit_or` là INT + method - theo R19c của lexer thật).
    if (src[j] === "." && isDigit(src[j + 1])) {
      isFloat = true;
      j++;
      while (isDigit(src[j])) j++;
      while (src[j] === "_" && isDigit(src[j + 1])) { j += 2; while (isDigit(src[j])) j++; }
    }
    if (src[j] === "e" || src[j] === "E") {
      let k = j + 1;
      if (src[k] === "+" || src[k] === "-") k++;
      if (isDigit(src[k])) {
        while (isDigit(src[k])) k++;
        j = k;
        isFloat = true;
      }
    }
  }

  if (src.startsWith("pct", j)) return j + 3;
  if (isFloat) return j;
  for (const u of SIZE_UNITS) if (src.startsWith(u, j)) return j + u.length;
  const dur = scanDurationLen(src, j);
  return dur > 0 ? j + dur : j;
}

// ---- Quét mã nguồn (script mode) ----
function highlightCode(src, nest = 0) {
  if (nest > 80) return escHtml(src); // lồng quá sâu: trơn nhưng không vỡ ô soạn
  let html = "";
  let i = 0;
  let prev = ""; // token/dấu câu đáng kể gần nhất (cho ngữ cảnh kiểu ở dưới)
  while (i < src.length) {
    const c = src[i];

    if (c === " " || c === "\t" || c === "\n" || c === "\r") {
      html += escHtml(c);
      i++;
      continue;
    }

    if (c === "#") {
      let j = i;
      while (j < src.length && src[j] !== "\n" && src[j] !== "\r") j += cpLen(src, j);
      html += span("tok-com", src.slice(i, j));
      i = j;
      prev = "";
      continue;
    }

    if (parseStringOpen(src, i)) {
      const r = highlightString(src, i, nest);
      html += r.html;
      i = r.end;
      prev = '"';
      continue;
    }

    if (c === "'") {
      const e = scanCharEnd(src, i);
      if (e > 0) {
        html += span("tok-str", src.slice(i, e));
        i = e;
      } else {
        html += escHtml(c);
        i++;
      }
      prev = "'";
      continue;
    }

    if (isDigit(c)) {
      const e = scanNumberEnd(src, i);
      html += span("tok-num", src.slice(i, e));
      i = e;
      prev = "0";
      continue;
    }

    if (src.startsWith("->", i)) {
      html += escHtml("->");
      i += 2;
      prev = "->";
      continue;
    }

    IDENT_RE.lastIndex = i;
    const m = IDENT_RE.exec(src);
    if (m) {
      const text = m[0];
      const e = i + text.length;
      let cls = null;
      if (KEYWORDS.has(text)) cls = "tok-kw";
      else if (text === "test" && /^\s+fn(?![\p{XID_Continue}_])/u.test(src.slice(e))) cls = "tok-kw";
      else if (text === "set" && src[e] === "{") cls = "tok-kw";
      else if (UPPER_RE.test(String.fromCodePoint(src.codePointAt(i)))) cls = "tok-type";
      else if (
        PRIMITIVE_TYPES.has(text) && TYPE_CONTEXT_PREV.has(prev) &&
        src[e] !== "." && src[e] !== "("
      ) cls = "tok-type";
      else if (src[e] === "(") cls = "tok-fn";
      html += cls ? span(cls, text) : escHtml(text);
      prev = text;
      i = e;
      continue;
    }

    const len = cpLen(src, i);
    html += escHtml(src.slice(i, i + len));
    prev = src.slice(i, i + len);
    i += len;
  }
  return html;
}

/** Tô cú pháp một đoạn mã nguồn thành HTML đã escape (an toàn cho innerHTML). */
export function highlightHtml(src) {
  return highlightCode(src);
}

/** Gắn tay kéo đổi chiều cao cho khung soạn: dải kéo ở đáy `.editor-shell`
 *  (role=separator, kéo chuột/cảm ứng hoặc phím mũi tên; nhấp đúp để về cao
 *  mặc định của CSS). Chiều cao áp thẳng lên `.editor-body`; gutter và lớp
 *  tô sáng cao 100% theo nó nên không cần đồng bộ thêm. Gọi nhiều lần trên
 *  cùng một khung chỉ gắn một tay kéo. */
function ganTayKeoChieuCao(textarea) {
  const body = textarea.closest(".editor-body");
  const shell = textarea.closest(".editor-shell");
  if (!body || !shell || body.dataset.resizeGan === "1") return;
  body.dataset.resizeGan = "1";
  const MIN = 96;
  const defaultH = Math.round(body.getBoundingClientRect().height);
  const maxBound = Math.max(defaultH, Math.floor(window.innerHeight * 0.8));
  const clamp = (v) => Math.min(maxBound, Math.max(MIN, Math.round(v)));
  const handle = document.createElement("div");
  handle.className = "editor-resize-handle";
  handle.setAttribute("role", "separator");
  handle.setAttribute("aria-orientation", "horizontal");
  handle.setAttribute("aria-label", t("resizeEditorHeight"));
  handle.title = t("resizeEditorHeight");
  handle.tabIndex = 0;
  shell.appendChild(handle);
  const paint = (h) => {
    handle.setAttribute("aria-valuemin", String(MIN));
    handle.setAttribute("aria-valuemax", String(maxBound));
    handle.setAttribute("aria-valuenow", String(h));
    handle.setAttribute("aria-valuetext", h + "px");
  };
  // Đặt đủ thuộc tính ARIA ngay từ đầu (không qua apply để giữ nguyên chiều
  // cao CSS mặc định, kể cả khi mặc định cao hơn 80% màn hình thấp).
  paint(clamp(defaultH));
  const apply = (v) => {
    const h = clamp(v);
    body.style.height = h + "px";
    paint(h);
    return h;
  };
  const current = () => body.getBoundingClientRect().height;
  let dragging = null;
  handle.addEventListener("pointerdown", (ev) => {
    if (ev.button !== 0) return;
    dragging = { y: ev.clientY, h: current() };
    try { handle.setPointerCapture(ev.pointerId); } catch { /* trình duyệt cũ */ }
    shell.classList.add("editor-dragging");
    ev.preventDefault();
  });
  handle.addEventListener("pointermove", (ev) => {
    if (!dragging) return;
    apply(dragging.h + (ev.clientY - dragging.y));
  });
  const endDrag = () => {
    if (!dragging) return;
    dragging = null;
    shell.classList.remove("editor-dragging");
  };
  handle.addEventListener("pointerup", endDrag);
  handle.addEventListener("pointercancel", endDrag);
  handle.addEventListener("keydown", (ev) => {
    let step = 0;
    if (ev.key === "ArrowDown") step = 16;
    else if (ev.key === "ArrowUp") step = -16;
    else if (ev.key === "PageDown") step = 80;
    else if (ev.key === "PageUp") step = -80;
    else if (ev.key === "Home") { apply(defaultH); ev.preventDefault(); ev.stopPropagation(); return; }
    else if (ev.key === "End") { apply(maxBound); ev.preventDefault(); ev.stopPropagation(); return; }
    else return;
    apply(current() + step);
    // stopPropagation: phím mũi tên ở tay kéo không được lọt ra handler
    // toàn cục (ví dụ mini-game chèn bước đi theo mũi tên).
    ev.preventDefault();
    ev.stopPropagation();
  });
  handle.addEventListener("dblclick", () => apply(defaultH));
}

/** Gắn lớp tô cú pháp overlay cho một textarea: pre ở sau, đồng bộ cuộn + nhập liệu.
 *  Tay kéo chiều cao mặc định bật ở mọi khung soạn (sân chơi chính, widget
 *  nhúng trong tour/guide, mini-game); `opts.resizable === false` mới tắt. */
export function mountTextareaHighlight(textarea, pre, opts) {
  const render = () => { pre.innerHTML = highlightHtml(textarea.value) + "\n"; };
  textarea.addEventListener("input", render);
  textarea.addEventListener("scroll", () => {
    pre.scrollTop = textarea.scrollTop;
    pre.scrollLeft = textarea.scrollLeft;
  });
  if (!opts || opts.resizable !== false) ganTayKeoChieuCao(textarea);
  render();
  return render;
}

/** Đặt con trỏ ở đầu dòng `line` (1-based) trong textarea và cuộn tới gần đó.
 *  Dùng cho nút "tới dòng lỗi": chẩn đoán runtime có dạng `file:dòng:cột` ở
 *  mọi ngôn ngữ nên parse được thống nhất phía client. */
export function gotoLine(textarea, line) {
  const lines = textarea.value.split("\n");
  const target = Math.min(Math.max(1, line | 0), lines.length);
  let pos = 0;
  for (let i = 0; i < target - 1; i++) pos += lines[i].length + 1;
  textarea.focus();
  textarea.setSelectionRange(pos, pos);
  textarea.scrollTop = Math.max(0, (target - 1) * 24 - textarea.clientHeight / 2);
}

/** Bỏ dòng SPDX/Copyright ở đầu mã mẫu để người học thấy code sạch. */
export function stripLicenseHeader(code) {
  const lines = String(code).split("\n");
  let i = 0;
  while (i < lines.length && /^#\s*(SPDX-License-Identifier|Copyright)\b/i.test(lines[i])) i++;
  while (i < lines.length && lines[i].trim() === "") i++;
  return lines.slice(i).join("\n");
}

/** Chép văn bản vào bộ nhớ tạm (Clipboard API, dự phòng bằng cách chọn ô tạm). */
export async function copyToClipboard(text) {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch { /* xuống đường dự phòng bên dưới */ }
  try {
    const ta = document.createElement("textarea");
    ta.value = text;
    ta.style.position = "fixed";
    ta.style.opacity = "0";
    document.body.appendChild(ta);
    ta.focus();
    ta.select();
    const ok = document.execCommand("copy");
    ta.remove();
    return ok;
  } catch {
    return false;
  }
}

const COPY_ICON_SVG =
  '<svg class="copy-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>' +
  '<svg class="check-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>';

function ganNutCopy(pre) {
  const parent = pre.parentElement;
  let host = parent && (parent.classList.contains("code-lines") || parent.classList.contains("code-wrap"))
    ? parent : null;
  if (host && host.querySelector(":scope > .btn-copy-code")) return;
  const codeEl = pre.querySelector("code");
  if (!host) {
    host = document.createElement("div");
    host.className = "code-wrap";
    pre.before(host);
    host.appendChild(pre);
  }
  // Icon nằm trong góc phải trên của khung, KHÔNG nằm trong vùng cuộn ngang
  // của <pre> - nếu để trong pre, icon sẽ trôi theo nội dung khi vuốt ngang.
  pre.classList.add("has-copy");
  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "btn-copy-code";
  btn.title = COPY_BLOCK[0];
  btn.setAttribute("aria-label", COPY_BLOCK[0]);
  btn.innerHTML = COPY_ICON_SVG;
  btn.addEventListener("click", async () => {
    const ok = await copyToClipboard(codeEl ? codeEl.textContent : pre.textContent);
    btn.classList.toggle("copied", ok);
    btn.title = ok ? COPY_BLOCK[1] : COPY_BLOCK[2];
    setTimeout(() => {
      btn.classList.remove("copied");
      btn.title = COPY_BLOCK[0];
    }, 1200);
  });
  host.appendChild(btn);
}

/** Bọc khối mã tĩnh nhiều dòng với cột số hàng ở bên trái (đồng bộ dòng dọc). */
function ganSoHang(pre) {
  if (pre.classList.contains("has-line-numbers")) return;
  const codeEl = pre.querySelector("code");
  const text = codeEl ? codeEl.textContent : pre.textContent;
  const lines = text.replace(/\n$/, "").split("\n");
  if (lines.length < 2) return;
  const wrap = document.createElement("div");
  wrap.className = "code-lines";
  const gutter = document.createElement("div");
  gutter.className = "code-gutter";
  gutter.setAttribute("aria-hidden", "true");
  gutter.textContent = lines.map((_, i) => String(i + 1)).join("\n");
  pre.before(wrap);
  wrap.appendChild(gutter);
  wrap.appendChild(pre);
  pre.classList.add("has-line-numbers");
}

/** Tô màu mọi khối mã tĩnh `<pre class="code"><code>…` trong phạm vi doc, kèm nút sao chép. */
export function highlightStaticBlocks(doc = document) {
  for (const code of doc.querySelectorAll("pre.code code")) {
    code.innerHTML = highlightHtml(code.textContent);
  }
  for (const pre of doc.querySelectorAll("pre.code")) {
    ganSoHang(pre);
  }
  for (const pre of doc.querySelectorAll("pre.code, .install-vi pre")) {
    ganNutCopy(pre);
  }
}
