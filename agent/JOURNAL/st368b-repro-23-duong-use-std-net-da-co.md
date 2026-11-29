<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-368b — repro-first `#23` góc CHƯA đo: `use std.net; net.connect(addr[, timeout])` ⇒ **ĐÃ CÓ / ĐÚNG THIẾT KẾ**, `duong-use-std-net-da-co`; **`#23` vẫn giữ `mở`**

- **Nhánh** `plan/st368b`, worktree `/home/ps/viswt/st368b`, HEAD
  `60d5d0282af89b81d81fe1590742bb64eb634429` (`[ST-00] VD-397: chot Song 56 … + VD-398 mo Song
  57`). Nền giao `main` `0d2cf7ccb8772e388423d74c8f7781e5b262a41a` là **con trực tiếp** của HEAD
  (`git merge-base main HEAD` = HEAD, `git log main..HEAD` rỗng) ⇒ cùng mẫu ST-357b/361b/363a/366a:
  **0 dòng mã sản phẩm** trên nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.

  **Phân biệt góc**: góc lát này là **đường đã `use`** (`net.connect(addr)` / `net.connect_timeout(addr,ms)`) —
  **khác** góc literal `std.net.connect(host,port,timeout)` đã **DỪNG HOLD** ở ST-366a / VD-394 do trap
  `VS0501` (phân giải tên `std`). Hai đường **không cùng mã**: góc literal đi
  `CallBuiltin("std")+Field+CallMethod` ⇒ `VS0501`; góc `use std.net` đi `StdId`/registry/dispatch.
- **Lane**: journal này + driver/log **ngoài repo** (R7). **0 dòng mã sản phẩm**, **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40**: `crates/*/tests` cấp 1 **38** +
  `vis-host-linux/tests` cấp 1 **1**; `crates/vis-cli/tests` cấp 1 **8/15**). **Không** sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); `#23` giữ nguyên `mở` cho A0.
- **Môi trường**: repro **không build nặng / không ssh** — dùng binary có sẵn
  `/home/ps/vislogs/st339a-target/debug/vis`, `vis 0.6.0`, sha256 `decdc567…` (xem phụ lục), driver
  `/home/ps/vislogs/st368b-repro-driver.sh`. **Không build lại**: `git log a8cbfd9c..HEAD -- <net
  paths>` chỉ có `1f30be18 [ST-365a] fix #9 get_or/remove Var(1)` (**không đụng `net`**) ⇒ mã `net`
  không đổi kể từ binary ST-357b `9793fe48…`; repro lát này **byte-bằng** ST-357b nên không cần dựng
  binary mới. Gate chạy với `TMPDIR=/home/ps/vislogs/st368b-tmp` (**đĩa**, không tmpfs),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `RUSTUP_TOOLCHAIN=1.100.0`.
  Đĩa đầu **7,5 G** → cuối **6,5 G** (> ngưỡng dừng **5 G** ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro — góc CHƯA đo (`use std.net; net.connect(addr[, timeout])`)

Log `/home/ps/vislogs/st368b-repro-use-std-net.log` (sha256 phụ lục; ≤ 50 KB R7). Cùng một binary,
10 ca, `check`/`run`(interp)/`run --vm`. Mọi ca **không ssh**, **không build nặng**.

| Ca | Lệnh | Exit | Kết quả | Đọc |
|---|---|---|---|---|
| `use std.net; net.connect("__CLOSED__")` (1 đối số) | `check` | **0** | `ok 1` | chữ ký 1 đối số **được nhận** |
| cùng ca | `run` (interp) | **0** | `connect-addr err=địa chỉ '__CLOSED__' phải có dạng host:port` | **chạy được qua `StdId`/registry** — `Err` dữ liệu, **không trap**, **không `VS0501`** |
| cùng ca | `run --vm` | **0** | y hệt interp | interp ≡ VM **byte-bằng** |
| `net.connect("127.0.0.1:1", 500)` (2 đối số trực tiếp) | `check` | **1** | `VS0401: \`net.connect\` cần 1 đối số, được 2` | **không có overload 2 đối số** (registry khoá 1 chữ ký/tên) |
| cùng ca | `run` | **2** | `VS0401` y hệt check | bị chặn **tĩnh**, không rơi xuống trap |
| `net.connect_timeout("__CLOSED__", 120)` (2 đối số, hàm riêng) | `check` | **0** | `ok 1` | **timeout là hàm riêng** theo API-STD |
| cùng ca | `run` / `run --vm` | **0 / 0** | `ct err=địa chỉ '__CLOSED__' phải có dạng host:port` | chạy được qua `StdId`/registry, byte-bằng |
| `std.net.connect("127.0.0.1",1,1000)` literal (đối chứng) | `run` / `run --vm` | **101 / 101** | `VS0501: tên \`std\` chưa hỗ trợ ở VS0` | **góc HOLD VD-394** — khác đường mã, **không bị sửa ở lát này** |

Khớp **byte-bằng** với repro ST-357b (`CASE connect1 interp`/`connect2 check`/`connect_timeout_run`)
và ST-366a §1. Kết luận repro: **đường `use std.net` chạy được**; phần `[, timeout]` **không phải đối
 số thứ hai của `net.connect`** mà là hàm `net.connect_timeout(addr, ms)` riêng — đúng thiết kế đã được
 A0 cân nhắc ở ST-357b §5 / ST-361b §5 / ST-363a §5 / ST-366a §5 (phương án **(b)**).

## 2. Bằng chứng mã — 4 lớp khớp nhau (tại sao đường này dùng `StdId`)

| Lớp | Vị trí | Nội dung |
|---|---|---|
| Lowering | `crates/vis-types/src/lower/expr/goi.rs:229-267` (`std_call_named`) | sau `use std.net`, hạ `net.connect(...)` ⇒ `HExpr::Call { callee: HExpr::Var { name: "std.net.connect" } }` — **tên đầy đủ, không `Field`/`CallMethod`** |
| Tyck | `crates/vis-types/src/tyck/expr/builtin.rs:18-45` (`kiem_std`) | `name.strip_prefix("std.")` ⇒ `sig_of("net.connect")`; so chữ ký `[Str]` / `[Str,Int]` ⇒ `VS0401` khi sai số đối số (đúng repro) |
| Registry / API | `crates/vis-hir/src/stdlib/registry.rs:167-168`; `agent/API-STD.txt:79-80` | `NetConnect => "net.connect": [Str] -> ResultStrStr`; `NetConnectTimeout => "net.connect_timeout": [Str, Int] -> ResultStrStr` — **1 chữ ký/tên, không overload**; khớp API đóng băng |
| Runtime dispatch | `crates/vis-runtime/src/lit.rs:64-68`, `crates/vis-interp/src/frame/expr.rs:776-781`, `crates/vis-runtime/src/stdlib.rs:158-159`, `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:151-158` | bóc `std.` ⇒ `sig_of`/`StdId::from_name` ⇒ `call_by_id`; nhánh `StdId::NetConnect \| NetConnectTimeout`: `timeout = if args.len() == 2 { so(&args[1]) } else { 1_000 }` (mặc định 1 s) |

`#23` (`agent/SO-NO.md:110`, nguồn `R11 §5 + R12 §5`, còn `mở`) là nợ **hỗn hợp 5 vế**. Vế giao cho
lát này (**đường `use std.net`**) là thiết kế đã có từ ST-357b (4/5 vế "đã có") và được ST-366a §2
xác nhận đi qua `StdId`/registry: repro §1 + mã §2 khớp nhau ⇒ **ĐÃ CÓ / ĐÚNG THIẾT KẾ**, **không có
gap ở đường này**, **0 dòng mã đổi**, journal dạng `duong-use-std-net-da-co`.

**Caveat bắt buộc**: **KHÔNG tuyên bố đóng `#23`**. Vế literal `std.net.connect(host,port,timeout)`
vẫn **GAP/HOLD** — VD-394 (`agent/JOURNAL/quyet-dinh-a0-2026-11-29-vd394.md`, merge ST-366a) ghi rõ
"a #23 DỪNG HOLD (blast radius vượt bounded, A0 quyết)" và repro §1 (2 ca cuối) vẫn trap `VS0501`
exit 101. `#23` vì thế **giữ nguyên `mở`**; chỉ đề xuất A0 chốt riêng góc `use std.net` này (§5).

## 3. Blast radius — không tự đổi API/SPEC, không tự đóng nợ (VD-289)

Dù góc này đã xong, phần literal còn lại đụng cùng lúc: `vis-types` codegen/lowering nhận diện chuỗi
`std.<module>.<fn>` để emit `CallStd(StdId, …)` thay vì `CallBuiltin("std")+Field+CallMethod`
(`vis-bytecode/src/codegen/expr.rs`), `vis-hir` registry (thêm chữ ký), tyck, `vis-runtime/src/stdlib/fs_net/dispatch.rs`,
`vis-host-native/src/net` (tách `host`/`port`), `agent/API-STD.txt` (**API đóng băng**), `docs/SPEC.md`
+ `SPEC-lex.md`, conformance/parity interp↔VM, `vis-diff` 100k và gate 3 OS. A0 **chưa chốt** giữa
(a) hạ thật vế literal và (b) coi dạng ngắn là thiết kế có chủ đích. Builder **dừng ở đây**: 0 dòng mã,
0 fixture/test mới, **không chạy `vis-diff`** (`lech` = **N/A** khi 0 đổi mã), không đụng sổ
nợ/DECISIONS/QUEUE, không merge/push/tag.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` chạy với `TMPDIR=/home/ps/vislogs/st368b-tmp`, `CARGO_BUILD_JOBS=2`,
`CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `RUSTUP_TOOLCHAIN=1.100.0`, log
`/home/ps/vislogs/st368b-gate-fast.log` (sha256 phụ lục) ⇒ **PASS, `GATE_EXIT=0`**, đúng **baseline 3973**
của VD-397 (HEAD `60d5d028`):

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG self-test: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: 20/20 khối xanh` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **568** hàng QUEUE phủ đủ) |
| L0 nextest | `Starting 3973 tests across 66 binaries (4 tests skipped)` → `Summary [65.657s] 3973 tests run: 3973 passed, 4 skipped` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM
(VD-289 chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain`
trước gate rỗng; sau gate chỉ đúng tệp journal này (chưa commit), `git diff --stat` rỗng,
`git diff --stat main...HEAD` rỗng. R8 **39/40**, 0 tệp `.rs` cấp 1 mới. Đĩa đầu **7,5 G** → cuối
**6,5 G** (> 5 G). Cùng số **3973/3973, 4 skip** với VD-397 ⇒ **không hồi quy**.

## 5. Đề xuất Agent 0 (không tự áp)

1. **Chốt riêng góc `use std.net` của `#23` là đã xử lý/đúng thiết kế** bằng VD mới/ghi chú sổ:
   `net.connect(addr)` nhận `(str)` qua `StdId`/registry (không `VS0501`), timeout là hàm riêng
   `net.connect_timeout(addr, ms)` theo API-STD (mặc định 1 s khi dùng `net.connect`); căn cứ repro §1
   + mã §2, độc lập với ST-357b/361b/363a/366a.
2. **Giữ `#23` `mở`** cho vế literal `std.net.connect(host,port,timeout)` — **VD-394 đã DỪNG HOLD**
   (trap `VS0501`, blast radius vượt bounded). Quyết định tiếp theo như ST-366a §5: **(a)** hạ thật
   (VD nêu đích danh + `API-STD`/`SPEC` + codegen nhận diện `std.*` + tách `host`/`port` + parity +
   `vis-diff` 100k/gate 3 OS); hoặc **(b)** chốt dạng ngắn là thiết kế có chủ đích và đóng riêng vế
   literal bằng VD. **Khuyến nghị: GIỮ MỞ**, Builder không tự chọn; chờ A0.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st368b-repro-driver.sh` | `0c81bbec76eca8d68523e9d1eb274b25ee6dad6d1def7b204eb41fea4ffc7616` |
| `/home/ps/vislogs/st368b-repro-use-std-net.log` | `195dff28896737dfe3694247ab7efac08d2f8c6966b8c87697d738baf6007048` |
| `/home/ps/vislogs/st339a-target/debug/vis` (binary repro) | `decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e` |
| `/home/ps/vislogs/st368b-gate-fast.log` | `5d6ef43d90421eec4de4769466540bc6c9fee2b31afad9e4350314a022bdbac2` |
