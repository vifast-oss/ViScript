<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R118-viscript.md`](reports/R118-viscript.md), 116 báo cáo / 939 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-582` — HOÀN TẤT SÓNG 185 `ST-498a..b` · chính sách lỗi đồng nhất · API-STD 317/26 · `939` QUEUE `DONE` · sóng kế tiếp theo MASTER-PLAN (S186 parser recovery) (không GitHub Actions, hạn chế soak, song song ps+psvn))**: Sóng 185 ghép `--ff-only` từ `plan/std-error-policy` @ `0e6048ce`. `json.encode`/`base64.encode` về `Result`, tràn `VS0507`, `take/drop` âm trap, `parse_query` thứ tự chèn; khóa cache `PHIEN_BAN` → `2026-12-10`. Cổng: gate --fast gồm smoke trên cả hai máy (psvn 4364/4364) + vis-diff 100k lech=0 + conformance 575/575. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R118-viscript.md`](reports/R118-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-582`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
