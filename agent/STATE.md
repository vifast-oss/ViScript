<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R182-viscript.md`](reports/R182-viscript.md); `ST-881` DONE); [`QUEUE.md`](QUEUE.md) — hàng việc (`1421` hàng, cuối `ST-882` READY; hoàn tất gần nhất `ST-881` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-911`, 900 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (`VD-892..911`: tạm hoãn tối ưu hiệu năng thêm, **Pha 4A ĐÃ XONG (`ST-868..872`, `R175`)** + **`ST-872b` DONE**; **Pha 4B ĐÃ XONG: `ST-873..877` DONE (`VD-897..901`/`ADR-027..031`, đã đóng `R176`)**; **Pha 5 `ST-878..881` DONE (`VD-904..911`, `R177..R182`)**; **`ST-881` DONE (`311a18e9`, `R182`, `VD-911`: Pre-Freeze `v0.7.0`) → `ST-882` READY phát hành `v0.7.0`**) với [`ADR-024`](../docs/adr/ADR-024-grouped-use-and-pub-test.md)..[`ADR-033`](../docs/adr/ADR-033-pub-pkg-va-khoa-cong-entry.md); chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-15, `VD-601..911`: ST-842..880c + phát hành `v0.6.0` ĐÃ ĐÓNG · Pha 4A + `ST-872b` + Pha 4B (`R176`) + Pha 5 (`ST-878..881`, `R177..R182`) ĐÃ XONG · `ST-881` DONE Pre-Freeze `v0.7.0` · `ST-882` READY phát hành `v0.7.0` · API-STD 457/29 · `1421` hàng QUEUE (cuối `ST-882` READY, cuối DONE `ST-881`) · SO-NO `252 = 0/246/0/5/1` · `v0.6.0` ĐÃ PHÁT HÀNH Latest 2026-12-14)**: Sau `v0.6.0` (`R167..R174`), Pha 4A (`R175`), `ST-872b`, Pha 4B (`R176`), `ST-878` (`85d8cf87`), `ST-879` (`810baa66`/`R177`), `ST-880` (`fcf2a6ce`/`R178`), `ST-880b` (`ebfa1175`/`R179`), `ST-880c` (`c5f94b95`/`R180`) và `ST-880d` (`15f08a52`/`R181`), **`VD-911`** chốt **`ST-881`** Pre-Freeze `v0.7.0` (bump `0.7.0`, `PHIEN_BAN` mới, `COMPATIBILITY`/`CHANGELOG`, tài liệu/web 5 ngữ, rà soát Module v2.1 23 tệp/42 dòng, vá cổng 3-OS/WASI; 3-OS gates `ps`/`mps`/`psvn` PASS, soak 10/10 vòng PASS, fuzz parser 300s+60s 0 vi phạm, `vis-diff 100k lech=0`) và **mở `ST-882` READY** để đóng gói `vis-release --with-visup`/`visup-channel2`/VSIX, smoke 3 máy, `vis-web-build` và tag/Release **`v0.7.0`** (dừng ngay nếu bất kỳ cổng nào đỏ). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=59, R1-mềm allowlist **0 mục**, max `src/` 995 dòng (`crates/vis-types/src/tyck/expr/goi.rs`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R182-viscript.md`](reports/R182-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-875..911`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
