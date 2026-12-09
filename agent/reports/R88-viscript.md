<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R88 — Báo cáo ViScript (Sóng 154 · `list.reduce`)

- **Round:** R88
- **HEAD:** `ecefebaa`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-468a..b` trên `plan/std-list-reduce` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 154 thêm `list.reduce` (fold **trái**, `f(acc, x)`, rỗng ⇒ `init`, `acc` đổi kiểu được)
và biến kiểu `Ty::Fn2` (`fn(U, T) -> U`) cho lambda 2 tham số. API-STD 314 → **315**,
module 26 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: int/str/rỗng/tích/đổi kiểu `acc`; vis-diff 100k
lech=0.

## 3. Thay đổi

- **`Ty::Fn2`**: tyck bỏ qua kiểu trả lambda (như `FnKhoa`/`FnStr`/`FnBool`), runtime nhận
  `Fn`/`Vm`/`Builtin`, `api_dong_bang` render `fn(U, T) -> U`.
- **`dispatch/list.rs`**: gọi `host.call` 2 đối số theo thứ tự `f(acc, x)`.
- Registry/router/counts 315; `agent/API-STD.txt` regen 315/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn 4332/4332).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 315; `stdlib_ty` 315; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **44/44 PASS**.

## 5. Ghi chú

- Thứ tự tham số `f(acc, x)` (không phải `f(x, acc)`) — đã tài liệu hoá và test.
- `Ty::Fn2` chỉ là biến kiểu chữ ký, **không** thêm kiểu giá trị/`Value` mới.

## 6. Việc tiếp theo

- **Sóng 155 (`plan/vi-du-tong-hop`)**: ví dụ `tong-hop.vis` (reduce + sort_desc + map.invert),
  smoke 44 → 48 ca; không đổi API.
