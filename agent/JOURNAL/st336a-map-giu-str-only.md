<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-336a — chốt `#9` phần map: A0 (VD-333) **giữ `str`-only có chủ đích** cho `map.get_or`/`map.remove`, repro xác nhận gap, 0 dòng mã đổi

- **Nhánh** `plan/st336a`, worktree `/home/ps/viswt/st336a`, HEAD
  `b519f6d3f294f26c4584c813692a7314381d6903` (`[ST-00] VD-332: chot Song 24 (FIX #9 sort_by, giu #9/#57) + VD-333 mo Song 25`).
  Mốc `main` `ae6433c8250f503cdfb42544fab7c5d740e62d45` (`[ST-00] QUEUE: them 4 hang ST-336a..d`, VD-333) là **con** của HEAD
  (`git log HEAD..ae6433c8` đúng 1 commit docs-only, `git log ae6433c8..HEAD` rỗng) ⇒ worktree đứng ở **cha** của mốc QUEUE,
  cùng mẫu với `ST-333a/b/c/d`, `ST-334a/b/c`, `ST-335b`. **Không** đụng repo chính, **không** merge/push/tag,
  **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` / `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro, **docs-only**. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 case âm “bị bắt” ở `ok 16`/`ok 18`), `git status --porcelain` và
  `git diff --stat` rỗng trước lẫn sau gate. Không chạy `vis-diff` (lệnh cấm khi 0 đổi mã, `lech` = N/A).
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` 1.93.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st336a-tmp`
  (đĩa, **không** tmpfs — `/tmp` chỉ 5,1 G). Đĩa đầu **20 G** → cuối **12 G** (> ngưỡng dừng 5 G).
- **Quyết định áp dụng**: **VD-333 §1** (`agent/DECISIONS.md:4580`) — A0 chọn nhánh **(b) giữ `str`-only**;
  nhánh **(a) mở rộng `Var(1)`** chỉ làm khi có phê chuẩn riêng. Builder **không tự mở rộng ngôn ngữ**.

## 1. Repro — gap map có chủ đích, tái lập trên nền mới (`b519f6d3`)

Binary debug dựng **trong worktree** (`cargo build -p vis-cli --bin vis`, `BUILD_EXIT=0` lúc
`2026-11-28T16:03:14Z`), sha256 `1cefdaafd3952d2a201221c9c04c4b81e23635f20f2a8bd067524c035caf2a64`
(135 146 272 byte). Script `/home/ps/vislogs/st336a-tmp/repro/repro.sh`, 3 nguồn `.vis` cùng thư mục
(sha `96fa0a61…/a4204432…/608b9b79…`, ghi đầy trong log). Log đầy đủ stdout/stderr/exit + sha binary + sha nguồn:

- `/home/ps/vislogs/st336a-repro-20261128T160352Z.log` — sha256
  `81eeb4e5684e98b1a4f64b64b0faaad8a7aada535cd1e92e283e00597102bc56` (binary `1cef…2a64`).
- `/home/ps/vislogs/st336a-repro-gatebin-20261128T160924Z.log` — sha256
  `1089de61ad1beb46412aaaf963c4a2ffdc96480de2d5aa8d4a713cfa8049d39d` (binary sau gate `02d1…14d7`).

Ca dùng map khoá `int`, đối chiếu trực tiếp đường generic (`contains_key`, index) với đường bị nghi ngờ
(`get_or`, `remove`):

```
# baseline (xanh)
use std.map

fn main():
    let m = {1: "a", 2: "b"}
    print(m)
    print(map.contains_key(m, 2))
    print(m[2])
```

```
# getor / remove — mỗi ca là một tệp riêng
use std.map

fn main():
    let m = {1: "a", 2: "b"}
    print(map.get_or(m, 2, "z"))     # hoặc map.remove(m, 2)
```

| Ca | Lệnh | Exit | stdout / stderr |
|---|---|---|---|
| baseline | `check` | **0** | TAP `ok 1`, stderr rỗng |
| baseline | `run` | **0** | `{1: a, 2: b}` / `true` / `b` — map khoá `int`, `contains_key(m,2)` và `m[2]` **xanh** |
| getor | `check` | **1** | TAP `not ok 1`; `# VS0412 6:11 \`std.map.get_or (đối số 2)\`: cần \`str\`, được \`int\`` |
| getor | `run` | **2** | stderr `st336a-repro-getor.vis:6:11: error VS0412: \`std.map.get_or (đối số 2)\`: cần \`str\`, được \`int\``; stdout rỗng |
| remove | `check` | **1** | TAP `not ok 1`; `# VS0412 6:11 \`std.map.remove (đối số 2)\`: cần \`str\`, được \`int\`` |
| remove | `run` | **2** | stderr `st336a-repro-remove.vis:6:11: error VS0412: \`std.map.remove (đối số 2)\`: cần \`str\`, được \`int\``; stdout rỗng |

**Kết luận repro**: rơi thẳng vào nhánh **`VS0412 cần str`**, không phải nhánh “đã hỗ trợ generic”.
`contains_key`/index nhận khoá generic, nhưng `get_or`/`remove` **vẫn ép `str`** ở cả chữ ký lẫn runtime.
Kết quả **y hệt** `ST-335b` trên nền mới (`b519f6d3`), và **y hệt** khi chạy lại trên binary sau gate
(`02d1…14d7`) ⇒ nợ còn nguyên, không phải lỗi đã hết hạn, không phải artifact của bản dựng.

Đọc mã để giải thích (**không sửa**):
- `crates/vis-hir/src/stdlib/registry.rs:151-158`: `is_empty`/`contains_key`/`keys`/`values`/`merge`
  dùng `Ty::Var(1)` (generic), nhưng `MapGetOr`/`MapRemove` **hardcode `Ty::Str`** ở đối số 2
  (đã kiểm chứng lại tại lát này — nguồn không đổi).
- `crates/vis-runtime/src/stdlib/dispatch/map.rs:29-40` và `crates/vis-runtime/src/stdlib/helper.rs:363-367`:
  `MapGetOr`/`MapRemove` dựng `Value::Str(k.to_string())` trước `VisMap::get`/`.remove`.
- `crates/vis-runtime/src/stdlib.rs:129-131`: cả hai route chung vào `dispatch::map::goi` — **đường stdlib
  dùng chung của shell**, sửa ở đây đụng nhiều chỗ.

## 2. Quyết định của Agent 0 (VD-333) — giữ `str`-only, KHÔNG mở rộng `Var(1)`

A0 đã chọn **(b)**: `map.get_or`/`map.remove` **giữ `str`-only dạng có chủ đích**, ghi nhận bằng VD-333
và journal này — **đây không phải lỗi cần sửa**. Lý do: muốn nhận khoá generic phải đổi **đồng thời**
chữ ký registry + `vis-types` tyck + `vis-runtime` dispatch/helper (**lõi dùng chung shell**) + SPEC
(`SPEC.md`/`SPEC-lex.md`) + ca conformance + parity interp↔VM + `vis-diff` 100k + gate **3 OS** —
**blast radius lớn**, vượt phạm vi một lát journal-only và là **mở rộng ngôn ngữ** (chỉ A0 được quyết,
VD-279/VD-289). Builder vì thế **không sửa mã**, không đụng SPEC/sổ nợ/DECISIONS/QUEUE.

Hệ quả thực tế được ghi nhận: với map khoá không-`str`, dùng `contains_key`/index cho đường generic;
`get_or`/`remove` chỉ nhận khoá `str`. `VS0412` ở đây là **chặn đúng thiết kế**, không phải diagnostic sai.

## 3. Trạng thái nợ `#9` — vẫn MỞ (đã fix một phần ở ST-335a)

- `#9` **giữ nguyên `mở`**: bản chất còn lại là phần map (`get_or`/`remove` hardcode `Ty::Str`);
  đã **fix một phần** ở `ST-335a` (VD-332) — `sort_by` lambda 2 đối số giờ trap `VS0501 arity`
  byte-bằng interp≡VM (`vm/host.rs` tra `fc.nparams`), gate 3956, diff 100k `lech=0`. Thứ tự khoá
  đã đúng SPEC §4.9. Builder **không** tự đóng/mở số nợ, không sửa `agent/SO-NO.md`.
- **Nợ tương lai**: nếu sau này muốn mở rộng `get_or`/`remove` sang `Var(1)` thì **mở nợ riêng** mới,
  kèm phê chuẩn riêng của A0 (SPEC + tyck + dispatch/helper + conformance + `vis-diff` + gate 3 OS);
  **không** gộp vào việc đã chốt ở đây, cũng **không** tái lập lại lát này để đóng `#9`.

## 4. Cổng xác nhận (`/home/ps/vislogs/st336a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, sha binary `1cefdaaf…2a64` | — (ghi trong `/home/ps/vislogs/st336a-build.log`) |
| Repro 3 ca × `check`/`run` + sha binary + sha nguồn | gap `VS0412` tái lập; path generic xanh | `81eeb4e5684e98b1a4f64b64b0faaad8a7aada535cd1e92e283e00597102bc56` |
| Repro lại trên binary sau gate | **y hệt**, sha binary `02d1feec…14d7` | `1089de61ad1beb46412aaaf963c4a2ffdc96480de2d5aa8d4a713cfa8049d39d` |
| `./vis-dev gate --fast` | **PASS exit 0** — `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `self-test case âm: OK` (**R8 39/40**, `ok 16`/`ok 18` “bị bắt”), `build: OK`, `readme-examples: 20/20`, nextest **3956 passed / 4 skipped**, doc-tests OK, `report-check 37 báo cáo / 440 hàng QUEUE` | `ece6f9343fff4ed053d081f95b124c980e3ab1eb6b7b7aa4a79a8c9b45d7f024` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A | — |

Binary sau gate sha256 `02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7` **trùng**
binary của `ST-335a` (cùng nguồn) ⇒ nguồn không đổi. `git status --porcelain` / `git diff --stat` rỗng
trước và sau gate (VD-289/VD-290: không soak/fuzz/clippy riêng; clippy nằm trong gate).

## 5. Bàn giao

- Commit duy nhất của lát: `[ST-336a] journal: #9 map giu str-only` + journal này.
- **0 tệp `crates/` đổi**, không test mới, không `.rs` cấp 1 mới, không merge/push/tag, không diff.
- `VD-289` tiếp diễn, `ST-309` **BLOCKED**, không tag. Chờ A0 chốt Sóng 25 ([ST-00] riêng).
