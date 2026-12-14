// playground.js - widget playground nhúng vào trang guide/tour (VD-589).
// Mỗi khối `.pg-embed` trở thành một ô soạn + nút Chạy + khung kết quả thu gọn,
// chạy bằng cùng một Worker dùng chung (hàng đợi tuần tự, timeout cứng thì tạo
// lại worker). Mã nguồn ban đầu lấy theo thứ tự: data-lesson (examples.json),
// <template class="pg-source"> trong khối, rồi rỗng.
// Web luôn chạy bằng VM (không có bộ chọn engine trong widget).
import { mountTextareaHighlight, highlightStaticBlocks, copyToClipboard, stripLicenseHeader, gotoLine } from "./highlight.js";
import { pageLang, t, tf, workerErrorText } from "./i18n.js";

const CONFIG = await (async () => {
  try {
    const r = await fetch(new URL("./playground.json", import.meta.url));
    if (r.ok) return await r.json();
  } catch { /* mặc định bên dưới */ }
  return {};
})();
const TIMEOUT_MS = CONFIG.timeoutMs ?? 10000;
const SOURCE_MAX_BYTES = CONFIG.sourceMaxBytes ?? 64 * 1024;
const OUT_CAP_BYTES = CONFIG.outputCapBytes ?? 256 * 1024;
const WASM_URL = new URL(CONFIG.wasmUrl || "./vis-wasm-run.wasm", import.meta.url).href;
const ENGINE = "vm";
const PAGE_LANG = pageLang();

let lessonsPromise = null;
function loadLessons() {
  if (!lessonsPromise) {
    lessonsPromise = (async () => {
      try {
        const r = await fetch(new URL("./examples.json", import.meta.url));
        if (!r.ok) return [];
        const lessons = await r.json();
        if (PAGE_LANG !== "vi") {
          try {
            const ri = await fetch(new URL("./examples-i18n.json", import.meta.url));
            if (ri.ok) {
              const ov = await ri.json();
              for (const l of lessons) {
                const o = ov[l.id]?.[PAGE_LANG];
                if (o) {
                  if (o.title) l.title = o.title;
                  if (o.description) l.description = o.description;
                  if (o.code) l.code = o.code;
                }
              }
            }
          } catch { /* giữ nguyên bản vi */ }
        }
        return lessons;
      } catch { return []; }
    })();
  }
  return lessonsPromise;
}

// ---------- Worker dùng chung: một worker, hàng đợi tuần tự ----------
let worker = null;
let workerReady = false;
let workerPromise = null;
let seq = 0;
let currentJob = null; // {id, resolve, timer}
const embedStatuses = new Set(); // cập nhật "sẵn sàng" thật cho mọi pill khi worker dùng chung xong

function spawnWorker() {
  workerPromise = new Promise((resolve) => {
    try { if (worker) worker.terminate(); } catch { /* bỏ qua */ }
    workerReady = false;
    worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
    const onMsg = (ev) => {
      const msg = ev.data || {};
      if (msg.type === "ready") {
        workerReady = true;
        embedStatuses.forEach((s) => {
          if (!s.dataset.state) { s.textContent = t("ready"); s.dataset.state = "ready"; }
        });
        worker.removeEventListener("message", onMsg);
        worker.addEventListener("message", onWorkerMessage);
        resolve(true);
      } else if (msg.type === "init-error") {
        worker.removeEventListener("message", onMsg);
        resolve(false);
      }
    };
    worker.addEventListener("message", onMsg);
    worker.onerror = () => {
      worker.removeEventListener("message", onMsg);
      if (currentJob) { clearTimeout(currentJob.timer); currentJob.resolve({ error: t("workerError") }); currentJob = null; }
      // Không spawn lại ngay (tránh vòng lặp spawn khi init hỏng liên tục) -
      // lượt chạy kế tiếp tự spawn lười ở đầu task.
      worker = null;
      workerReady = false;
      resolve(false);
    };
    worker.postMessage({ type: "init", wasmUrl: WASM_URL, outCapBytes: OUT_CAP_BYTES });
  });
  return workerPromise;
}

function onWorkerMessage(ev) {
  const msg = ev.data || {};
  if (!currentJob || msg.id !== currentJob.id) return;
  const job = currentJob;
  currentJob = null;
  clearTimeout(job.timer);
  if (msg.type === "run-done") job.resolve(msg);
  else job.resolve({ error: workerErrorText(msg) });
}

let queueTail = Promise.resolve();
function runSource(source) {
  const task = async () => {
    if (!worker || !workerReady) {
      const ok = await spawnWorker();
      if (!ok || !workerReady) return { error: t("workerInitError") };
    }
    const id = ++seq;
    return await new Promise((resolve) => {
      currentJob = { id, resolve, timer: null };
      currentJob.timer = setTimeout(() => {
        if (currentJob && currentJob.id === id) {
          currentJob = null;
          // Worker đang kẹt trong lượt vô hạn: terminate nó, nhưng KHÔNG spawn ngay -
          // lượt chờ kế tiếp tự spawn ở đầu task (spawn eager ở đây bị lượt sau
          // terminate mất worker vừa tạo, tốn một vòng init thừa).
          try { if (worker) worker.terminate(); } catch { /* bỏ qua */ }
          worker = null;
          workerReady = false;
          resolve({ timeout: true });
        }
      }, TIMEOUT_MS);
      worker.postMessage({ type: "run", id, source, engine: ENGINE, lang: PAGE_LANG });
    });
  };
  const p = queueTail.then(task, task);
  queueTail = p.then(() => {}, () => {});
  return p;
}

// ---------- Gắn widget vào từng khối .pg-embed ----------
function el(tag, cls, text) {
  const e = document.createElement(tag);
  if (cls) e.className = cls;
  if (text != null) e.textContent = text;
  return e;
}

const COPY_ICON_SVG =
  '<svg class="copy-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/></svg>' +
  '<svg class="check-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" aria-hidden="true"><path d="M20 6 9 17l-5-5"/></svg>';

async function mountEmbed(box) {
  const lessonId = box.dataset.lesson || "";
  const tpl = box.querySelector("template.pg-source");
  const presetTpls = [...box.querySelectorAll("template.pg-source")];
  const title = box.dataset.title || "";

  const head = el("div", "pg-title");
  head.append(document.createTextNode((title || t("tryHere")) + " "));
  const small = el("small");
  small.textContent = t("wasmNoInstall");
  head.appendChild(small);

  const stack = el("div", "editor-stack");
  const ta = document.createElement("textarea");
  ta.spellcheck = false;
  ta.setAttribute("aria-label", t("sourceLabel"));
  const pre = el("pre", "highlight");
  pre.setAttribute("aria-hidden", "true");
  stack.append(pre, ta);
  const playBtn = el("button", "btn-play-overlay", "▶");
  playBtn.type = "button";
  playBtn.title = t("runTitle");
  playBtn.setAttribute("aria-label", t("runSource"));
  const copyBtn = el("button", "btn-copy-icon");
  copyBtn.type = "button";
  copyBtn.title = t("copyCode");
  copyBtn.setAttribute("aria-label", t("copyCode"));
  copyBtn.innerHTML = COPY_ICON_SVG;
  copyBtn.addEventListener("click", async () => {
    const ok = await copyToClipboard(ta.value);
    copyBtn.classList.toggle("copied", ok);
    copyBtn.title = ok ? t("copiedCode") : t("copyFailed");
    status.textContent = ok ? t("copiedCode") : t("copyFailed");
    status.dataset.state = ok ? "ready" : "error";
    setTimeout(() => { copyBtn.classList.remove("copied"); copyBtn.title = t("copyCode"); }, 1200);
  });
  const tools = el("span", "editor-tools");
  tools.append(copyBtn, playBtn);
  const toolbar = el("div", "editor-toolbar");
  const tbLabel = el("span", "editor-toolbar-label", "ViScript · .vis");
  toolbar.append(tbLabel, tools);
  const gutter = el("div", "gutter", "1");
  gutter.setAttribute("aria-hidden", "true");
  const body = el("div", "editor-body");
  body.append(gutter, stack);
  const shell = el("div", "editor-shell");
  shell.append(toolbar, body);

  const row = el("div", "runrow");
  const status = el("span", "status-pill", t("startingWorker"));
  status.setAttribute("role", "status");
  embedStatuses.add(status);
  row.append(status);
  const gotoBtn = el("button", "btn-ghost btn-goto-line", "");
  gotoBtn.type = "button";
  gotoBtn.hidden = true;
  gotoBtn.addEventListener("click", () => gotoLine(ta, Number(gotoBtn.dataset.line || 1)));
  row.append(gotoBtn);

  const out = el("pre", "out");
  out.hidden = true;

  // Nhiều preset trong một embed: hàng tab chuyển mã mẫu tức thì (hero trang chủ).
  let presetRow = null;
  if (!lessonId && presetTpls.length > 1) {
    presetRow = el("div", "pg-presets");
    presetRow.setAttribute("role", "tablist");
    presetRow.setAttribute("aria-label", t("sampleCodes"));
    for (let idx = 0; idx < presetTpls.length; idx++) {
      const pt = presetTpls[idx];
      const b = el("button", "pg-preset-tab", pt.dataset.title || box.dataset.title || "");
      b.type = "button";
      b.setAttribute("role", "tab");
      b.setAttribute("aria-selected", idx === 0 ? "true" : "false");
      b.tabIndex = idx === 0 ? 0 : -1;
      b.addEventListener("click", () => {
        ta.value = stripLicenseHeader(pt.content.textContent.replace(/^\n/, ""));
        ta.rows = Math.min(Math.max(ta.value.split("\n").length, 4), 14);
        ta.dispatchEvent(new Event("input", { bubbles: true }));
        presetRow.querySelectorAll(".pg-preset-tab").forEach((x) => {
          x.classList.toggle("active", x === b);
          x.setAttribute("aria-selected", String(x === b));
          x.tabIndex = x === b ? 0 : -1;
        });
      });
      presetRow.appendChild(b);
    }
    presetRow.firstChild?.classList.add("active");
    presetRow.addEventListener("keydown", (ev) => {
      const tabs = [...presetRow.querySelectorAll(".pg-preset-tab")];
      const cur = tabs.indexOf(document.activeElement);
      if (cur < 0) return;
      let next = null;
      if (ev.key === "ArrowRight") next = tabs[(cur + 1) % tabs.length];
      else if (ev.key === "ArrowLeft") next = tabs[(cur - 1 + tabs.length) % tabs.length];
      else if (ev.key === "Home") next = tabs[0];
      else if (ev.key === "End") next = tabs[tabs.length - 1];
      if (!next) return;
      ev.preventDefault();
      next.focus();
      next.click();
    });
  }
  box.replaceChildren(head, ...(presetRow ? [presetRow] : []), shell, row, out);
  // Prewarm worker dùng chung khi người đọc chạm/rê vào khung (như sân chơi
  // chính) để lần Chạy đầu ở tour không chịu trọn độ trễ tải WASM.
  for (const evName of ["pointerenter", "focusin"]) {
    box.addEventListener(evName, () => { if (!worker) spawnWorker(); }, { once: true });
  }

  let initial = "";
  if (tpl) initial = tpl.content.textContent.replace(/^\n/, "");
  if (lessonId) {
    const lessons = await loadLessons();
    const found = lessons.find((x) => x.id === lessonId);
    if (found) {
      initial = found.code;
      if (!title) head.firstChild.textContent = found.title + " ";
    }
  }
  initial = stripLicenseHeader(initial);
  ta.value = initial;
  ta.rows = Math.min(Math.max(initial.split("\n").length, 4), 14);
  mountTextareaHighlight(ta, pre, { resizable: !lessonId });
  const syncGutter = () => {
    const lines = ta.value.split("\n").length;
    let g = "";
    for (let i = 1; i <= lines; i++) g += i + "\n";
    gutter.textContent = g;
    gutter.scrollTop = ta.scrollTop;
  };
  ta.addEventListener("input", syncGutter);
  ta.addEventListener("scroll", syncGutter);
  syncGutter();

  function scrollToOut() {
    if (out.hidden) return;
    const r = out.getBoundingClientRect();
    if (r.top >= 0 && r.bottom <= window.innerHeight) return;
    out.scrollIntoView({ behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "center" });
  }

  let widgetBusy = false;
  async function doRun() {
    if (widgetBusy) return; // Ctrl+Enter không xếp lượt trùng khi đang chạy
    widgetBusy = true;
    try {
      await doRunInner();
    } finally {
      widgetBusy = false;
    }
  }

  async function doRunInner() {
    const source = ta.value;
    if (new TextEncoder().encode(source).length > SOURCE_MAX_BYTES) {
      out.hidden = false;
      out.textContent = tf("sourceTooLarge", SOURCE_MAX_BYTES);
      out.classList.add("has-error");
      gotoBtn.hidden = true;
      requestAnimationFrame(scrollToOut);
      return;
    }
    playBtn.disabled = true;
    status.textContent = t("running");
    delete status.dataset.state;
    out.hidden = false;
    out.classList.remove("has-error");
    out.textContent = "";
    let r;
    try {
      r = await runSource(source);
    } finally {
      // Kể cả khi await ném lỗi: không để nút Chạy kẹt disabled.
      playBtn.disabled = false;
    }
    if (r.timeout) {
      out.textContent = t("timeoutText").replace("%s", TIMEOUT_MS / 1000);
      out.classList.add("has-error");
      status.textContent = t("timeoutBadge"); status.dataset.state = "error";
    } else if (r.error) {
      out.textContent = r.error;
      out.classList.add("has-error");
      status.textContent = t("runError"); status.dataset.state = "error";
    } else {
      out.textContent = (r.stdout || "") + (r.stderr ? "\n" + r.stderr : "");
      if (r.stderr && r.exit !== 0) out.classList.add("has-error");
      status.textContent = "exit " + r.exit + " · " + r.runMs + " ms";
      status.dataset.state = r.exit === 0 ? "ready" : "error";
    }
    const errLine = ((r && r.stderr) || "").match(/:(\d+):(\d+):/);
    if (r && r.exit !== 0 && errLine && Number(errLine[1]) > 0) {
      gotoBtn.hidden = false;
      gotoBtn.textContent = tf("gotoLine", errLine[1]);
      gotoBtn.dataset.line = errLine[1];
    } else {
      gotoBtn.hidden = true;
    }
    requestAnimationFrame(scrollToOut);
  }
  playBtn.addEventListener("click", doRun);
  ta.addEventListener("keydown", (ev) => {
    if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") { ev.preventDefault(); doRun(); }
  });
}

for (const box of document.querySelectorAll(".pg-embed")) {
  mountEmbed(box);
}

// Tô màu các khối mã tĩnh trong guide (tour, bắt-đầu-nhanh, lỗi-thường-gặp…).
highlightStaticBlocks(document);
