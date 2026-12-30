<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-125 — Nhãn vòng lặp `ten:` với `break`/`continue` (`v0.91.0`)

- **Trạng thái:** chấp nhận (`VD-1209`, 2026-12-30, Agent 0/2 theo `VD-1056`; `ST-1709`)
- **Liên quan:** `crates/vis-syntax/src/parse/lenh.rs`, `crates/vis-hir/src/hir/stmt.rs`, `crates/vis-types/src/{lower/stmt.rs,tyck/*}`, `crates/vis-bytecode/src/{codegen/cau.rs,util.rs}`, `crates/vis-interp/src/{frame/*,interp/*}`, `crates/vis-vm/src/vm/{frame.rs,vm.rs,exec.rs}`, `crates/vis-cli/tests/lang_it/st1709_nhan_vong.rs`

## 1. Bối cảnh

ViScript chỉ có `break`/`continue` thoát vòng trong cùng, vòng lặp lồng sâu phải dùng cờ boolean/`match`, dễ rối và sai `defer`. Nhãn vòng lặp là tính năng ngôn ngữ lớn còn non-goal nhiều bản.

## 2. Quyết định

- Cú pháp: `ten: for ...`, `ten: while ...`, `ten: loop:` (nhãn định danh trước `:`), `break ten`/`continue ten`.
- Tyck: `loop_labels` ngăn xếp nhãn trong từng hàm; nhãn phải đang mở trong cùng hàm (nhãn lạ/ngoài hàm ⇒ lỗi tĩnh `VS0412`/tương đương); reset ngăn xếp ở biên hàm/lambda/phương thức.
- HIR thêm `label: Option<String>` cho `For`/`While`/`Loop`/`Break`/`Continue`; bytecode `Vong.label` + codegen chọn vòng theo nhãn; `util` xử lý nhãn.
- Interpreter: `Ctrl::BreakLabel/ContinueLabel`, `tach_ctrl`/`ctrl_abort` mang nhãn, tìm vòng theo nhãn, `finish_continue` truncate `loops` đúng vòng bị `continue`, chạy `defer`/`scope` LIFO như `break` thường.
- VM: `loop_ends` đổi thành `HashMap<usize, (usize, bool)>` (`end_pc → (iter_len, la_vong)`); `IterInit` đăng ký cả `IterPC` (cờ `true`) để `continue <nhãn>` cắt iterator vòng trong trước khi nhảy; `dat_pc` dọn phantom frame/iterator.
- Tương thích ngược: mã cũ không dùng nhãn không đổi; `break`/`continue` không nhãn giữ nguyên.

## 3. Hệ quả

- Không tăng `API-STD` (tính năng ngôn ngữ, không phải hàm std); HIR/bytecode đổi nhưng `VBC1 VERSION = 2`, ABI v3, lock v4 giữ; cache nhãn `0.91.0+v091-...` vô hiệu cache cũ.
- Test `st1709_nhan_vong_break_continue_parity` (for/while/loop lồng, `break`/`continue` nhãn, `defer` trong vòng bị thoát, parity interp ≡ VM) + `st1709_nhan_khong_ton_tai_bao_loi_tinh` (nhãn lạ bị chặn tĩnh).
