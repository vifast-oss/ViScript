<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R181-viscript.md`](reports/R181-viscript.md); `ST-880d` DONE); [`QUEUE.md`](QUEUE.md) — hàng việc (`1421` hàng, cuối `ST-882` READY; hoàn tất gần nhất `ST-880d` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-910`, 899 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (`VD-892..909`: tạm hoãn tối ưu hiệu năng thêm, **Pha 4A ĐÃ XONG (`ST-868..872`, `R175`)** + **`ST-872b` DONE**; **Pha 4B ĐÃ XONG: `ST-873..877` DONE (`VD-897..901`/`ADR-027..031`, đã đóng `R176`)**; **Pha 5 `ST-878`..`ST-880c` DONE (`VD-904`..`VD-908`)**; **`ST-880d` DONE (`15f08a52`, `R181`, `VD-910`: `pub(pkg)` + khoá cổng `entry`, bỏ `pub(test)`) → `ST-881..882` READY phát hành `v0.7.0`**) với [`ADR-024`](../docs/adr/ADR-024-grouped-use-and-pub-test.md)..[`ADR-033`](../docs/adr/ADR-033-pub-pkg-va-khoa-cong-entry.md); chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-15, `VD-601..909`: ST-842..880c + phát hành `v0.6.0` ĐÃ ĐÓNG · Pha 4A + `ST-872b` + Pha 4B (`R176`) + Pha 5 (`ST-878..880c`, `R177..R180`) ĐÃ XONG · `ST-880d` DONE (`R181`) · `ST-881..882` READY phát hành `v0.7.0` · API-STD 457/29 · `1421` hàng QUEUE (cuối `ST-882` READY, cuối DONE `ST-880d`) · SO-NO `252 = 0/246/0/5/1` · `v0.6.0` ĐÃ PHÁT HÀNH Latest 2026-12-14)**: Sau `v0.6.0` (`R167..R174`), Pha 4A (`R175`), `ST-872b`, Pha 4B (`R176`), `ST-878` (`85d8cf87`), `ST-879` (`810baa66`/`R177`), `ST-880` (`fcf2a6ce`/`R178`), `ST-880b` (`ebfa1175`/`R179`) và `ST-880c` (`c5f94b95`/`R180`), **`VD-909`** chốt bổ sung **`ST-880d`** ([`ADR-033`](../docs/adr/ADR-033-pub-pkg-va-khoa-cong-entry.md): thay `pub(test)` → `pub(pkg)` 3 mức `private`/`pub(pkg)`/`pub` + `pub(pkg) use/from` + Phương án A khoá cổng `entry` qua `pub use` + siết `use ../` workspace + đồng bộ `fmt`/`LSP`/`doc`/VS Code/tài liệu, **DONE `15f08a52`/`R181`/`VD-910`**) và **mở `ST-881..882` (`READY`)** để Pre-Freeze 3-OS (`VD-288`), đóng gói `vis-release --with-visup`/`visup-channel2`/VSIX, smoke 3 máy, `vis-web-build` và tag/Release **`v0.7.0`** (dừng ngay nếu bất kỳ cổng nào đỏ). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=59, R1-mềm allowlist **0 mục**, max `src/` 955 dòng (`crates/vis-cli/src/cli/doc.rs`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R181-viscript.md`](reports/R181-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-875..910`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
