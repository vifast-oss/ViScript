<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R90 — Báo cáo ViScript (Sóng 156 · `map.filter`)

- **Round:** R90
- **HEAD:** `06968065`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-470a..b` trên `plan/std-map-filter` — không đổi VBC1, `Value` 32 B,
  0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 156 thêm `map.filter(m, f)` với lambda **2 tham số** `f(k, v) -> bool`; giữ thứ tự chèn,
`f` trả khác `bool` ⇒ trap `VS0501`. Thêm biến kiểu `Ty::Fn2Bool`. API-STD 315 → **316**,
module 26 giữ nguyên.

## 2. Kết quả A/B

Không đo hiệu năng. CLI parity interp ≡ VM: lọc theo giá trị, map rỗng, khoá `int`, trap trả
`int`; vis-diff 100k lech=0.

## 3. Thay đổi

- **`Ty::Fn2Bool`**: hạ `Type::Error` như `Fn2`, tyck bỏ qua kiểu trả lambda, runtime nhận
  `Fn`/`Vm`/`Builtin`, render `fn(K, V) -> bool`.
- **`dispatch/map.rs`**: `goi` nhận `host` để gọi `host.call` 2 đối số; giữ thứ tự cặp.
- Registry/router/counts 316; `agent/API-STD.txt` regen 316/26.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS** (ps; psvn 4334/4334).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 316; `stdlib_ty` 316; `api_dong_bang` 3/3.
- Smoke `test/vi-du-smoke.sh`: **48/48 PASS**.

## 5. Ghi chú

- Đổi chữ ký `dispatch::map::goi` thêm `host` (chỉ một call site) để hàm lọc gọi được lambda.
- `map.filter` không sửa map gốc (trả map mới, giữ thứ tự).

## 6. Việc tiếp theo

- **Sóng 157 (`plan/std-hardening`)** — vá 2 P1 từ audit:
  (a) tyck `list.reduce` ràng buộc kiểu trả lambda với `init` (hiện `let r: int = reduce(["a"], 0, ...)` lọt `check` rồi trả `str`);
  (b) `map.invert` dựng `VisMap` trực tiếp (O(n²)→O(n); đo 10k–20k giảm 91–97%).
  Kèm `with_capacity` cho `map.filter` và test biên (NaN, `1` vs `1.0`, đếm lời gọi, side-effect).
- **Sóng 158 (`plan/std-map-insert`)**: `map.insert` → API-STD 317/26.

## 7. Kiểm chứng subagent (`VD-511`)

- **Iceman** `ses_da36c15bbffeCFE57ppGxwPBpC`: chạy ~30 ca interp + VM (filter/invert/reduce: non-bool, trap, đếm lời gọi, global mutation, nested key, rỗng, arity, đổi kiểu acc). **Không P0/P1**, không panic, không lệch engine.
- **Subq audit thay Beam** `ses_da3667b05ffe9yeXK2WArWJJMj`: xác nhận `map.filter` không aliasing/panic (`Rc` + `make_mut` + borrow checker); **P1** `list.reduce` lỗ hổng kiểu tĩnh (`Fn2` bị bỏ qua, `init` int nhưng lambda trả str vẫn qua `check`); **P1** `map.invert` O(n²) — 10k ~0,27s vs ~0,02s, 20k ~1,09s vs ~0,03s nếu dùng `VisMap`; **P2** `map.filter` clone/capacity; **P2** arity/chú thích lambda chưa kiểm tĩnh.
- **Fleet nền**: perf `ses_da3523b05...` (cùng P1 invert), parity `ses_da3523b0a...` (5 P1/P2 test gap, không lệch engine), recon `ses_da3667b04...` (S157+).
- **Quyết định**: `map.filter` (S156) **đủ điều kiện merge**; 2 P1 thuộc S154/S153 đã nằm trên `main`, đưa vào S157 hardening ngay sau merge.
