// mini-game.js - trang mini-game mê cung (VD-592): người học sửa danh sách
// `cac_buoc` trong mã ViScript, chương trình in từng khung hình theo giao thức
// `frame:<buoc>:<diem>` + lưới + dòng cuối `end:<THANG|CHUA_XONG>:<diem>:<buoc>`,
// trang này vẽ canvas và phát lại. Thắng/điểm chỉ công nhận từ dòng `end:` của
// lượt WASM thật; mô phỏng JS xem trước luôn gắn nhãn và tự tắt khi mã ngoài
// `cac_buoc` thay đổi. Worker: client riêng theo khuôn web/playground.js, giao
// thức với web/worker.js giữ nguyên (engine luôn vm), không sửa worker.js.
import { mountTextareaHighlight, highlightStaticBlocks, copyToClipboard } from "./highlight.js";
import { pageLang, t, tf, workerErrorText } from "./i18n.js";

const LANG = pageLang();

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

// ---------- Mã mẫu ViScript (đã chạy thật bằng vis, VD-592) ----------
const STARTER = `# SPDX-License-Identifier: MIT OR Apache-2.0
# Mini-game mê cung - sửa danh sách cac_buoc rồi bấm Chạy.
# Ký tự: # tường · . trống · o xu · D đích · @ người chơi (chỉ hiện khi in khung).

# === SỬA Ở ĐÂY: mỗi bước là "len", "xuong", "trai" hoặc "phai" ===
# Đây là chỗ duy nhất người học cần sửa: thêm/bớt/chỉnh thứ tự các bước rồi bấm Chạy.
var cac_buoc: list[str] = [
    "phai", "phai", "phai", "xuong", "xuong",
    "trai", "trai", "trai", "xuong", "xuong",
    "phai", "phai", "phai", "phai", "phai",
    "len", "len", "len", "phai", "xuong",
]

# === Phần dưới đây là máy chơi của trò chơi, thường không cần sửa ===

# Lưới mê cung: mỗi hàng là một danh sách ký tự (9 cột x 7 hàng).
var luoi: list[list[str]] = [
    ["#", "#", "#", "#", "#", "#", "#", "#", "#"],
    ["#", ".", ".", "o", ".", "#", ".", ".", "#"],
    ["#", ".", "#", "#", ".", "#", ".", ".", "#"],
    ["#", ".", ".", "o", ".", "#", ".", "D", "#"],
    ["#", ".", "#", "#", "#", "#", ".", ".", "#"],
    ["#", ".", ".", ".", ".", ".", ".", "#", "#"],
    ["#", "#", "#", "#", "#", "#", "#", "#", "#"],
]

# Nhân vật là một bản ghi: vị trí, ô đang đứng, điểm, cờ thắng và số bước đã đi.
type NhanVat:
    x: int
    y: int
    o_duoi: str
    diem: int
    thang: bool
    buoc_da_di: int

# Hành động đi một bước nằm trong impl: đâm tường thì đứng yên, ăn xu thì tăng điểm,
# chạm đích thì thắng. Hàm trả về nhân vật mới thay vì sửa nhân vật cũ.
impl NhanVat:
    fn buoc(self, huong: str) -> NhanVat:
        var x_moi = self.x
        var y_moi = self.y
        if huong == "len":
            y_moi = self.y - 1
        elif huong == "xuong":
            y_moi = self.y + 1
        elif huong == "trai":
            x_moi = self.x - 1
        elif huong == "phai":
            x_moi = self.x + 1
        if luoi[y_moi][x_moi] == "#":
            self with buoc_da_di: self.buoc_da_di + 1
        else:
            var o_duoi_moi = luoi[y_moi][x_moi]
            var diem_moi = self.diem
            if o_duoi_moi == "o":
                diem_moi += 1
                o_duoi_moi = "."
            self with x: x_moi, y: y_moi, o_duoi: o_duoi_moi, diem: diem_moi, thang: self.thang or o_duoi_moi == "D", buoc_da_di: self.buoc_da_di + 1

# In một khung hình: copy hàng của người chơi, đặt @ vào bản sao, in rồi trả lại.
fn in_khung(nv: NhanVat):
    print("frame:{nv.buoc_da_di}:{nv.diem}")
    var hang = 0
    for dong in luoi:
        if hang == nv.y:
            var dong_moi = dong
            dong_moi[nv.x] = "@"
            print(dong_moi.join(""))
            dong_moi[nv.x] = nv.o_duoi
        else:
            print(dong.join(""))
        hang += 1

var nhan_vat: NhanVat = {x: 1, y: 1, o_duoi: ".", diem: 0, thang: false, buoc_da_di: 0}
in_khung(nhan_vat)
for huong in cac_buoc:
    nhan_vat = nhan_vat.buoc(huong)
    # Ghi ô dưới chân trở lại lưới để xu đã ăn không xuất hiện lại khi quay đầu.
    luoi[nhan_vat.y][nhan_vat.x] = nhan_vat.o_duoi
    in_khung(nhan_vat)
    if nhan_vat.thang:
        break

if nhan_vat.thang:
    print("end:THANG:{nhan_vat.diem}:{nhan_vat.buoc_da_di}")
else:
    print("end:CHUAXONG:{nhan_vat.diem}:{nhan_vat.buoc_da_di}")
`;

const WALL_BLOCK = `        if luoi[y_moi][x_moi] == "#":
            self with buoc_da_di: self.buoc_da_di + 1
        else:
            var o_duoi_moi = luoi[y_moi][x_moi]
            var diem_moi = self.diem
            if o_duoi_moi == "o":
                diem_moi += 1
                o_duoi_moi = "."
            self with x: x_moi, y: y_moi, o_duoi: o_duoi_moi, diem: diem_moi, thang: self.thang or o_duoi_moi == "D", buoc_da_di: self.buoc_da_di + 1`;

const NO_WALL_BLOCK = `        var o_duoi_moi = luoi[y_moi][x_moi]
        var diem_moi = self.diem
        if o_duoi_moi == "o":
            diem_moi += 1
            o_duoi_moi = "."
        self with x: x_moi, y: y_moi, o_duoi: o_duoi_moi, diem: diem_moi, thang: self.thang or o_duoi_moi == "D", buoc_da_di: self.buoc_da_di + 1`;

const CAC_BUOC_RE = /var\s+cac_buoc\s*:\s*list\[str\]\s*=\s*\[/;

function replaceCacBuoc(src, inner) {
  const m = CAC_BUOC_RE.exec(src);
  if (!m) return src;
  const open = m.index + m[0].length; // sau dấu '[' của danh sách (không phải của list[str])
  const close = src.indexOf("]", open);
  if (close < 0) return src;
  return src.slice(0, m.index) + "var cac_buoc: list[str] = [" + inner + "]" + src.slice(close + 1);
}

// Chú thích trong mã mẫu đổi theo ngôn ngữ trang; phần mã chạy được giữ nguyên
// từng byte (WALL_BLOCK/NO_WALL_BLOCK và mọi phép so sánh chuỗi vẫn khớp).
const STARTER_COMMENTS = {
  "# Mini-game mê cung - sửa danh sách cac_buoc rồi bấm Chạy.": "mgStarterIntro",
  "# Ký tự: # tường · . trống · o xu · D đích · @ người chơi (chỉ hiện khi in khung).": "mgStarterChars",
  "# === SỬA Ở ĐÂY: mỗi bước là \"len\", \"xuong\", \"trai\" hoặc \"phai\" ===": "mgStarterEdit",
  "# Đây là chỗ duy nhất người học cần sửa: thêm/bớt/chỉnh thứ tự các bước rồi bấm Chạy.": "mgStarterOnly",
  "# === Phần dưới đây là máy chơi của trò chơi, thường không cần sửa ===": "mgStarterEngine",
  "# Lưới mê cung: mỗi hàng là một danh sách ký tự (9 cột x 7 hàng).": "mgStarterGrid",
  "# Nhân vật là một bản ghi: vị trí, ô đang đứng, điểm, cờ thắng và số bước đã đi.": "mgStarterRecord",
  "# Hành động đi một bước nằm trong impl: đâm tường thì đứng yên, ăn xu thì tăng điểm,": "mgStarterMove1",
  "# chạm đích thì thắng. Hàm trả về nhân vật mới thay vì sửa nhân vật cũ.": "mgStarterMove2",
  "# In một khung hình: copy hàng của người chơi, đặt @ vào bản sao, in rồi trả lại.": "mgStarterPrint",
  "# Ghi ô dưới chân trở lại lưới để xu đã ăn không xuất hiện lại khi quay đầu.": "mgStarterRestore",
};

function localizeStarter(src) {
  if (LANG === "vi") return src;
  return src.split("\n").map((line) => {
    const m = /^(\s*)(.*)$/.exec(line);
    const key = m && STARTER_COMMENTS[m[2]];
    return key ? m[1] + t(key) : line;
  }).join("\n");
}

const STARTER_LOCAL = localizeStarter(STARTER);

const NV3_CODE = replaceCacBuoc(
  STARTER_LOCAL.includes(WALL_BLOCK)
    ? STARTER_LOCAL.replace(WALL_BLOCK, NO_WALL_BLOCK)
    : STARTER_LOCAL,
  '"len", "xuong"',
);

const MISSIONS = [
  {
    id: "nv1", wallCheck: true,
    goal: t("mgGoal1"),
    code: replaceCacBuoc(STARTER_LOCAL, '"phai", "phai"'),
  },
  {
    id: "nv2", wallCheck: true,
    goal: t("mgGoal2"),
    code: STARTER_LOCAL,
  },
  {
    id: "nv3", wallCheck: false,
    goal: t("mgGoal3"),
    code: NV3_CODE,
  },
];

// Mê cung của mã mẫu (§ starter): mô phỏng JS phải khớp đúng lưới này.
const MAZE = [
  ["#", "#", "#", "#", "#", "#", "#", "#", "#"],
  ["#", ".", ".", "o", ".", "#", ".", ".", "#"],
  ["#", ".", "#", "#", ".", "#", ".", ".", "#"],
  ["#", ".", ".", "o", ".", "#", ".", "D", "#"],
  ["#", ".", "#", "#", "#", "#", ".", ".", "#"],
  ["#", ".", ".", ".", ".", ".", ".", "#", "#"],
  ["#", "#", "#", "#", "#", "#", "#", "#", "#"],
];
const DIRS = { len: [0, -1], xuong: [0, 1], trai: [-1, 0], phai: [1, 0] };

// ---------- Phần tử trang ----------
const $ = (id) => document.getElementById(id);
const els = {
  mission: $("mgMission"), goal: $("mgGoal"), mode: $("mgMode"),
  stage: $("mgStage"), canvas: $("mgCanvas"),
  score: $("mgScore"), steps: $("mgSteps"), state: $("mgState"),
  runTop: $("mgRunTop"), copyCode: $("mgCopyCode"), prev: $("mgPrev"), next: $("mgNext"),
  playPause: $("mgPlayPause"), resetSteps: $("mgResetSteps"),
  frameInfo: $("mgFrameInfo"), progress: $("mgProgress"), progressBar: $("mgProgressBar"),
  source: $("mgSource"), highlight: $("mgHighlight"), gutter: $("mgGutter"),
  stdout: $("mgStdout"), stderr: $("mgStderr"),
};
const ctx = els.canvas.getContext("2d");

let mission = MISSIONS[0];
let facing = "phai";
let playFrames = [];
let playIndex = -1;
let playTimer = null;
let playing = false;
let endInfo = null; // {win, score, buoc} từ dòng end: của lượt thật gần nhất
let playbackIsReal = false; // true chỉ trong lần phát lại từ lượt WASM thật
let busy = false;

// ---------- Trích bước + mô phỏng xem trước ----------
function cacBuocBlock(src) {
  const m = CAC_BUOC_RE.exec(src);
  if (!m) return null;
  const open = m.index + m[0].length; // ngay sau '[' mở danh sách
  const close = src.indexOf("]", open);
  if (close < 0) return null;
  return { start: m.index, open, close };
}

function khungNgoaiCacBuoc(src) {
  const b = cacBuocBlock(src);
  if (!b) return null;
  const transformed = src.slice(0, b.start) + "var cac_buoc=[<CAC_BUOC>]" + src.slice(b.close + 1);
  return transformed.split("\n").map((s) => s.replace(/\s+$/, "")).join("\n").trim();
}

function parseSteps(src) {
  const b = cacBuocBlock(src);
  if (!b) return { ok: false, tokens: [], invalid: [] };
  const inner = src.slice(b.open, b.close);
  const tokens = [...inner.matchAll(/"([^"]*)"/g)].map((m) => m[1]);
  return { ok: true, tokens, invalid: tokens.filter((t) => !Object.hasOwn(DIRS, t)) };
}

function simulate(tokens, wallCheck) {
  const grid = MAZE.map((r) => [...r]);
  let x = 1, y = 1, score = 0, thang = false, buoc = 0, invalidCount = 0, outOfBounds = false;
  const snap = () => ({
    buoc, diem: score,
    grid: grid.map((row, ry) => row.map((ch, rx) => (rx === x && ry === y ? "@" : ch)).join("")),
  });
  const frames = [snap()];
  for (const tok of tokens) {
    const d = Object.hasOwn(DIRS, tok) ? DIRS[tok] : null;
    if (d && !wallCheck) {
      const tx = x + d[0], ty = y + d[1];
      if (ty < 0 || ty >= grid.length || tx < 0 || tx >= grid[0].length) {
        // Lượt thật sẽ lỗi chỉ số ở bước này (không có kiểm tra tường): dừng mô phỏng tại đây.
        outOfBounds = true;
        break;
      }
    }
    buoc++;
    if (!d) {
      invalidCount++;
    } else {
      const nx = x + d[0], ny = y + d[1];
      const inBounds = ny >= 0 && ny < grid.length && nx >= 0 && nx < grid[0].length;
      const blocked = !inBounds || (wallCheck && grid[ny][nx] === "#");
      if (!blocked) {
        x = nx; y = ny;
        const under = grid[y][x];
        if (under === "o") { score++; grid[y][x] = "."; }
        else if (under === "D") thang = true;
      }
    }
    frames.push(snap());
    if (thang) break;
  }
  return { frames, thang, buoc: frames.length - 1, invalidCount, score, outOfBounds };
}

// ---------- Parser stdout thật ----------
function parseFrames(stdout) {
  const lines = String(stdout).split("\n");
  const frames = [];
  let end = null, truncated = false;
  let i = 0;
  while (i < lines.length) {
    const fm = /^frame:(\d+):(\d+)$/.exec(lines[i]);
    if (fm) {
      const buoc = Number(fm[1]), diem = Number(fm[2]);
      i++;
      const grid = [];
      while (i < lines.length && !lines[i].startsWith("frame:") && !lines[i].startsWith("end:")) {
        if (lines[i].length > 0) grid.push(lines[i]);
        i++;
      }
      const widths = new Set(grid.map((r) => r.length));
      if (grid.length > 0 && widths.size === 1) {
        if (frames.length >= 300) truncated = true;
        else frames.push({ buoc, diem, grid });
      }
      continue;
    }
    const em = /^end:(THANG|CHUAXONG):(\d+):(\d+)$/.exec(lines[i]);
    if (em) end = { win: em[1] === "THANG", score: Number(em[2]), buoc: Number(em[3]) };
    i++;
  }
  return { frames, end, truncated };
}

// ---------- Vẽ canvas ----------
function findPlayer(grid) {
  for (let y = 0; y < grid.length; y++) {
    const x = grid[y].indexOf("@");
    if (x >= 0) return { x, y };
  }
  return null;
}

function drawFrame(frame) {
  const grid = frame.grid;
  const rows = grid.length;
  const cols = Math.max(...grid.map((r) => r.length), 1);
  const cssW = els.canvas.clientWidth || els.stage.clientWidth || 360;
  const cssH = Math.round(cssW * rows / cols);
  const dpr = window.devicePixelRatio || 1;
  const w = Math.round(cssW * dpr), h = Math.round(cssH * dpr);
  if (els.canvas.width !== w || els.canvas.height !== h) {
    els.canvas.width = w; els.canvas.height = h;
  }
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  const cell = cssW / cols;
  ctx.fillStyle = "#fffcf7";
  ctx.fillRect(0, 0, cssW, cssH);
  for (let y = 0; y < rows; y++) {
    for (let x = 0; x < cols; x++) {
      const ch = grid[y][x] || ".";
      const px = x * cell, py = y * cell;
      if (ch === "#") {
        ctx.fillStyle = "#3b2a22";
        ctx.fillRect(px, py, cell, cell);
      } else if (ch === "o") {
        ctx.beginPath();
        ctx.arc(px + cell / 2, py + cell / 2, cell * 0.27, 0, Math.PI * 2);
        ctx.fillStyle = "#d97706"; ctx.fill();
        ctx.beginPath();
        ctx.arc(px + cell / 2 - cell * 0.07, py + cell / 2 - cell * 0.07, cell * 0.1, 0, Math.PI * 2);
        ctx.fillStyle = "#fde68a"; ctx.fill();
      } else if (ch === "D") {
        ctx.fillStyle = "#eadbcc";
        ctx.fillRect(px, py, cell, cell);
        ctx.font = `700 ${Math.round(cell * 0.62)}px sans-serif`;
        ctx.textAlign = "center"; ctx.textBaseline = "middle";
        ctx.fillStyle = "#15803d";
        ctx.fillText("★", px + cell / 2, py + cell / 2 + cell * 0.03);
      } else if (ch === "@") {
        ctx.fillStyle = "#f9efdc";
        ctx.fillRect(px, py, cell, cell);
        const [fx, fy] = DIRS[facing] || [1, 0];
        ctx.beginPath();
        ctx.arc(px + cell / 2, py + cell / 2, cell * 0.38, 0, Math.PI * 2);
        ctx.fillStyle = "#c0392b"; ctx.fill();
        ctx.fillStyle = "#ffffff";
        for (const s of [-1, 1]) {
          ctx.beginPath();
          ctx.arc(px + cell / 2 + s * cell * 0.13 + fx * cell * 0.07,
                  py + cell / 2 - cell * 0.06 + fy * cell * 0.07, cell * 0.1, 0, Math.PI * 2);
          ctx.fill();
        }
        ctx.strokeStyle = "#ffffff";
        ctx.lineWidth = Math.max(1, cell * 0.05);
        ctx.beginPath();
        ctx.arc(px + cell / 2 + fx * cell * 0.05, py + cell / 2 + cell * 0.08 + fy * cell * 0.04,
                cell * 0.16, 0.15 * Math.PI, 0.85 * Math.PI);
        ctx.stroke();
      }
    }
  }
  const p = findPlayer(grid);
  const label = p
    ? tf("mgCanvasPlayer", cols, rows, p.x + 1, p.y + 1, frame.diem)
    : tf("mgCanvasNoPlayer", cols, rows, frame.diem);
  els.canvas.setAttribute("aria-label", label);
  els.stage.setAttribute("aria-label", label + " " + t("mgStageHint"));
}

function setHud(frame) {
  els.score.textContent = tf("mgScore", frame.diem);
  els.steps.textContent = tf("mgSteps", frame.buoc);
}

function showFrame(idx) {
  if (!playFrames.length) return;
  playIndex = Math.max(0, Math.min(idx, playFrames.length - 1));
  const frame = playFrames[playIndex];
  if (playIndex > 0) {
    const a = findPlayer(playFrames[playIndex - 1].grid);
    const b = findPlayer(frame.grid);
    if (a && b && (a.x !== b.x || a.y !== b.y)) {
      if (b.x > a.x) facing = "phai"; else if (b.x < a.x) facing = "trai";
      else if (b.y > a.y) facing = "xuong"; else facing = "len";
    }
  }
  drawFrame(frame);
  setHud(frame);
  els.frameInfo.textContent = tf("mgFrame", playIndex + 1, playFrames.length);
  els.progress.max = playFrames.length - 1;
  els.progress.setAttribute("aria-valuemax", String(playFrames.length - 1));
  els.progress.setAttribute("aria-valuenow", String(playIndex));
  els.progressBar.style.width = playFrames.length > 1
    ? (playIndex / (playFrames.length - 1) * 100).toFixed(1) + "%" : "100%";
}

function stopPlayback() {
  if (playTimer !== null) { clearInterval(playTimer); playTimer = null; }
  playing = false;
  els.playPause.textContent = t("mgPause");
  els.playPause.disabled = true;
}

// Tạm dừng để tua khung bằng ◀/▶: nút phát vẫn bấm tiếp được sau khi tua.
function pausePlayback() {
  if (playTimer !== null) { clearInterval(playTimer); playTimer = null; }
  playing = false;
  els.playPause.textContent = t("mgResume");
  els.playPause.disabled = playFrames.length <= 1;
}

function scrollToStage() {
  const r = els.stage.getBoundingClientRect();
  if (r.top >= 0 && r.bottom <= window.innerHeight) return;
  els.stage.scrollIntoView({ behavior: "smooth", block: "center" });
}

function finishText() {
  if (!playbackIsReal) return;
  if (endInfo) {
    els.state.textContent = endInfo.win
      ? tf("mgWin", endInfo.score, endInfo.buoc)
      : tf("mgLose", endInfo.score, endInfo.buoc);
    els.score.textContent = tf("mgScore", endInfo.score);
    els.steps.textContent = tf("mgSteps", endInfo.buoc);
  } else {
    els.state.textContent = t("mgIncompleteRun");
  }
}

function startPlayback(fromStart = false) {
  stopPlayback();
  if (playFrames.length <= 1) { showFrame(0); finishText(); return; }
  // Lượt chạy thật phải bắt đầu từ khung 0; trước đây playIndex còn ở khung
  // cuối của phần xem trước nên interval dừng ngay và người chơi thấy nhảy
  // thẳng tới kết quả. Giữ 450 ms/bước để thấy nhân vật đi từng bước.
  if (fromStart || playIndex < 0 || playIndex >= playFrames.length - 1) showFrame(0);
  playing = true;
  els.playPause.disabled = false;
  els.playPause.textContent = t("mgPause");
  playTimer = setInterval(() => {
    if (playIndex >= playFrames.length - 1) { stopPlayback(); finishText(); return; }
    showFrame(playIndex + 1);
    if (playIndex >= playFrames.length - 1) { stopPlayback(); finishText(); }
  }, 450);
}

// ---------- Xem trước JS ----------
function updatePreview(animate = false) {
  const prevIdx = playIndex;
  stopPlayback();
  endInfo = null;
  playbackIsReal = false;
  const outside = khungNgoaiCacBuoc(els.source.value);
  const templateOutside = khungNgoaiCacBuoc(mission.code);
  if (outside === null || templateOutside === null || outside !== templateOutside) {
    els.mode.textContent = t("mgPreviewOffMode");
    delete els.mode.dataset.state;
    els.state.textContent = t("mgPreviewOffState");
    return false;
  }
  const parsed = parseSteps(els.source.value);
  if (!parsed.ok) {
    els.mode.textContent = t("mgNoListMode");
    delete els.mode.dataset.state;
    return false;
  }
  const sim = simulate(parsed.tokens, mission.wallCheck);
  playFrames = sim.frames;
  els.mode.textContent = t("mgModePreview");
  delete els.mode.dataset.state;
  if (animate && sim.frames.length > 1) {
    // Chèn bước bằng D-pad/phím: phát lại ngắn từ khung đang xem tới khung mới
    // thay vì nhảy thẳng tới đích, để người chơi thấy nhân vật đi từng bước.
    showFrame(Math.min(Math.max(prevIdx, 0), sim.frames.length - 2));
    startPlayback();
  } else {
    showFrame(sim.frames.length - 1);
  }
  if (sim.outOfBounds) {
    els.state.textContent = tf("mgOutOfBounds", sim.buoc + 1);
  } else if (parsed.invalid.length > 0) {
    els.state.textContent = tf(
      "mgInvalidSteps",
      [...new Set(parsed.invalid)].join(", "),
    );
  } else if (sim.thang) {
    els.state.textContent = t("mgSimWin");
  } else if (parsed.tokens.length === 0) {
    els.state.textContent = t("mgNoSteps");
  } else {
    els.state.textContent = tf("mgSimSummary", sim.buoc, sim.score);
  }
  return true;
}

// ---------- Chèn bước / xoá bước ----------
function refreshEditor() {
  renderHighlight();
  syncGutter();
}

function insertStep(dir) {
  facing = dir;
  const src = els.source.value;
  const b = cacBuocBlock(src);
  let pos;
  if (b) {
    // Chèn ngay sau token cuối (bỏ qua khoảng trắng cuối khối): khối rỗng thì
    // không thêm phẩy, ends bằng phẩy thì chỉ thêm token, ends bằng token thì
    // thêm cả dấu phẩy ở giữa, tránh hai token dính nhau không dấu phẩy.
    // Nếu dòng cuối của khối kết thúc bằng chú thích #, chèn trước dấu # đó
    // để token mới không bị nuốt vào chú thích.
    let j = b.close;
    while (j > b.open && /\s/.test(src[j - 1])) j--;
    const lineStart = src.lastIndexOf("\n", j - 1) + 1;
    const hashIdx = src.indexOf("#", lineStart);
    let inserted, insertPos = j;
    const quotesBeforeHash = hashIdx >= 0
      ? (src.slice(lineStart, hashIdx).match(/(?<!\\)"/g) || []).length : 0;
    if (hashIdx >= 0 && hashIdx < j && quotesBeforeHash % 2 === 0) {
      insertPos = hashIdx;
      let k = hashIdx;
      while (k > lineStart && /\s/.test(src[k - 1])) k--;
      const meaningful = k > lineStart ? src[k - 1] : "";
      if (meaningful === ",") inserted = ' "' + dir + '" ';
      else if (meaningful === '"') inserted = ', "' + dir + '" ';
      else {
        const hasTokens = parseSteps(src).tokens.length > 0;
        inserted = (hasTokens ? ', "' : '"') + dir + '"\n';
      }
    } else {
      const prev = src[j - 1];
      inserted = prev === "[" ? '"' + dir + '"'
        : prev === "," ? ' "' + dir + '"'
        : ', "' + dir + '"';
    }
    els.source.value = src.slice(0, insertPos) + inserted + src.slice(insertPos);
    pos = insertPos + inserted.length;
  } else {
    const inserted = '"' + dir + '"';
    const caret = els.source.selectionStart ?? src.length;
    els.source.value = src.slice(0, caret) + inserted + src.slice(caret);
    pos = caret + inserted.length;
    els.state.textContent = t("mgInsertedAtCursor");
  }
  els.source.setSelectionRange(pos, pos);
  refreshEditor();
  updatePreview(true);
}

document.querySelectorAll(".mg-dir").forEach((btn) => {
  btn.addEventListener("click", () => insertStep(btn.dataset.dir));
});

document.addEventListener("keydown", (ev) => {
  if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
  const el = ev.target;
  const tag = el && el.tagName;
  if (tag === "TEXTAREA" || tag === "INPUT" || tag === "SELECT" || (el && el.isContentEditable)) return;
  const dir = {
    ArrowUp: "len", ArrowDown: "xuong", ArrowLeft: "trai", ArrowRight: "phai",
    KeyW: "len", KeyS: "xuong", KeyA: "trai", KeyD: "phai",
  }[ev.code];
  if (dir) { ev.preventDefault(); insertStep(dir); }
});

els.resetSteps.addEventListener("click", () => {
  const b = cacBuocBlock(els.source.value);
  if (!b) { els.state.textContent = t("mgNoListToClear"); return; }
  els.source.value = els.source.value.slice(0, b.open) + els.source.value.slice(b.close);
  refreshEditor();
  updatePreview();
});

// ---------- Worker client riêng ----------
let worker = null, workerReady = false, workerPromise = null, jobSeq = 0, currentJob = null;

function spawnWorker() {
  workerPromise = new Promise((resolve) => {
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
      if (currentJob) { clearTimeout(currentJob.timer); currentJob.resolve({ error: t("workerError") }); currentJob = null; }
      worker = null; workerReady = false;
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

async function runSource(source) {
  if (!worker || !workerReady) {
    const ok = await spawnWorker();
    if (!ok || !workerReady) return { error: t("workerInitError") };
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
    worker.postMessage({ type: "run", id, source, engine: "vm", lang: LANG });
  });
}

// ---------- Chạy thật + phát lại ----------
function setRunBusy(v) {
  els.runTop.disabled = v;
}

async function runReal() {
  if (busy) return;
  const source = els.source.value;
  if (new TextEncoder().encode(source).length > SOURCE_MAX_BYTES) {
    els.state.textContent = tf("sourceTooLarge", SOURCE_MAX_BYTES);
    return;
  }
  busy = true;
  setRunBusy(true);
  stopPlayback();
  endInfo = null;
  els.mode.textContent = t("mgRunningWasm");
  delete els.mode.dataset.state;
  els.state.textContent = t("mgRunningReal");
  let r;
  try {
    r = await runSource(source);
  } catch (e) {
    r = { error: String(e && e.message || e) };
  }
  busy = false;
  setRunBusy(false);
  els.stdout.textContent = r.stdout || "";
  els.stderr.textContent = r.stderr || "";
  if (r.timeout) {
    els.mode.textContent = t("mgNotFinished");
    els.state.textContent = tf("mgTimeoutRun", TIMEOUT_MS / 1000);
    return;
  }
  if (r.error) {
    els.mode.textContent = t("runError");
    els.mode.dataset.state = "error";
    els.stderr.textContent = r.error;
    els.state.textContent = t("mgRunErrorState");
    return;
  }
  const parsed = parseFrames(r.stdout || "");
  if (parsed.truncated) els.state.textContent = t("mgTruncated300");
  if (parsed.frames.length > 0) {
    playFrames = parsed.frames;
    endInfo = parsed.end;
    els.mode.textContent = t("mgRealResult");
    if (parsed.end && parsed.end.win) els.mode.dataset.state = "ready";
    else delete els.mode.dataset.state;
    playbackIsReal = true;
    startPlayback(true);
    scrollToStage();
  } else {
    els.mode.textContent = t("mgRealResult");
    delete els.mode.dataset.state;
    els.state.textContent = r.exit === 0
      ? t("mgNoFramesOk")
      : tf("mgNoFramesError", r.exit);
  }
}

els.runTop.addEventListener("click", runReal);
els.copyCode.addEventListener("click", async () => {
  const ok = await copyToClipboard(els.source.value);
  els.copyCode.classList.toggle("copied", ok);
  els.copyCode.title = ok ? t("copiedCode") : t("copyFailed");
  setTimeout(() => { els.copyCode.classList.remove("copied"); els.copyCode.title = t("copyCode"); }, 1200);
});
els.prev.addEventListener("click", () => { pausePlayback(); showFrame(playIndex - 1); });
els.next.addEventListener("click", () => { pausePlayback(); showFrame(playIndex + 1); });
els.playPause.addEventListener("click", () => {
  if (playing) { stopPlayback(); return; }
  if (playFrames.length <= 1) return;
  if (playIndex >= playFrames.length - 1) showFrame(0);
  playing = true;
  els.playPause.disabled = false;
  els.playPause.textContent = t("mgPause");
  playTimer = setInterval(() => {
    if (playIndex >= playFrames.length - 1) { stopPlayback(); finishText(); return; }
    showFrame(playIndex + 1);
    if (playIndex >= playFrames.length - 1) { stopPlayback(); finishText(); }
  }, 450);
});

// ---------- Editor: tô cú pháp + gutter ----------
const renderHighlight = mountTextareaHighlight(els.source, els.highlight);
function syncGutter() {
  const lines = els.source.value.split("\n").length;
  let g = "";
  for (let i = 1; i <= lines; i++) g += i + "\n";
  els.gutter.textContent = g;
  els.gutter.scrollTop = els.source.scrollTop;
  els.highlight.scrollTop = els.source.scrollTop;
  els.highlight.scrollLeft = els.source.scrollLeft;
}
els.source.addEventListener("input", () => { syncGutter(); updatePreview(); });
els.source.addEventListener("scroll", syncGutter);
els.source.addEventListener("keydown", (ev) => {
  if ((ev.ctrlKey || ev.metaKey) && ev.key === "Enter") { ev.preventDefault(); runReal(); }
});

// ---------- Nhiệm vụ ----------
function loadMission(m, selEl) {
  mission = m;
  els.source.value = m.code;
  els.goal.textContent = m.goal;
  els.stdout.textContent = "";
  els.stderr.textContent = "";
  if (selEl) selEl.value = m.id;
  refreshEditor();
  els.source.scrollTop = 0;
  updatePreview();
}

els.mission.addEventListener("change", () => {
  const next = MISSIONS.find((m) => m.id === els.mission.value) || MISSIONS[0];
  if (next === mission) return;
  const dirty = els.source.value !== mission.code;
  if (dirty && !window.confirm(t("mgConfirmMission"))) {
    els.mission.value = mission.id;
    return;
  }
  loadMission(next, els.mission);
});

// ---------- Khởi tạo ----------
els.goal.textContent = mission.goal;
els.source.value = mission.code;
renderHighlight();
syncGutter();
highlightStaticBlocks(document);
updatePreview();
window.addEventListener("resize", () => { if (playIndex >= 0) showFrame(playIndex); });
