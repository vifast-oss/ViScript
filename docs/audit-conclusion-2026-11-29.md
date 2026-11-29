<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kết luận audit 2026-11-29: ba FIX THẬT và các góc đã xử lý

> **Trạng thái: TÀI LIỆU TỔNG KẾT — KHÔNG tự đóng nợ, KHÔNG thay thế quyết định của Agent 0.**
> Tệp này chỉ gom kết quả audit đã có bằng chứng (log + sha256 + HEAD merge) để A0 tiện quyết.
> Mọi thay đổi sổ nợ (`SO-NO.md`), `QUEUE.md`, `DECISIONS.md`, `SPEC*` vẫn do A0 chốt riêng
> bằng commit `[ST-00]` (VD-279/VD-396). Sóng 56 **đã chốt VD-397**: `#99` **FIX THẬT → đóng**;
> `#23`/`#57` **vẫn GIỮ MỞ chờ A0**. Sóng 57 mở (VD-398). Bản cập nhật này (`ST-368c`) chỉ bổ
> sung kết quả FIX #99 đã được A0 chốt — **không tự đóng/mở nợ nào**.

## 1. Phạm vi và nguồn sự thật

- Lane **docs-only** (`ST-367c` gốc, cập nhật ở `ST-368c`), disjoint với `ST-367a` (code `#99`) và
  `ST-367b` (gói bằng chứng `#57`): **0 dòng mã sản phẩm**, **0 test**, **0 dep**, **0 `#![allow]`**,
  **không đụng `crates/`**, không merge/push/tag.
- Thứ tự nguồn: code+test → `SPEC` → `agent/DECISIONS.md` (VD-389…VD-398) → `agent/QUEUE.md` /
  `agent/SO-NO.md` → `agent/JOURNAL/` → log & sha256 trong `/home/ps/vislogs/`. `QD` thắng thiết kế.
- Mốc hiện hành: **HEAD `45f91b5f`** (`[REVIEW] merge ST-367a fix: #99 bytecode Span mang file`)
  — mốc mã Sóng 56 mà A0 chốt VD-397; trên nhánh docs có thêm `[ST-00] 60d5d028` (VD-397 chốt
  Sóng 56 + VD-398 mở Sóng 57) và `[ST-00] 0d2cf7cc` (thêm 4 hàng `ST-368a..d` vào QUEUE — nền
  của lát docs này). Trước đó là `fa6a694d` (`[ST-00] VD-396: refine Sóng 56`).
  Thứ tự merge 4 lane: d `99156297` → c `996b2010` → b `1b70751b` → a `45f91b5f`. VD-396 tinh
  chỉnh VD-395 **trước khi Sóng 56 bắt đầu**; VD-395 vẫn giữ nguyên văn.

## 2. Bức tranh quyết định gần đây

| Sóng | Chốt | HEAD merge | Baseline test | Sổ §8 | Đóng nợ |
|---|---|---|---|---|---|
| 53 | **VD-390** | `6450bb33` (base `f48930ce`; merge d→c→b→a: `37d580f2`/`5fb525f1`/`6c4420e4`/`6450bb33`) | **3969** passed / 4 skip (3965 + 4 test mới) | 215 = **7/188**/16/3/1 | `#66` FIX THẬT |
| 54 | **VD-392** | `555ec528` (base `873a78e7`; d→c→b→a: `8f5fd16c`/`ec32c5f1`/`6812b987`/`555ec528`) | **3971** passed / 4 skip (3969 + 2 test mới) | 215 = **6/189**/16/3/1 | `#9` FIX THẬT |
| 55 | **VD-394** | `f32daa0e` (base `10a7f651`; d→c→b→a: `1edc8600`/`da4310b5`/`3eb7a954`/`f32daa0e`) | **3971** passed / 4 skip | 215 = **6/189**/16/3/1 (giữ nguyên) | **không đóng nợ** (`#23` HOLD) |
| 56 | VD-395 mở / VD-396 refine → **VD-397 chốt** | `45f91b5f` (merge cuối ST-367a; + `[ST-00] 60d5d028`) | **3973** passed / 4 skip (3971 + 2 test `#99`) | 215 = **5/190**/16/3/1 | **`#99` FIX THẬT → đóng** |
| 57 | **VD-398 mở** (`ST-368a/b/c/d`) | chưa merge | — | — | `#23`/`#57` GIỮ MỞ chờ A0 |

`ST-309` vẫn **BLOCKED**, **không tag**; VD-289 (Phát triển Kiến trúc) tiếp diễn: không soak dài,
không fuzz 8h, không lặp 3× full gate. `#23`/`#57` vẫn mở chờ A0 quyết ở Sóng 57; `#99` đã đóng
FIX THẬT ở VD-397 (xem §5).

## 3. FIX THẬT #66 — cache `ThanhVien` trong `AnalysisHost` vis-lsp (VD-390)

**Vấn đề**: completion sau `.` chạy lại toàn bộ lex/parse/lower trên toàn văn bản dù cache `KetQua`
của host đã hit (sentinel `__vis`, ST-91/VD-110). Đây là **gap hiệu năng**, không phải sai kết quả.

**Sửa**: 4 tệp, **đều nằm trong `crates/vis-lsp/`** — `analysis/thanh_vien.rs`
(`CacheThanhVien = Rc<RefCell<HashMap<(uri, text, byte), Rc<ThanhVien>>>>` +
`tu_van_ban_sua_voi_cache`), `analysis/host.rs` (host sở hữu cache; `xoa_cache()` clear trên
`didOpen`/`didChange`/`didClose`), `analysis/phan_tich.rs` (2 field `pub(crate)`),
`features/goi_y.rs` (gọi hàm cache). Interior mutability ⇒ **không đổi chữ ký public**
`tra_loi_completion`/`ds_goi_y`. 4 test mới nằm trong `#[cfg(test)] mod tests` **có sẵn** của
`host.rs` (hit/miss/close/change/isolation). **0 tệp `.rs` cấp 1 mới, 0 `#![allow]`, 0 API công
khải đổi** (R8: 39/40).

**Số đo chốt** (cùng `(uri, text, byte)`, 6 lần mỗi ca):

| Ca | Trước fix (`f48930ce`) | Sau fix trên branch | Sau fix trên cây gộp (`6450bb33`) |
|---|---|---|---|
| `DOT` median | **15,480 ms** | 0,384 ms | **0,470 ms** |
| `PLAIN` median | 0,278 ms | **0,239 ms** | 0,366 ms |
| Tỷ lệ `DOT`/`PLAIN` | **55,73×** | 1,61× | **1,28×** |

Log chốt `/home/ps/vislogs/final-main-st364a-after-66.log`: `INPUT_LINES=1211`,
`RATIO_DOT_OVER_PLAIN=1.28`, `DOT_RESULT=['hien', 'ten', 'x']`,
`PLAIN_RESULT=['panic', 'print', 'pub']`, `all_equal_result=True`, `REPRO_OK=True`,
`SERVER_EXIT=0`, `STDERR=''`. Kết quả không đổi ⇒ fix hiệu năng, **không đổi ngữ nghĩa**.

**Cổng**: `/home/ps/vislogs/final-main-st364a-fix-gate.log` = **3969 passed / 4 skipped**
(baseline mới VD-390). `vis-diff` 100k **được miễn** vì chỉ đụng `vis-lsp`, không compiler/
runtime/VM (VD-289); ca `vis-vm::diff_100k` trong gate vẫn chạy và PASS. Thiết kế + caveat đầy đủ
tại `docs/design-66-cache.md` (đã cập nhật status **ĐÃ FIX** ở `ST-365c`).

## 4. FIX THẬT #9 — `map.get_or`/`map.remove` nhận khoá `Var(1)` (VD-392)

**Vấn đề**: hardcode `Ty::Str` trong khi `contains_key` dùng `Var(1)` ⇒ khoá `int` bị chặn
`VS0412` ở cả check lẫn run/VM (interp≡VM byte-bằng, đây là **lệch kiểu**, không phải lệch parity).

**Sửa**: 7 tệp — `vis-hir/src/stdlib/registry.rs` (`MapGetOr`/`MapRemove`: `Ty::Str` → `Var(1)`),
`vis-runtime/src/stdlib/dispatch/map.rs`, `vis-runtime/src/stdlib/helper.rs` (dùng thẳng
`args[1].clone()`), `agent/API-STD.txt` (**test golden** VD-129, không phải sổ nợ), 2 tệp test đã
có (`stdlib_it/stdlib.rs`, `stdlib_ty.rs`) + journal. **0 API Rust công khai đổi**, 0 crate mới,
0 tệp `.rs` cấp 1 mới, 0 `#![allow]` mới; test trong aggregator/submodule có sẵn.

**Repro** (5 ca × check/run/vm, sha nguồn không đổi): trước fix `getor_int`/`remove_int` check
exit **1** (`not ok 1`), run/VM exit **2** (`VS0412`); sau fix **tất cả exit 0**,
`VS0412_TOTAL_HITS=0` (`/home/ps/vislogs/final-main-st365a-fix9-repro.log`, HEAD `555ec528…`,
binary sha `cd83c6c4…`). Đối chứng `str` và `baseline_int` **không hồi quy**, byte-bằng bản trước.

**Cổng**: `VIS_DIFF_N=100000 ./bin/vis-diff` **bắt buộc** (đụng `vis-hir` registry + `vis-runtime`
dispatch/helper) ⇒ `tong=100000 loi_tinh=5575 chay=94425 **lech=0** giay=58.5 toc_do=1711/s`,
7/7 test, `DIFF_EXIT=0` (`final-main-st365a-fix9-diff.log`; ca 2000 cũng `lech=0`). Gate cuối
`final-main-st365a-fix9-gate.log` = **3971 passed / 4 skipped** (3969 + 2 test mới). Lần đầu gate
flake BrokenPipe PTY (không liên quan), chạy riêng ca đó 8/8 PASS rồi gate lại xanh — **không sửa
mã để che flake**.

## 5. FIX THẬT #99 — `format::Span` mang `file_id` (VD-397)

**Vấn đề**: `format::Span` chỉ có `{start:u32, end:u32}`. VM dựng span với `file = 0`, nên CLI
`vi_tri_runtime` (ST-240/#177) phải đoán tệp theo độ dài byte; tệp chính che được byte-span của
module phụ, và hai module trùng byte-span thì điều kiện "duy nhất" cũng hỏng. Trước fix:
`covered` VM `main.vis:1:23` vs interp `util.vis:1:23`; `hai-module` VM `main.vis:4:5` vs interp
`util.vis:3:5` (ST-362a/VD-386, ST-353a/VD-368).

**Sửa**: **8 tệp sản phẩm** — `vis-bytecode/src/format.rs` thêm `pub file_id: u16`; `encode.rs`/
`decode.rs` ghi/đọc +2 byte/span (kèm `span_file()` cho test); `codegen/f.rs` gắn `file_id:
span.file`; `verify.rs` giữ nguyên kiểm bảng span 3 trường; `vis-vm/src/vm/exec.rs` dùng
`Span::new_file(s.file_id, …)`; `vis-cli/src/cli/run_cmd/ho_tro.rs` chỉ đoán tệp cho span tổng hợp
`(0,0)`; `vis-loader/src/cache.rs` đổi nhãn `PHIEN_BAN` + ghim hash khoá để cache 2-field tự vô
hiệu. **17 tệp test cơ học** (thêm `file_id: 0`), trong đó 2 test mới nằm ở aggregator có sẵn:
`bytecode_it/roundtrip.rs::span_file_id_song_sinh_qua_encode_decode` và
`cli_it/modules.rs::vm_trap_module_trung_byte_span_bao_dung_tep`. **Golden churn = 0** (không `.out`
nào đổi tên tệp chẩn đoán). "VBC1 bump" theo VD-397 ở đây là **bump nhãn cache `PHIEN_BAN`**
(đủ để cache 2-field cũ tự vô hiệu): `MAGIC`/`VERSION = 2`/`SO_THE = 55`/`API-VBC1.txt` giữ
nguyên, **không thêm opcode/tag**. **0 crate mới, 0 dep, 0 `#![allow]`,
0 API Rust công khai đổi** (chỉ thêm field công khai mới vào `Span`); R8 **39/40**
(`vis-cli/tests` cấp 1 = 8/15). Lane docs này **không đụng `crates/`**.

**Repro trên cây gộp** (`/home/ps/vislogs/final-main-st367a-fix99-repro.log`, HEAD
`45f91b5f156eac09391eb0807b6c823206d9e459`, binary sha `417f002e…`, 3 ca / 6 lệnh):

| Ca | VM | interp | kết luận |
|---|---|---|---|
| `covered` | `util.vis:1:23` | `util.vis:1:23` | VM=interp, đúng tệp (trước: `main.vis:1:23`) |
| `hai-module` | `util.vis:3:5` | `util.vis:3:5` | VM=interp, đúng tệp (trước: `main.vis:4:5`) |
| `mot-module` | `util.vis:3:5` | `util.vis:3:5` | VM=interp, đối chứng không hồi quy |

Cả 3 ca exit **101** / `VS0502` không đổi ⇒ fix đúng tệp, **không đổi ngữ nghĩa**
(`VERDICT: PASS`). Nguồn sự thật là log cây gộp `final-main-st367a-fix99-repro.log` (log branch
`st367a-repro-after-fix.log` có bảng summary stale pre-fix — theo VD-397).

**Cổng**: `./vis-dev gate --fast` = **3973 passed / 4 skipped** (= 3971 + 2 test `#99`,
`final-main-st367a-fix99-gate.log`); `VIS_DIFF_N=100000 ./bin/vis-diff` — **bắt buộc** vì đụng
bytecode/VM — `tong=100000 loi_tinh=5575 chay=94425 **lech=0**`, 64,7 s, 7/7 test
(`final-main-st367a-fix99-diff.log`; N=2000 cũng `lech=0`).

## 6. Các góc đã xử lý — kèm caveat (chưa đóng nợ)

| Nợ | Góc đã xử lý (bằng chứng) | Caveat / trạng thái |
|---|---|---|
| **#57** | Góc `VS0208` frontend chạy mỗi lần `--vm` (ST-334c/356b/360b: 1/1/1); góc cache codegen hit (ST-365b/VD-392): fast-path ST-87b đã bị xoá (khoá v1, nhánh chết), `khoa_multi` xây từ **output frontend** ⇒ luôn lex→parse→lower→tyck trước khi tra cache; `LoadState::cache_phu` là `thread_local!` **trong một tiến trình**. Strace: 2× `openat` nguồn rồi mới 1× `openat` `.vbc`, mtime cache không đổi qua 3 lần, stdout/exit như nhau. | Cache **chỉ bỏ codegen, không bỏ frontend** — đúng thiết kế hiện hành, đã ghi trong `SO-NO.md:144`. Đường "hit ⇒ skip parse/lower" cần định nghĩa lại khoá (AST/HIR-closure liên tiến trình) ⇒ A0 quyết. **VD-396 gói bằng chứng A0 tại `ST-367b`** (scaling tệp lớn 12→250 ms; VS0208 1/1/1; journal-only,
không đổi VM — đã merge ở Sóng 56). `#57` **GIỮ MỞ chờ A0**. |
| **#23** | Các góc `net.read` lossy + timeout mặc định 1 s (ST-363a), `net.read` 3 đối số / `is_open` (ST-361b) đã xử lý; vế `std.net.connect(host, port, timeout)` **HOLD tại VD-394** (ST-366a). | Repro: literal `std.net.connect` trap `VS0501` ở cả interp/VM; bytecode là `CallBuiltin("std")+Field+CallMethod`, **không sinh `StdId`** (cùng gốc phân giải `std.*` literal với `#24`), trong khi dạng đã `use std.net` thì chặn `VS0401` (arity). Registry khoá **1 chữ ký/tên** (đổi phá VD-129), `API-STD.txt`/`SPEC.md` thuộc A0, muốn hết `VS0501` phải sửa codegen + ≥6 crate + gate 3 OS ⇒ **blast radius vượt bounded**. A0 **chưa chọn** (a) hạ API thật vs (b) chốt dạng ngắn `use std.net; net.connect(addr[, ms])`. `#23` **GIỮ MỞ**. |

`#99` đã rời bảng này: **FIX THẬT, đóng ở VD-397** (xem §5) — A0 tự chốt bằng `[ST-00]`,
Builder không tự đóng. Bảng trên giữ `#57`/`#23`, vẫn **mở chờ A0**; các góc này **đã được xử lý
về mặt audit/bằng chứng**, nhưng **không làm thay đổi trạng thái nợ** trong `SO-NO.md`.

## 7. Chỉ số sổ và bất biến hiện hành

- **Sổ §8: 215 = 5 mở / 190 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (VD-397 thiết lập
  `6−1=5`, `189+1=190` — `#99` FIX THẬT đóng; VD-392 thiết lập `7−1=6`, `188+1=189`;
  VD-394 giữ nguyên). Các số 82/114, 7/188… trước đó là lịch sử (VD-142). **`#23`/`#57` vẫn mở,
  chờ A0.**
- **Baseline: 3973 passed / 4 skipped** (66 binaries, `./vis-dev gate --fast`), kế thừa 3965
  (trước Sóng 53) → 3969 (+4 test `#66`) → 3971 (+2 test `#9`) → **3973 (+2 test `#99`, VD-397)**.
- **R8**: 39/40 tệp `.rs` cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/`; `crates/vis-cli/tests`
  cấp 1 = 8/15. **Report-check**: 37 báo cáo / **572 hàng QUEUE** phủ đủ (`0d2cf7cc` thêm 4 hàng
  `ST-368a..d` so với 568 ở Sóng 56).
- Gate lát này (docs-only): `./vis-dev rules` **OK** + `python3 test/report/check_report.py --all`
  **PASS (37/572)** + `git diff --check` sạch; log `/home/ps/vislogs/st368c-*.log`.

## 8. Bảng bằng chứng (đối chiếu bằng `sha256sum` tại thời điểm audit)

| Artefact | sha256 | Đọc được gì |
|---|---|---|
| `st364a-baseline-66.log` | `f34fce38c2e792b460c33000cdbdb9ec4aab4d25c530d28d5fe21e17db14f3f3` | ratio `55,73×` trước fix `#66` |
| `final-main-st364a-after-66.log` | `daa57d22bdd1a548de462657c7577e88a14a4aed84b5dcb655903993b49d5f33` | ratio `1,28`, `REPRO_OK=True` |
| `final-main-st364a-fix-gate.log` | `2a2dfa63e1b3b645befc82d2dfe1b0c2edd7d2a23fb5f145135503a582eca89e` | 3969/3969, 4 skip |
| `st365a-repro-before-20261128T234527Z.log` | `c46b1a4958758ee679267283976b2fb8d0c5e8c760450d58e631e1f657a43f68` | `VS0412` đỏ với khoá `int` |
| `st365a-repro-after-20261128T234744Z.log` | `c7e5def9c5dac3cde5cd3a686313fca6eaf9e9257c82c259d093688d7ddb81dc` | `VS0412` hết, `str` không hồi quy |
| `final-main-st365a-fix9-repro.log` | `1e63577cdbbc094d63e2e58f69d6a0aa0911943417946437d31cb42068ea0fb6` | **`VS0412_TOTAL_HITS=0`**, 15 lệnh exit 0 |
| `final-main-st365a-fix9-diff.log` | `41f61653a034f8f7ec9c97a871812c82460d8e2dddfc1aabbc2f87a914ce709b` | **`lech=0`** ở N=100000, 7/7 test |
| `final-main-st365a-fix9-gate.log` | `c930e4c099e2185ef7321353be5ba5a3ba162f84e78e1b88678a906f65f48f86` | 3971/3971, 4 skip |
| `st353a-repro-99.log` | `e3256fa21a35d59bc854825f01090e8bc5504a2ca520b3aef1826ffd30b63d3f` | ca đỏ VM `main.vis:4:5` vs interp `util.vis:3:5` (VD-396) |
| `st362a-repro-99.log` | `1598132e6ea6d5eaa372ca2011f346774d51c8f3d91ef5a6db05645a61906f4b` | góc trap `(0,0)` tổng hợp |
| `st366b-repro-99.log` | `bc29990c07fee9ba2b4aa77e78edb8e9028ce6652da657f89768872dca6b3bcb` | góc module phụ, 4 ca/11 lệnh |
| `final-main-st366a-hold-gate.log` | `fcc024c629320befd57e65bdf1d5f4efc1828c83ef7de6919c0bda7b0651e5a2` | 3971/3971, **0 dòng mã đổi** (#23 HOLD) |
| `vistmp/.../debug/vis` (`ST-365a`, sau fix) | `cd83c6c4edce899a765bfc0149be71aace385fabfabc6674bc0ccfcc387de2d1` | binary dùng cho repro `VS0412_TOTAL_HITS=0` |
| `st367a-repro-before-fix.log` | `f0cd2943cdd9e5f316a93b2a7f21c8df3b816723e82eaa44a16a28caabb9f782` | 3 ca đỏ pre-fix: VM `main.vis:1:23`/`main.vis:4:5` vs interp `util.vis` |
| `final-main-st367a-fix99-repro.log` | `adaf986fe2a80412b9fff41bdadb688016737a7f4654e8ea5c5310f46a1c4632` | **3 ca VM=interp `util.vis`** (1:23 / 3:5 / 3:5), `VERDICT: PASS` |
| `target/debug/vis` (`ST-367a`, cây gộp `45f91b5f`) | `417f002e030bc7834518f8d5b017ef9c1a4843a8b06855f59dde667c6ff4ba9c` | binary dùng cho repro #99 trên cây gộp |
| `final-main-st367a-fix99-gate.log` | `75874b1ef7e44cc47f2a97d2747412c44e1b03a11fd06a34ed9128be7f77a1a4` | **3973/3973**, 4 skip (baseline mới) |
| `final-main-st367a-fix99-diff.log` | `bfb457fdaa4141d68edfda8b9c319cd12e67510a13cf5b7c9cc06644505a0e3c` | **`lech=0`** ở N=100000 (và N=2000), 7/7 test |

> Lưu ý: `final-main-st364a-after-66.log` có **dòng tự ghi sha nội bộ** (`24f435da…`) lấy trước
> khi append dòng đó; giá trị đối chiếu đúng là `daa57d22…` từ `sha256sum` bên ngoài — cùng mẫu
> với ghi chú trong journal `ST-365b` (tự ghi trước khi append ⇒ lệch).

## 9. Trách nhiệm và ranh giới

- Tệp này là **tổng kết có bằng chứng**, không phải quyết định: **không tự đóng nợ**, không sửa
  `SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*`, không merge/push/tag.
- **Quyết định cuối thuộc Agent 0**: **đã chốt Sóng 56 / VD-397** (FIX THẬT `#99` đóng, sổ
  `5/190`, baseline `3973`); tiếp tục chọn hướng xử lý `#23`, phê chuẩn gói bằng chứng `#57`
  của `ST-367b` ở Sóng 57 (VD-398), và cập nhật sổ bằng commit `[ST-00]` riêng.
- `ST-367a`/`ST-367b` đã xong và merge ở lane khác; bản tổng kết này **disjoint**, không đụng mã
  của hai lane đó, **không đụng `crates/`**, **0 dep**, **0 `#![allow]`**. Worktree/nhánh dọn theo
  VD-288 sau khi A0 chốt.
