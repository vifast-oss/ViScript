// app.js — main thread của playground (bản pack để chép vào repo, từ prototype W1).
// Sở hữu vòng đời Worker: tạo một Worker, timeout cứng mỗi lượt chạy thì
// terminate + tạo Worker mới (khách đồng bộ nên chính Worker không tự cắt được).
// Giới hạn lượt chạy đọc từ playground.json cùng thư mục (build ghi thêm wasmUrl
// vào bản dist); không tải được cấu hình thì dùng mặc định dưới đây.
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

const $ = (id) => document.getElementById(id);
const els = {
  source: $("source"), engine: $("engine"), run: $("run"), lesson: $("lesson"),
  status: $("status"), stdout: $("stdout"), stderr: $("stderr"), exit: $("exit"),
};

let worker = null;
let ready = false;
let busy = false;
let runSeq = 0;
let timer = null;
let currentId = null;

function setStatus(text) { els.status.textContent = text; }
function setRunEnabled(v) { els.run.disabled = !v; }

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
    setStatus("worker lỗi: " + (ev.message || "không rõ"));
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
    setStatus("sẵn sàng (compile wasm " + msg.compileMs + " ms)");
    setRunEnabled(!busy);
    return;
  }
  if (msg.type === "init-error") {
    setStatus("không khởi tạo được worker: " + msg.message);
    setRunEnabled(false);
    return;
  }
  if (msg.id !== currentId) return; // lượt cũ đã bị thay thế sau timeout — bỏ qua
  if (msg.type === "run-done") {
    finishTo(() => {
      els.stdout.textContent = msg.stdout || "(không có stdout)";
      els.stderr.textContent = msg.stderr || "(không có stderr)";
      let note = "";
      if (msg.truncatedOut) note += " stdout bị cắt ở " + OUT_CAP_BYTES + " byte đầu;";
      if (msg.truncatedErr) note += " stderr bị cắt ở " + OUT_CAP_BYTES + " byte đầu;";
      els.exit.textContent = "exit: " + msg.exit + " · " + msg.runMs + " ms" + note;
      setStatus(msg.exit === 0 ? "Chạy xong" : "Chạy lỗi (exit " + msg.exit + ") — xem stderr");
    });
    return;
  }
  if (msg.type === "run-error") {
    finishTo(() => {
      els.stdout.textContent = "";
      els.stderr.textContent = msg.message;
      els.exit.textContent = "";
      setStatus("lượt chạy lỗi (worker vẫn sống)");
    });
  }
}

els.run.addEventListener("click", () => {
  if (!worker || !ready || busy) return;
  const source = els.source.value;
  if (new TextEncoder().encode(source).length > SOURCE_MAX_BYTES) {
    setStatus("source vượt " + SOURCE_MAX_BYTES + " byte — không gửi lên worker");
    return;
  }
  busy = true;
  const id = ++runSeq;
  currentId = id;
  setRunEnabled(false);
  setStatus("đang chạy…");
  els.stdout.textContent = "";
  els.stderr.textContent = "";
  els.exit.textContent = "";
  worker.postMessage({
    type: "run", id, source, engine: els.engine.value,
  });
  timer = setTimeout(() => {
    els.stdout.textContent = "";
    els.stderr.textContent =
      "Quá " + (TIMEOUT_MS / 1000) + " giây — lượt chạy đã bị dừng (budget/fuel của khách " +
      "chưa kịp chặn). Worker được tạo lại; hãy thử lại.";
    els.exit.textContent = "timeout";
    setStatus("timeout — đang tạo worker mới…");
    respawn();
  }, TIMEOUT_MS);
});

// Nạp danh sách bài học (dist/examples.json do bin/vis-web-build sinh từ
// web/examples.json + vi-du/): chỉ gán value vào textarea, không innerHTML.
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
    }
    els.lesson.addEventListener("change", () => {
      const found = lessons.find((x) => x.id === els.lesson.value);
      if (found) els.source.value = found.code;
    });
    // Deep-link ?lesson=<id> (từ nút "Chạy bài này" ở trang tour): nạp bài khớp id
    // vào ô soạn và đặt dropdown theo bài đó. Cơ chế duy nhất chốt đợt tích hợp
    // hướng dẫn là ?lesson= (không đọc #lesson=) — xem guide-pack-report.md.
    const wanted = new URLSearchParams(location.search).get("lesson");
    const picked = lessons.find((x) => x.id === wanted);
    if (picked) {
      els.lesson.value = picked.id;
      els.source.value = picked.code;
    }
  } catch { /* không có examples.json (ví dụ mở file://) — giữ mã tự soạn */ }
}

loadLessons();
spawnWorker();
