# ADR-005 — Strict-caps audit & opt-in `#33`/`#43`/`#120` cho `v1.2.0`

**Trạng thái**: `PROPOSED` (soạn bởi Builder `ST-393c`, Sóng 82 — chờ Agent 0 phê duyệt trước Sóng 84).
**Căn cứ**: `VD-450` §2 (W3), `VD-449` §3 (Sóng 84–88), `docs/ROADMAP-LONG-TERM.md` §3.
**Phạm vi**: chỉ thiết kế, không chạm mã sản phẩm/SPEC ở Sóng 82.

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