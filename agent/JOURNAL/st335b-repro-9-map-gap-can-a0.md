<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-335b — repro-first **phần map** của nợ `#9`: `map.get_or` / `map.remove` ép khoá `str` — **TÁI LẬP `VS0412`, gap thiết kế có chủ đích, giữ nợ mở, HOLD chờ A0**

- **Nhánh** `plan/st335b`, worktree `/home/ps/viswt/st335b`, HEAD
  `b43a02e5b7b1f31cc63974fda88b6cd7cb82e13a` (`[ST-00] VD-330: chot Song 23 (dong #6, giu #9/#57) + VD-331 mo Song 24`).
  Lệnh ghi nền `main` `0bfce0c3` (`[ST-00] QUEUE: them 4 hang ST-335a..d`, VD-331) là **con** của HEAD
  (`git log 0bfce0c3..HEAD` rỗng, `git log HEAD..0bfce0c3` đúng 1 commit docs-only) ⇒ worktree đứng ở
  **cha** của mốc đó, cùng mẫu với `ST-333a/b/c/d`, `ST-334a/b/c`. **Không** đụng repo chính, **không**
  merge/push/tag, **không** sửa `agent/SO-NO.md` / `agent/DECISIONS.md` / `agent/QUEUE.md` / SPEC (VD-279).
- **Lane**: journal + repro. **0 dòng mã sản phẩm đổi**, không tạo test, không `.rs` cấp 1 mới
  (R8 giữ **39/40** — gate xác nhận 2 case âm “bị bắt”), `git status --porcelain` và `git diff --stat`
  rỗng trước khi commit journal.
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` là 1.93.1 nên **không** dùng), `CARGO_BUILD_JOBS=2`, `TMPDIR=/home/ps/vislogs/st335b-tmp`
  (đĩa, **không** tmpfs — `/tmp` chỉ 5,1 G). Đĩa đầu **20 G** → cuối **13 G** (> ngưỡng dừng 5 G).
- **Binary repro**: dựng **trong worktree** (`cargo build -p vis-cli --bin vis`, exit 0) lúc
  `2026-11-28T15:47:28Z`, sha256 `deaf9306e1a2fe94fdaf2e272a4ce39ced9f7ba9d7d7e2e1ec24051ac86be1eb`
  (dev debug mặc định, 135 144 184 byte). Sau `gate --fast` (vis-dev build lại với
  `CARGO_PROFILE_DEV_DEBUG=0`) binary chuẩn sha256
  `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85` — **trùng** binary của
  ST-333a/b/c, ST-334a/b/c ⇒ nguồn không đổi. Chạy lại cùng 3 ca trên binary chuẩn cho **kết quả y hệt**.

## 1. Repro — ca tối thiểu (`agent/SO-NO.md:96`, nợ `#9`, phần map)

Log đầy đủ stdout/stderr/exit + sha binary + timing:
- `/home/ps/vislogs/st335b-repro-20261128T154809Z.log` — sha256
  `b94516c4bd45500d726bd4c591253ad96bbc2d5ed7843e9591cdb0c1779cd339` (binary `deaf…be1eb`).
- `/home/ps/vislogs/st335b-repro-gatebin-20261128T155323Z.log` — sha256
  `a78f1e886dd1d3e014356c7bbc2571c969a2dd7d51bb08e7013f0faba51bf47d` (binary chuẩn `b669…af85`).

Nguồn 3 ca nằm **ngoài repo** tại `/home/ps/vislogs/st335b-repro-{baseline,getor,remove}.vis`
(sha256 lần lượt `6f0b3ab9829d99fc3031ce89b03fbca353329e55df7fd0c3b342c7f4d7e8b8d3`,
`a9828fe0ac9650af8db47f3004997d71389aa138944006b247a9590de64424d0`,
`3404f7fbc42e697a94a2151ffc064f17df353134367afe09db5b6b77ef39da33`). Ca dùng map khoá `int`,
đối chiếu trực tiếp đường generic (`contains_key`, index) với đường bị nghi ngờ (`get_or`, `remove`):

```
# baseline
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
| getor | `run` | **2** | stderr `st335b-repro-getor.vis:6:11: error VS0412: \`std.map.get_or (đối số 2)\`: cần \`str\`, được \`int\``; stdout rỗng |
| remove | `check` | **1** | TAP `not ok 1`; `# VS0412 6:11 \`std.map.remove (đối số 2)\`: cần \`str\`, được \`int\`` |
| remove | `run` | **2** | stderr `st335b-repro-remove.vis:6:11: error VS0412: \`std.map.remove (đối số 2)\`: cần \`str\`, được \`int\``; stdout rỗng |

**Kết luận repro**: rơi thẳng vào nhánh **`VS0412 cần str`** (không phải nhánh “đã hỗ trợ generic”).
`contains_key`/index nhận khoá generic, nhưng `get_or`/`remove` **vẫn ép `str`** ở cả chữ ký lẫn runtime.
Kết quả này **trùng** phần B của journal `ST-334b` (`st334b-repro-9-gap-can-a0.md`) — nay **tái lập lại**
trên nền mới (`b43a02e5` sau VD-330/VD-331), chứng tỏ nợ vẫn còn nguyên, không phải đã hết hạn.

## 2. Giải thích (đọc mã, **không sửa**)

- `crates/vis-hir/src/stdlib/registry.rs:151-158`: `is_empty`/`contains_key`/`keys`/`values`/`merge`
  dùng `Ty::Var(1)` (generic), nhưng `MapGetOr` và `MapRemove` **hardcode `Ty::Str`** ở đối số 2.
  Đây là nguồn trực tiếp của `VS0412` lúc check.
- `crates/vis-runtime/src/stdlib/dispatch/map.rs:29-40`: `StdId::MapGetOr` gọi
  `chuoi(name, &args[1], 1, span)?` rồi `Value::Str(k.to_string())` trước `VisMap::get`.
- `crates/vis-runtime/src/stdlib/helper.rs:363-367`: `map_remove` cũng dựng
  `Value::Str(chuoi(...)?.to_string())` rồi `Rc::make_mut(&mut a).remove(&k)`.
- `crates/vis-runtime/src/stdlib.rs:129-131`: `MapGetOr`/`MapRemove` được route chung vào
  `dispatch::map::goi` (dùng chung đường stdlib của shell) — sửa ở đây đụng nhiều chỗ.

Vì vậy đây là **gap thiết kế có chủ đích**, không phải lỗi cơ học: muốn `get_or`/`remove` nhận khoá
generic phải đổi **đồng thời** chữ ký registry + tyck + dispatch/helper + SPEC (`SPEC.md`/`SPEC-lex.md`)
+ ca conformance; đây là **mở rộng ngôn ngữ**, chỉ Agent 0 được quyết (VD-279/VD-289).

## 3. Blast radius — **DỪNG HOLD cho Builder**

Đụng cùng lúc: registry + `vis-types` tyck + `vis-runtime` dispatch/helper (lõi dùng chung shell) +
SPEC + fixture/conformance + parity interp↔VM + `vis-diff` 100k + gate 3 OS. Ngoài ra cần A0 trả lời
câu hỏi thiết kế: **“`get_or`/`remove` nhận khoá generic, hay `str`-only là có chủ đích?”**
Theo lệnh: gap kiểu ⇒ **KHÔNG** tự mở rộng SPEC/runtime lõi; blast radius lớn ⇒ **DỪNG HOLD**.
Builder dừng ở đây: **0 dòng mã đổi**, không test mới, không chạy `vis-diff` (lệnh cấm khi 0 đổi mã,
`lech` = N/A), không đụng sổ nợ/DECISIONS/QUEUE, không merge/push/tag.

**Trạng thái**: nợ `#9` **giữ nguyên `mở`** (bản chất: phần map — `get_or`/`remove` — chưa generic;
các tiểu mục khác của `#9` xem journal `ST-334b`). Chờ A0 chọn hướng ở §5.

## 4. Cổng xác nhận (`/home/ps/vislogs/st335b-gate-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | OK, exit 0 | — (binary `deaf…be1eb`, sha ghi trong repro log) |
| Repro 3 ca × `check`/`run` + sha binary | gap `VS0412` tái lập; path generic xanh | `b94516c4bd45500d726bd4c591253ad96bbc2d5ed7843e9591cdb0c1779cd339` |
| Repro lại trên binary sau gate | **y hệt**, sha binary `b669…af85` | `a78f1e886dd1d3e014356c7bbc2571c969a2dd7d51bb08e7013f0faba51bf47d` |
| `./vis-dev gate --fast` | **PASS exit 0** — `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `self-test case âm: OK` (R8 2 case âm “bị bắt”), `build: OK`, `readme-examples: OK`, nextest **3955 passed / 4 skipped**, doc-tests OK | `f49d056149de935f4ead77b298cf2e69ce15311e7ddef9f6bb0fedf7575d6022` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A | — |

Binary sau gate sha256 `b669ebc9fe7af1b48ad9af243cf4fd3dedacc6b04301e7e853ee42d21e75af85` **trùng**
binary của ST-333a/b/c, ST-334a/b/c ⇒ **nguồn không đổi**. `git status --porcelain` / `git diff --stat`
đều rỗng trước khi commit journal (VD-289/VD-290: không soak/fuzz/clippy riêng; clippy nằm trong gate).

## 5. Đề xuất Agent 0 (không tự áp)

Giữ nợ `#9` **mở**; khi mở task riêng, chốt riêng phần map:

1. Chọn **(a)** mở rộng `map.get_or`/`map.remove` sang `Var(1)` — sửa registry + tyck +
   `dispatch/map.rs` + `stdlib/helper.rs` + SPEC + ca conformance kèm `vis-diff` 100k và gate 3 OS;
   hoặc **(b)** giữ `str`-only dạng **có chủ đích** bằng VD mới, ghi rõ đây không phải lỗi.
2. Phần còn lại của `#9` (`Ty::Fn` cho `sort_by`, thứ tự khoá) đã repro ở `ST-334b` — không mở lại
   ở lát này; A0 gộp quyết định chung khi chốt `#9`.

Builder **không** tự đóng/mở số nợ, không merge/push/tag; VD-289 tiếp diễn.
