// mini-game.js - trang mini-game mê cung (VD-592): người học sửa danh sách
// `steps` trong mã ViScript, chương trình in từng khung hình theo giao thức
// `frame:<buoc>:<diem>` + lưới + dòng cuối `end:<THANG|CHUA_XONG>:<diem>:<buoc>`,
// trang này vẽ canvas và phát lại. Thắng/điểm chỉ công nhận từ dòng `end:` của
// lượt WASM thật; mô phỏng JS xem trước luôn gắn nhãn và tự tắt khi mã ngoài
// `steps` thay đổi. Worker: client riêng theo khuôn web/playground.js, giao
// thức với web/worker.js giữ nguyên (engine luôn vm), không sửa worker.js.
import { mountTextareaHighlight, highlightStaticBlocks, copyToClipboard } from "./highlight.js";
import { pageLang, t, tf, workerErrorText } from "./i18n.js";

const LANG = pageLang();

// Mã mẫu dùng tên biến tiếng Anh cho mọi ngôn ngữ (trừ bài đặt tên tiếng Việt
// có dấu ở tour). Chú thích trong mã mẫu được dịch theo ngôn ngữ trang.
const STEP_VAR = "steps";
const STEP_UP = "up";
const STEP_DOWN = "down";
const STEP_LEFT = "left";
const STEP_RIGHT = "right";
const DIRS = { up: [0, -1], down: [0, 1], left: [-1, 0], right: [1, 0] };
const DEFAULT_FACING = STEP_RIGHT;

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
const STARTER_EN = `# SPDX-License-Identifier: MIT OR Apache-2.0
# Maze mini-game - edit the steps list, then click Run.
# Characters: # wall · . empty · o coin · D goal · @ player (shown only when a frame is printed).

# === EDIT HERE: each step is "up", "down", "left" or "right" ===
# This is the only place you need to edit: add, remove or reorder steps, then click Run.
var steps: list[str] = [
    "right", "right", "right", "down", "down",
    "left", "left", "left", "down", "down",
    "right", "right", "right", "right", "right",
    "up", "up", "up", "right", "down",
]

# === Everything below is the game engine; you usually do not need to edit it ===

# Maze grid: each row is a list of characters (9 columns x 7 rows).
var grid: list[list[str]] = [
    ["#", "#", "#", "#", "#", "#", "#", "#", "#"],
    ["#", ".", ".", "o", ".", "#", ".", ".", "#"],
    ["#", ".", "#", "#", ".", "#", ".", ".", "#"],
    ["#", ".", ".", "o", ".", "#", ".", "D", "#"],
    ["#", ".", "#", "#", "#", "#", ".", ".", "#"],
    ["#", ".", ".", ".", ".", ".", ".", "#", "#"],
    ["#", "#", "#", "#", "#", "#", "#", "#", "#"],
]

# The character is a record: position, cell underneath, score, win flag and steps taken.
type Player:
    x: int
    y: int
    under: str
    score: int
    won: bool
    steps_taken: int

# Moving one step lives in impl: hitting a wall stays put, eating a coin adds a point,
# reaching the goal wins. The function returns a new character instead of mutating the old one.
impl Player:
    fn move(self, direction: str) -> Player:
        var next_x = self.x
        var next_y = self.y
        if direction == "up":
            next_y = self.y - 1
        elif direction == "down":
            next_y = self.y + 1
        elif direction == "left":
            next_x = self.x - 1
        elif direction == "right":
            next_x = self.x + 1
        if grid[next_y][next_x] == "#":
            self with steps_taken: self.steps_taken + 1
        else:
            var next_under = grid[next_y][next_x]
            var next_score = self.score
            if next_under == "o":
                next_score += 1
                next_under = "."
            self with x: next_x, y: next_y, under: next_under, score: next_score, won: self.won or next_under == "D", steps_taken: self.steps_taken + 1

# Print one frame: copy the player's row, put @ in the copy, print it, then restore it.
fn print_frame(player: Player):
    print("frame:{player.steps_taken}:{player.score}")
    var row_index = 0
    for row in grid:
        if row_index == player.y:
            var new_row = row
            new_row[player.x] = "@"
            print(new_row.join(""))
            new_row[player.x] = player.under
        else:
            print(row.join(""))
        row_index += 1

var player: Player = {x: 1, y: 1, under: ".", score: 0, won: false, steps_taken: 0}
print_frame(player)
for direction in steps:
    player = player.move(direction)
    # Write the cell under the player back into the grid so an eaten coin does not reappear when turning back.
    grid[player.y][player.x] = player.under
    print_frame(player)
    if player.won:
        break

if player.won:
    print("end:WIN:{player.score}:{player.steps_taken}")
else:
    print("end:INCOMPLETE:{player.score}:{player.steps_taken}")
`;

const WALL_BLOCK = `        if grid[next_y][next_x] == "#":
            self with steps_taken: self.steps_taken + 1
        else:
            var next_under = grid[next_y][next_x]
            var next_score = self.score
            if next_under == "o":
                next_score += 1
                next_under = "."
            self with x: next_x, y: next_y, under: next_under, score: next_score, won: self.won or next_under == "D", steps_taken: self.steps_taken + 1`;

const NO_WALL_BLOCK = `        var next_under = grid[next_y][next_x]
        var next_score = self.score
        if next_under == "o":
            next_score += 1
            next_under = "."
        self with x: next_x, y: next_y, under: next_under, score: next_score, won: self.won or next_under == "D", steps_taken: self.steps_taken + 1`;


const STEP_LIST_RE = new RegExp("var\\s+" + STEP_VAR + "\\s*:\\s*list\\[str\\]\\s*=\\s*\\[");

function replaceStepList(src, inner) {
  const m = STEP_LIST_RE.exec(src);
  if (!m) return src;
  const open = m.index + m[0].length; // ngay sau '[' mở danh sách (không phải của list[str])
  const close = src.indexOf("]", open);
  if (close < 0) return src;
  return src.slice(0, m.index) + "var " + STEP_VAR + ": list[str] = [" + inner + "]" + src.slice(close + 1);
}

// Comment lines in the English starter map to the same i18n keys as the
// Vietnamese starter; en values are the English text, ja/zh/ko are translations.
const STARTER_COMMENTS = {
  "# Maze mini-game - edit the steps list, then click Run.": "mgStarterIntro",
  "# Characters: # wall · . empty · o coin · D goal · @ player (shown only when a frame is printed).": "mgStarterChars",
  "# === EDIT HERE: each step is \"up\", \"down\", \"left\" or \"right\" ===": "mgStarterEdit",
  "# This is the only place you need to edit: add, remove or reorder steps, then click Run.": "mgStarterOnly",
  "# === Everything below is the game engine; you usually do not need to edit it ===": "mgStarterEngine",
  "# Maze grid: each row is a list of characters (9 columns x 7 rows).": "mgStarterGrid",
  "# The character is a record: position, cell underneath, score, win flag and steps taken.": "mgStarterRecord",
  "# Moving one step lives in impl: hitting a wall stays put, eating a coin adds a point,": "mgStarterMove1",
  "# reaching the goal wins. The function returns a new character instead of mutating the old one.": "mgStarterMove2",
  "# Print one frame: copy the player's row, put @ in the copy, print it, then restore it.": "mgStarterPrint",
  "# Write the cell under the player back into the grid so an eaten coin does not reappear when turning back.": "mgStarterRestore",
};

function localizeStarter(src) {
  return src.split("\n").map((line) => {
    const m = /^(\s*)(.*)$/.exec(line);
    const key = m && STARTER_COMMENTS[m[2]];
    return key ? m[1] + t(key) : line;
  }).join("\n");
}

const STARTER = STARTER_EN;
const STARTER_LOCAL = localizeStarter(STARTER);

const NV3_CODE = replaceStepList(
  STARTER_LOCAL.includes(WALL_BLOCK)
    ? STARTER_LOCAL.replace(WALL_BLOCK, NO_WALL_BLOCK)
    : STARTER_LOCAL,
  `"${STEP_UP}", "${STEP_DOWN}"`,
);

const MISSIONS = [
  {
    id: "nv1", wallCheck: true,
    goal: t("mgGoal1"),
    code: replaceStepList(STARTER_LOCAL, `"${STEP_RIGHT}", "${STEP_RIGHT}"`),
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
  stdout: $("mgStdout"), stderr: $("mgStderr"), details: $("mgDetails"),
};
const ctx = els.canvas.getContext("2d");

let mission = MISSIONS[0];
let facing = DEFAULT_FACING;
let playFrames = [];
let playIndex = -1;
let playTimer = null;
let playing = false;
let endInfo = null; // {win, score, buoc} từ dòng end: của lượt thật gần nhất
let playbackIsReal = false; // true chỉ trong lần phát lại từ lượt WASM thật
let busy = false;

// ---------- Trích bước + mô phỏng xem trước ----------
function stepListBlock(src) {
  const m = STEP_LIST_RE.exec(src);
  if (!m) return null;
  const open = m.index + m[0].length; // ngay sau '[' mở danh sách
  const close = src.indexOf("]", open);
  if (close < 0) return null;
  return { start: m.index, open, close };
}

function outsideStepList(src) {
  const b = stepListBlock(src);
  if (!b) return null;
  const transformed = src.slice(0, b.start) + "var " + STEP_VAR + "=[<CAC_BUOC>]" + src.slice(b.close + 1);
  return transformed.split("\n").map((s) => s.replace(/\s+$/, "")).join("\n").trim();
}

function parseSteps(src) {
  const b = stepListBlock(src);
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
    const em = /^end:(THANG|CHUAXONG|WIN|INCOMPLETE):(\d+):(\d+)$/.exec(lines[i]);
    if (em) end = { win: em[1] === "THANG" || em[1] === "WIN", score: Number(em[2]), buoc: Number(em[3]) };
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
      if (b.x > a.x) facing = STEP_RIGHT; else if (b.x < a.x) facing = STEP_LEFT;
      else if (b.y > a.y) facing = STEP_DOWN; else facing = STEP_UP;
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
  els.stage.scrollIntoView({ behavior: window.matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth", block: "center" });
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
function updatePreview() {
  stopPlayback();
  endInfo = null;
  playbackIsReal = false;
  const outside = outsideStepList(els.source.value);
  const templateOutside = outsideStepList(mission.code);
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
  // Chèn bước bằng D-pad/phím: nhảy thẳng tới khung mới để nhân vật di chuyển
  // ngay, không chờ hoạt ảnh 450 ms (người dùng phản hồi bị delay).
  showFrame(sim.frames.length - 1);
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
  const b = stepListBlock(src);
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
  updatePreview();
}

document.querySelectorAll(".mg-dir").forEach((btn) => {
  btn.addEventListener("click", () => insertStep(btn.dataset.dir));
});

document.addEventListener("keydown", (ev) => {
  if (ev.ctrlKey || ev.metaKey || ev.altKey) return;
  const el = ev.target;
  const tag = el && el.tagName;
  if (tag === "TEXTAREA" || tag === "INPUT" || tag === "SELECT" || (el && el.isContentEditable)) return;
  if (el && el.classList && el.classList.contains("editor-resize-handle")) return;
  const dir = {
    ArrowUp: STEP_UP, ArrowDown: STEP_DOWN, ArrowLeft: STEP_LEFT, ArrowRight: STEP_RIGHT,
    KeyW: STEP_UP, KeyS: STEP_DOWN, KeyA: STEP_LEFT, KeyD: STEP_RIGHT,
  }[ev.code];
  if (dir) { ev.preventDefault(); insertStep(dir); }
});

els.resetSteps.addEventListener("click", () => {
  const b = stepListBlock(els.source.value);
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
    if (els.details) els.details.open = true;
    return;
  }
  if (r.error) {
    if (els.details) els.details.open = true;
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
  els.state.textContent = ok ? t("copiedCode") : t("copyFailed");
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
