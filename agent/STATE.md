<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R111-viscript.md`](reports/R111-viscript.md), 109 báo cáo / 925 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-10, `VD-575` — HOÀN TẤT SÓNG 177 `ST-491a..b` · fmt --check không lộ path nội bộ · API-STD 317/26 · `925` QUEUE `DONE` · fuzz mutate 120m EXIT=0 (39,1M ca, vi phạm 0, sha256 `19b458e0…`); thiết kế lại toàn hệ thống đang triển khai (không GitHub Actions); chủ dự án cho phép 1 luồng DeepSeek không theo cao điểm)**: Sóng 177 ghép `--ff-only` từ `plan/std-fmt-path` @ `d4694751`. Cảnh báo `fmt --check` trỏ `vis fmt --indent-report`; test chặn `agent/` trong stderr. Cổng: gate --fast + clippy + workspace test + vis-diff 100k lech=0 + targets + bench (ps); psvn gate --fast 4354/4354 + smoke 78/78. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R111-viscript.md`](reports/R111-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-575`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
