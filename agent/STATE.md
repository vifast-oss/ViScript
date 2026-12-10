<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R117-viscript.md`](reports/R117-viscript.md), 115 báo cáo / 937 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-581` — HOÀN TẤT SÓNG TOOLCHAIN `ST-497a..b` · nâng ghim Rust 1.100.1 · API-STD 317/26 · `937` QUEUE `DONE` · S185 error-policy đang chạy theo MASTER-PLAN (không GitHub Actions, hạn chế soak, song song ps+psvn, toolchain mặc định hai máy 1.100.1))**: Sóng toolchain ghép `--ff-only` từ `plan/std-toolchain-1101` @ `e1e8f570`. Mọi chỗ ghim sống đã 1.100.1; clippy 1.100.1 không phát sinh lint mới. Cổng: gate --fast gồm smoke + clippy + workspace test + vis-diff 100k lech=0 + targets + bench (ps); psvn 4364/4364. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R117-viscript.md`](reports/R117-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-581`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
