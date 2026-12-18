// SPDX-License-Identifier: MIT OR Apache-2.0
// admin/timezone.js - gửi độ lệch + tên múi giờ trình duyệt cho dashboard /admin.
// Cookie `vis-tz` = số phút lệch UTC (ví dụ 420, -240, 330) hoặc "server" khi
// quản trị viên chọn tay dùng múi giờ máy chủ. `vis-tz-name` = tên IANA
// (Asia/Ho_Chi_Minh). Chỉ reload một lần khi giá trị khác cookie hiện tại.
(function () {
  try {
    var match = document.cookie.match(/(?:^|; )vis-tz=([^;]*)/);
    var current = match ? decodeURIComponent(match[1]) : "";
    if (current === "server") return; // chế độ máy chủ do người dùng chọn tay
    var offset = -new Date().getTimezoneOffset();
    if (!Number.isFinite(offset)) return;
    offset = Math.max(-720, Math.min(840, Math.round(offset)));
    var value = String(offset);
    var tzName = "";
    try {
      tzName = String(Intl.DateTimeFormat().resolvedOptions().timeZone || "");
      if (!/^[A-Za-z0-9_+/-]{1,64}$/.test(tzName)) tzName = "";
    } catch (e) {
      tzName = "";
    }
    var nameMatch = document.cookie.match(/(?:^|; )vis-tz-name=([^;]*)/);
    var currentName = nameMatch ? decodeURIComponent(nameMatch[1]) : "";
    if (current === value && currentName === tzName) return;
    var secure = location.protocol === "https:" ? "; Secure" : "";
    var maxAge = "; Path=/; Max-Age=31536000; SameSite=Lax" + secure;
    document.cookie = "vis-tz=" + encodeURIComponent(value) + maxAge;
    document.cookie = "vis-tz-name=" + encodeURIComponent(tzName) + maxAge;
    location.reload();
  } catch (e) {
    /* không chặn dashboard khi trình duyệt tắt cookie/JS */
  }
})();
