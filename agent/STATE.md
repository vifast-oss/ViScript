<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R61-viscript.md`](reports/R61-viscript.md), 59 báo cáo / 820 hàng `QUEUE`); [`QUEUE.md`](QUEUE.md) — hàng việc.
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.

> **Chế độ hiện hành (2026-12-09, `VD-524` — HOÀN TẤT SÓNG 127 `ST-441a..b` · QA debt + `time` duration · API-STD 255 · 8/8 CỔNG `ps`+`psvn` · `820` QUEUE `DONE` · IDLE SẠCH)**: Sóng 127 ghép `--ff-only` từ `plan/qa-debt`. Dọn nợ: comment 167→tra `StdId::COUNT`, `TamDir` RAII cho 7 ca test, dời test đếm thread sang `worker_leak_it` (mutex, chờ 2 s); thêm `time.parse_duration/format_duration` (d/h/m/s/ms, không âm, chống tràn); host_parity 79→81. API-STD 253→255. Cổng: gate --fast (lượt 2), clippy, cargo test workspace (lượt 2 sau flake `vis_test`), vis-diff 100k lech=0, vis-targets --wasm, bench self-test, psvn gate PASS (lượt 2). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R61-viscript.md`](reports/R61-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-524`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
