<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R65-viscript.md`](reports/R65-viscript.md), 63 báo cáo / 828 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-528` — HOÀN TẤT SÓNG 131 `ST-445a..b` · `std.bytes` · API-STD 268/21 · 8/8 CỔNG `ps`+`psvn` · `828` QUEUE `DONE` · IDLE SẠCH)**: Sóng 131 ghép `--ff-only` từ `plan/std-bytes`. Thêm `std.bytes` 10 hàm trên kiểu `bytes` thật (`Value::Bytes`/`Type::Bytes`), `Ty::Bytes`; slice Python clamp, `to_str` UTF-8 strict, `hex` thường, `list` bytes→list[int], `index_of` dãy con. API-STD 258→268, 20→21 module. Cổng: gate --fast (ps+psvn), clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R65-viscript.md`](reports/R65-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-528`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
