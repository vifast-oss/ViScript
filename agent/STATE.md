<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# STATE — ViScript (chỉ mục trạng thái)

> **2026-11-23 (ST-296d)** — `STATE.md` cũ (2.256 dòng) đã được giữ nguyên văn tại
> [`archive/state/STATE-2026-11-22.md`](archive/state/STATE-2026-11-22.md) theo `VD-142`;
> tệp này là chỉ mục thay thế.

**Đọc trạng thái hiện hành theo thứ tự**:
1. [`ACTIVE.md`](ACTIVE.md) — bảng điều khiển nhanh, tag và luồng đang chạy.
2. [`ROADMAP.md`](ROADMAP.md) — trạng thái hiện hành; lịch sử các sóng ở `archive/`.
3. [`reports/`](reports/) — báo cáo vòng mới nhất đã chốt ([`R199-viscript.md`](reports/R199-viscript.md); `ST-1280`..`ST-1283` DONE — Sóng 0.11-1 chốt tài liệu Việt-first 5 ngữ, cấu trúc docs/vi|en|ja|zh|ko + archive, phát hành cuối `v0.11.0`; trước đó `ST-1274`..`ST-1279` DONE — Sóng 0.11-0 ([`R198-viscript.md`](reports/R198-viscript.md))); [`QUEUE.md`](QUEUE.md) — hàng việc (`1681` hàng, cuối `ST-1283` DONE; hoàn tất gần nhất `ST-1283` DONE).
4. [`DECISIONS.md`](DECISIONS.md) / [`DECISIONS-INDEX.md`](DECISIONS-INDEX.md) — quyết định (`VD-01..VD-943`, 932 mục) và chỉ mục.
5. [`KE-HOACH-PHAT-HANH-VA-TOI-UU.md`](KE-HOACH-PHAT-HANH-VA-TOI-UU.md) — lộ trình và đích hiện hành `v1.0.0`.

> **Chế độ hiện hành (2026-12-18, `VD-943`)**: **`v0.11.0` đã phát hành** (tag annotated local `v0.11.0`, 2026-12-18; mốc mã `504e63aeb`). Sóng `0.11-0` + `0.11-1` (`ST-1274`..`ST-1283`, `R198`/`R199`) **DONE**: tài liệu tiếng Việt là chuẩn, giữ bản dịch Anh/Nhật/Trung/Hàn, `docs/vi|en|ja|zh|ko` + `docs/archive`; website `/` tiếng Việt, `/en/` `/ja/` `/zh/` `/ko/`; bỏ pipeline Markdown trùng lặp; bump `0.11.0` + nhãn cache mới; cổng local PASS; `API-STD 461/29`, `API-CODES=59`, `VBC1=2`, `Value 32B`, 0 unsafe, 1 dep ngoài `regex-lite`, R8=37/40, max `src/` 883 dòng (`vis-up/src/self_cmd.rs`), `1681` hàng QUEUE (cuối `ST-1283`). Đích kế tiếp: `1.0.0`; không retag `v0.1.0..v0.10.0`, không push remote. Chi tiết: [`ACTIVE.md`](ACTIVE.md), [`DECISIONS.md`](DECISIONS.md) (`VD-942..943`), `R199`.

> **Lịch sử các sóng** — toàn bộ khối `VD-*` cũ ở
> [`agent/archive/state/STATE-lich-su-2026-12-09.md`](archive/state/STATE-lich-su-2026-12-09.md); hiện trạng chỉ ở đầu tệp + [`ACTIVE.md`](ACTIVE.md)/[`DECISIONS.md`](DECISIONS.md).
