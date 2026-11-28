<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-334b — repro-first nợ `#9`: `Ty::Fn` thật / map khoá không-`str` / thứ tự khoá map — **TÁI LẬP gap kiểu (2/3 tiểu mục), HOLD chờ A0**

- **Nhánh** `plan/st334b`, worktree `/home/ps/viswt/st334b`, HEAD
  `6ae0be67ecfc3fd7666cb17f2fe49dd5b364b465` (`[ST-00] VD-328: chot Song 22 …` + VD-329 mở Sóng 23).
  Lệnh ghi nền `main` `6fb2c239` (`[ST-00] QUEUE: them 4 hang ST-334a..d`, VD-329); commit đó có trong
  lịch sử nhưng **không phải tổ tiên** của HEAD worktree này (cùng nền với `plan/st334a`/`st334c`).
  **Không** đụng repo chính, **không** merge/push, **không** sửa `agent/SO-NO.md` /
  `agent/DECISIONS.md` / `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận luật R8 OK, 2 case âm R8 “bị bắt”), `git status` sạch trước khi
  commit.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`,
  `RUSTUP_TOOLCHAIN=1.100.0`; `/usr/bin/cargo` là bản khác nên **không** dùng),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st334b`
  (đĩa, không tmpfs). Đĩa đầu **20 G** → cuối **14 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`, `BUILD_EXIT=0`),
  log `/home/ps/vislogs/st334b-build.log` (sha256
  `3a82bad30c83c08bfbd7f625cd2f12184d5effb59841b44be8c35b4115bbe2fc`). build đầu với
  `CARGO_PROFILE_DEV_DEBUG=0` cho sha256 `87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77`
  (log repro phụ `/home/ps/vislogs/st334b-repro-9-debug0.log`, kết quả **identical**). Sau
  `gate --fast` (vis-dev build lại cùng nguồn) binary chuẩn sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85` — **trùng** binary repro của
  ST-333a/b/c và ST-334a ⇒ nguồn không đổi. Mọi số liệu §1 dùng **một binary duy nhất** này.

## 1. Repro — ba tiểu mục của `#9` (`agent/SO-NO.md:96`, nguồn `R11`/`R12` §5 mục 9)

Log đầy đủ stdout/stderr/exit + sha binary + sha từng nguồn + mã nguồn từng ca:
`/home/ps/vislogs/st334b-repro-9.log` (sha256
`aa3349a45421a499fbb15e5ee05b9c8c01d8c3d1411ff1432d1113b052b8425f`); script chạy
`/home/ps/vislogs/tmp-st334b/repro9/run.sh` (sha256
`0fd7a255e71b2c29dd4e75e9a11b9deaa43f0834187c569efbb18df5624ad411`). Ca nằm **ngoài repo** tại
`/home/ps/vislogs/tmp-st334b/repro9/`, đuôi `.vis` (chế độ script).

### A. `list.sort_by` với lambda so sánh **2 đối số** (`Ty::Fn` thật) — **TÁI LẬP gap**

**`a_comparator2.vis`** (sha256 `049a85a6f6c4ebf1789cfb37052d21b7bb8c0c306ccf5caa6a84b60f8003239c`):

```
use std.list
fn main():
    print(list.sort_by([3, 1, 2], (a, b) => a - b))
```

**`a2_comparator2_fn.vis`** (sha256 `46434770fcca3c1408603d284a2cbcfa2b3965c33f2f4f8cbcc28d18da63281a`)
— cùng ca, closure viết `fn(a, b): a - b` (cú pháp `docs/SPEC.md:566`).

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| A `(a,b)=>…` | `vis check` | **0** | TAP `ok 1`, stderr rỗng — **tyck không bắt arity** |
| A `(a,b)=>…` | `vis run` (interp) | **101** | stdout rỗng; `VS0501: hàm <fn> cần 2 đối số, được 1` |
| A `(a,b)=>…` | `vis run --vm --no-cache` | **101** | stdout rỗng; `VS0501: \`Sub\` chưa hỗ trợ cho \`3\` và \`()\` ở VS0` — **khác byte interp** |
| A2 `fn(a,b):…` | `check` / `run` / `vm` | **0 / 101 / 101** | y hệt A (cùng thông điệp) |

*(Ngoài ca đích)* shell `( [3,1,2] ) | sort_by (a, b) => a - b` (`.vish`) cho
`check=1 / run=2 / vm=2`, `VS0602 … cần fn([int], error)` — đối số lambda bị đọc rỗng; không dùng để
kết luận gốc nhưng xác nhận đường shell cũng **không** có comparator 2 đối số.

### B. Map khoá không-`str` — **một phần tái lập gap** (literal/keys/index/merge xanh, `get_or`/`remove` bị chặn)

**`b1_map_int_co_ban.vis`** (sha256 `ce5e3d2bc6a35eed356d39165c1bf9de009de4e313c86856d75ee41205c17eeb`):
`{1: "a", 2: "b", 3: "c"}` rồi `print(m)` / `map.keys(m)` / `map.values(m)` /
`map.contains_key(m, 2)` / `m[3]`.
**`b2_map_get_or_int.vis`** (sha256 `e33448ab76887d3cc4c4b9bf4acc4405702dba1c30f5b7064d05277b64ef5a5a`):
`map.get_or(m, 2, "x")` với `m` khoá `int`.
**`b3_map_remove_int.vis`** (sha256 `e9083ff9271afb53ab4d02bd349b1be06d871d6707d16f35d40691943baf41af`):
`map.remove(m, 2)`.
**`b4_map_merge_int.vis`** (sha256 `0d559f3583c3c24ea0253a08f180b7d35057eac14bdddc0349cb12e8941e160c`):
`map.merge({1: "a"}, {2: "b"})` rồi `map.keys`.

| Ca | `check` / `run` / `vm` | stdout / stderr |
|---|---|---|
| B1 int cơ bản | **0 / 0 / 0** | `{1: a, 2: b, 3: c}` / `[1, 2, 3]` / `[a, b, c]` / `true` / `c` — **byte-bằng** interp ↔ VM |
| B2 `get_or(m, 2, "x")` | **1 / 2 / 2** | `check`: TAP `not ok 1` + `VS0412 5:11 \`std.map.get_or (đối số 2)\`: cần \`str\`, được \`int\``; `run`/`vm`: cùng `VS0412`, stderr |
| B3 `remove(m, 2)` | **1 / 2 / 2** | `VS0412 5:11 \`std.map.remove (đối số 2)\`: cần \`str\`, được \`int\`` (cả 3 đường) |
| B4 `merge` int | **0 / 0 / 0** | `{1: a, 2: b}` / `[1, 2]` — byte-bằng |

### C. Thứ tự khoá map — **KHÔNG tái lập** (đúng thiết kế)

**`c_thu_tu_khoa.vis`** (sha256 `e4d92c4b259ee61e6f5e48f4870d8bdc5bfbe4c26a41b95634f98bb663b378f9`):
`{"b":2,"a":1,"c":3}` và `{3:"c",1:"a",2:"b"}` → `map.keys`/`map.values`.

| Ca | `check` / `run` / `vm` | stdout |
|---|---|---|
| C | **0 / 0 / 0** | `[b, a, c]` / `[2, 1, 3]` / `[3, 1, 2]` / `[c, a, b]` — **byte-bằng** interp ↔ VM |

**Kết luận repro**: `#9` **tái lập ở 2/3 tiểu mục** ⇒ rơi vào nhánh **gap kiểu**, **không** rơi vào
nhánh “đã hỗ trợ” ⇒ **không** commit dạng `da ho tro`, **không** đề xuất A0 đóng hết hạn.
Cụ thể: (A) `sort_by` **vẫn chỉ có khoá 1 đối số** `Ty::FnKhoa`, lambda 2 đối số bị chạy với 1 đối số
⇒ trap, và **interp lệch VM**; (B) map nhận khoá `int` ở literal/index/`keys`/`values`/`contains_key`/
`merge`, nhưng `get_or`/`remove` **vẫn ép `str`** cả ở chữ ký lẫn runtime; (C) thứ tự **chèn** đã đúng
và ổn định theo SPEC. Không có ca nào trong A/B là “hết hạn/đúng thiết kế” được tự tuyên bố — đó là
quyết định thiết kế của A0.

## 2. Giải thích (đọc mã, **không sửa**)

- **`Ty::Fn`**: `crates/vis-hir/src/stdlib/ty.rs:19-21` định nghĩa `FnKhoa` là *“ngoại lệ có ghi”*
  `fn(T) -> int | str`; `crates/vis-hir/src/stdlib/registry.rs:127` gán `list.sort_by` nhận `Ty::FnKhoa`.
  `crates/vis-types/src/tyck/expr/builtin.rs:52-55` **cố tình `continue`** (bỏ kiểm đối số 2) nên
  `vis check` xanh; `crates/vis-types/tests/types_it/stdlib_ty.rs:959-968` ghi rõ đây là ngoại lệ
  **có chủ đích** VD-94 (3)/VD-99 (5)/ST-56. Runtime `crates/vis-runtime/src/builtin/mod.rs:63-128`
  (`sap_xep_theo_khoa`, dùng chung với shell) gọi `host.call(f, vec![x.clone()])` — **luôn 1 đối số**,
  rồi sort theo khoá (`dispatch/list.rs:43-56`). Vì vậy lambda 2 đối số không bao giờ nhận `b`:
  interp báo arity `VS0501`; VM đưa đối số thiếu thành `()` rồi trap ở `Sub` — **lệch interp↔VM** thêm
  (đây là hệ quả của gap, không mở số nợ mới từ lát này). Muốn có comparator thật phải định nghĩa
  kiểu hàm/arity/kiểu trả (`int`? `Ordering`? `bool`?) trong SPEC + tyck + runtime + VM ⇒ **không**
  phải sửa lỗi cơ học.
- **Map khoá không-`str`**: `registry.rs:152-158` — `is_empty`/`contains_key`/`keys`/`values`/`merge`
  dùng `Var(1)` (generic), nhưng `get_or` và `remove` **hardcode `Ty::Str`** ở đối số 2. Runtime cũng
  ép: `dispatch/map.rs:29-40` gọi `chuoi(...)` rồi `Value::Str(k)`; `stdlib/helper.rs:363-367`
  `map_remove` cũng `Value::Str(chuoi(...))`. Nên B1/B4 xanh còn B2/B3 bị `VS0412` từ `check` và
  `VS0412` runtime.
- **Thứ tự khoá**: `docs/SPEC.md:589-592` quy định map giữ **thứ tự chèn**, so sánh theo ánh xạ;
  `test/conformance/stdlib/edge_map/{thu-tu,remove-merge-thu-tu,khoa-khong-bac-cau}.vis` đã có ca
  xanh (Q3). Repro C khớp đúng, **không** sửa gì.

## 3. Blast radius — **DỪNG HOLD cho Builder**

- Vá (A) đụng đồng thời: **SPEC** (`docs/SPEC.md` §4.6/§4.7, `SPEC-lex.md`), kiểu `Ty` (`vis-hir`),
  chữ ký registry, tyck `sort_by`/`std.*`, **lõi so sánh dùng chung** `sap_xep_theo_khoa` (ảnh hưởng
  cả shell `sort_by` lẫn `std.list.sort_by`), đường VM/codegen gọi hàm, parity interp↔VM, conformance,
  `vis-diff` 100k, gate 3 OS. Đây là **mở rộng ngôn ngữ**, không phải sửa lỗi cục bộ.
- Vá (B) đụng chữ ký `get_or`/`remove` + dispatch/helper + SPEC + fixture; và cần A0 trả lời câu hỏi
  thiết kế: “có muốn `get_or`/`remove` nhận khoá generic, hay `str`-only là có chủ đích?”
- Theo lệnh: gap kiểu ⇒ **KHÔNG tự mở rộng ngôn ngữ/SPEC (chỉ A0)**; blast radius lớn ⇒ **DỪNG
  HOLD**. Builder dừng ở đây: **0 dòng mã đổi**, không test mới, không diff (`VIS_DIFF_N` không chạy
  vì không đụng mã), không đụng sổ nợ/DECISIONS/QUEUE, không merge/push, không tag.
- **Trạng thái**: **HOLD** — nợ `#9` **giữ nguyên `mở`**; chờ A0 chọn hướng ở §5.

## 4. Cổng xác nhận (`/home/ps/vislogs/st334b-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa, `BUILD_EXIT=0`) | OK | `3a82bad30c83c08bfbd7f625cd2f12184d5effb59841b44be8c35b4115bbe2fc` |
| Repro 7 ca `.vis` × `check`/`run`/`vm` (stdout/stderr/exit + sha binary + sha nguồn) | gap A/B tái lập, C đúng; interp≠VM ở A | `aa3349a45421a499fbb15e5ee05b9c8c01d8c3d1411ff1432d1113b052b8425f` |
| `./vis-dev gate --fast` | **PASS exit 0** — `--- fmt/clippy/luật R1..R10/DAG/DAG self-test/toolchain/build/doc-examples: OK`; self-test case âm OK (R8 **39/40**, 2 case âm “bị bắt”); nextest **3955 passed / 4 skipped**; doc-tests OK | `511f7acac28116b5abbad11f21837b0715021fbdae4c6d0e6f44ffa8b72d3615` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — lệnh cấm diff khi 0 đổi mã; `lech` = N/A | — |

Binary sau gate sha256 `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85` =
binary lúc repro ⇒ **nguồn không đổi**. `git status --porcelain` và `git diff --stat` đều rỗng trước
khi commit journal (VD-289/VD-290: không chạy soak/fuzz/clippy riêng; clippy nằm trong gate).

## 5. Đề xuất Agent 0 (không tự áp)

Giữ nợ `#9` **mở**, đưa vào Sóng 24/task riêng với các quyết định bắt buộc:

1. **`Ty::Fn` cho `sort_by`**: chọn (a) giữ `FnKhoa` 1-đối số như thiết kế VD-94 (3)/VD-99 (5)/ST-56
   và đóng **chỉ phần này** dạng “đúng thiết kế/hết hạn” bằng VD mới — nhưng ghi rõ lambda 2 đối số
   hiện **lệch interp↔VM** (`VS0501 arity` vs `Sub … ()`) nếu muốn chấp nhận; hoặc (b) định nghĩa
   comparator 2 đối số thật (kiểu tham số `T`, kiểu trả) trong SPEC, sửa registry/tyck/lõi
   `sap_xep_theo_khoa`/VM, kèm parity + conformance + diff 100k + gate 3 OS.
2. **Map khoá không-`str`**: quyết định mở rộng `get_or`/`remove` sang `Var(1)` (sửa chữ ký +
   `dispatch/map.rs` + `stdlib/helper.rs` + SPEC + ca conformance) hay giữ `str`-only dạng có chủ đích.
3. **Thứ tự khoá map**: không việc cần làm — repro C xác nhận insertion-order đúng SPEC §4.9; có thể
   gộp vào VD chốt của `#9` như “đã đúng, không đổi”.

Builder **không** tự đóng/mở số nợ (VD-279), không merge/push, không tag phát hành; VD-289 tiếp diễn.
