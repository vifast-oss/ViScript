<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-363a — repro-first `#23` góc MỚI (`read` trả `str` lossy + connect mặc định 1 s): **ĐÃ CÓ / HẾT HẠN**, `da xu ly`; **`#23` vẫn giữ `mở`**

- **Nhánh** `plan/st363a`, worktree `/home/ps/viswt/st363a`, HEAD
  `3d3ee4262805b216660419519e999a02b10c5dd4` (`[ST-00] VD-386: chot Song 51 (khong dong no,
  so 8/187) + VD-387 mo Song 52`). Lệnh giao nền `main`
  `177da0deae61afb054951208169838fa1e6380d8` là **con trực tiếp** của HEAD
  (`git log HEAD..main` = đúng 1 commit `[ST-00] QUEUE: them 4 hang ST-363a..d (VD-387)`,
  `git log main..HEAD` rỗng, `git merge-base main HEAD` = HEAD, `git diff --stat main...HEAD`
  rỗng) ⇒ cùng mẫu ST-357b/ST-361b: **0 dòng mã sản phẩm** trên nhánh. **Không** đụng repo
  chính, **không** merge/push/tag/rebase.
- **Lane**: journal này + driver/log **ngoài repo** (R7). **0 dòng mã sản phẩm**, **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40**: `crates/*/tests` cấp 1 **38** +
  `vis-host-linux/tests` cấp 1 **1**; `crates/vis-cli/tests` cấp 1 **8/15**). **Không** sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); `#23` giữ nguyên `mở` cho A0.
- **Môi trường**: `rustc`/`cargo` **1.100.0** từ `/home/ps/.cargo/bin` (`RUSTUP_TOOLCHAIN=1.100.0`).
  Theo lệnh **KHÔNG build nặng / KHÔNG ssh**, nên repro ở đây là **tĩnh 3 lớp**
  (`API-STD` + `vis-hir` registry + `vis-runtime` dispatch) + **kế thừa chứng cứ hành vi ST-357b**:
  `git log a8cbfd9c..HEAD -- <net paths>` **rỗng** ⇒ mã `net` không đổi kể từ binary
  ST-357b (`9793fe48…`). Gate chạy với `TMPDIR=/home/ps/vislogs/st363a-tmp` (**đĩa**, không
  tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0` (giảm dấu
  vết build khi đĩa đang chật do các nhánh `st363b`/`st363c` chạy gate cùng lúc). Đĩa đầu
  **11 G** → (xem §4) (> ngưỡng dừng **5 G** ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro — góc MỚI (`read` trả `str` lossy / connect mặc định 1 s)

Driver `/home/ps/vislogs/st363a-repro-driver.sh`, log stdout/exit
`/home/ps/vislogs/st363a-repro-23-goc-lossy-timeout.log` (4.198 B ≤ 50 KB R7). Mọi ca
**không ssh**, **không build nặng**.

| Lớp kiểm chứng | Kết quả | Đọc |
|---|---|---|
| `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:151-158` | `let timeout = if args.len() == 2 { so(&args[1]) } else { 1_000 }`, chú thích *"Mặc định 1 s — đủ rộng cho loopback, không treo chương trình"* | **connect mặc định = 1000 ms**, có chủ đích |
| `dispatch.rs:205-211` | `host.read(...)` trả byte, rồi `String::from_utf8_lossy(&b).into_owned()`; chú thích *"Body là byte; ngôn ngữ chỉ có `str` ⇒ giải mã lossy (không cắt giữa ký tự). `Ok(vec![])` = EOF ⇒ `\"\"`. Nợ: API byte thật cho tới khi có `buf`"* | **`read` trả `str` lossy**, có chủ đích |
| `agent/API-STD.txt:79,83` | `net.connect (str) -> Result[str, Error]`; `net.read (str, int, int) -> Result[str, Error]` | hợp đồng API đóng băng trả **`str`**, nhất quán với lossy |
| `crates/vis-hir/src/stdlib/registry.rs:167-169` | `NetConnect/NetConnectTimeout` nhận `[Str]`/`[Str,Int]`; `NetRead` `[Str,Int,Int] -> ResultStrStr` | tyck đăng ký đúng, trả `Result[str,str]` |
| `crates/vis-host-native/src/net.rs`, `net/quyen.rs:78` | `fn read(&mut self, …, timeout_ms) -> Result<Vec<u8>, String>` (cả ở adapter mock `quyen.rs:203`) | byte tồn tại **ở host**; phép giải mã lossy **chỉ xảy ra ở dispatch** |
| `git log a8cbfd9c..HEAD -- dispatch.rs registry.rs net.rs net/ API-STD.txt` | **rỗng** | mã `net` **không đổi** từ ST-357b ⇒ kế thừa chứng cứ hành vi |
| `grep -rn is_open crates/ --include=*.rs`; `grep 'bytes\|buf' agent/API-STD.txt` | rỗng / chỉ có `fs.read_bytes`, `fs.write_bytes` | `is_open` đã bỏ; **API byte chỉ có ở `fs.*`, không có ở `net.*`** |

**Kế thừa hành vi (ST-357b, binary cùng nguồn `net`)**: loopback `write("ping")` →
`read(s, 64, 500)` rồi nối chuỗi ⇒ `read-result-is-str=ping` (`read` trả **`str`**, nối trực
tiếp được, không phải byte); `net.read("C99", 8, 50)` 3 đối số exit **0**, 2 đối số `VS0401`;
connect mặc định 1 s **không đo wall-clock** được vì địa chỉ TEST-NET/loopback bị policy chặn
**trước** deadline ⇒ dùng bằng chứng mã (dòng `1_000`) làm chuẩn. Interp ≡ VM byte-bằng.

## 2. Kết luận: góc này **đúng thiết kế / hết hạn — KHÔNG sửa mã, KHÔNG tự đóng `#23`**

`#23` (`agent/SO-NO.md:110`, nguồn `R11 §5 + R12 §5`, còn `mở`) là nợ **hỗn hợp 5 vế**.
ST-357b (`agent/JOURNAL/st357b-repro-23-gap-can-a0.md`) đã đo cả 5 và chốt **4/5 ĐÃ CÓ**, chỉ
vế 5 GAP; ST-361b (`agent/JOURNAL/st361b-repro-23-goc-doc-da-xu-ly.md`) đã tách chốt riêng góc
**DOC** (vế 1 + vế 3). Góc giao cho lát này là **2 vế còn lại đã được ST-357b phân loại là
ĐÃ CÓ** — repro §1 xác nhận lại độc lập ở HEAD mới:

1. **`read` trả `str` lossy — ĐÃ CÓ / đúng thiết kế** (vế 2). Ngôn ngữ chỉ có `str`, nên giải
   mã byte→`str` lossy là bắt buộc để trả `Result[str, Error]` theo API-STD; `EOF` ⇒ `""` chứ
   không phải lỗi. **Caveat**: trong mã có ghi *"Nợ: API byte thật cho tới khi có `buf`"* — đó là
   **nợ riêng, khác góc này** (hiện API byte chỉ tồn tại ở `fs.*`). Không tuyên bố "đã có API
   byte cho `net`".
2. **Connect mặc định 1 s — ĐÃ CÓ / đúng thiết kế** (vế 4). `dispatch.rs:157` = `1_000` ms,
   chú thích rõ lý do; dạng có timeout (`net.connect_timeout`) nhận đối số từ `args[1]`.

⇒ Góc này **hết hạn/đã xử lý**: không có gap, **0 dòng mã đổi**, journal dạng
`da xu ly`. Tuy **không tuyên bố đóng `#23`**: vế 5 (`std.net.connect` dạng đầy đủ) vẫn là
**GAP thật** — ST-357b repro trap `VS0501` exit **101** ở cả interp lẫn VM; API-STD chỉ có
`net.connect(str)` + `net.connect_timeout(str,int)`. `#23` vì thế **giữ nguyên `mở`**; chỉ đề
xuất A0 chốt riêng góc này (xem §5).

## 3. Blast radius — không tự mở rộng API/SPEC (VD-289 chế độ Phát triển Kiến trúc)

Dù 2 vế góc này đã xong, phần còn lại của `#23` đụng cùng lúc:
`vis-hir/src/stdlib/registry.rs` (thêm `StdId`/chữ ký), phân giải tên `std.*` + tyck
`vis-types`, `vis-runtime/src/stdlib/fs_net/dispatch.rs`, `vis-host-native/src/net`
(tách `host`/`port` thay vì parse `"host:port"`), `agent/API-STD.txt` (**API đóng băng 167
hàm**), `docs/SPEC.md` + `SPEC-lex.md`, fixture/conformance + parity interp↔VM, `vis-diff`
100k và gate 3 OS. A0 chưa chốt thiết kế (xem §5). Builder **dừng ở đây**: 0 dòng mã, 0
fixture/test mới, **không chạy `vis-diff`** (`lech` = **N/A** khi 0 đổi mã), không đụng sổ
nợ/DECISIONS/QUEUE, không merge/push.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` chạy với `TMPDIR=/home/ps/vislogs/st363a-tmp`,
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, log
`/home/ps/vislogs/st363a-gate-fast.log` (sha256
`ffb8c5b840b03e483aea86ebdf741c819e5f7def621dbdef982f36509f7abc1a`) ⇒ **PASS, `GATE_EXIT=0`**:

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG 5 tầng: OK`, `DAG self-test: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: 20/20 khối xanh` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **548 hàng QUEUE** phủ đủ) |
| L0 nextest | `Starting 3965 tests across 66 binaries (4 tests skipped)` → `Summary [158.339s] 3965 tests run: 3965 passed (2 slow), 4 skipped` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng
compiler/runtime/VM (VD-289 chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi
mã**: `git status --porcelain` trước gate rỗng; sau gate chỉ đúng tệp journal này (chưa commit),
`git diff --stat` rỗng, `git diff --stat main...HEAD` rỗng. R8 **39/40**
(`crates/*/tests` cấp 1 **38** + `vis-host-linux/tests` cấp 1 **1**; `crates/vis-cli/tests`
cấp 1 **8/15**), 0 tệp `.rs` cấp 1 mới. Đĩa đầu **11 G** → cuối **7,2 G** (> ngưỡng dừng
**5 G** ⇒ **không** HOLD vì disk; có đóng góp từ việc các nhánh `st363b`/`st363c` chạy gate
cùng lúc). Cùng số **3965/3965, 4 skip** với mốc VD-374/ST-357b và VD-383/ST-361b ⇒ **không
hồi quy**.

## 5. Đề xuất Agent 0 (không tự áp)

1. **Chốt góc lossy/timeout của `#23` là đã xử lý/hết hạn** bằng VD mới/ghi chú sổ: `read` trả
   `str` lossy (vì ngôn ngữ chỉ có `str`; `EOF` ⇒ `""`) và connect mặc định `1000 ms` —
   căn cứ repro §1 + mã §2, độc lập với ST-357b/ST-361b.
2. **Giữ `#23` `mở`** cho vế `std.net.connect` dạng đầy đủ. Quyết định như ST-357b §5: **(a)** hạ
   vế đó (registry + nhận diện `std.*` + tách `host`/`port` + `SPEC`/`API-STD` + conformance, kèm
   `vis-diff` 100k/gate 3 OS); hoặc **(b)** chốt dạng ngắn `use std.net` +
   `net.connect(addr[, timeout_ms])` là thiết kế có chủ đích (VD mới), coi cụm "chưa hạ" là hết
   hạn và đóng riêng. **Khuyến nghị: GIỮ MỞ** (#23 là nợ cố ý).
3. **Ghi nợ riêng (nếu A0 muốn tách)**: *"API byte thật cho `net.read` (thay `str` lossy) cho
   tới khi có kiểu `buf`"* — nợ này nằm trong comment `dispatch.rs:207`, **không** phải góc đã
   chốt ở mục 1 và **không** tự mở rộng API trong lát này.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st363a-repro-driver.sh` | `4a189297d129ae294c9486ae9eac3c23ff660a551950fc534474e98d5bb16ecf` |
| `/home/ps/vislogs/st363a-repro-23-goc-lossy-timeout.log` | `8442bc5e057d20bf195d9980276830567855fe77c6a7b600b6a8e99dcc1610ab` |
| `/home/ps/vislogs/st363a-gate-fast.log` | `ffb8c5b840b03e483aea86ebdf741c819e5f7def621dbdef982f36509f7abc1a` |
