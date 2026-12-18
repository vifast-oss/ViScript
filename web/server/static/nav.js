// nav.js - thu gọn menu header trên mobile + bộ chọn ngôn ngữ (progressive enhancement).
// Nhãn ngôn ngữ, tên tự thân, cờ và nhãn menu đọc từ manifest `#vis-languages`
// (sinh từ web/server/i18n/languages.json); không hardcode danh sách 5 ngôn ngữ.
(() => {
  const nav = document.querySelector(".mainnav");
  if (!nav || nav.dataset.navEnhanced === "1") return;

  const brand = nav.querySelector(".brand");
  const github = nav.querySelector(".ghost-btn");
  if (!brand || !github) return;

  function readManifest() {
    const el = document.getElementById("vis-languages");
    if (el) {
      try {
        const v = JSON.parse(el.textContent || "{}");
        if (v && Array.isArray(v.languages) && v.languages.length > 0) return v;
      } catch {
        /* fallback */
      }
    }
    return { default: "vi", languages: [] };
  }

  const manifest = readManifest();
  const langs = Array.isArray(manifest.languages) ? manifest.languages : [];
  const defaultLang = manifest.default || (langs[0] && langs[0].code) || "vi";
  const pageLang = (document.documentElement.lang || defaultLang).split("-")[0].toLowerCase();

  const findMeta = (rawCode) => {
    if (!rawCode) return null;
    const raw = String(rawCode);
    const base = raw.toLowerCase().split("-")[0];
    return (
      langs.find((x) => x && (x.code === raw || x.code === base || x.hreflang === raw)) ||
      null
    );
  };
  const currentMeta = findMeta(pageLang) || findMeta(defaultLang);
  const ui = (key) => {
    const cur = currentMeta && currentMeta[key];
    if (cur) return cur;
    const def = findMeta(defaultLang);
    return (def && def[key]) || "";
  };
  const labelOf = (rawCode, full) => {
    const meta = findMeta(rawCode);
    if (!meta) return String(rawCode || "").toUpperCase();
    const name = full ? meta.name || meta.code : meta.short || meta.code;
    return meta.flag ? `${meta.flag} ${name}` : name;
  };

  const links = [...nav.querySelectorAll(":scope > a")].filter(
    (a) => a !== brand && a !== github,
  );
  if (links.length === 0) return;

  const panel = document.createElement("div");
  panel.className = "nav-links";
  panel.id = "nav-links";
  links[0].before(panel);
  for (const a of links) panel.append(a);
  // Đưa switcher ngôn ngữ vào panel: desktop `display: contents` giữ nguyên hàng,
  // mobile/tablet switcher nằm trong menu thay vì làm tràn thanh header.
  const existingSwitch = nav.querySelector(".lang-switch");
  if (existingSwitch) panel.append(existingSwitch);

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "nav-toggle";
  toggle.setAttribute("aria-controls", "nav-links");
  toggle.setAttribute("aria-expanded", "false");
  const menuOpen = ui("menuOpen") || "Open menu";
  const menuClose = ui("menuClose") || "Close menu";
  const menuLabel = (open) => (open ? menuClose : menuOpen);
  toggle.setAttribute("aria-label", menuLabel(false));
  toggle.innerHTML =
    '<svg class="icon-menu" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>' +
    '<svg class="icon-close" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>';
  github.after(toggle);
  github.setAttribute("aria-label", "GitHub");

  // Language switcher luôn do SSR/client tĩnh sinh sẵn trong HTML (SEO, no-JS).
  // JS chỉ nâng cấp thành <select> gọn; nếu thiếu switcher thì giữ nguyên.
  // Biến switcher tĩnh thành <select> gọn: một hàng, dễ dùng trên mobile,
  // vẫn giữ link tĩnh làm fallback khi không có JS.
  const swStatic = nav.querySelector(".lang-switch");
  if (swStatic) {
    const swLinks = [...swStatic.querySelectorAll("a")];
    if (swLinks.length > 1) {
      const mobile = window.matchMedia("(max-width: 640px)").matches;
      const picker = document.createElement("label");
      picker.className = "lang-picker";
      const sel = document.createElement("select");
      sel.id = "langSelect";
      sel.setAttribute("aria-label", swStatic.getAttribute("aria-label") || ui("languageAria") || "Language");
      for (const link of swLinks) {
        const rawCode = link.getAttribute("hreflang") || "";
        const opt = document.createElement("option");
        opt.value = link.href;
        opt.textContent = labelOf(rawCode, !mobile) || link.textContent.trim();
        if (link.getAttribute("aria-current") === "true") opt.selected = true;
        sel.appendChild(opt);
      }
      sel.addEventListener("change", () => {
        const opt = swLinks.find((a) => a.href === sel.value);
        const meta = findMeta(opt?.getAttribute("hreflang") || "");
        const baseCode = meta ? meta.code : (opt?.getAttribute("hreflang") || "").split("-")[0];
        if (baseCode) document.cookie = "vis-lang=" + baseCode + "; Path=/; Max-Age=31536000; SameSite=Lax";
        location.href = sel.value;
      });
      picker.innerHTML =
        '<svg class="lang-globe" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a15 15 0 0 1 0 18M12 3a15 15 0 0 0 0 18"/></svg>';
      picker.appendChild(sel);
      const chev = document.createElement("span");
      chev.className = "lang-chev";
      chev.setAttribute("aria-hidden", "true");
      chev.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><path d="m6 9 6 6 6-6"/></svg>';
      picker.appendChild(chev);
      // Bộ chọn ngôn ngữ luôn nằm ngoài menu mobile, cạnh GitHub + nút menu.
      nav.insertBefore(picker, github);
      nav.classList.add("has-lang-picker");
    }
  }

  // ST-838: chốt lựa chọn ngôn ngữ của người dùng vào cookie (thắng mọi đoán tự động).
  document.addEventListener("click", (ev) => {
    const a = ev.target.closest ? ev.target.closest(".lang-switch a") : null;
    if (a) {
      const meta = findMeta(a.getAttribute("hreflang") || "");
      const code = meta ? meta.code : (a.getAttribute("hreflang") || "").split("-")[0];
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
