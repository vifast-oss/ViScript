<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R110 — Báo cáo ViScript (Sóng 176 · `map.filter` callback trap)

- **Round:** R110
- **HEAD:** `0a7b9199`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-490a..b` trên `plan/std-map-filter` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Audit P2 test coverage: `map.filter` đã có ca thứ tự/khoá `int`/non-bool/arity/kiểu, nhưng
**thiếu ca callback trap giữa chừng** — cần chứng minh không in map dở dang và hai engine
giống nhau từng byte (exit/stdout/stderr).

Sóng 176 thêm 1 ca:

- Callback `hong` gọi `assert(false, "hỏng giữa chừng")` trên `{"a":1, "b":2}`.
- Kỳ vọng: exit **101**, **stdout rỗng** (không lộ `{...}` dở dang), stderr có `VS0501` +
  `hỏng giữa chừng`; `interp` ≡ `vm`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| Callback trap giữa chừng | exit **101** cả hai engine |
| stdout | **0 byte** (không in map dở dang) |
| stderr | `VS0501` + `hỏng giữa chừng` |
| parity `interp` vs `vm` | `(exit, stdout, stderr)` bằng nhau |
| `map_filter_callback_trap_khong_in_ket_qua_dang_do` | PASS |

## 3. Thay đổi

- `crates/vis-cli/tests/stdlib_it/map_filter.rs` — 1 ca mới (5 assertion).
- `agent/DECISIONS.md` — `VD-574`; `QUEUE` **923**; index **563**.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4354/4354; smoke **78/78**.

## 5. Kiểm chứng subagent (`VD-511`)

- Không cần cặp subagent: 1 ca test cơ học, probe hai engine đã xác nhận trước khi viết.

## 6. Việc tiếp theo

- Đọc kết quả fuzz mutate 120 phút (~09:30 ICT), ghi `FUZZM_EXIT` + `sha256` cuối.
- Sóng 177: thay thông điệp `vis fmt --check` trỏ tài liệu nội bộ `agent/HOST-BAO-DAM.md`
  bằng hướng dẫn người dùng (`vis fmt --indent-report`).
