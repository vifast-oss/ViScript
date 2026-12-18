// SPDX-License-Identifier: MIT OR Apache-2.0
// admin/timezone.js - gửi độ lệch múi giờ trình duyệt cho dashboard /admin.
// Cookie `vis-tz` = số phút lệch UTC (ví dụ 420, -240, 330), server tự kẹp
// trong UTC-12..UTC+14. Chỉ tải lại một lần khi giá trị khác cookie hiện tại.
(function () {
  try {
    var offset = -new Date().getTimezoneOffset();
    if (!Number.isFinite(offset)) return;
    offset = Math.max(-720, Math.min(840, Math.round(offset)));
    var value = String(offset);
    var match = document.cookie.match(/(?:^|; )vis-tz=([^;]*)/);
    var current = match ? decodeURIComponent(match[1]) : "";
    if (current === value) return;
    var secure = location.protocol === "https:" ? "; Secure" : "";
    document.cookie = "vis-tz=" + encodeURIComponent(value) + "; Path=/; Max-Age=31536000; SameSite=Lax" + secure;
    location.reload();
  } catch (e) {
    /* không chặn dashboard khi trình duyệt tắt cookie/JS */
  }
})();
