<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R108 — Báo cáo ViScript (Sóng 174 · vá tài liệu đóng băng)

- **Round:** R108
- **HEAD:** `31a5d4da`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-488a..b` trên `plan/std-docs-freeze` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Ba lệch tài liệu/kiểm tra đã tồn tại từ lâu, không đổi mã sản phẩm:

1. `agent/API-STD.txt` dòng 2 ghi nguồn sinh `crates/vis-types/src/stdlib.rs`, trong khi nguồn
   thật là `crates/vis-hir/src/stdlib/registry.rs` (`vis_hir::stdlib::FUNCS`). Sửa cả tệp đóng
   băng lẫn chuỗi kỳ vọng trong `api_dong_bang.rs`.
2. `CHEAT-SHEET-ViScript.md` ghi `const N = 10` ⇒ `VS0201`, thực tế **`VS0204`** (probe
   `vis run`: "`const` cần ghi kiểu tường minh").
3. `docs/SPEC.md` §std có **dòng trống cắt bảng** giữa `std.args` và `std.proc` — Markdown vỡ
   bảng; bỏ dòng trống, không đổi nội dung.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `api_dong_bang` (header mới khớp tệp) | PASS |
| `vis run` `const N = 10` | `VS0204` đúng cheat-sheet |
| Bảng SPEC liền mạch | `std.args` → `std.proc` không dòng trống |
| `check_report.py --all` | PASS |

## 3. Thay đổi

- `agent/API-STD.txt` — dòng 2 trỏ `vis-hir/src/stdlib/registry.rs`.
- `crates/vis-conformance/tests/misc_api_it/api_dong_bang.rs` — chuỗi kỳ vọng khớp.
- `CHEAT-SHEET-ViScript.md` — `const N = 10` ⇒ `VS0204`.
- `docs/SPEC.md` — bỏ dòng trống cắt bảng std.
- `agent/DECISIONS.md` — `VD-572`; `QUEUE` **919**; index **561**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4353/4353; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- Không cần cặp subagent: thay đổi cơ học 1 dòng/tệp, đúng ngoại lệ `VD-511` (task cơ học nhỏ).

## 6. Việc tiếp theo

- Đọc kết quả fuzz mutate 120 phút (~09:30 ICT), ghi `FUZZM_EXIT` + `sha256` cuối vào R108/ACTIVE.
- Sóng kế: tiếp tục backlog P1/P2 còn lại (`/tmp/opencode/audit-fleet/BACKLOG.md`).
