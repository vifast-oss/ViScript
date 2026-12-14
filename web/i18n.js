// SPDX-License-Identifier: MIT OR Apache-2.0
// i18n.js — bộ nạp chuỗi giao diện đa ngôn ngữ (ST-838, tách bạch theo ngôn ngữ).
//
// **Cấu trúc**: mỗi ngôn ngữ là MỘT tệp riêng trong `web/i18n/<lang>.js`, export
// default một bảng khóa → chuỗi. Tệp này chỉ là bộ nạp: xác định ngôn ngữ của trang
// (`<html lang>`) rồi lấy đúng bảng của ngôn ngữ đó. Muốn sửa/soát chuỗi một ngôn ngữ,
// mở đúng một tệp — không có chỗ nào trộn chuỗi nhiều ngôn ngữ trong cùng tệp.
//
// **Thêm ngôn ngữ mới** (4 bước, theo thứ tự):
//   1. Tạo `web/i18n/<lang>.js` (copy một tệp có sẵn, dịch toàn bộ giá trị).
//   2. Thêm mã vào `LANGS` bên dưới + import vào `MODULES`.
//   3. Trang mới phải có `<html lang="<lang>">` và đặt trong `web/<lang>/`.
//   4. Chạy `./bin/vis-web-build --apply` — bước kiểm sẽ báo khóa thiếu/lệch.
//
// Tệp này nạp bằng `<script type="module">`; app.js/playground.js/repl.js/highlight.js
// import `t`/`tf` từ đây nên tất cả dùng chung một nguồn chuỗi duy nhất.

import vi from "./i18n/vi.js";
import en from "./i18n/en.js";
import ja from "./i18n/ja.js";
import zh from "./i18n/zh.js";
import ko from "./i18n/ko.js";

/** Mã ngôn ngữ được hỗ trợ (thứ tự dùng cho switcher và kiểm khóa). */
export const LANGS = ["vi", "en", "ja", "zh", "ko"];

/** Bảng chuỗi theo ngôn ngữ — một tệp nguồn cho mỗi ngôn ngữ. */
const MODULES = { vi, en, ja, zh, ko };

/** Ngôn ngữ của trang hiện tại, suy từ `<html lang>`; rỗng/không hỗ trợ ⇒ `vi`. */
export function pageLang() {
  const raw = (document.documentElement.lang || "vi").toLowerCase();
  const base = raw.split("-")[0];
  return LANGS.includes(base) ? base : "vi";
}

/** Lấy chuỗi theo khóa cho ngôn ngữ của trang; thiếu khóa ⇒ rơi về `vi`, rồi về chính khóa. */
export function t(key, lang = pageLang()) {
  const table = MODULES[lang] || MODULES.vi;
  return table[key] ?? MODULES.vi[key] ?? key;
}

/** Như `t` nhưng thay các `%s` lần lượt bằng tham số (dùng cho câu có số/giá trị). */
export function tf(key, ...args) {
  let out = t(key);
  for (const a of args) out = out.replace("%s", String(a));
  return out;
}

/** Áp chuỗi dịch cho các phần tử tĩnh khai báo data-i18n / data-i18n-aria trên trang. */
export function applyStaticI18n(root = document) {
  const lang = pageLang();
  root.querySelectorAll("[data-i18n]").forEach((e) => {
    e.textContent = t(e.dataset.i18n, lang);
  });
  root.querySelectorAll("[data-i18n-aria]").forEach((e) => {
    e.setAttribute("aria-label", t(e.dataset.i18nAria, lang));
  });
}
