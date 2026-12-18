// SPDX-License-Identifier: MIT OR Apache-2.0
// i18n.js - bộ nạp chuỗi giao diện + manifest ngôn ngữ do SERVER chọn (VD-867/VD-944).
//
// **Nguồn sự thật**:
//   - `web/server/i18n/<lang>.json` (chuỗi giao diện từng ngôn ngữ);
//   - `web/server/i18n/languages.json` (danh sách ngôn ngữ + metadata/UI shell).
// `vis-web-build` sinh `dist/i18n.json`, `dist/languages.json`,
// `dist/languages-client.json` và nhúng vào HTML:
//   <script type="application/json" id="vis-languages">...</script>
//   <script type="application/json" id="vis-i18n">{...}</script>
// Máy chủ ViScript (SSR) chèn tương tự cho các trang guide động.
//
// **Thêm ngôn ngữ tài liệu** (không sửa file JS này):
//   1. Thêm `docs/<lang>/guide/*.md`.
//   2. Tạo `web/server/i18n/<lang>.json` (cùng tập khóa).
//   3. Thêm một mục vào `web/server/i18n/languages.json`.
//   4. Chạy `./bin/vis-web-build --apply`.

function readManifest() {
  const el = document.getElementById("vis-languages");
  if (el) {
    try {
      const v = JSON.parse(el.textContent || "{}");
      if (v && Array.isArray(v.languages) && v.languages.length > 0) return v;
    } catch {
      /* rơi xuống fallback bên dưới */
    }
  }
  return { default: "vi", languages: [] };
}

const MANIFEST = readManifest();
const MANIFEST_CODES = MANIFEST.languages
  .map((item) => (item && typeof item.code === "string" ? item.code : ""))
  .filter(Boolean);

/** Ngôn ngữ mặc định theo manifest của trang. */
export const DEFAULT_LANG = typeof MANIFEST.default === "string" && MANIFEST.default ? MANIFEST.default : "vi";

/** Mã ngôn ngữ được hỗ trợ theo manifest (thứ tự dùng cho switcher và kiểm khóa). */
export const LANGS = MANIFEST_CODES.length > 0 ? MANIFEST_CODES : [DEFAULT_LANG];

/** Ngôn ngữ của trang hiện tại, suy từ `<html lang>`; thiếu/không hỗ trợ ⇒ mặc định. */
export function pageLang() {
  const raw = (document.documentElement.lang || DEFAULT_LANG).toLowerCase();
  const base = raw.split("-")[0];
  return LANGS.includes(base) ? base : DEFAULT_LANG;
}

/** Đọc bảng server đã nhúng trong `<script id="vis-i18n">`; thiếu ⇒ trả khóa. */
function readDict() {
  const el = document.getElementById("vis-i18n");
  if (!el) return {};
  try {
    const v = JSON.parse(el.textContent || "{}");
    return v && typeof v === "object" ? v : {};
  } catch {
    return {};
  }
}

const DICT = readDict();

/** Lấy chuỗi theo khóa cho ngôn ngữ của trang; thiếu khóa ⇒ chính khóa. */
export function t(key) {
  return DICT[key] ?? key;
}

/** Như `t` nhưng thay các `%s` lần lượt bằng tham số (dùng cho câu có số/giá trị). */
export function tf(key, ...args) {
  let out = t(key);
  for (const a of args) out = out.replace("%s", String(a));
  return out;
}

/**
 * Câu hiển thị cho lỗi do worker gửi lên. Worker chỉ gửi mã + dữ liệu kỹ thuật,
 * không tự dịch; mọi ngôn ngữ lấy câu từ bảng i18n do server chọn.
 */
export function workerErrorText(msg) {
  if (msg.code === "workerNotReady") return t("workerInitError");
  if (msg.code === "inputTooLarge") return t("inputTooLarge");
  if (msg.code === "wasmLoadError") {
    return tf("wasmLoadError", msg.status ?? "?", msg.url ?? "");
  }
  return msg.message || t("runError");
}
