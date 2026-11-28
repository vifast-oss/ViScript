<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-357b — repro-first `#23`: 4/5 vế đã có, **`std.net.connect` dạng đầy đủ vẫn GAP** ⇒ giữ nợ `mở`, `gap can A0`

- **Nhánh** `plan/st357b`, worktree `/home/ps/viswt/st357b`, HEAD
  `a8cbfd9c3f710243e67e3372d1ccdb7355006d86` (`[ST-00] VD-374: chot Song 45 (dong #91/#95,
  #57 giu mo, so 13/182) + VD-375 mo Song 46`). Lệnh giao nền `main` `c612a06f` là **con trực
  tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit `[ST-00] QUEUE: them 4 hang ST-357a..d
  (VD-375)`, `git log main..HEAD` rỗng, `git merge-base main HEAD` = HEAD, `git diff --stat
  main...HEAD` rỗng) ⇒ cùng mẫu với các lát trước: **0 dòng mã sản phẩm** trên nhánh. **Không**
  đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal này + driver/log **ngoài repo** (R7). **0 dòng mã sản phẩm**, **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** — `crates/*/tests` cấp 1 **38** +
  `vis-host-linux/tests` cấp 1 **1**; `crates/vis-cli/tests` cấp 1 **8/15**). **Không** sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); `#23` giữ nguyên `mở` cho A0.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`RUSTUP_TOOLCHAIN=1.100.0`, `/usr/bin/cargo` 1.93.1 ⇒ không dùng);
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st357b-tmp`
  (**đĩa**, không tmpfs). Đĩa đầu **15 G** → sau build+repro **13 G** → cuối gate **8,4 G**
  (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro (một binary debug dựng trong worktree)

`cargo build --offline --jobs 2 -p vis-cli --bin vis` → `BUILD_EXIT=0` (30,75 s; log
`/home/ps/vislogs/st357b-build.log`). Binary `/home/ps/viswt/st357b/target/debug/vis`, sha256
**`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6`** — **trùng hệt** baseline
ST-356b/ST-355b ⇒ cùng nguồn, build tái lập được; `vis --version` ⇒ `vis 0.6.0`.

Driver `/home/ps/vislogs/st357b-repro-23-driver.sh`, nguồn ca
`/home/ps/vislogs/st357b-repro-23/*.vis`, log tổng hợp stdout/stderr/exit
`/home/ps/vislogs/st357b-repro-23.log` (sha256 cuối
`6f65e14c39d391385712539725bf22265f59b4afb308b16a2a8e3f79111b2a0c`). Mọi ca chạy **không ssh**.

| Ca | Lệnh | exit | stdout / stderr | Đọc |
|---|---|---|---|---|
| `net.read("C99", 8, 50)` 3 đối số | interp | **0** | `read3 err=tay mạng 'C99' không tồn tại…` / rỗng | 3 đối số **được nhận** (arg hợp lệ, handle giả → Err dữ liệu) |
| `net.read("C99", 8)` 2 đối số | check | **1** | `VS0401 3:11 \`net.read\` cần 3 đối số, được 2` | **bắt buộc 3 đối số** |
| `net.read("C99", 8)` 2 đối số | run | **2** | `VS0401 … cần 3 đối số, được 2` | byte-bằng check |
| `net.connect("__CLOSED__")` 1 đối số | interp | **0** | `connect1 err=địa chỉ '__CLOSED__' phải có dạng host:port` | chữ ký ngắn 1 đối số **được nhận** |
| `net.connect("127.0.0.1:1", 500)` 2 đối số | check | **1** | `VS0401 3:11 \`net.connect\` cần 1 đối số, được 2` | **không có dạng đầy đủ** |
| `net.connect_timeout("__CLOSED__", 120)` | interp | **0** | `ct err=… phải có dạng host:port` | chỉ có `(addr[, timeout])` tách thành hàm riêng |
| `std.net.connect("127.0.0.1", 1, 1000)` dạng đầy đủ | interp | **101** | rỗng / `VS0501: tên \`std\` chưa hỗ trợ ở VS0` | **GAP** — chưa hạ |
| `std.net.connect(...)` dạng đầy đủ | VM | **101** | `VS0501` y hệt | interp ≡ VM byte-bằng |
| `net.is_open("C99")` | check / run | **1 / 2** | `VS0301: module \`std.net\` không có hàm \`is_open\`` | **`is_open` đã bỏ** |
| loopback `write("ping")` → `read(s, 64, 500)` rồi `"read-result-is-str=" + x` | interp | **0** | `w ok / read-result-is-str=ping / cc ok / cs ok / cl ok` | `read` trả **`str`** (nối chuỗi trực tiếp được) |
| `net.connect("127.0.0.1:1")` cổng đóng | interp | **0** | `connect=bị từ chối kết nối … Connection refused (os error 111)` | bằng chứng errno `ECONNREFUSED` (ST-321c/d) |

**Đối chiếu ST-321c/d (errno `ECONNREFUSED`)**: `crates/vis-conformance/tests/misc_api_it/host_parity/net_http.rs:147,160-161`
— ST-321c chuẩn hoá `61` (macOS/BSD) / `111` (Linux) **trong test parity**, ST-321d là `cfg(unix)` import
`Command` cho Windows. Cả hai là **test-only / cfg-only**, **không đổi API `net`**; repro cổng đóng ở
trên in `os error 111` đúng Linux. Vì thế by-chứng ST-321c/d **không** làm `#23` hết hạn.

## 2. Kết luận: **gap thật — GIỮ NỢ `mở`, KHÔNG tự đổi API/SPEC**

`#23` (`agent/SO-NO.md:110`, nguồn `R11 §5 + R12 §5`, còn `mở`) là nợ **hỗn hợp 5 vế**. Bằng chứng
mã + repro §1 khớp nhau:

1. **`net.read` 3 đối số — ĐÃ CÓ**. `agent/API-STD.txt:83` `net.read (str, int, int) -> Result[str, Error]`;
   `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:178-181` đọc `args[0..2]` (`tay`, `toi_da`,
   `timeout`), `gioi_han_net_read` (ST-238) chặn âm/overflow/cap trước khi cấp phát.
2. **`read` trả `str` lossy — ĐÃ CÓ**. `dispatch.rs:206-209`: `String::from_utf8_lossy(&b)` với chú
   thích *"Body là byte; ngôn ngữ chỉ có `str` ⇒ giải mã lossy… **Nợ: API byte thật cho tới khi có
   `buf`**"*; repro loopback nối chuỗi trực tiếp thành công ⇒ kiểu trả là `str`, không phải byte.
3. **Bỏ `is_open` — ĐÃ CÓ**. `agent/API-STD.txt:75-84` liệt kê 10 hàm `std.net.*`, **không** có
   `is_open`; runtime/repro trả `VS0301`.
4. **Connect mặc định 1 s — ĐÃ CÓ**. `dispatch.rs:151-157`:
   `let timeout = if args.len() == 2 { so(&args[1]) } else { 1_000 }`, chú thích *"Mặc định 1 s —
   đủ rộng cho loopback, không treo chương trình"*. (Địa chỉ TEST-NET/loopback bị policy chặn trước
   deadline nên không đo wall-clock ~1 s; dùng bằng chứng mã làm chuẩn.)
5. **`std.net.connect` dạng đầy đủ — VẪN GAP**. `agent/API-STD.txt:79-80` chỉ có
   `net.connect (str)` + `net.connect_timeout (str, int)`; `vis-hir` registry chỉ đăng ký tên ngắn
   sau `use std.net`; gọi `std.net.connect(host, port, timeout)` trap `VS0501` exit **101** ở **cả
   interp lẫn VM** (repro §1). Không có entry `std.net.connect` đầy đủ trong grammar/tyck/dispatch.

=> Không tái lập thành công **toàn bộ** nợ ⇒ **giữ `#23` nguyên trạng `mở`**; **không** commit dạng
`#23 da xu ly`, **không** đề xuất A0 đóng hết hạn. Tiền lệ trực tiếp: **ST-340a / VD-342** đã repro
cùng #23 và giữ mở (`agent/JOURNAL/st340a-repro-23-gap-can-a0.md`); lát này là tái lập độc lập ở HEAD
mới (`a8cbfd9c`, sau VD-374), binary cùng nguồn, **không đổi kết luận**.

## 3. Blast radius — **DỪNG HOLD cho Builder**, chờ A0

Hạ vế còn lại đụng cùng lúc: `vis-hir/src/stdlib/registry.rs` (thêm `StdId`/chữ ký), phân giải tên
`std.*` + tyck `vis-types`, `vis-runtime/src/stdlib/fs_net/dispatch.rs`, `vis-host-native/src/net`
(tách `host`/`port` thay vì parse `"host:port"`), `agent/API-STD.txt` (**API đóng băng 167 hàm**),
`docs/SPEC.md` + `SPEC-lex.md`, fixture/conformance + parity interp↔VM, `vis-diff` 100k và gate 3 OS.
Cần A0 chốt thiết kế: (1) có đưa tên đủ `std.net.connect` vào grammar/tyck hay giữ dạng ngắn sau
`use`? (2) "đầy đủ" là 3 đối số `host, port, timeout_ms` hay chỉ tên đủ với địa chỉ `"host:port"` +
timeout? Theo lệnh (VD-289 chế độ Phát triển Kiến trúc): **không** tự mở rộng API net/SPEC. Builder
dừng ở đây: **0 dòng mã đổi**, không test/new fixture, không chạy `vis-diff` (`lech` = N/A khi 0 đổi
mã), không đụng sổ nợ/DECISIONS/QUEUE, không merge/push.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` chạy với `TMPDIR=/home/ps/vislogs/st357b-tmp`,
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, log
`/home/ps/vislogs/st357b-gate-fast.log` (sha256
`f2dd0abc87b874c6fc5e438482790183a9c717abced81dc47bffcafda7f5c767`) ⇒ **PASS, `GATE_EXIT=0`**:

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 524 hàng QUEUE phủ đủ) |
| L0 nextest | `Starting 3965 tests across 66 binaries (4 tests skipped)` → `Summary [64.073s] 3965 tests run: 3965 passed, 4 skipped` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng
compiler/runtime/VM (VD-289 chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi
mã**: `git status --porcelain` trước gate rỗng; sau gate chỉ có đúng tệp journal này (chưa commit),
`git diff --stat` rỗng, `git diff --stat main...HEAD` rỗng. R8 **39/40**, 0 tệp `.rs` cấp 1 mới.
Đĩa cuối **8,4 G** (> ngưỡng dừng 5 G). Cùng số **3965/3965, 4 skip** với mốc VD-374 ⇒ không hồi quy.

## 5. Đề xuất Agent 0 (không tự áp)

Giữ `#23` **mở**, tách thành 2 quyết định:

1. **Chốt 4 vế đã xong** bằng VD mới/ghi chú sổ: `net.read` 3 đối số `(tay, tối_đa, timeout_ms)`;
   `read` trả `str` lossy; `is_open` đã bỏ; connect mặc định `1000 ms` — repro §1 + mã §2.1–2.4.
2. **Quyết vế còn lại**: **(a)** hạ `std.net.connect` dạng đầy đủ — thêm entry registry + nhận diện
   tên `std.*` + tách `host`/`port` ở runtime/host + `SPEC`/`API-STD` + conformance, kèm `vis-diff`
   100k/gate 3 OS; hoặc **(b)** chốt dạng ngắn `use std.net` + `net.connect(addr[, timeout_ms])` là
   thiết kế có chủ đích (VD mới), coi cụm "chưa hạ" trong R11/R12 là **hết hạn** và đóng riêng vế đó.
   **Khuyến nghị: GIỮ MỞ** (#23 là nợ cố ý). Builder không tự chọn; chờ A0.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st357b-repro-23-driver.sh` | `de04b682890a695342dde8a4c4b8dafb0e502f1e920c58f92242f0795d68e461` |
| `/home/ps/vislogs/st357b-repro-23.log` | `6f65e14c39d391385712539725bf22265f59b4afb308b16a2a8e3f79111b2a0c` |
| `/home/ps/vislogs/st357b-build.log` | `6aaa8ffd405b6ff46b720018f755013e7dc166e628c2ba3784edd8103168bba1` |
| `/home/ps/vislogs/st357b-gate-fast.log` | `f2dd0abc87b874c6fc5e438482790183a9c717abced81dc47bffcafda7f5c767` |
| `target/debug/vis` | `9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` |
