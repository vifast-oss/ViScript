// SPDX-License-Identifier: MIT OR Apache-2.0
// install-tabs.js - Hộp Tải xuống/Cài đặt nhanh ở hero (ST-829, VD-863).
// Tự chọn tab theo hệ điều hành; nút sao chép 1 chạm với phản hồi aria-live.
// Không có JS: tab đầu (Linux/macOS) hiện mặc định và mọi liên kết vẫn dùng được.

import { t } from "./i18n.js";

const box = document.querySelector("[data-install-tabs]");
if (box) {
  const tabs = [...box.querySelectorAll('[role="tab"]')];
  const panels = [...box.querySelectorAll('[role="tabpanel"]')];

  function selectTab(tab, focus = false) {
    if (!tab) return;
    for (const t of tabs) {
      const on = t === tab;
      t.setAttribute("aria-selected", String(on));
      t.tabIndex = on ? 0 : -1;
    }
    for (const p of panels) {
      p.hidden = p.id !== tab.getAttribute("aria-controls");
    }
    if (focus) tab.focus();
  }

  function detectTab() {
    const hay = `${navigator.userAgentData?.platform || ""} ${navigator.platform || ""} ${navigator.userAgent || ""}`.toLowerCase();
    return hay.includes("win")
      ? tabs.find((t) => t.dataset.os === "windows")
      : tabs.find((t) => t.dataset.os === "unix");
  }

  tabs.forEach((tab, i) => {
    tab.addEventListener("click", () => selectTab(tab));
    tab.addEventListener("keydown", (ev) => {
      let j = null;
      if (ev.key === "ArrowRight") j = (i + 1) % tabs.length;
      if (ev.key === "ArrowLeft") j = (i - 1 + tabs.length) % tabs.length;
      if (j !== null) { ev.preventDefault(); selectTab(tabs[j], true); }
    });
  });
  selectTab(detectTab() || tabs[0]);

  box.querySelectorAll("[data-copy-target]").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const src = document.getElementById(btn.dataset.copyTarget);
      const live = box.querySelector("[data-copy-live]");
      if (!src) return;
      let ok = false;
      try {
        await navigator.clipboard.writeText(src.textContent.trim());
        ok = true;
      } catch {
        const ta = document.createElement("textarea");
        ta.value = src.textContent.trim();
        document.body.appendChild(ta);
        ta.select();
        try { ok = document.execCommand("copy"); } catch { ok = false; }
        ta.remove();
      }
      const label = btn.querySelector("[data-copy-label]");
      if (label) {
        const old = label.textContent;
        label.textContent = ok ? "✓ " + t("copied") : t("copyFailedShort");
        if (ok) btn.classList.add("copied");
        setTimeout(() => {
          label.textContent = old;
          btn.classList.remove("copied");
        }, 1500);
      }
      if (live) live.textContent = ok ? "✓ " + t("copied") : "";
    });
  });
}
