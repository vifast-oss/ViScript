// app.js - main thread của playground (VD-589: giao diện mới, logic worker giữ nguyên).
// Sở hữu vòng đời Worker: tạo một Worker, timeout cứng mỗi lượt chạy thì
// terminate + tạo Worker mới (khách đồng bộ nên chính Worker không tự cắt được).
// Giới hạn lượt chạy đọc từ playground.json cùng thư mục (build ghi thêm wasmUrl
// vào bản dist); không tải được cấu hình thì dùng mặc định dưới đây.
// Web luôn chạy bằng VM (không có bộ chọn engine - người mới chỉ cần bấm Chạy).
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
const ENGINE = "vm";
import { DEFAULT_LANG, LANGS, pageLang, t, tf, workerErrorText } from "./i18n.js";
let diagLang = pageLang();
// Ngôn ngữ chẩn đoán dùng chung với REPL trên cùng trang (repl.js đọc biến này).
if (typeof window !== "undefined") window.__pgLang = diagLang;

const $ = (id) => document.getElementById(id);
const els = {
  source: $("source"), run: $("run"), lesson: $("lesson"),
  status: $("status"), stdout: $("stdout"), stderr: $("stderr"), exit: $("exit"),
  stdinData: $("stdinData"),
  gutter: $("gutter"), highlight: $("highlight"),
  lessonList: $("lessonList"), lessonFilter: $("lessonFilter"),
  lessonDesc: $("lessonDesc"), lessonTitle: $("lessonTitle"), lessonText: $("lessonText"),
};

let worker = null;
let ready = false;
let busy = false;
let starting = false;
let runSeq = 0;
let timer = null;
let currentId = null;
let pgBeaconLesson = ""; // bài đã gửi beacon gần nhất (chống gửi trùng khi chọn lại)
let initPromise = null;
let initResolve = null;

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

function settleInit(ok) {
  if (!initResolve) return;
  const resolve = initResolve;
  initResolve = null;
  initPromise = null;
  resolve(ok);
}

function spawnWorker() {
  settleInit(false); // lượt init cũ (nếu còn) không bao giờ treo promise
  ready = false;
  // Không disable nút Chạy ở đây: prewarm xảy ra ngay trước click, disable lúc
  // pointerdown sẽ nuốt mất click đầu tiên. runNow tự disable khi thật sự chạy.
  setStatus(t("startingWorker"));
  initPromise = new Promise((resolve) => { initResolve = resolve; });
  worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });
  worker.onmessage = onWorkerMessage;
  worker.onerror = (ev) => {
    setStatus(tf("workerErrorDetail", ev.message || t("unknownWord")), "error");
    settleInit(false);
    if (busy) finishTo(null);
    respawn();
  };
  worker.postMessage({ type: "init", wasmUrl: WASM_URL, outCapBytes: OUT_CAP_BYTES });
  return initPromise;
}

function ensureWorker() {
  if (worker && ready) return Promise.resolve(true);
  if (initPromise) return initPromise;
  return spawnWorker();
}

function respawn() {
  clearTimer();
  settleInit(false);
  if (worker) { worker.terminate(); worker = null; }
  busy = false;
  currentId = null;
  ready = false;
  spawnWorker();
}

function scrollToResult() {
  // Có lỗi thì cuộn tới khối chẩn đoán thật, không phải heading stdout trống.
  const head = document.querySelector("pre#stderr.has-error") || document.querySelector(".out-head");
  if (!head) return;
  const r = head.getBoundingClientRect();
  if (r.top >= 0 && r.bottom <= window.innerHeight) return;
  head.scrollIntoView({ behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "start" });
}

function finishTo(render) {
  clearTimer();
  busy = false;
  currentId = null;
  if (render) {
    render();
    scrollToResult();
  }
  setRunEnabled(ready);
}

function onWorkerMessage(ev) {
  const msg = ev.data || {};
  if (msg.type === "ready") {
    ready = true;
    settleInit(true);
    setStatus(tf("compileReady", msg.compileMs), "ready");
    setRunEnabled(!busy);
    return;
  }
  if (msg.type === "init-error") {
    settleInit(false);
    setStatus(tf("workerCreateError", workerErrorText(msg)), "error");
    setRunEnabled(true); // cho phép bấm Chạy thử lại (ensureWorker sẽ tạo worker mới)
    return;
  }
  if (msg.id !== currentId) return; // lượt cũ đã bị thay thế sau timeout - bỏ qua
  if (msg.type === "run-done") {
    finishTo(() => {
      els.stdout.textContent = msg.stdout || t("noStdout");
      els.stderr.textContent = msg.stderr || t("noStderr");
      els.stderr.classList.toggle("has-error", !!(msg.stderr && msg.exit !== 0));
      let note = "";
      if (msg.truncatedOut) note += " " + tf("truncatedAt", "stdout", OUT_CAP_BYTES) + ";";
      if (msg.truncatedErr) note += " " + tf("truncatedAt", "stderr", OUT_CAP_BYTES) + ";";
      const badge = document.createElement("span");
      badge.className = "badge " + (msg.exit === 0 ? "ok" : "bad");
      badge.textContent = "exit: " + msg.exit;
      els.exit.replaceChildren(badge, document.createTextNode(" · " + msg.runMs + " ms" + note));
      const errLine = (msg.stderr || "").match(/:(\d+):(\d+):/);
      if (msg.exit !== 0 && errLine && Number(errLine[1]) > 0) {
        const gb = document.createElement("button");
        gb.type = "button";
        gb.className = "btn-ghost btn-goto-line";
        gb.textContent = tf("gotoLine", errLine[1]);
        gb.addEventListener("click", () => gotoLine(els.source, Number(errLine[1])));
        els.exit.appendChild(gb);
      }
      setStatus(msg.exit === 0 ? t("runDone") : tf("runFailed", msg.exit),
                msg.exit === 0 ? "ready" : "error");
    });
    return;
  }
  if (msg.type === "run-error") {
    finishTo(() => {
      els.stdout.textContent = "";
      els.stderr.textContent = workerErrorText(msg);
      els.stderr.classList.add("has-error");
      els.exit.textContent = "";
      setStatus(t("runErrorWorkerAlive"), "error");
    });
  }
}

async function runNow() {
  if (busy || starting) return;
  starting = true;
  try {
    if (!worker || !ready) {
      let ok = false;
      try {
        ok = await ensureWorker();
      } catch (e) {
        setStatus(tf("workerCreateError", e.message || e), "error");
        return;
      }
      if (!ok || !ready) {
        setStatus(t("workerInitError"), "error");
        return;
      }
    }
    if (busy) return;
    const source = els.source.value;
    if (new TextEncoder().encode(source).length > SOURCE_MAX_BYTES) {
      setStatus(tf("sourceTooLarge", SOURCE_MAX_BYTES), "error");
      return;
    }
    const input = els.stdinData ? els.stdinData.value : "";
    if (new TextEncoder().encode(input).length > 65536) {
      setStatus(t("inputTooLarge"), "error");
      return;
    }
    busy = true;
  const id = ++runSeq;
  currentId = id;
  setRunEnabled(false);
  setStatus(t("running"));
  els.stdout.textContent = "";
  els.stderr.textContent = "";
  els.stderr.classList.remove("has-error");
  els.exit.textContent = "";
  worker.postMessage({
    type: "run", id, source, engine: ENGINE, input, lang: diagLang,
  });
  timer = setTimeout(() => {
    els.stdout.textContent = "";
    els.stderr.textContent = tf("timeoutLongText", TIMEOUT_MS / 1000);
    els.stderr.classList.add("has-error");
    els.exit.textContent = t("timeoutBadge");
    setStatus(t("timeout"), "error");
    respawn();
  }, TIMEOUT_MS);
  } finally {
    starting = false;
  }
}
els.run.addEventListener("click", runNow);
document.getElementById("runOverlay")?.addEventListener("click", runNow);
els.source.addEventListener("keydown", (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") { ev.preventDefault(); runNow(); }
});

// ---- Tô cú pháp + số dòng (overlay sau textarea trong suốt) ----
// Scanner dùng chung ở highlight.js (cả widget nhúng cũng dùng).
import { highlightHtml, mountTextareaHighlight, copyToClipboard, stripLicenseHeader, gotoLine } from "./highlight.js";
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
  } catch { /* clipboard không sẵn sàng (file://) - bỏ qua */ }
}
const copyCodeBtn = $("copyCode");
copyCodeBtn.addEventListener("click", async () => {
  const ok = await copyToClipboard(els.source.value);
  copyCodeBtn.classList.toggle("copied", ok);
  copyCodeBtn.title = ok ? t("copiedCode") : t("copyFailed");
  setStatus(ok ? t("copiedCode") : t("copyFailed"), ok ? "ready" : "error");
  setTimeout(() => { copyCodeBtn.classList.remove("copied"); copyCodeBtn.title = t("copyCode"); }, 1200);
});
$("copyOut").addEventListener("click", (ev) => copyText(els.stdout.textContent, ev.currentTarget, t("copied")));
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
    // ST-830/831: ghi đè tiêu đề/mô tả/mã bài học theo ngôn ngữ trang (examples-i18n.json).
    if (pageLang() !== DEFAULT_LANG) {
      try {
        const ri = await fetch(new URL("./examples-i18n.json", import.meta.url));
        if (ri.ok) {
          const ov = await ri.json();
          for (const l of lessons) {
            const o = ov[l.id]?.[pageLang()];
            if (o) {
              if (o.title) l.title = o.title;
              if (o.description) l.description = o.description;
              if (o.code) l.code = o.code;
            }
          }
        }
      } catch { /* giữ nguyên bản vi */ }
    }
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
      lv.textContent = "L" + lsn.level;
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
        const code = stripLicenseHeader(found.code);
        pgResetSource = code;
        els.source.value = code;
        renderHighlight(code);
        syncEditorChrome();
        // Beacon lượt mở bài cho trang admin (chỉ đường dẫn bài, không gửi mã
        // nguồn; máy chủ băm khách theo ngày như các lượt xem trang khác).
        if (pgBeaconLesson !== found.id) {
          pgBeaconLesson = found.id;
          try {
            fetch("./api/track", {
              method: "POST",
              headers: { "Content-Type": "application/x-www-form-urlencoded" },
              body: "p=" + encodeURIComponent("/playground?lesson=" + found.id),
              keepalive: true,
            }).catch(() => {});
          } catch { /* beacon là tùy chọn */ }
        }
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
  } catch { /* không có examples.json (ví dụ mở file://) - giữ mã tự soạn */ }
}

loadLessons();
setStatus(t("startingWorker"));

// ST-829: bộ chọn ngôn ngữ chẩn đoán trên thanh sân chơi (mặc định theo ngôn ngữ trang).
const pgLangSel = document.getElementById("pgLang");
if (pgLangSel) {
  pgLangSel.value = diagLang;
  pgLangSel.addEventListener("change", () => {
    diagLang = LANGS.includes(pgLangSel.value) ? pgLangSel.value : DEFAULT_LANG;
    window.__pgLang = diagLang;
    setStatus(t("ready"), "ready");
  });
}
// ST-829: nút đặt lại mã gốc (mã khởi đầu của trang hoặc bài đang chọn).
let pgResetSource = els.source.value;
document.getElementById("resetCode")?.addEventListener("click", () => {
  els.source.value = pgResetSource;
  renderHighlight(els.source.value);
  syncEditorChrome();
  setStatus(t("resetDone"), "ready");
});
// ST-829: hộp stdin thu gọn bằng <details>; tự mở khi bài học dùng io.read_line/read_stdin.
const stdinDetails = document.getElementById("stdinDetails");
els.lesson?.addEventListener("change", () => {
  if (stdinDetails) stdinDetails.open = /read_line|read_stdin/.test(els.source.value);
});

// Mobile-first: không tải WASM (~1,5 MB) ngay khi mở trang. Worker chỉ được tạo
// khi người dùng chạm/focus vào ô soạn hoặc nút Chạy (prewarm), rồi lượt Chạy
// thật sẽ chờ đúng promise init đó thay vì tạo worker thứ hai.
let prewarmStarted = false;
function prewarm() {
  if (prewarmStarted || (worker && ready)) return;
  prewarmStarted = true;
  ensureWorker().then((ok) => {
    if (busy) return;
    if (!ok) setStatus(t("workerInitError"), "error");
  }).catch(() => {});
}
for (const t of [els.source, els.run, document.getElementById("runOverlay")]) {
  if (!t) continue;
  t.addEventListener("pointerenter", prewarm, { once: true });
  t.addEventListener("focusin", prewarm, { once: true });
  t.addEventListener("pointerdown", prewarm, { once: true });
}
