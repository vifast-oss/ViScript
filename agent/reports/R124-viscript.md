<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R124 — Báo cáo ViScript (Web W1 lát repo · chép pack playground vào repo + rebuild wasm)

- **Round:** R124
- **HEAD:** `013d2185`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-504a..b` trên `plan/web-w1-playground` (lát repo của Web W1;
  deploy `jp` là lát 3 tách riêng ngay sau báo cáo này).
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Web W1 lát repo (`VD-588`): playground trình duyệt vào repo ở dạng **nguồn**
(wasm ~5 MB không chép sẵn — build lúc đóng gói), kèm rebuild wasm từ HEAD
đã merge để loại artifact đóng băng cũ trước S185:

- Chép 22 tệp pack nguyên văn vào `web/` (6 gốc + `guide/` 5 + `vendor/` 11)
  theo manifest tường minh (không `cp -r` cả cây — tránh symlink wasm), đối
  chiếu byte từng tệp với pack; sinh 2 sidecar `.license` cho hai JSON (R3);
  thêm `/web/dist/` vào `.gitignore`.
- `bin/vis-web-build` (vá từ nháp pack): SPDX dòng 2, `unset CARGO_TARGET_DIR`
  trước build, cổng chống symlink + đối chiếu sha bản chép (exit 7), sinh
  `SHA256SUMS` nguyên tử tmp+`mv` rồi tự verify (exit 8), cổng gzip ≤ 2 MiB.
- `bin/vis-wasm-suite`: thêm ca `json_encode_result` khóa kênh `Result` của
  `json.encode_pretty` trên wasm cả hai engine.
- Liên kết playground từ `README.md` (sau Cách 2 REPL) và
  `docs/getting-started.md`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| Rebuild wasm từ HEAD | 4.913.455 B thô, gzip-9 1.476.339 B (≤ 2 MiB), sha `095aadbd…` |
| `bin/vis-web-build --apply` | đóng gói + `sha256sum -c` đạt |
| `bin/vis-wasm-suite --no-build --require-runtime` | **30/30** (14 ca cũ + `json_encode_result`, × interp/vm) |
| E2 trên `web/dist` trong repo (`harness-lessons.mjs`) | **24/24 byte-exact hai lần liên tiếp** (12 bài × 2 engine; `toml-config` xanh sau rebuild) |
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |

## 3. Thay đổi

- 32 tệp mới/sửa (`web/**`, `bin/vis-web-build`, `bin/vis-wasm-suite`,
  `.gitignore`, README/getting-started); `agent/DECISIONS.md` — `VD-588`;
  `QUEUE` **951**; index **577**. Không đổi mã Rust sản phẩm.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- Conformance giữ nguyên **577/577**; suite wasm **30/30**.

## 5. Kiểm chứng subagent

Điều tra lệch `Result` ở wasm-runner kết luận artifact đóng băng (không phải
lỗi tầng in); hai bản kế hoạch rebuild được đối chiếu chéo và hợp nhất
(trọng tài: bỏ `--bin`, sums nguyên tử, E2 chốt trên `web/dist` hai lần);
manifest chép repo liệt kê từng tệp kèm sha256 đối chiếu.

## 6. Việc tiếp theo

- **Deploy `jp` (lát 3)**: đóng gói lại `web/dist`, rsync staging +
  `sha256sum -c` trên `jp`, xoay thư mục, docker compose lên Traefik
  (`viscript.vifast.org`, cert letsencrypt sẵn) — thực hiện ngay sau báo cáo này.
- **Bin-hardening đợt 3 (B `-e`)** theo bản đồ v3.
