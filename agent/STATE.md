<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R53-viscript.md`](reports/R53-viscript.md), 51 báo cáo / 804 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-516` — HOÀN TẤT SÓNG 119 `ST-433a..b` · `std.http` v2 9 HÀM + `HttpResp` · API-STD 227 · 8/8 CỔNG `ps`+`psvn` · `804` QUEUE `DONE` · IDLE SẠCH)**: Sóng 119 ghép `--ff-only` từ `plan/std-http-v2`. `HttpResp = {status, headers, body}`; thêm `get_resp[_timeout]`, `request[_timeout]`, `post`, `post_json`, `put`, `patch`, `delete`; trả `Ok` cho mọi mã HTTP, không tự redirect, Content-Length theo byte, chặn CR/LF, body ≤ 8 MiB. Async method mới trả `Err` rõ (không fallback blocking). API-STD 218→227; 7 ca E2E mock TCP + host_parity 78 hàm PASS. Cổng: gate --fast, clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test, psvn gate PASS lượt 3. Bất biến: VBC1=2, Value 32B, 0 unsafe, 0 dep mới, R8=37/40, max src 996 dòng; tag/Release `v0.1.0`/`v0.1.1` giữ nguyên. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R53-viscript.md`](reports/R53-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-516`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
