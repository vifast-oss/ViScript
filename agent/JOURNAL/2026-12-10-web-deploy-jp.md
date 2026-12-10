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
