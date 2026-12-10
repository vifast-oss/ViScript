<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R116 — Báo cáo ViScript (Sóng 183 · thư mục tạm độc quyền không đoán được)

- **Round:** R116
- **HEAD:** `9ad8a43d`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-496a..b` trên `plan/std-tempdir` — MASTER-PLAN Pha 1 (bảo mật P1).
  API-STD giữ **317**/26, `API-CODES` giữ 57.

## 1. Tóm tắt

Ba điểm dùng thư mục tạm đoán được trong `/tmp` dùng chung đều chuyển sang tạo độc quyền:

1. **Plugin host** (driver `driver.mjs`/`driver.py` + bản sao chỉ-đọc của cap): helper chung
   `wasi::tao_thu_muc_tam_rieng` — tên `{prefix}-{pid}-{đếm}-{entropy16}` (`/dev/urandom` trên
   Unix, fallback `RandomState`), `DirBuilder::create` nguyên tử 0700, thử lại khi trùng;
   driver ghi bằng `create_new` + mode 0600.
2. **`vis-pkg`** (`ThuMucTam` cho tải registry HTTP): bản helper cục bộ cùng cơ chế,
   bỏ `remove_dir_all`+`create_dir_all` trên tên đoán trước.
3. **`vis test`** (`vistest/ca.rs`, phát hiện thêm cùng đợt): thư mục theo ca dùng helper
   chung (đã promote `pub`), ghi `t.vis` bằng `create_new`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| Trồng thư mục tên cũ tại cả 3 điểm | đường tạo riêng, sentinel nguyên vẹn |
| Trồng symlink tên cũ (Unix) | không bị theo; thư mục driver mode 0700 |
| `vis-plugin-host` (gồm test mới) | PASS |
| `vis-pkg` test thư mục tạm | PASS |
| `cargo check --workspace` | 0 warning (kể cả Windows qua cổng psvn) |

Ghi chú amend: bản đầu của sóng đỏ trên psvn vì `let mut bld` thành `unused_mut` khi khối
`cfg(unix)` bị loại trên Windows — đã tách khai báo theo `cfg` và chạy lại cổng cả hai máy.

## 3. Thay đổi

- `crates/vis-plugin-host/src/wasi/mod.rs` — helper `tao_thu_muc_tam_rieng` (pub).
- `crates/vis-plugin-host/src/wasi/runner.rs`, `sandbox.rs` — driver/bản-sao dùng helper; xoá `DEM`.
- `crates/vis-pkg/src/pkg/registry_http.rs` — `ThuMucTam::moi` độc quyền.
- `crates/vis-cli/src/vistest/ca.rs` — thư mục theo ca + `create_new`.
- `agent/DECISIONS.md` — `VD-580`; `QUEUE` **935**; index **569**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (gồm smoke trong cổng).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** cả Linux và Windows.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- psvn `./vis-dev gate --fast`: **PASS** 4364/4364.

## 5. Kiểm chứng subagent

Thiết kế vá (`ses_da20bf883...`) từ review bảo mật gốc; đợt quét temp-pattern bổ sung điểm
`vistest/ca.rs` cùng lớp, được gộp vào amend trước khi merge.

## 6. Việc tiếp theo

- **Sóng toolchain:** nâng ghim dự án 1.100.0 → 1.100.1 (mặc định hai máy đã 1.100.1).
- **S184 error-policy:** kênh `Result` cho base64/json.encode, `VS0507` cho overflow,
  `take/drop` âm thành trap, `parse_query` thứ tự chèn (giữ `build_query` sắp khoá).
