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

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "nav-toggle";
  toggle.setAttribute("aria-controls", "nav-links");
  toggle.setAttribute("aria-expanded", "false");
  toggle.setAttribute("aria-label", "Mở menu");
  toggle.innerHTML =
    '<svg class="icon-menu" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>' +
    '<svg class="icon-close" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>';
  github.after(toggle);
  github.setAttribute("aria-label", "GitHub");

  nav.classList.add("nav-enhanced");
  nav.dataset.navEnhanced = "1";

  const setOpen = (open, focusToggle = false) => {
    nav.classList.toggle("nav-open", open);
    toggle.setAttribute("aria-expanded", String(open));
    toggle.setAttribute("aria-label", open ? "Đóng menu" : "Mở menu");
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
    if (window.innerWidth > 720 && nav.classList.contains("nav-open")) {
      setOpen(false);
    }
  });
})();
