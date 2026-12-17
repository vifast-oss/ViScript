<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R187-viscript.md`](reports/R187-viscript.md); `ST-1241` DONE — chốt Sóng 0.9-A; `ST-1242` DONE — B1 MsgId catalog Tier-1; `ST-1243` DONE — B2 tag proc.spawn/timeout + kill trực tiếp + xoay khoá; `ST-1244` DONE — B3 completion powershell + rà DX; `ST-1245` DONE — B4 error model 181/64/216 + docs 5 ngữ, chốt 0.9-B); [`QUEUE.md`](QUEUE.md) — hàng việc (`1644` hàng, cuối `ST-1245` DONE; hoàn tất gần nhất `ST-1245` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-929`, 918 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (lịch sử) + **đích hiện hành `v0.9.0`** (`VD-927/928/929`, §4c, 0.9-0 rồi 0.9-A/0.9-B/0.9-C). `v0.8.0` đã phát hành 2026-12-17 (`ffe0a462`).

> **Chế độ hiện hành (2026-12-18, `VD-929`)**: **`v0.8.0` đã phát hành** (tag `ffe0a462`, 2026-12-17). `main` `f7af3710` hậu v0.8.0: `0.9-0` DONE, `0.9-A` DONE (`ST-1233`..`ST-1241`; Sóng 0.9-A chốt `R186`), `0.9-B` DONE toàn bộ: B1 `ST-1242` (catalog 625 mẫu 5 ngữ, audit raw-string Tier-1 = 0), B2 `ST-1243` (tag proc.spawn + `/bin/kill` trực tiếp + xoay khoá vis-pkg/vis-up), B3 `ST-1244` (`completion powershell` + xác nhận REPL/dry-run/LSP parity), B4 `ST-1245` (kiểm toán error model 181 Result/64 Option/216 plain + 20 hàm Result Err dữ liệu, `vis doc --std --lang` 5 ngữ, web-sync 461/461; chốt Sóng `R187`). Kế tiếp `0.9-C` Pre-Freeze + phát hành **`v0.9.0`**. Bất biến giữ nguyên: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài `regex-lite`, R8=37/40, API-CODES=59, API-STD 461/29, `1644` hàng QUEUE (cuối `ST-1245`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`DECISIONS.md`](DECISIONS.md) (`VD-927..929`), [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) §4c.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
