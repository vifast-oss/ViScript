<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R115-viscript.md`](reports/R115-viscript.md), 113 báo cáo / 933 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-579` — HOÀN TẤT SÓNG 182 `ST-495a..b` · xoá khỏi chỉ mục tăng dần · API-STD 317/26 · `933` QUEUE `DONE` · S183 temp-dir đang chạy theo MASTER-PLAN (không GitHub Actions, hạn chế soak, song song ps+psvn, toolchain mặc định hai máy đã 1.100.1))**: Sóng 182 ghép `--ff-only` từ `plan/std-remove-index` @ `e0d3fdf1`. `HashIndex::xoa` thay dựng lại chỉ mục mỗi remove (A/B 55s→17s); `frame::index_of` ủy quyền `doc_chi_so`. Cổng: gate --fast gồm smoke + clippy + workspace test + vis-diff 100k lech=0 + targets + bench (ps); psvn 4361/4361. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R115-viscript.md`](reports/R115-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-579`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
