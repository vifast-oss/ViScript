<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R175-viscript.md`](reports/R175-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1417` hàng, cuối `ST-882` BLOCKED; hoàn tất gần nhất `ST-872` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-895`, 884 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (`VD-892..895`: tạm hoãn tối ưu hiệu năng thêm, **Pha 4A ĐÃ XONG (`ST-868..872`, `R175`)**; **Pha 4B/5 (`ST-873..880` READY; `ST-881..882` chờ chốt phát hành)** với [`ADR-024`](../docs/adr/ADR-024-grouped-use-and-pub-test.md) Module v2 & [`ADR-025`](../docs/adr/ADR-025-warning-vs0417-vs0418-da-ngu.md)); chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-15, `VD-601..895`: ST-842..872 + phát hành `v0.6.0` ĐÃ ĐÓNG · Pha 4A ĐÃ XONG (`ST-868..872`, `R175`/`VD-895`) · Pha 4B/5 MỞ `ST-873..880` READY (`ST-881..882` BLOCKED chốt phát hành) · API-STD 420/27 · `1417` hàng QUEUE (cuối `ST-882` BLOCKED, cuối DONE `ST-872`) · SO-NO `252 = 0/246/0/5/1` · `v0.6.0` ĐÃ PHÁT HÀNH Latest 2026-12-14)**: Sau `v0.6.0` (`R167..R174`, Async v2 + Pha 7 **9/12 bài thắng Python**), `VD-892..894` (Agent 0) tạm hoãn tối ưu hiệu năng thêm và phê duyệt tổng thể lộ trình **hoàn thiện toàn bộ các phần còn thiếu**: **Pha 4A ĐÃ XONG** (`ST-868..872`, `R175`/`VD-895`: Module v2 lõi [cô lập `mod_id`, namespace mặc định, `as`, `from ... use`, `../`, 0 `{}`/`*`] + `ST-868b` công cụ/di chuyển sạch 0 legacy + `ST-869` vá `vis test` ngữ cảnh gốc & `pub(test)` [`ADR-024`](../docs/adr/ADR-024-grouped-use-and-pub-test.md), `ST-870` Warning `VS0417`/`VS0418` + `MsgId` 100% + `long_help` `zh`/`ko` [`ADR-025`](../docs/adr/ADR-025-warning-vs0417-vs0418-da-ngu.md), `ST-871` Generic `derives`/`Node[T]?`/HOF `#237`, `ST-872` nhất quán `T→dyn`/`pub const`/newtype), **Pha 4B** (`ST-873..877`: CSPRNG Windows/API di sản, Streaming I/O, `std.bit`, `sqlite.transaction`, `fs.temp`/`proc.spawn`/`std.term`), **Pha 5** (`ST-878..880`: `assert_eq`/`bench fn`, REPL/fmt/LSP/`bin-hardening`, `vis pkg` mẫu/`--vm`/`web/server` test). Agent 2 tự chủ thi công nối tiếp qua các sóng không cần chờ duyệt giữa chặng; chỉ dừng xin xác nhận cuối ở `ST-881..882` trước khi Pre-Freeze/tạo tag công khai. Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=59, R1-mềm allowlist **0 mục**, max `src/` 995 dòng (`goi.rs`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R175-viscript.md`](reports/R175-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-875..895`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
