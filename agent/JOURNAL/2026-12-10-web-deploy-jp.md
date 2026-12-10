<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Deploy web W1 lên `jp` (2026-12-10)

- **Ngày:** 2026-12-10 · **Người thực hiện:** phiên chính (theo lệnh chủ dự án triển khai cả 3 lát)
- **Đích:** `https://viscript.vifast.org/` trên `root@100.104.111.17` (vm-1634a404-d1),
  thư mục `/opt/viscript-web`, container `viscript-web` (nginx 1.27-alpine) nối mạng
  `coolify`, Traefik của Coolify cấp cert Let's Encrypt qua HTTP challenge.
- **Artifact:** `web/dist` đóng gói bằng `bin/vis-web-build --apply` từ mã nguồn
  commit `77214881` (R124): wasm `assets/vis-wasm-run-095aadbd.wasm`
  sha256 `095aadbd4759eef7697cccaf115ccbe12131355b7c908f675c2bf4f932449b1e`
  (thô 4.913.455 B, gzip-9 1.476.339 B); `SHA256SUMS` tự verify đạt trước khi niêm phong.
- **Cách deploy:** `VIS_WEB_ROOT=/home/ps/ViScript bash web/deploy/vis-web-deploy.sh`
  — dry-run sạch trước, rồi `--apply`: rsync staging `dist.new-<ts>` →
  `sha256sum -c` trên `jp` → xoay thư mục (`dist` → `dist.bak-<ts>`, mới → `dist`) →
  `docker compose config -q` + `up -d --build`.
- **Kiểm chứng sau deploy (đều đạt):**
  - `http://viscript.vifast.org/` → 307 redirect https.
  - `https://viscript.vifast.org/healthz` → `ok` (200).
  - Chứng chỉ: `CN=viscript.vifast.org`, issuer Let's Encrypt (sau ~1 phút chờ ACME;
    lúc đầu là TRAEFIK DEFAULT CERT trong lúc chờ cấp).
  - Wasm asset: `application/wasm`, gzip, `cache-control: immutable`, sha tải về khớp.
  - CSP trên trang chính có đủ `connect-src 'self'`, `frame-src 'none'`,
    `frame-ancestors 'none'` (bản đã cứng hoá so với mẫu prototype).
  - Chrome headless mở trang thật: hiện playground (textarea, nút Chạy, bài `xin-chao`),
    tiêu đề “ViScript trên web — prototype”.
  - E2 trong repo trước deploy: 24/24 byte-exact hai lần trên `web/dist`.
- **Rollback một dòng** (bản áp 20261210154736):
  `ssh root@100.104.111.17 "cd /opt/viscript-web && mv dist dist.bad-20261210154736 && mv dist.bak-20261210154736 dist && docker compose up -d --build"`
- **Ghi chú:** thư mục `dist.bak-*` giữ tối đa 3 bản (script tự dọn sau khi bản mới
  up thành công). Đổi nội dung sau này: build lại bằng `bin/vis-web-build --apply`
  rồi chạy lại `web/deploy/vis-web-deploy.sh --apply`.

## Deploy redesign — 2026-12-10 (sau R125)

- **Đích:** cùng `/opt/viscript-web` trên `jp`; artifact từ mã nguồn
  commit `f2a50667` (VD-589) qua `bin/vis-web-build --apply` rồi
  `web/deploy/vis-web-deploy.sh --apply` (dry-run sạch trước).
  Wasm giữ nguyên sha `095aadbd4759…` (0 tệp Rust đổi), gzip-9 1.476.348 B.
- **Nghiệm thu trực tiếp bằng agent-browser trên site sống (đều đạt):**
  trang chính hiện segmented VM được chọn mặc định (`aria-pressed=true`,
  select=`vm`), gutter + tô cú pháp (`span.tok-*`) có mặt, sidebar 12 bài;
  chọn “Báo cáo doanh số” + Chạy cho stdout đúng (`tổng: 520…`, exit 0);
  tour đủ 12 widget `.pg-embed`, Bài 1 ra `Xin chào, ViScript!`, Bài 12 ra
  đúng bảng điểm lớp; widget VS0413 ở trang lỗi-thường-gặp cho exit 2 + chẩn
  đoán `VS0413`; trang bắt-đầu-nhanh widget chạy đúng. Ảnh chụp lưu
  `/tmp/agent-browser-live/{index,tour}.png` ở máy làm việc.
- **Ghi nhận giữ nguyên từ hai lượt kiểm thử bản VD-588:** SPA fallback cũ đã
  sửa ở nginx của bản redesign (asset có đuôi thiếu ⇒ 404 thật, kiểm chứng
  bằng ma trận 13 URI trên cấu hình repo); các cảnh báo console meta-CSP và
  redirect 302/307 là ghi nhận quen thuộc, không chặn vận hành.
- **Rollback của lượt redesign:** dòng `# rollback (một dòng)` do script deploy
  in ở lượt áp này (TS mới) — xem log phiên deploy trong lịch sử phiên làm việc;
  thư mục `dist.bak-<TS>` trên `jp` là đệm lui.

## Deploy homepage + highlight + logo — 2026-12-10 (sau R126)

- **Đích:** cùng `/opt/viscript-web` trên `jp`; artifact từ mã nguồn
  `d2b782f0` (VD-590 + VD-591) qua `bin/vis-web-build --apply` rồi
  `VIS_WEB_ROOT=/home/ps/ViScript web/deploy/vis-web-deploy.sh --apply`.
  Wasm giữ nguyên sha `095aadbd4759…` (0 tệp Rust đổi), gzip-9 1.476.348 B.
- **Nghiệm thu trực tiếp bằng agent-browser trên site sống (đều đạt):**
  header có logo icon (tải thật, 32px) cạnh wordmark; favicon SVG 200;
  không còn phần tử chọn engine (`[data-engine]`, `#engine`, select trong
  widget đều 0); hero hai cột + widget Bài 1 chạy thật cho
  `Xin chào, ViScript!` exit 0; bản mobile 390px xếp một cột, logo giữ nguyên.
  `/healthz` → `ok`. Lúc vừa áp, trang trả 503 trong giây đầu (container đang
  khởi động) rồi lên 200 — đã kiểm lại sau đó.
- **Ảnh chụp:** `/tmp/home2-{desktop,mobile-c}.png`,
  `/tmp/home2-{toml-b,range}.png`, `/tmp/live-home-{desktop,mobile}.png`
  ở máy làm việc.
- **Rollback của lượt này:**
  `ssh root@100.104.111.17 "cd /opt/viscript-web && mv dist dist.bad-20261210164133 && mv dist.bak-20261210164133 dist && docker compose up -d --build"`

## Deploy mini-game + REPL + ví dụ 19 bài — 2026-12-10 (sau R127, đợt web trước phát hành)

- **Đích:** cùng `/opt/viscript-web` trên `jp`; artifact từ mã nguồn
  `48f577ea` (VD-592/593) qua `bin/vis-web-build --apply` rồi
  `VIS_WEB_ROOT=/home/ps/ViScript web/deploy/vis-web-deploy.sh --apply`
  (dry-run sạch trước). Wasm giữ nguyên sha `095aadbd4759…`.
- **Nghiệm thu trực tiếp bằng agent-browser trên site sống (đều đạt):**
  `/` có mục gom ưu điểm và lưới đặc điểm 9 thẻ; `/playground.html` deep-link
  bài học và REPL gửi `print(40 + 2)` ra `42`; `/guide/mini-game.html` hiện
  mô phỏng nhiệm vụ 1 đúng điểm/bước; tour đủ 19 widget; `/healthz` → `ok`.
- **Ảnh chụp:** `/tmp/polish-home-{desktop,mobile}.png`, `/tmp/origin-desktop.png`,
  `/tmp/mg-{nv1-run,nv2-win,mobile}.png`, `/tmp/repl-{desktop,mobile}.png` ở máy làm việc.
- **Rollback của lượt này:**
  `ssh root@100.104.111.17 "cd /opt/viscript-web && mv dist dist.bad-20261210174142 && mv dist.bak-20261210174142 dist && docker compose up -d --build"`

## Deploy hợp nhất stdin + web song song — 2026-12-10 (sau R129)

- **Đích:** cùng `/opt/viscript-web` trên `jp`; artifact từ mã nguồn
  `8e3f8577` (merge `plan/web-stdin-input` vào `main`) qua `bin/vis-web-build --apply`
  rồi `VIS_WEB_ROOT=/home/ps/ViScript web/deploy/vis-web-deploy.sh --apply`.
- **Nghiệm thu:** `/healthz` ok; trang sân chơi có ô dữ liệu đầu vào và bài
  nhập bàn phím; khối mã tĩnh có icon sao chép góc phải kèm padding chừa chỗ.
- **Rollback của lượt này:**
  `ssh root@100.104.111.17 "cd /opt/viscript-web && mv dist dist.bad-20261210190226 && mv dist.bak-20261210190226 dist && docker compose up -d --build"`
