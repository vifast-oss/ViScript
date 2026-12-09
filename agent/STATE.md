<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R67-viscript.md`](reports/R67-viscript.md), 65 báo cáo / 833 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-530` — HOÀN TẤT SÓNG 133 `ST-447a..c` · `std.toml` · API-STD 278/22 · 8/8 CỔNG `ps`+`psvn` · `833` QUEUE `DONE` · Sóng 134 `std.args` đang chạy)**: Sóng 133 ghép `--ff-only` từ `plan/std-toml` @ `8ad05377`. Thêm `toml.decode`/`toml.encode` (TOML subset thực dụng, parser/encoder thuần `vis-core`, 0 dep); API-STD 276→278, module 21→22. Hotfix flake budget chunk `vs3_worker` stress (`VD-531`). Cổng: gate --fast (ps + psvn 4269/4269), clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R67-viscript.md`](reports/R67-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-530`, `VD-531`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
