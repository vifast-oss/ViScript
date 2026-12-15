<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng, cập nhật cuối 22/11/2026, mốc `v0.3.6`)
> đã được **giữ nguyên văn** tại [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md)
> theo `VD-142` (không sửa/xoá lịch sử; chỉ `git mv`). Tệp này là **chỉ mục** thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh (≤ 100 dòng), tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R185-viscript.md`](reports/R185-viscript.md); `ST-1166` DONE); [`QUEUE.md`](QUEUE.md) — hàng việc (`1629` hàng, cuối `ST-1166` DONE; hoàn tất gần nhất `ST-1166` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-927`, 916 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình hậu-`v0.6.0` (`VD-892..927`: tạm hoãn tối ưu hiệu năng thêm, **Pha 4A ĐÃ XONG (`ST-868..872`, `R175`)** + **`ST-872b` DONE**; **Pha 4B ĐÃ XONG: `ST-873..877` DONE (`VD-897..901`/`ADR-027..031`, đã đóng `R176`)**; **Pha 5 `ST-878..882` DONE (`VD-904..912`, `R177..R183`)**; **`ST-881` DONE (`311a18e9`, `R182`, `VD-911`: Pre-Freeze `v0.7.0`) + `ST-882` DONE (`568efd4b`, `R183`, `VD-912`: phát hành `v0.7.0` Latest) + sóng cứng hoá hậu phát hành ST-993..1166 DONE (`R185`/`VD-926..927`, 172 ID/185 commit) + `VD-927` chốt kế hoạch `v0.8.0` (mở khoá ST-950b/972, phá vỡ tương thích 0.7 được phép)**) với [`ADR-024`](../docs/adr/ADR-024-grouped-use-and-pub-test.md)..[`ADR-033`](../docs/adr/ADR-033-pub-pkg-va-khoa-cong-entry.md); chỉ thị Sóng W đã xong ở [`CHI-THI-WEB-VA-DA-NGU-v0.5.md`](CHI-THI-WEB-VA-DA-NGU-v0.5.md).

> **Chế độ hiện hành (2026-12-16, `VD-601..927`: ST-842..880c + phát hành `v0.6.0` ĐÃ ĐÓNG · Pha 4A + `ST-872b` + Pha 4B (`R176`) + Pha 5 (`ST-878..882`, `R177..R183`) ĐÃ XONG · `ST-881` DONE Pre-Freeze `v0.7.0` · `ST-882` DONE phát hành `v0.7.0` · Sóng hậu phát hành ST-993..1166 DONE (`R185`, `VD-926..927`, 185 commit) + kế hoạch `v0.8.0` (`VD-927`) · API-STD 462/29 · `1629` hàng QUEUE (cuối `ST-1166` DONE) · SO-NO `252 = 0/246/0/5/1` · `v0.7.0` ĐÃ PHÁT HÀNH Latest 2026-12-15)**: Sau `v0.6.0` (`R167..R174`), Pha 4A (`R175`), `ST-872b`, Pha 4B (`R176`), `ST-878`..`ST-880d` (`R177..R181`), **`VD-911`** chốt **`ST-881`** Pre-Freeze `v0.7.0` (3-OS gates `ps`/`mps`/`psvn` PASS, soak 10/10 vòng exit 0, fuzz 300s+60s 0 vi phạm, `vis-diff 100k lech=0`) và **`VD-912`** chốt **`ST-882`** phát hành **`v0.7.0` Latest** (tag annotated `v0.7.0` tại `568efd4b`, Release 13 asset `visup-channel2` 4 target, SHA256 12/12, smoke 3 máy Linux + macOS arm64/Rosetta + Windows PASS, web `build-20261215185757` 5 ngữ `v0.7.0` 457 hàm). Bất biến: VBC1=2, Value 32B, 0 unsafe, 1 dep ngoài duy nhất regex-lite (ADR VD-521), R8=37/40, API-CODES=59, R1-mềm allowlist **0 mục**, max `src/` 995 dòng (`crates/vis-types/src/tyck/expr/goi.rs`). Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`reports/R185-viscript.md`](reports/R185-viscript.md), [`DECISIONS.md`](DECISIONS.md) (`VD-875..927`).

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ (giữ nguyên văn) ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
