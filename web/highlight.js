// highlight.js — scanner tô cú pháp dùng chung cho trang chính, widget nhúng
// và các khối mã tĩnh trong guide (VD-589, bổ sung theo yêu cầu chủ dự án).
// Mọi đoạn đều qua escHtml trước khi vào innerHTML; class là cố định theo loại token.

const escHtml = (s) =>
  s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");

const TOK_RE = /(#[^\n]*)|("(?:\\.|[^"\\\n])*")|\b(fn|let|var|return|if|elif|else|for|while|loop|match|type|enum|trait|impl|use|pub|async|const|break|continue|scope|test|cmd|alias|newtype|extern|in|and|or|not|true|false|none)\b|(\b\d[\w.]*\b)|(\b[A-Z][A-Za-z0-9_]*\b)/g;

/** Tô cú pháp một đoạn mã nguồn thành HTML đã escape (an toàn cho innerHTML). */
export function highlightHtml(src) {
  let html = "";
  let last = 0;
  for (const m of src.matchAll(TOK_RE)) {
    html += escHtml(src.slice(last, m.index));
    const cls = m[1] ? "tok-com" : m[2] ? "tok-str" : m[3] ? "tok-kw" : m[4] ? "tok-num" : "tok-type";
    html += `<span class="${cls}">${escHtml(m[0])}</span>`;
    last = m.index + m[0].length;
  }
  html += escHtml(src.slice(last));
  return html;
}

/** Gắn lớp tô cú pháp overlay cho một textarea: pre ở sau, đồng bộ cuộn + nhập liệu. */
export function mountTextareaHighlight(textarea, pre) {
  const render = () => { pre.innerHTML = highlightHtml(textarea.value) + "\n"; };
  textarea.addEventListener("input", render);
  textarea.addEventListener("scroll", () => {
    pre.scrollTop = textarea.scrollTop;
    pre.scrollLeft = textarea.scrollLeft;
  });
  render();
  return render;
}

/** Tô màu mọi khối mã tĩnh `<pre class="code"><code>…` trong phạm vi doc. */
export function highlightStaticBlocks(doc = document) {
  for (const code of doc.querySelectorAll("pre.code code")) {
    code.innerHTML = highlightHtml(code.textContent);
  }
}
