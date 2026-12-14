// SPDX-License-Identifier: MIT OR Apache-2.0
// i18n.js - bộ nạp chuỗi giao diện từ dữ liệu do SERVER chọn (ST-838, VD-867).
//
// **Nguồn sự thật** vẫn là `web/i18n/<lang>.js` (mỗi ngôn ngữ một tệp) để soát/dịch.
// Khi build, `vis-web-build` chuyển các tệp đó thành `dist/i18n.json` và nhúng **đúng
// một** bảng ngôn ngữ của trang vào HTML:
//
//   <script type="application/json" id="vis-i18n">{...}</script>
//
// Nhờ vậy client không còn import 5 tệp JS ngôn ngữ; máy chủ ViScript (SSR) cũng chèn
// cùng bảng nếu trang chưa có. `t()` chỉ đọc bảng đã được server chọn.
//
// **Thêm ngôn ngữ mới**:
//   1. Tạo `web/i18n/<lang>.js` (copy một tệp có sẵn, dịch toàn bộ giá trị).
//   2. Thêm mã vào `LANGS` bên dưới.
//   3. Trang mới phải có `<html lang="<lang>">` và đặt trong `web/<lang>/`.
//   4. Chạy `./bin/vis-web-build --apply` - bước kiểm sẽ báo khóa thiếu/lệch.

/** Mã ngôn ngữ được hỗ trợ (thứ tự dùng cho switcher và kiểm khóa). */
export const LANGS = ["vi", "en", "ja", "zh", "ko"];

/** Ngôn ngữ của trang hiện tại, suy từ `<html lang>`; rỗng/không hỗ trợ ⇒ `vi`. */
export function pageLang() {
  const raw = (document.documentElement.lang || "vi").toLowerCase();
  const base = raw.split("-")[0];
  return LANGS.includes(base) ? base : "vi";
}

/** Đọc bảng server đã nhúng; nếu chạy tĩnh không có nhúng thì tải `i18n.json` một lần. */
async function readDict() {
  const el = document.getElementById("vis-i18n");
  if (el) {
    try {
      const v = JSON.parse(el.textContent || "{}");
      if (v && typeof v === "object") return v;
    } catch { /* rơi xuống fetch */ }
  }
  try {
    const r = await fetch(new URL("./i18n.json", import.meta.url));
    if (r.ok) {
      const all = await r.json();
      const one = all && all[pageLang()];
      if (one && typeof one === "object") return one;
    }
  } catch { /* không có dữ liệu: trả khóa */ }
  return {};
}

const DICT = await readDict();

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
