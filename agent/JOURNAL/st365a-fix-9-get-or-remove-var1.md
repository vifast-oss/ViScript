<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-365a — FIX THẬT nợ `#9`: `map.get_or`/`map.remove` nhận khoá `Var(1)` (= `K`) như `map.contains_key`

- **Nhánh** `plan/st365a`, worktree `/home/ps/viswt/st365a`, HEAD
  `572bacd274615af6d16997490e4e8a104fcb901c` (`[ST-00] VD-390 … + VD-391 mở Sóng 54`). Mốc giao
  `873a78e7` (`[ST-00] QUEUE: them 4 hang ST-365a..d`) là **con trực tiếp** của HEAD
  (`git rev-list --count HEAD..873a78e7` = 1, diff **docs-only** 1 tệp `agent/QUEUE.md`). Worktree
  đứng ở cha của mốc QUEUE — đúng mẫu các lát trước. **Không** đụng repo chính, **không**
  merge/push/tag/rebase; không sửa `agent/QUEUE.md`/`SO-NO.md`/`DECISIONS.md`/`docs/**`.
- **Quyết định VD-391 §1** (A0, 2026-11-29): FIX THẬT tiếp theo nếu bounded — đổi `Ty::Str` →
  `Var(1)` như `contains_key`, kèm test + gate + diff 100k; nếu blast radius vượt dự kiến ⇒ HOLD.
  VD-333 từng chọn giữ `str`-only, nay VD-391 **phê chuẩn mở rộng** — Builder áp dụng, không tự
  đổi SPEC ngôn ngữ (`SPEC.md` chỉ liệt kê tên hàm, **không** khoá chữ ký ⇒ không cần sửa SPEC).
- **Blast radius ĐÁNH GIÁ TRƯỚC KHI SỬA**: **bounded** — đúng 6 tệp: registry 2 dòng,
  `dispatch/map.rs` + `helper.rs` (cùng lane runtime), 1 test golden (`agent/API-STD.txt`,
  **bắt buộc** để test `api_std_khop_code` / VD-129 khớp; VD-391 nêu đích danh 2 mục đổi),
  2 tệp test đã có (`stdlib_ty.rs`, `stdlib_it/stdlib.rs`). **0 dòng tyck sản phẩm**, 0 crate mới,
  **0 Rust API công khai đổi** (chỉ đổi giá trị dữ liệu trong bảng chữ ký + thân hàm `pub(crate)`).
  Không đụng SPEC/SO-NO/QUEUE/DECISIONS. ⇒ **KHÔNG HOLD**.
- **R8**: **0 tệp `.rs` cấp 1 mới** — test mới đặt trong submodule `tests/stdlib_it/stdlib.rs`
  (aggregator `stdlib_it.rs` đã khai `#[path]`) và `#[cfg(test)] mod tests` **có sẵn** của
  `chung` trong `helper.rs`. **0 `#![allow]`** mới. Gate xác nhận luật R1..R10/DAG/self-test OK.
- **Môi trường**: `rustc`/`cargo` **1.100.0** (`/home/ps/.cargo/bin`, `RUSTUP_TOOLCHAIN=1.100.0`;
  `/usr/bin/cargo` 1.93.1 ⇒ không dùng), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `CARGO_TARGET_DIR=/home/ps/vistmp/st365a-target`, `TMPDIR=/home/ps/vistmp/st365a-tmp` (đĩa,
  không tmpfs). Đĩa đầu **7,4 G**; dọn 2 target dir stale của ST-364a (`st364a-target`,
  `final-main-st364a-fix-gate-target`, ~4 G) ⇒ **12 G**; cuối **7,8 G** (> ngưỡng dừng 5 G ⇒
  **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`, không tag.

## 1. Repro TRƯỚC fix — `VS0412` tái lập (`/home/ps/vislogs/st365a-repro-before-20261128T234527Z.log`)

Binary dựng trong worktree `cargo build --offline --jobs 2 -p vis-cli --bin vis`, `BUILD_EXIT=0`
(23,60 s), sha `88b496cb…fe931f`, `vis 0.6.0`. Driver `/home/ps/vislogs/st365a-repro-driver.sh`,
5 nguồn `.vis` tại `/home/ps/vistmp/st365a/repro/` (sha trong log). Mọi ca chạy **không ssh**,
check/run/`run --vm --no-cache`.

| Ca | check | run (interp) | run --vm | Đọc |
|---|---|---|---|---|
| `baseline_int` — `{1: a, 2: b}`, `contains_key(m,2)`, `m[2]` | 0 | 0 — `{1: a, 2: b}` / `true` / `b` | 0 — y hệt | đường generic `Var(1)` chạy được |
| `getor_int` — `map.get_or(m, 2, "z")` | **1** `not ok 1` | **2** `VS0412 5:11 … cần \`str\`, được \`int\`` | **2** y hệt | **gap lệch kiểu** |
| `remove_int` — `map.remove(m, 2)` | **1** `not ok 1` | **2** `VS0412 5:11 …` | **2** y hệt | **gap lệch kiểu** |
| `getor_str` / `remove_str` (đối chứng) | 0 | 0 — `2` / `{"b": 2}`+`[a, b]` | 0 — y hệt | đường `str` cũ nguyên vẹn |

Interp≡VM **byte-bằng** cả 5 ca (cùng chặn ở tyck); đây là lệch kiểu, **không** phải lệch parity.

## 2. Sửa — đúng 3 chỗ sản phẩm + test/golden

- `crates/vis-hir/src/stdlib/registry.rs:157-158`: đối số khoá của `MapGetOr`/`MapRemove`
  `Ty::Str` → **`Ty::Var(1)`**, khớp `MapContainsKey`.
- `crates/vis-runtime/src/stdlib/dispatch/map.rs:29-40`: `MapGetOr` bỏ `chuoi()` +
  `Value::Str(...)`, dùng thẳng `args[1].clone()` làm khoá cho `VisMap::get`.
- `crates/vis-runtime/src/stdlib/helper.rs:363-367`: `map_remove` bỏ `Value::Str(chuoi(...)?)`,
  dùng thẳng `args[1].clone()` cho `VisMap::remove` (giữ CoW/Q3/chỉ mục băm).
- Test/golden: `agent/API-STD.txt` 2 dòng `str` → `K`; `stdlib_ty.rs` 2 kỳ vọng → `k`;
  test mới `map_get_or_remove_khoa_int_khong_con_vs0412` (interp+VM byte-bằng, check sạch,
  0 `VS0412`, đối chứng `str`) và `remove_khoa_int_va_giu_thu_tu` (xoá đúng entry, giữ Q3).

## 3. Repro SAU fix — hết `VS0412` (`/home/ps/vislogs/st365a-repro-after-20261128T234744Z.log`)

Rebuild binary sha `f5cf3fa5…568c5d9`. Cùng driver/nguồn (sha nguồn **không đổi**):

| Ca | check | run | run --vm | Đọc |
|---|---|---|---|---|
| `getor_int` | **0** `ok 1` | **0** `b` | **0** `b` | **hết `VS0412`** |
| `remove_int` | **0** `ok 1` | **0** `{1: a}` | **0** `{1: a}` | **hết `VS0412`**, thứ tự giữ nguyên |
| `baseline_int` / `getor_str` / `remove_str` | 0 | 0 | 0 | **không hồi quy**, byte-bằng bản trước |

## 4. Cổng

| Kiểm | Kết quả | Log / sha256 |
|---|---|---|
| `./vis-dev gate --fast` (lần đầu) | **FAIL ở `fmt`** — 2 assert mới quá dài; đã `cargo fmt --all`, chỉ đổi đúng 6 tệp của lát | `/home/ps/vislogs/st365a-gate-fast.log` · `31ee50ec…06e9b47` |
| `./vis-dev gate --fast` (cuối) | **PASS, `GATE_EXIT=0`** — fmt/clippy/R1..R10/DAG/self-test/build/doc-examples OK, report-check **37 báo cáo / 556 hàng QUEUE**; L0 nextest **3971 passed / 4 skipped** = baseline **3969 + 2 test mới**; doc-tests 2+1+2 OK | `/home/ps/vislogs/st365a-gate-fast-final.log` · `882a9cd8…69945b6f6a` |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | **`lech=0`**, `DIFF_EXIT=0` — `tong=100000 loi_tinh=5575 chay=94425 lech=0 giay=59.7 toc_do=1675/s`, 7/7 test | `/home/ps/vislogs/st365a-diff-100k.log` · `2011edda…f524be3` |

`vis-diff` **bắt buộc** vì đụng `vis-hir` registry + `vis-runtime` dispatch/helper (runtime lõi
dùng chung shell).

## 5. Bất biến & bàn giao

- **0** tệp `docs/**`, `agent/SO-NO.md`, `agent/QUEUE.md`, `agent/DECISIONS.md` bị đổi; journal này
  là tệp `agent/JOURNAL/` duy nhất được thêm. `agent/API-STD.txt` là **test golden** của
  `api_dong_bang.rs` (VD-129), không phải sổ nợ/docs — đổi 2 dòng để khớp chữ ký VD-391.
- Nợ `#9` phần map đã có fix thật; trạng thái sổ vẫn do A0 chốt riêng `[ST-00]` (Builder không
  sửa sổ). Các góc khác của `#9` (`sort_by` — ST-335a; thứ tự khoá — đúng SPEC §4.9) không mở lại.
- **Không** merge/push/tag; repo chính `/home/ps/ViScript` nguyên vẹn. Disk cuối **7,8 G**.
- Commit: `[ST-365a] fix: #9 get_or/remove Var(1)`.

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st365a-build.log` | `9f87b96a13cec67fbeac84995763b502b7096026ad91ffcccc485cfd1732efe3` |
| `/home/ps/vistmp/st365a-target/debug/vis` (trước) | `88b496cb8a2a4e4a8dc25c092f2a110d0ee13c92034c5c688997c27224fe931f` |
| `/home/ps/vistmp/st365a-target/debug/vis` (sau) | `f5cf3fa52b65c0a81822c455bf37b726100fb2b7e67ae80065ef47383568c5d9` |
| `/home/ps/vislogs/st365a-repro-driver.sh` | `0d751b56c4daf43843a0f06e3263652b319c80d8571ab05a5c448daa72cf8b76` |
| `/home/ps/vislogs/st365a-repro-before-20261128T234527Z.log` | `c46b1a4958758ee679267283976b2fb8d0c5e8c760450d58e631e1f657a43f68` |
| `/home/ps/vislogs/st365a-repro-after-20261128T234744Z.log` | `c7e5def9c5dac3cde5cd3a686313fca6eaf9e9257c82c259d093688d7ddb81dc` |
| `/home/ps/vislogs/st365a-gate-fast-final.log` | `882a9cd8fb19c776c057e57650dede4503c9368947d6441c6149ee69945b6f6a` |
| `/home/ps/vislogs/st365a-diff-100k.log` | `2011edda17b19ad0f67b5d5b9a403efdf6d1b3c118d4815c8866050fbf524be3` |
