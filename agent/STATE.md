<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R151-viscript.md`](reports/R151-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1278` hàng, cuối `ST-743` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định và chỉ mục.
5. [`KE-HOACH-v0.5-v1.0.md`](KE-HOACH-v0.5-v1.0.md) — kế hoạch tương lai 4 pha (`VD-764`).

> **Chế độ hiện hành (2026-12-13, `VD-601..777` — ST-557..743 ĐÃ ĐÓNG · API-STD 413/27 · `1278` hàng QUEUE (cuối `ST-743` DONE) · SO-NO `252 = 6/241/0/4/1` · tag/release PAUSED theo `VD-640`)**: thêm `fs.remove_dir`/`fs.remove_all` (API 342) và 6 hàm `list.find/position/any/all`, `map.keys_sorted`, `str.reverse` (API 348) `list.stdev` (API 349) `time.format` (API 350) `fs.modified` (API 351) 5 hàm list/str (API 356) 3 hàm list (API 359) 7 hàm list/str/math (API 366) 5 hàm json/str (API 371) 5 hàm json/str (API 376) 5 hàm fs/csv/regex/sqlite/list (API 381) và 5 hàm list/sqlite (API 386); bốn FastOp RAM: trim bitmap (22→8 ms), `?? const` (opt-bench −15%), mapbench (16→5 ms), map_lookup (21→8 ms), opt-bench (17→8 ms) với `get_str`, fib_iter (7→5 ms), opt-bench (8→7 ms với F10, wall −11,8%); smoke 256/256 (VD-765). Cổng hiện hành: `./vis-dev gate --fast` trên `ps` bắt buộc mỗi lát + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM; `psvn`/3-OS chỉ khi Pha Phát hành (`VD-618`); không soak dài/fuzz dài. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…-unk1-2026-12-11` (ghim `6ff4ad08…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R150-viscript.md`](reports/R150-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-601..719`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
