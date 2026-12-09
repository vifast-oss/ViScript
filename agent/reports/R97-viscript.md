<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R97 — Báo cáo ViScript (Sóng 163 · fast path `map.insert/remove/merge`)

- **Round:** R97
- **HEAD:** `47c5fe8c`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-477a..c` trên `plan/std-map-insert-fastpath` — API-STD giữ **317**/26,
  VBC1=2, `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 163 xoá nợ P1 hiệu năng từ S158/S160: `m = m.insert(k, v)` và
`m = map.insert(m, k, v)` là O(n)/lần (O(n²) cả vòng) vì phép gán giữ thêm handle `Rc`
⇒ `Rc::make_mut` chép toàn bộ map. Ba vá:

1. **A1** `builtin/method.rs`: sugar `x.f(a) ≡ std.<mod>.f(x,a)` **move** `recv`/`args`
   thay vì clone (nhánh `return`) ⇒ không còn handle dư từ phương thức.
2. **A2** VM `Instr::CallBuiltin`: với `std.*` cần sở hữu (`map.insert/remove/merge`,
   `std_can_slice == false`), `!frame_on`, `tach_dich(&args[0])` trước call và
   `tra_dich(&v, da)` sau — chỉ tách khi lệnh kế ghi lại đúng ô.
3. **A3** interp: cờ `gan_tai_cho = Some(id)` khi `HStmt::Assign` (`=`, đích `Var`, RHS là call
   trực tiếp); `eval_call` `take()` cờ, **sau khi eval đối số** `tach_o(id, ..)` nếu
   receiver/first-arg là chính `Var(id)` và là map. Đường nhanh **không** giữ `cur` clone —
   chỉ kiểm ô tồn tại (cùng trap `tên chưa có giá trị`).

## 2. Kết quả A/B (debug, min-of-3)

| Dạng 8000 vòng | Trước interp | Sau interp | Trước VM | Sau VM |
|---|---:|---:|---:|---:|
| `m = map.insert(m, i, i)` | 1,05 s | **0,06 s** (~17×) | 1,26 s | **0,02 s** (~60×) |
| `m = m.insert(i, i)` | 1,01 s | **0,06 s** (~17×) | 0,98 s | **0,04 s** (~25×) |
| `m[i] = i` (đối chứng) | 0,03 s | 0,03 s | 0,01 s | 0,01 s |

2000 vòng: 0,09 → 0,02 s interp; 0,09 → 0,01 s VM. Co giãn 8k/2k còn ~3 (trước ~12).

## 3. Ngữ nghĩa được khóa

| Ca | Kết quả |
|---|---|
| alias `let a = m` rồi `m = m.insert(...)` | `a` giữ map cũ, `m` nhận map mới (CoW) |
| `m = m.insert("b", m["a"] + 1)` | đối số đọc receiver **trước** khi tách ô ⇒ `{"a": 1, "b": 2}` |
| `m = m.remove("b")` / `m = m.merge(...)` / dạng free | alias cũ giữ nguyên, interp ≡ VM |
| `var q: map[int,int] = {1:1}; q = map.insert(q, 2, 9)` | `{1: 1, 2: 9}` |
| biểu thức không gán (`print(map.insert(m, ...))`) | `m` không đổi (đường CoW cũ) |
| mọi ca `map_insert` cũ (NaN, list/map key, lỗi arity/kiểu) | PASS 4/4 |

## 4. Thay đổi

- `crates/vis-runtime/src/builtin/method.rs` — A1 move.
- `crates/vis-vm/src/vm/exec.rs` — A2 `tach_dich`/`tra_dich` nhánh `CallBuiltin`.
- `crates/vis-interp/src/interp.rs`, `interp/stmt.rs`, `interp/goi_ham.rs` — A3 cờ + `tach_o`.
- `crates/vis-cli/tests/stdlib_it/map_insert.rs` — +1 ca fast path (alias/`k`/remove/merge).
- `docs/SPEC.md`, `CHEAT-SHEET-ViScript.md` — ghi gán lại đúng ô ⇒ upsert tại chỗ O(1).
- `agent/DECISIONS.md` — `VD-561`; `QUEUE` **897**; index **550**.

## 5. Cổng (8/8)

- `./vis-dev gate --fast`: **PASS**.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS** (`CLIPPY_EXIT=0`).
- `cargo test --workspace`: **PASS** (`TEST_EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- `./bin/vis-targets --wasm`: **PASS**.
- `./bin/vis-bench-compare --self-test`: **PASS**.
- `stdid_tests` 317; `stdlib_ty` 317; `api_dong_bang` 3/3; `stdlib_it` 342; `lang_it` 540.
- psvn `gate --fast`: **PASS** 4347/4347; smoke **48/48**.

## 6. Kiểm chứng subagent (`VD-511`)

- **Subq fastpath** `ses_da313a7ce...` (báo cáo `map-insert-fastpath.md`): chỉ đúng 3 điểm nghẽn
  A1/A2/A3, dự đoán ~20× interp / ~24–85× VM; số đo sau vá khớp (17× / 25–60×).
- **Iceman polish** `ses_da30d4355...`: xác nhận `Var(1)/Var(2)` chỉ đổi hiển thị; shape table đúng.

## 7. Việc tiếp theo

- **Sóng 164 (`plan/std-field-of`)**: P1 `field_of` gọi thẳng `doc_truong` (một nguồn) +
  test chéo frame/async; dọn `#[allow(dead_code)]` che item chết.
- **Sóng 165**: docs `VS0204`/mã ngoài sổ; `AsyncNet` embedder docs; `FsGuard::list_entries`.
