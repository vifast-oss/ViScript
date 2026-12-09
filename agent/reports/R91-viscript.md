<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R91 — Báo cáo ViScript (Sóng 157 · hardening P1)

- **Round:** R91
- **HEAD:** `2a089b2e`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-471a..c` trên `plan/std-hardening` — không đổi API (316/26), VBC1=2,
  `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 157 vá 2 P1 do audit độc lập phát hiện trên API đã merge:

1. **`list.reduce` mất an toàn kiểu**: `Ty::Fn2` bị bỏ qua trong `kiem_std`, nên
   `let r: int = list.reduce(["a"], 0, (acc: int, x: int) -> int => x)` qua `check` nhưng trả
   `str`. Nay tyck ràng buộc tham số/kiểu trả lambda với `T`/`K`/`V` (`VS0401`/`VS0412`), và
   runtime kiểm accumulator **cùng kiểu** (`VS0501`).
2. **`map.invert` O(n²)**: thay quét tuyến tính bằng `VisMap` + chỉ mục băm lười; 20k cặp
   ~1,16 s → **0,042 s** (interp; VM tương đương).

Kèm `map.filter` `Vec::with_capacity` và test biên (NaN, `1` vs `1.0`, ≥8 entry, đếm lời gọi,
arity/param sai kiểu).

## 2. Kết quả A/B

| Ca | Trước | Sau |
|---|---:|---:|
| `map.invert` 20k cặp (interp, debug) | ~1,16 s | **0,042 s** |
| `map.invert` 20k cặp (VM, debug) | ~1,1 s | **0,040 s** |

Ngữ nghĩa giữ nguyên: giá trị trùng ⇒ khoá cuối thắng, vị trí xuất hiện đầu; NaN không `eq`
chính nó ⇒ 9 NaN thành 9 entry; `1` và `1.0` trong `map[str,float]` gộp đúng.

## 3. Thay đổi

- **`tyck/expr/builtin.rs`**: sau khi `T/K/V` đã ràng buộc, kiểm lambda `Fn2`/`Fn2Bool`:
  đủ 2 tham số (`VS0401`), tham số chú thích lệch (`VS0412`), kiểu trả `Fn2` lệch `init` /
  `Fn2Bool` khác `bool` (`VS0412`). Lambda chưa chú thích (`{error}`) do runtime kiểm.
- **`dispatch/list.rs`**: `list.reduce` so `discriminant` kết quả `f` với `acc`; lệch ⇒
  `VS0501` nêu `init`/giá trị nhận. `helper.rs` thêm `ten_kieu`.
- **`dispatch/map.rs`**: `map.invert` dựng `VisMap::with_capacity` + `insert`;
  `map.filter` `with_capacity`.
- **Test**: `list_reduce` +2, `map_invert` +1, `map_filter` +2.
- **Docs**: `SPEC` 24→26 module + semantics reduce/filter; `CHEAT-SHEET`; `README` std.map;
  `VD-555`; QUEUE 882; index 544.

## 4. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **PASS**.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS** (lần đầu 2/400 ca WASI transient; `vis-wasm-conformance` chạy lại 0/400 + `vis-targets` `EXIT=0`).
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 316; `stdlib_ty` 316; `api_dong_bang` 3/3.
- psvn `gate --fast`: **PASS** 4339/4339; smoke **48/48**.

## 5. Kiểm chứng subagent (`VD-511`)

- **Iceman** `ses_da36c15bbffeCFE57ppGxwPBpC` (S156): ~30 ca interp/VM, không P0/P1; P2 invert
  O(n²) + docs side-effect.
- **Subq audit thay Beam** `ses_da3667b05ffe9yeXK2WArWJJMj`: P1 reduce tyck + P1 invert O(n²);
  xác nhận `map.filter` không aliasing/panic.
- **Perf** `ses_da3523b05ffefLVL4IOhaQzH25`: cùng P1 invert; top 5 gồm `list.unique`/`frequency`/
  `group_by` O(n²)/O(n·k).
- **Parity** `ses_da3523b0affeGPJPCgpgoFWBZe`: không lệch engine; 5 P1/P2 test gap.
- **Fleet nền** (chỉ `opencode-go` free): R1–R9 **DONE** (0 P0/P1; 12 crate thiếu
  `forbid(unsafe_code)`, 2 file >1000 dòng mềm), test coverage **DONE** (2 P0 coverage),
  error codes **DONE** (4 mã ngoài sổ); security/docs/dead-code đang chạy.

## 6. Việc tiếp theo

- **Sóng 158 (`plan/std-map-insert`)**: `map.insert` → API-STD **317**/26.
- **Backlog ưu tiên**: (a) triage P0 security (`expect` worker/async-net/VM) bằng ca tái lập;
  (b) `#![forbid(unsafe_code)]` cho 12 crate còn thiếu; (c) test parity callback/conformance
  stdlib + phủ `VS0415`/`VS0205`/parser recovery/VM neg/fs strict-caps; (d) perf
  `list.unique`/`frequency`/`group_by`; (e) docs drift `SPEC`/`CHEAT-SHEET`;
  (f) mã ngoài sổ `VS0000`/`VS0501-FUEL`/`VS0501-TIME`/`VS9001-CTRL` + `CHEAT-SHEET` ghi
  `VS0201` thay vì `VS0204` (error-codes audit `ses_da3470a55...`).
