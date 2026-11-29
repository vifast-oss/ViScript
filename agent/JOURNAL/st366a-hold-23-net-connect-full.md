<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-366a — FIX có điều kiện `#23`: `std.net.connect(host, port, timeout)` ⇒ **DỪNG HOLD** (blast radius vượt phạm vi bounded), `#23` GIỮ MỞ chờ A0

- **Nhánh** `plan/st366a`, worktree `/home/ps/viswt/st366a`, HEAD
  `24c28ece76b0a8c227c840c62b46a5679ec75de1` (`[ST-00] VD-392: chot Song 54 … + VD-393 mo Song
  55`). Nền giao `main` `10a7f651` là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1
  commit `[ST-00] QUEUE: them 4 hang ST-366a..d (VD-393)`, `git log main..HEAD` rỗng,
  `git merge-base main HEAD` = HEAD) ⇒ cùng mẫu ST-357b/361b/363a/365b: **0 dòng mã sản phẩm** trên
  nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal này + driver/log **ngoài repo** (R7). **0 dòng mã sản phẩm đổi**, **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40**: `find crates/*/tests vis-host-linux/tests -maxdepth 1
  -name '*.rs'` = **39**; `crates/vis-cli/tests` cấp 1 = **8/15**). **0 crate mới**, **0 `#![allow]`**.
  **Không** sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); `#23` giữ nguyên `mở`.
- **Môi trường**: binary repro dựng **tại worktree này** bằng `~/.cargo/bin/cargo` **1.100.0**
  (`CARGO_PROFILE_DEV_DEBUG=0`), sha256 `f5cf3fa5…` (xem phụ lục). Log repro
  `/home/ps/vislogs/st366a-repro-before-20261129T001552Z.log`. Gate chạy với
  `TMPDIR=/home/ps/vislogs/st366a-tmp`, `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `RUSTUP_TOOLCHAIN=1.100.0`. Đĩa đầu repro **8,0 G** → sau build **5,4 G** → (agents khác dọn)
  trước gate **9,5 G** → cuối gate **6,5 G** (> ngưỡng dừng **5 G** ⇒ **không** HOLD vì disk).
  `ST-309` vẫn `BLOCKED`, không tag.

## 1. Repro TRƯỚC (bắt buộc, đã làm)

Log `/home/ps/vislogs/st366a-repro-before-20261129T001552Z.log` (3,4 KB ≤ 50 KB R7, sha phụ lục).
Cùng binary, 9 ca, `check`/`run`(interp)/`run --vm`:

| Ca | Lệnh | Exit | Kết quả |
|---|---|---|---|
| `std.net.connect("127.0.0.1",1,1000)` | `check` | **0** | `ok 1` — checker **chấp nhận** (không `VS0401`) |
| cùng ca | `run` (interp) | **101** | `VS0501: tên \`std\` chưa hỗ trợ ở VS0` (3:11) |
| cùng ca | `run --vm` | **101** | `VS0501: tên \`std\` chưa hỗ trợ ở VS0` (3:11) |
| `net.connect("127.0.0.1",1,1000)` (bỏ `std.`) | `check` | **1** | `VS0401: \`net.connect\` cần 1 đối số, được 3` |
| cùng ca | `run` / `run --vm` | **2 / 2** | cùng `VS0401` |
| `net.connect("127.0.0.1:1")` (1 đối số) | `check`/`run` | **0 / 0** | đối chứng xanh (`Err` dữ liệu, không trap) |
| `net.connect_timeout("127.0.0.1:1",1000)` | `run` | **0** | đối chứng xanh |

Khớp **byte-bằng** với bằng chứng giao `/home/ps/vislogs/st357b-repro-23.log` (`CASE connect_full
interp` / `connect_full VM`: EXIT=101, `VS0501`). Repro xác nhận lỗi, đồng thời phân tách **hai
triệu chứng**: dạng **literal `std.net.connect`** trap `VS0501` (phân giải tên), còn dạng **đã `use`
+ `net.connect` 3 đối số** bị chặn `VS0401` (arity) — **không phải cùng một đường mã**.

## 2. Root cause — bằng chứng bytecode (vì sao "thêm chữ ký" KHÔNG đủ)

`vis run --vm --dump-bytecode` ca literal cho thấy **không có `StdId` nào được sinh**:

```
const[0]="std"  const[1]="net"  const[5]="connect"
0000 CallBuiltin(0, 0)   ; gọi tên `std`
0001 Field(1)           ; .net
0005 CallMethod(5, 3)   ; .connect(3 đối số)
```

⇒ interp/VM thực thi `std` như một **builtin tên tự do** và rơi vào nhánh dự phòng
`crates/vis-runtime/src/builtin/goi.rs:507`:
`other => Err(trap(RT, format!("tên \`{other}\` chưa hỗ trợ ở VS0"), span))`.
Đây **cùng cơ chế** với ghi chú `std.http.get` literal ở `#24` (`agent/SO-NO.md:111`: *"literal
`std.http.get` vẫn `VS0501` — nợ riêng nếu cần"*) — **nợ phân giải tên `std.*` literal**, khác với
nợ arity/chữ ký.

Đường **đã `use std.net`** thì khác: `crates/vis-types/src/lower/expr/goi.rs:229-267`
(`std_call_named`) hạ `net.connect(...)` thành `HExpr::Var { name: "std.net.connect" }`; tyck
`crates/vis-types/src/tyck/expr/builtin.rs:18-45` (`kiem_std`) bóc `std.` rồi so chữ ký (⇒ `VS0401`
3 đối số); runtime `crates/vis-runtime/src/lit.rs:64-68` và
`crates/vis-interp/src/frame/expr.rs:778` bóc `std.` → `StdId::from_name` ⇒ gọi được. **Chỉ đường
này mới dùng registry/dispatch.** Sửa registry/dispatch **không** sửa được ca literal trong repro.

## 3. Blast radius — cả 3 trigger HOLD của lệnh giao đều bật

1. **Đụng `SPEC.md` / API đóng băng (Agent 0)**: `docs/SPEC.md:831` liệt kê `std.net` gồm `connect`;
   `agent/API-STD.txt:79` khóa `net.connect	(str) -> Result[str, Error]` (tệp *"thuộc Agent 0 sau
   lần tạo đầu"*, chỉ thêm khi có VD nêu đích danh — VD-222/VD-129: KHÔNG xoá/đổi nghĩa/tái dùng).
   Thêm chữ ký 3 đối số hoặc đổi chữ ký `connect` **bắt buộc** sửa `SPEC.md` (chỉ Agent 0) + VD mới.
2. **API công khai nhiều chỗ**: `StdId`(`registry.rs`) + `FUNCS` + `call_by_id` (`stdlib.rs:99-177`,
   match vét cạn) + `dispatch/fsnet.rs` + `fs_net/dispatch.rs:151` + `vis-host-native/src/net`
   (phải tách `host`/`port` thay vì parse `"host:port"`) + tyck `vis-types` + lowering + codegen
   `vis-bytecode` + interp + VM — **≥ 6 crate**, vượt xa `API-STD` + registry + dispatch + 1 test.
3. **Vượt phạm vi bounded**: để ca literal hết `VS0501` phải sửa **codegen/lowering** nhận diện chuỗi
   `std.<module>.<fn>` và emit `CallStd(StdId, …)` thay vì `CallBuiltin("std")+Field+CallMethod`
   (`crates/vis-bytecode/src/codegen/expr.rs:70-76,277`) — tức **đụng compiler, thay bytecode**, kéo
   theo parity interp↔VM, conformance/fixture, `vis-diff` 100k và gate **3 OS**.

**Chặn kỹ thuật bổ sung**: registry khóa **một chữ ký cho mỗi tên** (`StdFn { params: &'static [Ty] }`,
`FUNCS` tên duy nhất được test `registry_mot_nguon_va_metadata_khop` khoá) ⇒ **không có overload**
cho `net.connect(str)` lẫn `net.connect(str,int,int)` cùng tên; đổi chữ ký 1→3 đối số phá tương
thích VD-129. Dù thêm chữ ký, ca literal trong repro **vẫn `VS0501`** ⇒ tiêu chí nghiệm thu
"Repro sau fix phải hết `VS0501`" **không đạt**. Cuối cùng, A0 **chưa chốt thiết kế** giữa (a) hạ
vế đầy đủ và (b) coi dạng ngắn `use std.net; net.connect(addr[, timeout])` là thiết kế có chủ đích
(`st357b §5`, `st361b §5`, `st363a §5`). ⇒ **DỪNG HOLD là lựa chọn hợp lệ** theo VD-393.

## 4. Quyết định & cổng xác nhận 0 đổi mã

**DỪNG HOLD. 0 dòng mã sản phẩm, 0 test, 0 `.rs` cấp 1 mới, 0 crate, 0 `#![allow]`. `#23` giữ `mở`.**

`./vis-dev gate --fast` log `/home/ps/vislogs/st366a-gate-fast.log` (sha phụ lục) ⇒ **PASS,
`GATE_EXIT=0`**, đúng **baseline 3971/3971, 4 skip** của VD-392:

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **560** hàng QUEUE phủ đủ) |
| L0 nextest | `Starting 3971 tests across 66 binaries (4 tests skipped)` → `Summary [70.543s] 3971 tests run: 3971 passed, 4 skipped` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã đổi, **không đụng compiler/runtime/VM**
(VD-289 chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A** (không phải `0` đo được, vì không có gì để
so). Kiểm chứng 0 đổi mã: `git status --porcelain` trước gate rỗng; sau gate chỉ đúng tệp journal
này (chưa commit), `git diff --stat` rỗng, `git diff --stat main...HEAD` rỗng. R8 **39/40**,
`crates/vis-cli/tests` cấp 1 **8/15**. Đĩa cuối **6,5 G** (> 5 G). Cùng số **3971/3971, 4 skip**
với VD-392 ⇒ **không hồi quy**.

## 5. Đề xuất Agent 0 (không tự áp)

1. **Giữ `#23` `mở`** cho vế `std.net.connect` dạng đầy đủ (4 vế còn lại đã ST-357b/361b/363a chốt
   "đã có/hết hạn"). Chọn một trong hai, **cần VD riêng**:
   - **(a) Hạ thật**: A0 đặt tên/chữ ký mới (VD nêu đích danh), cập nhật `API-STD.txt` +
   `SPEC.md`/`SPEC-lex.md`, sửa lowering+codegen để literal `std.<m>.<f>` đi qua `StdId`, tách
   `host`/`port` ở host-native, kèm conformance/parity + `vis-diff` 100k + gate 3 OS.
   - **(b) Chốt thiết kế**: dùng dạng ngắn `use std.net; net.connect(addr[, timeout_ms])` /
   `net.connect_timeout(addr, ms)`; coi cụm "chưa hạ" là hết hạn và đóng riêng bằng VD.
   **Khuyến nghị: GIỮ MỞ, chờ A0** — Builder không tự chọn; FIX có điều kiện thất bại ở blast radius.
2. **Tách nợ riêng (nếu A0 muốn)**: *"phân giải literal `std.<module>.<fn>` ở codegen/interp/VM"* —
   đây là gốc `VS0501` của ca repro, chạm chung với ghi chú `std.http.get` ở `#24`, **không** phải
   vế arity/chữ ký; không tự mở rộng trong lát này.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st366a-repro-before-20261129T001552Z.log` | `919eb31345a3d300ef77608d1db4adf610bc72208a5a5ae46e2c3c802a9af3b0` |
| `/home/ps/viswt/st366a/target/debug/vis` | `f5cf3fa52b65c0a81822c455bf37b726100fb2b7e67ae80065ef47383568c5d9` |
| `/home/ps/vislogs/st366a-repro-before/full.vis` | `1f13a8ca9112c4d1b953b5f81fcec36c1c73063961134868b98a9e70a132a020` |
| `/home/ps/vislogs/st366a-repro-before/full_unqual.vis` | `5b31e43d4b12927f8001dba4a715b1d036721788928550b75fc13b89bb710c7b` |
| `/home/ps/vislogs/st366a-gate-fast.log` | `877d9afce5e9e66c3e7641b4400f4d7e6676c3a19b1b578e50f0247d072599a1` |
