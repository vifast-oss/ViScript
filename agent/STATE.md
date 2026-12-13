<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R161-viscript.md`](reports/R161-viscript.md)); [`QUEUE.md`](QUEUE.md) — hàng việc (`1363` hàng, cuối `ST-828` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-862`, 851 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — kế hoạch cập nhật bàn giao Agent 2 thực thi chặng đóng băng `v0.5.0` (`ST-827..828` — đã xong), bảo trì `v0.5.1` (`ST-829..831`), Pha 3 hiệu năng (`ST-832..837`) và Pha 4 (`ST-838..846`) (`VD-862`); kế hoạch nền trước đó ở [`KE-HOACH-v0.5-v1.0.md`](KE-HOACH-v0.5-v1.0.md) (`VD-764`).

> **Chế độ hiện hành (2026-12-14, `VD-601..862` — ST-557..828 ĐÃ ĐÓNG · API-STD 419/27 · `1363` hàng QUEUE (cuối `ST-828` DONE) · SO-NO `252 = 0/246/0/5/1` · `v0.5.0` đã phát hành theo `VD-862` (tag+Latest 2026-12-13))**: Sóng E (`ST-811..826`) đã xong và A0 đã chốt đủ 10/10 mục `R160 §6` (`VD-850..862`, `docs/SPEC.md` 419/27 & `docs/SPEC-lex.md` đồng bộ). Agent 2 **đã thực thi xong** chặng đóng băng `ST-827..828` (tắt LSP quick-fix `VS0402`, sửa `vis-release` date, áp 5 dòng WASI oracle, tái kiểm 3-OS trên `H_code`, đóng gói 13 asset và kiểm sống cục bộ — `R161`) theo [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md). Cổng hiện hành: `./vis-dev gate --fast` trên `ps` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) + `./bin/vis-parity-sem --with-conformance` (1088/0) + `./bin/vis-targets --wasm` (390/390 sau `ST-828`). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=57, `PHIEN_BAN` bản `…msgid-lspmatch` (ghim `c67a1bcc…`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R161-viscript.md`](reports/R161-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-850..862`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
