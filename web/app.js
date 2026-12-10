// app.js — main thread của playground (VD-589: giao diện mới, logic worker giữ nguyên).
// Sở hữu vòng đời Worker: tạo một Worker, timeout cứng mỗi lượt chạy thì
// terminate + tạo Worker mới (khách đồng bộ nên chính Worker không tự cắt được).
// Giới hạn lượt chạy đọc từ playground.json cùng thư mục (build ghi thêm wasmUrl
// vào bản dist); không tải được cấu hình thì dùng mặc định dưới đây.
// Engine mặc định: VM (playground.json "defaultEngine", thiếu thì "vm").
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
const DEFAULT_ENGINE = CONFIG.defaultEngine === "interp" ? "interp" : "vm";

const $ = (id) => document.getElementById(id);
const els = {
  source: $("source"), engine: $("engine"), run: $("run"), lesson: $("lesson"),
  status: $("status"), stdout: $("stdout"), stderr: $("stderr"), exit: $("exit"),
  gutter: $("gutter"), highlight: $("highlight"),
  lessonList: $("lessonList"), lessonFilter: $("lessonFilter"),
  lessonDesc: $("lessonDesc"), lessonTitle: $("lessonTitle"), lessonText: $("lessonText"),
  engineChip: $("engineChip"),
};

// ---- Engine: segmented control đồng bộ hai chiều với <select id="engine"> ----
function setEngine(v) {
  els.engine.value = v;
  document.querySelectorAll(".seg button[data-engine]").forEach((b) => {
    b.setAttribute("aria-pressed", String(b.dataset.engine === v));
  });
  if (els.engineChip) els.engineChip.textContent = "Engine: " + (v === "vm" ? "VM" : "Interp");
}
document.querySelectorAll(".seg button[data-engine]").forEach((b) => {
  b.addEventListener("click", () => {
    setEngine(b.dataset.engine);
    // Đồng bộ cả contract cũ: nghe change trên select vẫn thấy (harness/test cũ).
    els.engine.dispatchEvent(new Event("change", { bubbles: true }));
  });
});
els.engine.addEventListener("change", () => setEngine(els.engine.value));
setEngine(DEFAULT_ENGINE);

let worker = null;
let ready = false;
let busy = false;
let runSeq = 0;
let timer = null;
let currentId = null;

function setStatus(text, state) {
  els.status.textContent = text;
  if (state) els.status.dataset.state = state;
  else delete els.status.dataset.state;
}
function setRunEnabled(v) {
  els.run.disabled = !v;
  const ov = document.getElementById("runOverlay");
  if (ov) ov.disabled = !v;
}

function clearTimer() {
  if (timer !== null) { clearTimeout(timer); timer = null; }
}

function spawnWorker() {
  ready = false;
  setRunEnabled(false);
  setStatus("đang khởi tạo worker…");
  worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
  worker.onmessage = onWorkerMessage;
  worker.onerror = (ev) => {
    setStatus("worker lỗi: " + (ev.message || "không rõ"), "error");
    if (busy) finishTo(null);
    respawn();
  };
  worker.postMessage({ type: "init", wasmUrl: WASM_URL, outCapBytes: OUT_CAP_BYTES });
}

function respawn() {
  clearTimer();
  if (worker) { worker.terminate(); worker = null; }
  busy = false;
  currentId = null;
  ready = false;
  spawnWorker();
}

function finishTo(render) {
  clearTimer();
  busy = false;
  currentId = null;
  if (render) render();
  setRunEnabled(ready);
}

function onWorkerMessage(ev) {
  const msg = ev.data || {};
  if (msg.type === "ready") {
    ready = true;
    setStatus("sẵn sàng (compile wasm " + msg.compileMs + " ms)", "ready");
    setRunEnabled(!busy);
    return;
  }
  if (msg.type === "init-error") {
    setStatus("không khởi tạo được worker: " + msg.message, "error");
    setRunEnabled(false);
    return;
  }
  if (msg.id !== currentId) return; // lượt cũ đã bị thay thế sau timeout — bỏ qua
  if (msg.type === "run-done") {
    finishTo(() => {
      els.stdout.textContent = msg.stdout || "(không có stdout)";
      els.stderr.textContent = msg.stderr || "(không có stderr)";
      els.stderr.classList.toggle("has-error", !!(msg.stderr && msg.exit !== 0));
      let note = "";
      if (msg.truncatedOut) note += " stdout bị cắt ở " + OUT_CAP_BYTES + " byte đầu;";
      if (msg.truncatedErr) note += " stderr bị cắt ở " + OUT_CAP_BYTES + " byte đầu;";
      const badge = document.createElement("span");
      badge.className = "badge " + (msg.exit === 0 ? "ok" : "bad");
      badge.textContent = "exit: " + msg.exit;
      els.exit.replaceChildren(badge, document.createTextNode(" · " + msg.runMs + " ms" + note));
      setStatus(msg.exit === 0 ? "Chạy xong" : "Chạy lỗi (exit " + msg.exit + ") — xem stderr",
                msg.exit === 0 ? "ready" : "error");
    });
    return;
  }
  if (msg.type === "run-error") {
    finishTo(() => {
      els.stdout.textContent = "";
      els.stderr.textContent = msg.message;
      els.stderr.classList.add("has-error");
      els.exit.textContent = "";
      setStatus("lượt chạy lỗi (worker vẫn sống)", "error");
    });
  }
}

function runNow() {
  if (!worker || !ready || busy) return;
  const source = els.source.value;
  if (new TextEncoder().encode(source).length > SOURCE_MAX_BYTES) {
    setStatus("source vượt " + SOURCE_MAX_BYTES + " byte — không gửi lên worker", "error");
    return;
  }
  busy = true;
  const id = ++runSeq;
  currentId = id;
  setRunEnabled(false);
  setStatus("đang chạy…");
  els.stdout.textContent = "";
  els.stderr.textContent = "";
  els.stderr.classList.remove("has-error");
  els.exit.textContent = "";
  worker.postMessage({
    type: "run", id, source, engine: els.engine.value,
  });
  timer = setTimeout(() => {
    els.stdout.textContent = "";
    els.stderr.textContent =
      "Quá " + (TIMEOUT_MS / 1000) + " giây — lượt chạy đã bị dừng (budget/fuel của khách " +
      "chưa kịp chặn). Worker được tạo lại; hãy thử lại.";
    els.stderr.classList.add("has-error");
    els.exit.textContent = "timeout";
    setStatus("timeout — đang tạo worker mới…", "error");
    respawn();
  }, TIMEOUT_MS);
}
els.run.addEventListener("click", runNow);
document.getElementById("runOverlay")?.addEventListener("click", runNow);
els.source.addEventListener("keydown", (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") { ev.preventDefault(); runNow(); }
});

// ---- Tô cú pháp + số dòng (overlay sau textarea trong suốt) ----
// Scanner dùng chung ở highlight.js (cả widget nhúng cũng dùng).
import { highlightHtml, mountTextareaHighlight } from "./highlight.js";
function renderHighlight(src) {
  els.highlight.innerHTML = highlightHtml(src) + "\n";
}
function syncEditorChrome() {
  const lines = els.source.value.split("\n").length;
  let gutter = "";
  for (let i = 1; i <= lines; i++) gutter += i + "\n";
  els.gutter.textContent = gutter;
  els.gutter.scrollTop = els.source.scrollTop;
  els.highlight.scrollTop = els.source.scrollTop;
  els.highlight.scrollLeft = els.source.scrollLeft;
}
mountTextareaHighlight(els.source, els.highlight);
els.source.addEventListener("input", syncEditorChrome);
els.source.addEventListener("scroll", syncEditorChrome);
syncEditorChrome();

// ---- Sao chép / tải xuống ----
async function copyText(text, btn, label) {
  try {
    await navigator.clipboard.writeText(text);
    const old = btn.textContent;
    btn.textContent = label;
    setTimeout(() => { btn.textContent = old; }, 1200);
  } catch { /* clipboard không sẵn sàng (file://) — bỏ qua */ }
}
$("copyCode").addEventListener("click", (ev) => copyText(els.source.value, ev.currentTarget, "Đã chép mã"));
$("copyOut").addEventListener("click", (ev) => copyText(els.stdout.textContent, ev.currentTarget, "Đã chép"));
$("downloadCode").addEventListener("click", () => {
  const id = els.lesson.value || "main";
  const blob = new Blob([els.source.value], { type: "text/plain;charset=utf-8" });
  const a = document.createElement("a");
  a.href = URL.createObjectURL(blob);
  a.download = id + ".vis";
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
});

// ---- Bài học: dropdown (giữ hợp đồng cũ) + sidebar đồng bộ hai chiều ----
async function loadLessons() {
  try {
    const r = await fetch(new URL("./examples.json", import.meta.url));
    if (!r.ok) return;
    const lessons = await r.json();
    for (const lsn of lessons) {
      const opt = document.createElement("option");
      opt.value = lsn.id;
      opt.textContent = lsn.level + ". " + lsn.title;
      els.lesson.appendChild(opt);

      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.dataset.title = (lsn.title + " " + lsn.description).toLowerCase();
      const lv = document.createElement("span");
      lv.className = "lv";
      lv.textContent = "C" + lsn.level;
      const tx = document.createElement("span");
      tx.textContent = lsn.title;
      btn.append(lv, tx);
      btn.addEventListener("click", () => {
        els.lesson.value = lsn.id;
        els.lesson.dispatchEvent(new Event("change", { bubbles: true }));
      });
      li.appendChild(btn);
      els.lessonList.appendChild(li);
      btn.dataset.lessonId = lsn.id;
    }
    els.lesson.addEventListener("change", () => {
      const found = lessons.find((x) => x.id === els.lesson.value);
      els.lessonList.querySelectorAll("button[data-lesson-id]").forEach((b) => {
        b.setAttribute("aria-current", String(b.dataset.lessonId === els.lesson.value));
      });
      if (found) {
        els.source.value = found.code;
        renderHighlight(found.code);
        syncEditorChrome();
        if (els.lessonDesc) {
          els.lessonDesc.hidden = false;
          els.lessonTitle.textContent = found.level + ". " + found.title;
          els.lessonText.textContent = found.description;
        }
      } else if (els.lessonDesc) {
        els.lessonDesc.hidden = true;
      }
    });
    if (els.lessonFilter) {
      els.lessonFilter.addEventListener("input", () => {
        const q = els.lessonFilter.value.toLowerCase();
        els.lessonList.querySelectorAll("button[data-lesson-id]").forEach((b) => {
          b.parentElement.style.display = b.dataset.title.includes(q) ? "" : "none";
        });
      });
    }
    // Deep-link ?lesson=<id> (từ nút "Chạy bài này" ở trang tour): nạp bài khớp id
    // vào ô soạn và đặt dropdown theo bài đó.
    const wanted = new URLSearchParams(location.search).get("lesson");
    const picked = lessons.find((x) => x.id === wanted);
    if (picked) {
      els.lesson.value = picked.id;
      els.lesson.dispatchEvent(new Event("change", { bubbles: true }));
    }
  } catch { /* không có examples.json (ví dụ mở file://) — giữ mã tự soạn */ }
}

loadLessons();
spawnWorker();
