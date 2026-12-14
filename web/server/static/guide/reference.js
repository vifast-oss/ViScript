// reference.js - tô cú pháp các khối mã tĩnh + lọc thư viện chuẩn.
import { highlightStaticBlocks } from "../highlight.js";
import { t, tf } from "../i18n.js";

highlightStaticBlocks(document);

const input = document.getElementById("apiFilter");
const count = document.getElementById("apiCount");
const groups = [...document.querySelectorAll(".api-group")];
const total = groups.reduce((n, g) => n + g.querySelectorAll(".api-list li").length, 0);

function update() {
  const q = (input?.value || "").trim().toLowerCase();
  let visible = 0;
  for (const g of groups) {
    const moduleHit = !q || (g.dataset.module || "").includes(q);
    let n = 0;
    for (const li of g.querySelectorAll(".api-list li")) {
      const hit = !q || moduleHit || (li.dataset.search || "").includes(q);
      li.hidden = !hit;
      if (hit) n++;
    }
    g.hidden = !!q && n === 0;
    if (q && n > 0) g.open = true;
    else if (!q) g.open = false;
    visible += n;
  }
  if (count) {
    count.textContent = q ? tf("apiCountFiltered", visible, total) : tf("apiCountAll", total, groups.length);
  }
}

if (input) {
  input.addEventListener("input", update);
  update();
}
