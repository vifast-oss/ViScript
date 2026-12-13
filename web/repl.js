// repl.js — REPL từng dòng trên trang sân chơi (VD-592).
// Cơ chế cộng dồn theo khuôn `vis repl` native (crates/vis-cli/src/repl.rs,
// hàm Phien::xu_ly): giữ `committed` (mã đã chốt) + `committedOut`; mỗi lượt
// gửi `committed + khối ứng viên` chạy thật qua Worker; chỉ khi sạch (exit 0,
// stderr rỗng) mới chốt và chỉ hiện phần stdout thêm theo tiền tố đã chốt;
// lỗi thì không chốt, hiện chẩn đoán và giữ nguyên văn trong ô nhập.
// Worker riêng theo khuôn web/mini-game.js; giao thức với web/worker.js giữ
// nguyên (engine luôn vm), không sửa worker.js/app.js.
const CONFIG = await (async () => {
  try {
    const r = await fetch(new URL("./playground.json", import.meta.url));
    if (r.ok) return await r.json();
  } catch { /* dùng mặc định bên dưới */ }
  return {};
})();
const TIMEOUT_MS = CONFIG.timeoutMs ?? 10000;
const SOURCE_MAX_BYTES = CONFIG.sourceMaxBytes ?? 64 * 1024;
const OUT_CAP_BYTES = CONFIG.outputCapBytes ?? 256 * 1024;
const WASM_URL = new URL(CONFIG.wasmUrl || "./vis-wasm-run.wasm", import.meta.url).href;

import { t, tf } from "./i18n.js";
const $ = (id) => document.getElementById(id);
const els = { log: $("replLog"), input: $("replInput"), gutter: $("replGutter"), send: $("replSend"), reset: $("replReset"), status: $("replStatus") };

function syncReplGutter() {
  const lines = els.input.value.split("\n").length;
  let g = "";
  for (let i = 1; i <= lines; i++) g += i + "\n";
  els.gutter.textContent = g;
  els.gutter.scrollTop = els.input.scrollTop;
}

let committed = "";
let committedOut = "";
let busy = false;
let closed = false;
let forceNextSendFor = null; // nội dung khối đã bị chặn "chưa xong" lần trước
const history = [];
let historyIdx = -1; // bằng history.length nghĩa là đang ở bản nháp hiện tại
let draft = "";

function setStatus(text, state) {
  els.status.textContent = text;
  if (state) els.status.dataset.state = state;
  else delete els.status.dataset.state;
}

function scrollToReplLog() {
  const r = els.log.getBoundingClientRect();
  if (r.top >= 0 && r.bottom <= window.innerHeight) return;
  els.log.scrollIntoView({ behavior: "smooth", block: "center" });
}

function appendLog(text, cls) {
  for (const line of String(text).split("\n")) {
    const div = document.createElement("div");
    if (cls) div.className = cls;
    div.textContent = line;
    els.log.appendChild(div);
  }
  els.log.scrollTop = els.log.scrollHeight;
}

// ---------- Gom khối tối thiểu ----------
// Bỏ chuỗi "..." (kể cả chuỗi chưa đóng) và phần chú thích `#...` cuối dòng
// để dấu ngoặc trong chuỗi/chú thích không làm lệch số đếm.
function boChuoiVaChuThich(src) {
  let out = "", inStr = false;
  for (let i = 0; i < src.length; i++) {
    const ch = src[i];
    if (inStr) {
      if (ch === "\\") { i++; continue; }
      if (ch === '"') inStr = false;
      continue;
    }
    if (ch === '"') { inStr = true; continue; }
    if (ch === "#") { while (i < src.length && src[i] !== "\n") i++; if (i < src.length) out += "\n"; continue; }
    out += ch;
  }
  return { text: out, inStr };
}

function chuaXong(src) {
  const { text, inStr } = boChuoiVaChuThich(src);
  if (inStr) return "chuỗi chưa đóng";
  let depth = 0;
  for (const ch of text) {
    if (ch === "(" || ch === "[" || ch === "{") depth++;
    else if (ch === ")" || ch === "]" || ch === "}") depth--;
  }
  if (depth > 0) return "ngoặc chưa đóng";
  const lines = src.split("\n").filter((l) => l.trim() !== "");
  const last = lines.length ? lines[lines.length - 1].trim() : "";
  if (last.endsWith(":")) return "dòng cuối kết thúc bằng ':' (khối thụt lề)";
  return null;
}

// ---------- Worker (khuôn web/mini-game.js) ----------
let worker = null, workerReady = false, workerPromise = null, jobSeq = 0, currentJob = null;

function onWorkerMessage(ev) {
  const msg = ev.data || {};
  if (!currentJob || msg.id !== currentJob.id) return;
  const job = currentJob;
  currentJob = null;
  clearTimeout(job.timer);
  if (msg.type === "run-done") job.resolve(msg);
  else job.resolve({ error: msg.message || "lượt chạy lỗi" });
}

function spawnWorker() {
  return new Promise((resolve) => {
    try { if (worker) worker.terminate(); } catch { /* bỏ qua */ }
    workerReady = false;
    worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
    const onMsg = (ev) => {
      const msg = ev.data || {};
      if (msg.type === "ready") {
        workerReady = true;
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
      if (currentJob) { clearTimeout(currentJob.timer); currentJob.resolve({ error: "worker lỗi" }); currentJob = null; }
      worker = null; workerReady = false;
      resolve(false);
    };
    worker.postMessage({ type: "init", wasmUrl: WASM_URL, outCapBytes: OUT_CAP_BYTES });
  });
}

// Một worker dùng chung cho mọi lượt REPL; chỉ tải WASM khi người dùng thật sự
// gửi khối đầu tiên (hoặc rê/focus vào ô nhập), không tải ~1,5 MB lúc mở trang.
function ensureWorker() {
  if (worker && workerReady) return Promise.resolve(true);
  if (workerPromise) return workerPromise;
  workerPromise = spawnWorker().finally(() => { workerPromise = null; });
  return workerPromise;
}

async function runSource(source) {
  if (!worker || !workerReady) {
    const ok = await ensureWorker();
    if (!ok || !workerReady) return { error: "không khởi tạo được worker" };
  }
  const id = ++jobSeq;
  return await new Promise((resolve) => {
    currentJob = {
      id, resolve,
      timer: setTimeout(() => {
        if (currentJob && currentJob.id === id) {
          currentJob = null;
          try { if (worker) worker.terminate(); } catch { /* bỏ qua */ }
          worker = null; workerReady = false;
          resolve({ timeout: true });
        }
      }, TIMEOUT_MS),
    };
    worker.postMessage({ type: "run", id, source, engine: "vm", lang: (window.__pgLang || document.documentElement.lang || "vi").split("-")[0] });
  });
}

// ---------- Lệnh : của phiên ----------
const REPL_HELP = [
  ":help          trợ giúp",
  ":type <expr>   in kiểu tĩnh của biểu thức (bản web chưa hỗ trợ)",
  ":reset         xoá trạng thái phiên",
  ":quit          thoát",
  "Nút Gửi và Xoá phiên trên trang này làm cùng việc của :reset.",
];

function handleCommand(block) {
  const trimmed = block.trim();
  const cmd = trimmed.slice(1).split(/\s+/, 1)[0];
  appendLog("vis> " + trimmed, "repl-in");
  if (cmd === "help" || cmd === "h") {
    appendLog(REPL_HELP.join("\n"), "repl-note");
  } else if (cmd === "reset") {
    committed = ""; committedOut = ""; closed = false;
    appendLog("(đã xoá trạng thái)", "repl-note");
    setStatus(t("ready"), "ready");
  } else if (cmd === "quit" || cmd === "q") {
    committed = ""; committedOut = ""; closed = true;
    appendLog("(đã thoát phiên, bấm Xoá phiên hoặc tải lại trang để mở phiên mới)", "repl-note");
    setStatus(t("closed"), "");
  } else if (cmd === "type" || cmd === "t") {
    appendLog("vis repl: :type chưa hỗ trợ trên bản web, dùng vis repl ở máy thật", "repl-err");
  } else {
    appendLog("vis repl: lệnh lạ `:" + cmd + "` (dùng :help)", "repl-err");
  }
  els.input.value = "";
  syncReplGutter();
  forceNextSendFor = null;
}

// ---------- Một lượt gửi ----------
async function sendBlock() {
  if (busy) return;
  const block = els.input.value;
  if (block.trim() === "") return;
  if (closed) {
    appendLog("(phiên đã đóng, bấm Xoá phiên để mở phiên mới)", "repl-note");
    return;
  }
  if (block.trimStart().startsWith(":")) { handleCommand(block); return; }

  // Gom khối tối thiểu: chưa xong thì giữ bản nháp trong ô nhập, không gửi
  // Worker, trừ khi người dùng bấm Gửi lần hai với đúng nội dung đó.
  const reason = chuaXong(block);
  if (reason && forceNextSendFor !== block) {
    forceNextSendFor = block;
    setStatus(t("incomplete"), "");
    appendLog(`(chưa xong: ${reason}. Bản nháp vẫn trong ô nhập, bấm Gửi lần hai để chạy thử.)`, "repl-note");
    scrollToReplLog();
    return;
  }
  forceNextSendFor = null;

  const candidate = committed + (committed && !committed.endsWith("\n") ? "\n" : "")
    + block + (block.endsWith("\n") ? "" : "\n");
  if (new TextEncoder().encode(candidate).length > SOURCE_MAX_BYTES) {
    appendLog("vis> " + block.replace(/\n/g, "\n     "), "repl-in");
    appendLog(`source vượt ${SOURCE_MAX_BYTES} byte, không gửi lên worker`, "repl-err");
    setStatus(t("tooLong"), "error");
    scrollToReplLog();
    return;
  }

  if (history[history.length - 1] !== block) history.push(block);
  historyIdx = history.length;

  busy = true;
  els.send.disabled = true;
  els.reset.disabled = true;
  setStatus(t("running"), "");
  let r;
  try {
    r = await runSource(candidate);
  } catch (e) {
    r = { error: String((e && e.message || e)) };
  }
  busy = false;
  els.send.disabled = false;
  els.reset.disabled = false;

  appendLog("vis> " + block.replace(/\n/g, "\n     "), "repl-in");

  if (r.timeout) {
    appendLog(`Quá ${TIMEOUT_MS / 1000} giây, lượt chạy chưa hoàn tất (không chốt phiên).`, "repl-err");
    setStatus(t("timeoutNotCommitted"), "error");
    scrollToReplLog();
    return;
  }
  if (r.error) {
    appendLog(r.error, "repl-err");
    setStatus(t("runErrorNotCommitted"), "error");
    scrollToReplLog();
    return;
  }
  const stderr = r.stderr || "";
  if (r.exit !== 0 || stderr.trim() !== "") {
    // Lỗi: hiện nguyên văn chẩn đoán, KHÔNG chốt; giữ nguyên văn trong ô nhập.
    appendLog(stderr.trim() !== "" ? stderr.replace(/\n$/, "") : `vis repl: chương trình thoát ${r.exit}`, "repl-err");
    setStatus(tf("errorNotCommitted", r.exit), "error");
    scrollToReplLog();
    return;
  }
  // Sạch: chốt phiên, chỉ hiện phần stdout mới so với tiền tố đã chốt.
  const extra = r.stdout.startsWith(committedOut) ? r.stdout.slice(committedOut.length) : r.stdout;
  committed = candidate;
  committedOut = r.stdout;
  els.input.value = "";
  syncReplGutter();
  if (extra) appendLog(extra.replace(/\n$/, ""));
  setStatus(t("ready"), "ready");
  scrollToReplLog();
}

els.send.addEventListener("click", sendBlock);
els.input.addEventListener("keydown", (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") { ev.preventDefault(); sendBlock(); return; }
  if (ev.key === "ArrowUp" && els.input.selectionStart === 0 && historyIdx > 0) {
    ev.preventDefault();
    if (historyIdx === history.length) draft = els.input.value;
    historyIdx--;
    els.input.value = history[historyIdx];
    els.input.setSelectionRange(els.input.value.length, els.input.value.length);
  } else if (ev.key === "ArrowDown" && els.input.selectionStart === els.input.value.length && historyIdx < history.length) {
    ev.preventDefault();
    historyIdx++;
    els.input.value = historyIdx >= history.length ? draft : history[historyIdx];
    els.input.setSelectionRange(els.input.value.length, els.input.value.length);
  }
});
els.input.addEventListener("input", () => { forceNextSendFor = null; syncReplGutter(); });
els.input.addEventListener("scroll", syncReplGutter);

els.reset.addEventListener("click", () => {
  committed = "";
  committedOut = "";
  closed = false;
  forceNextSendFor = null;
  els.input.value = "";
  syncReplGutter();
  appendLog("(đã xoá trạng thái)", "repl-note");
  setStatus(t("ready"), "ready");
});

// ---------- Khởi tạo ----------
syncReplGutter();
appendLog("(phiên mới: gõ khối mã rồi bấm Gửi, Ctrl+Enter cũng gửi được)", "repl-note");
setStatus(t("ready"), "ready");

// Không tải WASM ngay khi mở trang: worker chỉ được tạo khi người dùng thật sự
// chạm/focus vào ô REPL hoặc bấm Gửi. Trên desktop, rê chuột vào ô nhập là đủ
// để prewarm; trên mobile, pointerdown xảy ra ngay trước click nên vẫn kịp.
let prewarmStarted = false;
function prewarmRepl() {
  if (prewarmStarted) return;
  prewarmStarted = true;
  if (!busy) setStatus(t("loadingWorker"), "");
  ensureWorker().then((ok) => {
    if (busy) return; // lượt Gửi đang tự quản lý trạng thái
    setStatus(ok ? t("ready") : t("workerInitError"), ok ? "ready" : "error");
  });
}
for (const t of [els.input, els.send]) {
  if (!t) continue;
  t.addEventListener("pointerenter", prewarmRepl, { once: true });
  t.addEventListener("focusin", prewarmRepl, { once: true });
  t.addEventListener("pointerdown", prewarmRepl, { once: true });
}
