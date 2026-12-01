<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-005 — Strict-caps audit & opt-in `#33`/`#43`/`#120` cho `v1.2.0`

**Trạng thái**: **`REWRITE REQUIRED` (`VD-451`, Agent 0, 2026-12-01 — giao `ST-393g` Sóng 82b viết lại có kiểm chứng `tệp:dòng` thật + đo thực tế corpus; KHÔNG triển khai trước khi A0 ký `ACCEPTED`)**.
- **Lý do bác bản nháp 24 dòng (`8da0edf9`)**: (1) thiếu dẫn chứng `tệp:dòng` thật; (2) sai hiện trạng mã nguồn — **`vis test --strict-caps` ĐÃ CÓ SẴN** tại `crates/vis-cli/src/vistest/run.rs:11,56`, `tien_trinh.rs:67`, `ca.rs:68` (chỉ thiếu liệt kê trên dòng usage `crates/vis-cli/src/main.rs:24` và thiếu số liệu kiểm toán corpus thật); (3) chưa đối chiếu điểm rẽ thực của **`#43`** (`crates/vis-cli/src/cli/run_cmd.rs:247-262`: `--sandbox-check`/`--dry` trả sớm trước khi tính `strict_caps`/`co_pkg`); (4) cần đề xuất cờ kiểm toán không chặn (`--audit-caps` hoặc `--strict-caps=audit`) đối chiếu thẳng `quyen::FsGuard`/`NetGuard`/`ngoai::Runner` cùng số đo thực tế khi chạy `vis test --strict-caps` trên `test/sem` & `test/conformance`.
**Căn cứ**: `VD-451`, `VD-450` §2 (W3), `VD-449` §3 (Sóng 84–88), `docs/ROADMAP-LONG-TERM.md` §3.
**Phạm vi**: chỉ thiết kế, không chạm mã sản phẩm/SPEC cho `v1.2.0` trước khi A0 ký `ACCEPTED`.

## 1. Bối cảnh

- `#33`/`#43`: siết mặc định toàn cục (strict-caps mặc định bật) — hiện opt-in qua `--strict-caps` (VD-124).
- `#120`: `vis test`/host suite chưa áp strict-caps.

## 2. Quyết định đề xuất (additive, SemVer `1.x`)

1. **Giữ opt-in** trong toàn bộ dòng `1.x`: strict-caps mặc định **không** bật (tránh phá chương trình `v1.0.0`/`v1.1.0`).
2. Thêm cờ `--strict-caps=audit` chỉ **đo và báo cáo** (không chặn) để thu thập dữ liệu trước `v2.0.0`.
3. `vis test` thêm `--strict-caps` opt-in; không đổi default.

## 3. Tương thích

Additive-only: default không đổi, không thêm mã lỗi mới, không đụng `API-STD`/`API-CODES`/VBC1/`LOCK_PHIEN_BAN`.

## 4. Tiêu chí nghiệm thu (Sóng 84+)

- Audit report trên corpus; `gate --fast` + `vis-diff 100k lech=0`; `R45` PASS.