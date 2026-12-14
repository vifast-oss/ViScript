// nav.js — thu gọn menu header trên mobile: logo + GitHub (icon) + nút menu.
// Không có JS thì header vẫn dùng dải link cuộn ngang như trước (progressive enhancement).
(() => {
  const nav = document.querySelector(".mainnav");
  if (!nav || nav.dataset.navEnhanced === "1") return;

  const brand = nav.querySelector(".brand");
  const github = nav.querySelector(".ghost-btn");
  if (!brand || !github) return;

  const links = [...nav.querySelectorAll(":scope > a")].filter(
    (a) => a !== brand && a !== github,
  );
  if (links.length === 0) return;

  const panel = document.createElement("div");
  panel.className = "nav-links";
  panel.id = "nav-links";
  links[0].before(panel);
  for (const a of links) panel.append(a);

  const pageLang = (document.documentElement.lang || "vi").split("-")[0].toLowerCase();

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "nav-toggle";
  toggle.setAttribute("aria-controls", "nav-links");
  toggle.setAttribute("aria-expanded", "false");
  const menuLabels = {
    vi: ["Mở menu", "Đóng menu"],
    en: ["Open menu", "Close menu"],
    ja: ["メニューを開く", "メニューを閉じる"],
    zh: ["打开菜单", "关闭菜单"],
    ko: ["메뉴 열기", "메뉴 닫기"],
  };
  const menuLabel = (open) => (menuLabels[pageLang] || menuLabels.vi)[open ? 1 : 0];
  toggle.setAttribute("aria-label", menuLabel(false));
  toggle.innerHTML =
    '<svg class="icon-menu" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>' +
    '<svg class="icon-close" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>';
  github.after(toggle);
  github.setAttribute("aria-label", "GitHub");

  // ST-829: bộ chuyển VI|EN|JA từ <link rel="alternate" hreflang> (một nguồn sự thật duy nhất).
  const alternates = [...document.querySelectorAll('link[rel="alternate"][hreflang]')]
    .filter((a) => a.getAttribute("hreflang") !== "x-default");
  if (alternates.length > 1 && !nav.querySelector(".lang-switch")) {
    const sw = document.createElement("span");
    sw.className = "lang-switch";
    sw.setAttribute("aria-label", "Ngôn ngữ / Language / 言語 / 语言 / 언어");
    for (const link of alternates) {
      const code = link.getAttribute("hreflang");
      const a = document.createElement("a");
      a.href = link.href;
      a.setAttribute("hreflang", code);
      a.textContent = ({ vi: "VI", en: "EN", ja: "JA", "zh-Hans": "中文", ko: "한국어" })[code] || code.toUpperCase();
      if (code.split("-")[0] === pageLang) a.setAttribute("aria-current", "true");
      sw.appendChild(a);
    }
    toggle.before(sw);
  }

  // ST-838: chốt lựa chọn ngôn ngữ của người dùng vào cookie (thắng mọi đoán tự động).
  document.addEventListener("click", (ev) => {
    const a = ev.target.closest ? ev.target.closest(".lang-switch a") : null;
    if (a) {
      const code = (a.getAttribute("hreflang") || "").split("-")[0];
      if (code) document.cookie = "vis-lang=" + code + "; Path=/; Max-Age=31536000; SameSite=Lax";
    }
  });

  nav.classList.add("nav-enhanced");
  nav.dataset.navEnhanced = "1";

  const setOpen = (open, focusToggle = false) => {
    nav.classList.toggle("nav-open", open);
    toggle.setAttribute("aria-expanded", String(open));
    toggle.setAttribute("aria-label", menuLabel(open));
    if (open) {
      panel.querySelector("a")?.focus();
    } else if (focusToggle) {
      toggle.focus();
    }
  };

  toggle.addEventListener("click", () => {
    setOpen(!nav.classList.contains("nav-open"));
  });

  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && nav.classList.contains("nav-open")) {
      setOpen(false, true);
    }
  });

  document.addEventListener("click", (ev) => {
    if (nav.classList.contains("nav-open") && !nav.contains(ev.target)) {
      setOpen(false);
    }
  });

  window.addEventListener("resize", () => {
    if (window.innerWidth > 900 && nav.classList.contains("nav-open")) {
      setOpen(false);
    }
  });
})();
