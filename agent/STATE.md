<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R172-viscript.md`](reports/R172-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1396` hàng, cuối `ST-862` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-887`, 876 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình `v0.6.0` (đã phát hành 2026-12-14, `VD-887`; Pha 3 Async v2 + Pha 7 hiệu năng DONE) → Pha 4 (`ST-846..856`) chờ duyệt; chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-15, `VD-601..887`: ST-842..862 + phát hành `v0.6.0` ĐÃ ĐÓNG · API-STD 420/27 · `1396` hàng QUEUE (cuối `ST-862` DONE) · SO-NO `252 = 0/246/0/5/1` · `v0.6.0` ĐÃ PHÁT HÀNH Latest 2026-12-14)**: Phát hành `v0.6.0` hoàn tất (`VD-887`, `ST-862`, `6bd68c8e`): bump 0.5.1 → 0.6.0 + cache label `v060` (ghim `861413e2…`), `API-STD = 420/27`; gate `--fast` PASS, macOS/Windows `--full` PASS, `VIS_DIFF_N=100000` lệch 0, WASI sem 390/390, suite 30/30, conformance 404×2, clippy 3 OS, `vis-vscode-check`, `vis-release --dry-run` PASS; build 4 host + VSIX `0.6.0`; 13 asset khớp `SHA256SUMS` 12/12; tag annotated `v0.6.0` peel `6bd68c8e`, GitHub Release Latest 13 asset; smoke Linux + macOS arm64/Rosetta + Windows PASS; web deploy `build-20261215022302` 5 ngữ `v0.6.0`, reference 420 hàm + `http.resp_bytes`, healthz ok. Nội dung chính: Async v2 (`ST-842..845b`: HTTP server đa kết nối + `http.resp_bytes`, HTTP async đủ method, timer hợp tác, `scope:` có cấu trúc, `spawn` closure, `async trait`, `spawn d.m()` dyn) và Pha 7 hiệu năng (`ST-857..861`, 7/12 bài thắng Python runtime, `fast_exec.rs` 885 dòng, R1-mềm allowlist **0 mục**). Chưa mở Pha 4 (`ST-846..856`) trước khi chủ dự án duyệt. Cổng hiện hành: `./vis-dev gate --fast` + `bin/vis-web-build --apply` + `vis-docs-check` + `./bin/vis-targets --wasm`. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, R1-mềm allowlist **0 mục**, max `src/` 995 dòng (`goi.rs`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R172-viscript.md`](reports/R172-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-875..887`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
