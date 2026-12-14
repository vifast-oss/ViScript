// SPDX-License-Identifier: MIT OR Apache-2.0
// lang-detect.js — đoán ngôn ngữ mặc định khi vào trang ViScript (ST-838).
// Bản sao của tools/lang-detect.vis (nguồn sự thật của quy tắc):
//   lựa chọn đã lưu (cookie vis-lang) > IP (cookie vis-country-lang do nginx đặt từ header nước của edge)
//   > navigator.languages > "vi".
// IP thắng trình duyệt khi lệch nhau; nút "ngôn ngữ trình duyệt" (banner cuối trang)
// cho phép chuyển tay về ngôn ngữ của trình duyệt — lựa chọn đó thắng mọi đoán tự động.
(function () {
  var SUPPORTED = ["vi", "en", "ja", "zh", "ko"];
  var AUTONYM = { vi: "Tiếng Việt", en: "English", ja: "日本語", zh: "简体中文", ko: "한국어" };
  var BANNER = {
    vi: "Xem bằng ngôn ngữ trình duyệt của bạn",
    en: "View in your browser language",
    ja: "ブラウザの言語で表示",
    zh: "用浏览器语言查看",
    ko: "브라우저 언어로 보기"
  };
  function langFromTag(tag) {
    var t = String(tag || "").toLowerCase();
    for (var i = 0; i < SUPPORTED.length; i++) {
      if (t.indexOf(SUPPORTED[i]) === 0) return SUPPORTED[i];
    }
    return "";
  }
  function langFromCountry(code) {
    var c = String(code || "").toUpperCase();
    if (c === "VN") return "vi";
    if (["CN", "TW", "HK", "SG", "MO"].indexOf(c) >= 0) return "zh";
    if (c === "KR" || c === "KP") return "ko";
    if (c === "JP") return "ja";
    if (["US", "GB", "AU", "CA", "NZ", "IE", "ZA"].indexOf(c) >= 0) return "en";
    return "";
  }
  function cookie(name) {
    var m = document.cookie.match(new RegExp("(?:^|; )" + name + "=([^;]*)"));
    return m ? decodeURIComponent(m[1]) : "";
  }
  function browserLang() {
    var langs = navigator.languages && navigator.languages.length ? navigator.languages : [navigator.language || ""];
    for (var i = 0; i < langs.length; i++) {
      var found = langFromTag(langs[i]);
      if (found) return found;
    }
    return "";
  }
  function detect() {
    var saved = langFromTag(cookie("vis-lang"));
    if (saved) return saved;
    var ipCookie = cookie("vis-country-lang");
    var byIp = SUPPORTED.indexOf(ipCookie) >= 0 ? ipCookie : langFromCountry(ipCookie);
    if (byIp) return byIp;
    var byBrowser = browserLang();
    if (byBrowser) return byBrowser;
    return "vi";
  }
  var GUIDE_SLUG = {
    "bat-dau-nhanh.html": "getting-started.html",
    "loi-thuong-gap.html": "common-errors.html",
    "tra-cuu.html": "reference.html"
  };
  // Bỏ tiền tố ngôn ngữ của trang hiện tại để quay về đường dẫn gốc kiểu VI.
  function basePath() {
    var p = location.pathname;
    for (var i = 1; i < SUPPORTED.length; i++) {
      var lang = SUPPORTED[i];
      if (p === "/" + lang || p === "/" + lang + "/") return "/";
      if (p.indexOf("/" + lang + "/") === 0) p = "/" + p.slice(lang.length + 2);
    }
    if (p === "" || p === "/index.html") return "/";
    return p;
  }
  // Tên tệp guide khác nhau giữa bản VI và bản dịch — ánh xạ hai chiều.
  function mapGuide(rest, lang) {
    var m = /^\/guide\/([^\/]+)$/.exec(rest);
    if (!m) return rest;
    var toVi = {};
    for (var k in GUIDE_SLUG) toVi[GUIDE_SLUG[k]] = k;
    var slug = lang === "vi" ? (toVi[m[1]] || m[1]) : (GUIDE_SLUG[m[1]] || m[1]);
    return "/guide/" + slug;
  }
  function pathFor(lang) {
    var rest = mapGuide(basePath(), lang);
    return (lang === "vi" ? "" : "/" + lang) + (rest === "/" ? "/" : rest);
  }
  var here = (document.documentElement.lang || "vi").split("-")[0];
  var want = detect();
  var isViPage = here === "vi";
  // mini-game chỉ có bản VI — không chuyển hướng sang bản dịch không tồn tại.
  var viOnly = basePath() === "/guide/mini-game.html";
  if (isViPage && !viOnly && want && want !== here && SUPPORTED.indexOf(want) >= 0) {
    var to = pathFor(want);
    if (to !== location.pathname) {
      location.replace(to + location.search + location.hash);
      return;
    }
  }
  // Nút chuyển sang ngôn ngữ trình duyệt — chỉ hiện khi trình duyệt khác trang hiện tại
  // và người dùng chưa chốt lựa chọn (cookie vis-lang trống).
  var bl = browserLang();
  if (!bl || bl === here || viOnly || cookie("vis-lang")) return;
  function showBanner() {
    if (document.querySelector(".lang-banner")) return;
    var bar = document.createElement("div");
    bar.className = "lang-banner";
    bar.setAttribute("role", "region");
    var btn = document.createElement("button");
    btn.type = "button";
    btn.className = "btn-ghost lang-banner-btn";
    btn.textContent = (BANNER[here] || BANNER.vi) + ": " + AUTONYM[bl];
    btn.addEventListener("click", function () {
      document.cookie = "vis-lang=" + bl + "; Path=/; Max-Age=31536000; SameSite=Lax";
      location.href = pathFor(bl) + location.search + location.hash;
    });
    var close = document.createElement("button");
    close.type = "button";
    close.className = "btn-ghost lang-banner-close";
    close.setAttribute("aria-label", "×");
    close.textContent = "×";
    close.addEventListener("click", function () {
      document.cookie = "vis-lang=" + here + "; Path=/; Max-Age=31536000; SameSite=Lax";
      bar.remove();
    });
    bar.append(btn, close);
    document.body.appendChild(bar);
  }
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", showBanner);
  else showBanner();
})();
