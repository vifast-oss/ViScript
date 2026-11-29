# ST-379b — VM `CallBuiltin` pre-resolved dispatch (VD-419 §3 / VD-421)

- Ngày: 2026-11-29 · Builder Agent 2 · worktree `/home/ps/viswt/st379b`, nhánh `plan/st379b`
- Nền: `main` `ea850c59dc422aeb00c9b8ecf419452df93b9cea` — KHÔNG đụng repo chính, KHÔNG merge/push/tag
- Mục tiêu: ánh xạ `StdId` + internal tag thành `Vec<ResolvedBuiltin>` **1 lần tại `Vm::new`**, bỏ so chuỗi/cấp phát `String` lặp tại đường `exec.rs` `Instr::CallBuiltin`; **0 đổi VBC1/API-STD**.

## 1. Repro / Baseline (trước sửa)

**Phân tích tĩnh điểm nóng** — mỗi `CallBuiltin` cũ:

1. `vm.ten(i, span)?` → `to_string()` cấp phát `String` từ const pool (`vm.rs:458`).
2. So chuỗi tại `exec.rs`: `BI_MATCH_NO_ARM`, `BI_MAU_LIST_GE`, `BI_MAU_LIST_TAIL`.
3. `builtin::call(vm, &ten, …)` (`builtin/goi.rs:39`): so `name` với `$json:to/from`, `strip_prefix("$value:")`, 4 tên `select_*`, `strip_prefix('$')` + chuỗi `kieu`, `strip_prefix("exec.")`, `starts_with("std.")`, rồi `match name` ~30 nhánh.
4. Với `std.*`: `stdlib::call` làm `kiem(name, …)` → `sig_of(name)` quét `FUNCS` (167), rồi `StdId::from_name(name)` quét `ALL` (167) — **hai lần quét chuỗi mỗi lượt gọi**.

**Bench A** (`bin/vis-bench --runs 5 --json`, binary release A sha `1d9e9288…`):
`st379b-bench-before.log` sha256 `9c3e689a…`, JSON `…json` sha256 `49584457…`.
A lần đầu: vm median opt-bench 360 / trim-matches 177 / mapbench 335 / listbench 112 / writebench 16 ms — **bị nhiễu tải máy** (cùng lúc các luồng Sóng 68 khác chạy gate/diff, min 225 ms so median 360 ms ở opt-bench). Không dùng số này để kết luận A/B.

## 2. Blast radius — BIỀN HẸP, tiến hành sửa

| Tiêu chí HOLD | Kết quả |
|---|---|
| Đổi VBC1 / VERSION / opcode / định dạng bytecode | **Không** — chỉ đọc const pool có sẵn |
| Đổi API-STD (`FUNCS`/`StdId` 167, chữ ký, tên hàm) | **Không** — hàm mới `call_std_checked` là cổng vào **bổ sung**, không sửa `call`/`call_by_id`, không thêm hàm `std.*` |
| > 6 tệp | **Không** — đúng 5 tệp mã + 1 journal |
| `#![allow]` | **Không dùng** |

## 3. Sửa

- `crates/vis-vm/src/vm.rs`: `enum ResolvedBuiltin<'a> { Other(&'a str), Std(StdId), MatchNoArm, MauListGe, MauListTail }`; trường `resolved_builtins: Vec<…>` dựng trong `Vm::new` theo **chỉ số hằng**, dùng cùng phép đọc tên với `ten_str` (`kind == 5` bỏ nháy); `resolved_builtin(i, span)` trả `Copy` và vẫn trap `BadIdx` cho chỉ số lạ.
- `crates/vis-vm/src/vm/exec.rs`: `vm.ten(i, span)?` → `vm.resolved_builtin(i, span)?`; `match` enum thay 3 lần so chuỗi; giữ nguyên trật tự kiểm chỉ số → pop args → xử lý tag → gọi builtin.
- `crates/vis-vm/src/vm_frame.rs`: `call_builtin_frame` nhận `ResolvedBuiltin`; `Std` → `stdlib::call_std_checked`, `Other` → `builtin::call` cũ (giữ nguyên thông điệp lỗi/span), 3 tag có fallback không panic. Đường `Abort::Pending` khôi phục args + `pc` giữ nguyên.
- `crates/vis-runtime/src/stdlib.rs`: `pub fn call_std_checked` — `kiem(id.as_str(), …)?` rồi `call_by_id`; **`id.as_str()` đúng tên mà `call` truyền sau `trim_start_matches("std.")`** ⇒ thông điệp lỗi không đổi, không còn 2 lần quét chuỗi. Đặt sau `call_by_id` để test quét nguồn `stdid_tests` không nhầm hàm.
- Test mới trong aggregator có sẵn `crates/vis-vm/tests/vm_it/stdlib_diff.rs`: `goi_builtin_da_resolve_khop_interp_vm` — 4 chương trình phủ `Std`, `Other`, `MatchNoArm`, `MauListGe`/`MauListTail`, so byte-by-byte interp↔VM. **0 tệp `.rs` cấp 1 mới** (R8).

## 4. Nghiệm thu

- `./vis-dev gate --fast`: **PASS** — `Summary 3974 tests run: 3974 passed, 4 skipped` (= baseline 3973 + 1 test mới); fmt OK, clippy OK, R1..R9 OK, build + doc-examples OK. Log `/home/ps/vislogs/st379b-gate-fast.log` sha256 `22cf9f64…`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **`lech=0`** — `DIFF tong=100000 loi_tinh=5575 chay=94425 lech=0 giay=60.6 toc_do=1650/s seed=3523158054`. Log `/home/ps/vislogs/st379b-vis-diff-100k.log` sha256 `feabd637…`.
- Toolchain pinned `1.100.0` (`/home/ps/.cargo/bin/cargo`), đúng `Cargo.toml` `rust-version`.

## 5. Bench A/B — trung thực

**Official `bin/vis-bench` (đo lại A ngay trước/sau B, cùng điều kiện, 5 lần):** A sha `1d9e9288…`, B sha `c31e7ba3…`.

| program | A med (ms) | B med (ms) | Δ (ms) |
|---|---:|---:|---:|
| opt-bench | 44 | 38 | −6 |
| trim-matches | 27 | 26 | −1 |
| mapbench | 42 | 47 | +5 |
| listbench | 16 | 19 | +3 |
| writebench | 3 | 3 | 0 |

→ **Không có cải thiện rõ ràng trên 5 mẫu chính thức**; kết quả lẫn nhiễu (máy đang chạy song song các luồng khác). Không khẳng định tăng tốc ở đây. Log `st379b-bench-A-recheck.json` sha `704171f3…`, `st379b-bench-after.log` sha `e1af6ac0…`.

**Micro A/B đan xen (7 mẫu/binary, 200.000 lượt builtin, `--no-cache --vm`):** log `st379b-micro-ab-fair.log` sha `473056f1…`.

| ca | A med (ms) | B med (ms) | Δ | so lượt gọi |
|---|---:|---:|---:|---|
| `std.str.upper` lặp 200k | 74 | 64 | **−13,5 %** | `Std`: bỏ `String` + 2 lần quét 167 tên |
| `str(42)` lặp 200k | 49 | 46 | **−6,1 %** | `Other`: bỏ 1 cấp phát `String`/lượt |

→ Cải thiện **có đo được đúng tại điểm nóng mà task nhắm** (đường `CallBuiltin`); các bench tổng hợp không phản ánh vì hầu hết là `CallMethod`/vòng lặp không gọi builtin.

## 6. Phạm vi / bàn giao

- Đổi đúng 5 tệp mã + journal này. KHÔNG đụng `docs/`, `SO-NO.md`, `QUEUE.md`, `STATE.md`, `ROADMAP.md`. KHÔNG tự đóng nợ, KHÔNG tag, KHÔNG merge/push.
- Đĩa: bắt đầu 8,0 G → thấp nhất 6,4 G lúc build release → **9,3 G** hiện tại (cao nhất ngưỡng dừng 5 G; không lúc nào dưới 5 G).
- Ai tiếp theo: A0 chốt riêng `[ST-00]`; `ST-309` vẫn BLOCKED.
