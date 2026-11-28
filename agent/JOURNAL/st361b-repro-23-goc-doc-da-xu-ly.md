<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-361b — repro-first `#23` góc DOC: `net.read` 3 đối số + `is_open` đã bỏ ⇒ **ĐÃ CÓ / HẾT HẠN**, `goc-doc-da-xu-ly`; **`#23` vẫn giữ `mở`**

- **Nhánh** `plan/st361b`, worktree `/home/ps/viswt/st361b`, HEAD
  `8de6ea917b12b1ceac29ba41062f3358ca3be8e3`. Lệnh giao nền `main` `a5556a1a676951516117b5268ddd887599ebdff6`
  là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit
  `[ST-00] QUEUE: them 4 hang ST-361a..d (VD-383)`, `git log main..HEAD` rỗng,
  `git merge-base main HEAD` = HEAD, `git diff --stat main...HEAD` rỗng) ⇒ cùng mẫu ST-357b:
  **0 dòng mã sản phẩm** trên nhánh. **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal này + driver/log **ngoài repo** (R7). **0 dòng mã sản phẩm**, **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40**: `crates/*/tests` cấp 1 **38** +
  `vis-host-linux/tests` cấp 1 **1**; `crates/vis-cli/tests` cấp 1 **8/15**). **Không** sửa
  `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); `#23` giữ nguyên `mở` cho A0.
- **Môi trường**: `rustc`/`cargo` **1.100.0** từ `/home/ps/.cargo/bin` (`RUSTUP_TOOLCHAIN=1.100.0`).
  Theo lệnh giao **KHÔNG build nặng / KHÔNG ssh** (khác ST-357b có dựng binary), nên repro ở đây là
  **tĩnh 3 lớp** (`API-STD.txt` + `vis-hir` registry + `vis-runtime` dispatch), kế thừa chứng cứ hành vi
  đã đo ở **ST-357b/ST-340a** (binary sha `9793fe48…`, **cùng nguồn `net`**, không đổi kể từ đó).
  Gate chạy với `TMPDIR=/home/ps/vislogs/st361b-tmp` (**đĩa**, không tmpfs), `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`. Đĩa đầu **14 G** → cuối **7,1 G** (> ngưỡng dừng 5 G ⇒ **không** HOLD
  vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro — góc DOC (`net.read` 3 đối số / `is_open` đã bỏ)

Log `/home/ps/vislogs/st361b-repro-23-goc-doc.log` (sha256 cuối
`82f0fae11edf952e5e610ef523edaebb47c74a3f79b21952048811d7adaa9d1b`, 2 KB ≤ 50 KB R7). Mọi ca
**không ssh**, **không build nặng**.

| Lớp kiểm chứng | Kết quả | Đọc |
|---|---|---|
| `agent/API-STD.txt:83` | `net.read	(str, int, int) -> Result[str, Error]` | **3 đối số** `(tay, tối_đa, timeout_ms)` trong API đóng băng |
| `agent/API-STD.txt:75-84` (10 hàm `std.net.*`) | không có `is_open` (`grep` exit 1) | **`is_open` đã bỏ** khỏi API |
| `crates/vis-hir/src/stdlib/registry.rs:169` | `NetRead => "net.read": [Ty::Str, Ty::Int, Ty::Int] -> Ty::ResultStrStr` | tyck đăng ký đúng **3 đối số**, trả `Result[str,str]` |
| `crates/vis-hir/src/stdlib/registry.rs:167-176` | 10 entry `Net*`, không có `is_open`/`IsOpen` | registry khớp API-STD |
| `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:178-181` | `args[0]` tay / `args[1]` toi_da / `args[2]` timeout | runtime đọc đúng 3 đối số, `gioi_han_net_read` chặn âm/overflow/cap (ST-238) |
| `grep -rn is_open crates/ --include=*.rs` | rỗng | **không có handler `is_open`** trong runtime/interp/VM |

**Kế thừa hành vi (ST-357b, binary cùng nguồn `net`)**: `net.read("C99", 8)` 2 đối số ⇒ check
exit 1 / run exit 2 `VS0401 \`net.read\` cần 3 đối số, được 2`; `net.is_open("C99")` ⇒ check 1 / run 2
`VS0301: module \`std.net\` không có hàm \`is_open\``; `net.read("C99", 8, 50)` 3 đối số ⇒ exit 0.
Interp ≡ VM byte-bằng. Vì mã `net` không đổi giữa `a8cbfd9c` (ST-357b) và `8de6ea91` (lát này),
chứng cứ hành vi đó vẫn áp dụng; tĩnh 3 lớp ở trên độc lập xác nhận lại.

## 2. Kết luận: **góc DOC đúng / hết hạn — KHÔNG sửa mã, KHÔNG tự đóng `#23`**

`#23` (`agent/SO-NO.md:110`, nguồn `R11 §5 + R12 §5`, còn `mở`) là nợ **hỗn hợp 5 vế**. ST-357b
(`agent/JOURNAL/st357b-repro-23-gap-can-a0.md`) đã đo cả 5 và chốt **4/5 ĐÃ CÓ**, chỉ vế 5 GAP.
Góc giao cho lát này là **góc DOC chưa đo riêng** — đúng **vế 1 + vế 3** của bảng đó, **khác** góc
`std.net.connect` đầy đủ (vế 5) đã đo ST-357b. Repro §1 xác nhận độc lập:

1. **`net.read` 3 đối số — ĐÃ CÓ** (vế 1). API-STD + registry + dispatch + hành vi ST-357b khớp nhau.
2. **Bỏ `is_open` — ĐÃ CÓ** (vế 3). API-STD + registry + dispatch + hành vi `VS0301` khớp nhau.

⇒ Góc này **hết hạn / đã xử lý**: không có gap, **0 dòng mã đổi**, journal dạng
`goc-doc-da-xu-ly`. Tuy **không tuyên bố đóng `#23`**: vế 5 (`std.net.connect` dạng đầy đủ) vẫn là
**GAP thật** — ST-357b repro trap `VS0501` exit **101** ở cả interp lẫn VM khi gọi
`std.net.connect(host, port, timeout)`, API-STD chỉ có dạng ngắn `net.connect(str)` +
`net.connect_timeout(str,int)`. `#23` vì thế **giữ nguyên `mở`**; chỉ đề xuất A0 chốt riêng góc DOC
này (xem §5).

## 3. Blast radius — không tự mở rộng API/SPEC (VD-289 chế độ Phát triển Kiến trúc)

Dù 2 vế góc DOC đã xong, phần còn lại của `#23` đụng cùng lúc:
`vis-hir/src/stdlib/registry.rs` (thêm `StdId`/chữ ký), phân giải tên `std.*` + tyck `vis-types`,
`vis-runtime/src/stdlib/fs_net/dispatch.rs`, `vis-host-native/src/net`, `agent/API-STD.txt` (**API đóng
băng 167 hàm**), `docs/SPEC.md` + `SPEC-lex.md`, fixture/conformance + parity interp↔VM, `vis-diff`
100k và gate 3 OS. A0 chưa chốt thiết kế (tên đủ `std.net.connect` hay dạng ngắn sau `use`; "đầy đủ"
là 3 đối số `host, port, timeout_ms` hay tên đủ + `"host:port"`). Builder **dừng ở đây**: 0 dòng mã,
0 fixture/test mới, **không chạy `vis-diff`** (`lech` = **N/A** khi 0 đổi mã), không đụng sổ
nợ/DECISIONS/QUEUE, không merge/push.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` chạy với `TMPDIR=/home/ps/vislogs/st361b-tmp`,
`CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, log
`/home/ps/vislogs/st361b-gate-fast.log` (sha256
`175fe94ff6ae2b9b5221466350804707720f7ee79e4361c7815d2cd880ffb167`) ⇒ **PASS, `GATE_EXIT=0`**:

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 540 hàng QUEUE phủ đủ) |
| L0 nextest | `Starting 3965 tests across 66 binaries (4 tests skipped)` → `Summary [160.760s] 3965 tests run: 3965 passed (2 slow), 4 skipped` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

**Không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng
compiler/runtime/VM (VD-289 chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**:
`git status --porcelain` trước gate rỗng; sau gate chỉ đúng tệp journal này (chưa commit),
`git diff --stat` rỗng, `git diff --stat main...HEAD` rỗng. R8 **39/40**, 0 tệp `.rs` cấp 1 mới.
Đĩa cuối **7,1 G** (> ngưỡng dừng 5 G). Cùng số **3965/3965, 4 skip** với mốc VD-374/ST-357b ⇒
không hồi quy.

## 5. Đề xuất Agent 0 (không tự áp)

1. **Chốt góc DOC của `#23` là đã xử lý/hết hạn** bằng VD mới/ghi chú sổ: `net.read` 3 đối số
   `(tay, tối_đa, timeout_ms)` và `is_open` đã bỏ — căn cứ repro §1 + mã §1 (độc lập với ST-357b).
2. **Giữ `#23` `mở`** cho vế `std.net.connect` dạng đầy đủ. Quyết định như ST-357b §5: **(a)** hạ vế
   đó (registry + nhận diện `std.*` + tách `host`/`port` + `SPEC`/`API-STD` + conformance, kèm
   `vis-diff` 100k/gate 3 OS); hoặc **(b)** chốt dạng ngắn `use std.net` + `net.connect(addr[,
   timeout_ms])` là thiết kế có chủ đích (VD mới), coi cụm "chưa hạ" là hết hạn và đóng riêng.
   **Khuyến nghị: GIỮ MỞ** (#23 là nợ cố ý). Builder không tự chọn; chờ A0.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st361b-repro-23-goc-doc.log` | `82f0fae11edf952e5e610ef523edaebb47c74a3f79b21952048811d7adaa9d1b` |
| `/home/ps/vislogs/st361b-gate-fast.log` | `175fe94ff6ae2b9b5221466350804707720f7ee79e4361c7815d2cd880ffb167` |
