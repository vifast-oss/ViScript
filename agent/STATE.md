<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R70-viscript.md`](reports/R70-viscript.md), 68 báo cáo / 839 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-534` — HOÀN TẤT SÓNG 136 `ST-450a..b` · `json.pointer/merge_patch` · API-STD 287/24 · 8/8 CỔNG `ps`+`psvn` · `839` QUEUE `DONE` · Sóng 137 `csv.parse_with/encode_with` đang chạy)**: Sóng 136 ghép `--ff-only` từ `plan/std-json-patch` @ `b113a23e`. Thêm JSON Pointer RFC 6901 + Merge Patch RFC 7386 (thuần `vis-core`); API-STD 285→287, module 24 giữ nguyên. Cổng: gate --fast (ps + psvn 4285/4285), clippy, cargo test workspace, vis-diff 100k lech=0, vis-targets --wasm, bench self-test. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R70-viscript.md`](reports/R70-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-534`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
