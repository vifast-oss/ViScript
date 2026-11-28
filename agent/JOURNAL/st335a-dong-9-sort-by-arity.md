<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-335a — đóng một phần `#9`: `sort_by` lambda 2 đối số ⇒ VM trap `VS0501 arity` byte-bằng interp (VD-331)

- **Nhánh** `plan/st335a`, worktree `/home/ps/viswt/st335a`, HEAD nền `b43a02e5` (`main` 0bfce0c3
  chỉ hơn 1 commit `[ST-00] QUEUE` — không phải tổ tiên của HEAD worktree). **Không** đụng repo chính,
  **không** merge/push, **không** sửa SPEC / `SO-NO.md` / `DECISIONS.md` / `QUEUE.md` (VD-279).
- **Lane tối thiểu**: **1 hàm sản phẩm** (`Host for Vm::call`, tầng gọi closure callback HOF) +
  **1 ca test** nằm trong aggregator có sẵn. **0 thay đổi SPEC, 0 đổi chữ ký công khai, 0 opcode/
  bytecode/cache (không bump `PHIEN_BAN`)**. R8 giữ **39/40** (không `.rs` cấp 1 mới).
- **Môi trường**: rustc/cargo **1.100.0** (`PATH=$HOME/.cargo/bin:$PATH`, `RUSTUP_TOOLCHAIN=1.100.0`),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/tmp-st335a` (đĩa).
  Đĩa đầu **20 G** → cuối **15 G** (> ngưỡng dừng 5 G).

## 1. Repro TRƯỚC (`/home/ps/vislogs/st335a-repro-before.log`)

Binary dựng **trong worktree** (`cargo build -p vis-cli --bin vis`, `BUILD_EXIT=0`), sha256
`87e0d11d78f1d1c2e26d54813521c7399ab4bef843226f0f970dd7538037ef77` (trùng binary baseline ST-333/334).
Script `/home/ps/vislogs/tmp-st335a/repro/repro.sh`, nguồn `.vis` cùng thư mục (sha nguồn ghi trong log).

| Ca | Engine | Exit | stderr |
|---|---|---|---|
| `list.sort_by([3,1,2], (a,b) => a-b)` | interp `vis run` | **101** | `a_comparator2.vis:4:11: error VS0501: hàm \`<fn>\` cần 2 đối số, được 1` |
| | VM `vis run --vm --no-cache` | **101** | `a_comparator2.vis:4:45: error VS0501: \`Sub\` chưa hỗ trợ cho \`3\` và \`()\` ở VS0` — **khác byte + khác span** |
| `fn(a,b): a-b` | interp / VM | **101 / 101** | y hệt (hai dòng trên) |
| control `x => x` (1 đối số, ST-56) | interp / VM | **0 / 0** | cùng `[1, 2, 3]\n` — byte-bằng |

`vis check` xanh (exit 0) ở cả 2 ca 2-đối số — tyck cố tình bỏ arity (`Ty::FnKhoa`, VD-94/VD-99).
**Lệch interp↔VM thật** được tái lập.

## 2. Nguyên nhân + vá (đọc mã, đã sửa)

- `vis-runtime/src/builtin/mod.rs::sap_xep_theo_khoa:76` gọi `host.call(f, vec![x.clone()], span)`
  — **luôn 1 đối số** (đây là hàm **khoá** 1-đối số, không phải comparator 2-đối số).
- Interp: `Host for Interp::call` → `call_value` → `call_closure` → `call_closure_trong` kiểm
  `pos.len() != c.params.len()` ⇒ trap `VS0501` (`loi_arity`, `hàm \`<fn>\` cần …`) tại span lời gọi.
- VM: `Host for Vm::call` (`crates/vis-vm/src/vm/host.rs:183`) → `goi_ham_bytecode` **không kiểm arity**,
  khởi tạo `locals = vec![Unit; nlocals]` rồi đổ đối số vào đầu ⇒ lambda thiếu `b` thấy `()`, trap ở
  `Sub` trong thân (span thân lambda).
- **Vá**: trong `Host for Vm::call`, nhánh `Value::Vm(v)` — trước `goi_ham_bytecode`, tra `fc =
  m.funcs[v.idx]`, nếu `args.len() != fc.nparams` ⇒ `Abort::Trap(Trap::new(RT, "hàm `<ten>` cần {need}
  đối số, được {got}", span))`. Tên `<closure>`/rỗng (lambda) → `<fn>` để **byte-bằng** interp;
  hàm tên giữ nguyên tên. Dùng **cùng `span` lời gọi** do `sap_xep_theo_khoa` chuyển vào ⇒ cùng
  `4:11`. Không đụng `goi_than`, `Instr::Call`, `CallValue`/`push_vm_frame`, không đổi SPEC hay
  kiểu `Ty::FnKhoa`: đây là **sửa parity lỗi runtime**, **không** mở rộng ngôn ngữ.
- Hành vi 1-đối số (khoá `int`/`str`, shell `sort_by`) không đổi vì `args.len() == nparams`.

## 3. Test (R8 **39/40**, không `.rs` cấp 1 mới)

- `crates/vis-cli/tests/stdlib_it/sort_by_str.rs` (đã khai `#[path]` trong `stdlib_it.rs`): thêm
  1 `#[test] fn lambda_hai_doi_so_trap_arity_cung_byte` — dùng helper `hai_duong` sẵn (chạy cùng
  tệp trên 2 engine và assert **exit + stdout + stderr byte-bằng**), 2 biến thể `(a,b)=>…` và
  `fn(a,b):…`; khoá thêm exit **101**, `VS0501`, và nội dung `hàm \`<fn>\` cần 2 đối số, được 1`.
- Ca dương cũ `khoa_int_cu_khong_doi` / `khoa_str_chay_hai_duong_cung_byte` và shell `sort_by`
  (`lang_it/sap_xep.rs::int_tang_dan`) vẫn xanh ⇒ chứng minh lambda 1 đối số không đổi.

## 4. Cổng (log `/home/ps/vislogs/st335a-*.log`)

| Kiểm | Kết quả | sha256 log |
|---|---|---|
| Build binary repro trước (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, sha binary `87e0d11d…` | `bab6d2fd78fd48f0b3632335093ec41f3a06689dcf8a77cfdd4746ac3322f03d` |
| Repro trước (9 lượt × 3 ca, stdout/stderr/exit + sha binary + sha nguồn) | gap tái lập, interp≠VM | `88d6ca2a09fbe4d8b1d6f615a0d5b7bf2b309fb0d3ad2868d137f3db8a1c096f` |
| Build binary sau | `BUILD_EXIT=0`, sha binary `decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e` | `2e3aa2c2cd8f7dbebc3a06a88cca5ee66496d93bb39225b460239320fbffae4f` |
| Repro sau | interp≡VM byte-bằng (`4:11`, cùng `VS0501 arity`); control 1-đối số không đổi | `4d1a445232005698444a4e04a65bd9332c2126bedbaed9307c6efe6022ec7bae` |
| `./vis-dev gate --fast` | **PASS exit 0** — fmt/clippy/R1..R10/DAG/self-test/build/doc-examples OK; self-test case âm OK (**R8 39/40**, 2 case âm “bị bắt”); nextest **3956 passed / 4 skipped** (trước 3955, +1 ca mới); doc-tests OK | `86eb87366c16ed0b108152cd9e8c2f120b5487098a0122b5c9fe3cde2b94f2f4` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **`lech=0`** — `tong=100000`, `chay=94425`, 70,2 s, seed `3523158054` (bắt buộc vì đụng VM) | `d6040de8241d242ad78fc027f6fe9fbf21774f21319df67d4d7cfda6b0fb4fd0` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **OK exit 0**, 0 warning | `f1d0e587f4eaf9c5f6803d3e9210c0e1b536942252f03191c763f7b78b97cc4a` |

Script repro `/home/ps/vislogs/tmp-st335a/repro/repro.sh` sha256
`9f82b333a54dc992ac9cda86079057b136b00670b0a9253e432f2f9371bdaf94`; nguồn `a_comparator2.vis` sha256
`049a85a6f6c4ebf1789cfb37052d21b7bb8c0c306ccf5caa6a84b60f8003239c`. Binary sau gate sha256
`02d1feec165b85c4ab49c98bae9469b00fdcecfdf0b6efd90576d81e169f14d7` = binary lúc repro sau (cùng nguồn).

## 5. Phạm vi còn lại (KHÔNG tự đụng)

- Đây **chỉ là phần `sort_by` lambda 2-đối số của `#9`**. Hai tiểu mục khác của `#9` (map khoá
  không-`str` `get_or`/`remove`, thứ tự khoá) **giữ nguyên**, chờ A0 (`ST-334b` journal). Không tự
  đóng/mở số nợ, không sửa `agent/SO-NO.md`, không merge/push, không tag (VD-279/VD-288).
- Nhờ lane này, phần `sort_by` đã có parity interp↔VM; A0 vẫn quyết có giữ `FnKhoa` 1-đối số
  (hết hạn) hay định nghĩa comparator 2-đối số thật trong SPEC — việc đó **không** nằm ở đây.
