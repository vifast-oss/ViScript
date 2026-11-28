<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-340a — repro-first `#23`: 4/5 vế đã có, **`std.net.connect` dạng đầy đủ vẫn GAP** ⇒ giữ nợ `mở`, HOLD chờ A0

- **Nhánh** `plan/st340a`, worktree `/home/ps/viswt/st340a`, HEAD
  `f2a5d5f1c117cbd528d7117562b0a5c50cad1c69` (`[ST-00] VD-340: chot Song 28 (dong #59/#61, so 43/152) + VD-341 mo Song 29`).
  Lệnh ghi nền `main` `ef157fd9fddcb6b2e20cbd016c44d572faea4dd0` là **ancestor** của HEAD
  (`git merge-base main HEAD` = `f2a5d5f1`, `git rev-parse ef157fd9` trùng nền) — worktree đứng
  trên nền đó + 1 commit `[ST-00]` docs-only. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này + `/home/ps/vislogs/st340a-*.log` (ngoài repo, R7). **0 dòng mã sản phẩm**,
  **0 tệp `crates/`**, **0 fixture**, **không** đụng sổ nợ (`agent/SO-NO.md` giữ `#23` nguyên trạng
  `mở` để A0 quyết), **không** cập nhật QUEUE/DECISIONS/SPEC (VD-279/VD-289).
- **Môi trường**: toolchain ghim `1.100.0` (`rustc 1.100.0 (0ef1bc386)`,
  `cargo 1.100.0 (3acc79c0c)` qua `PATH=$HOME/.cargo/bin:$PATH`); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR=/home/ps/vislogs/st340a-tmp` (build) /
  `st340a-tmp2` (gate) — **đĩa**, không tmpfs; `CARGO_TARGET_DIR=/home/ps/vislogs/st340a-target`.
  Đĩa đầu/cuối **18 G → 11 G** (> ngưỡng dừng 5 G).

## 1. Repro (binary debug dựng trong worktree)

Build: `cargo build -p vis-cli --bin vis -j2 --offline` → `BUILD_EXIT=0` (32,5 s;
`/home/ps/vislogs/st340a-build.log`). Binary `/home/ps/vislogs/st340a-target/debug/vis`,
sha256 **`decdc567e79c7d04deadad95da0c6f700bb01c21961cc6dfe11aad1a3c341c9e`** (trùng binary
ST-339a ⇒ nguồn không đổi từ đó đến nay).

Ca tối thiểu — nguồn + driver ngoài repo `/home/ps/vislogs/st340a-work/` (R7). Server loopback
thật (`127.0.0.1:<ephemeral>`) gửi `b"hi\xff\xfe!"` rồi đóng; mỗi ca chạy **cả hai đường** interp
(`vis run`) và VM (`vis run --vm --no-cache`). Log đầy đủ stdout/stderr/exit + sha binary:
`/home/ps/vislogs/st340a-repro-final.log` (sha256
`36b0b9c4592756943023c4d9e58a0c4a3388b8385c611775b8511da55e451b6c`), raw cùng nội dung tại
`/home/ps/vislogs/st340a-repro-raw.log` (cùng sha).

| Ca (nguồn) | Lệnh | exit | stdout / stderr | Kết luận |
|---|---|---|---|---|
| `read3.vis` — `net.read(t, 64, 500)` **3 đối số** | interp | **0** | `'hi\uFFFD\uFFFD!\n'` / rỗng | **CÓ** 3 đối số; `str` **lossy** (2 byte `\xff\xfe` → 2 U+FFFD) |
| `read3.vis` | VM | **0** | `'hi\uFFFD\uFFFD!\n'` / rỗng | interp ≡ VM byte-bằng |
| `connect_full.vis` — `std.net.connect("127.0.0.1", <port>, 1000)` **dạng đầy đủ** | interp | **101** | rỗng / `…:4:11: error VS0501: tên \`std\` chưa hỗ trợ ở VS0` | **GAP** — không hạ |
| `connect_full.vis` | VM | **101** | `VS0501` y hệt | interp ≡ VM |
| `connect_short3.vis` — `net.connect("127.0.0.1", <port>, 1000)` (dạng ngắn 3 đối số) | interp | **2** | rỗng / `VS0401: \`net.connect\` cần 1 đối số, được 3` | **GAP** — chữ ký ngắn chỉ 1 đối số |
| `connect_short3.vis` | VM | **2** | `VS0401` y hệt | interp ≡ VM |
| `connect_timeout.vis` — `net.connect_timeout(addr, 1000)` (API hiện hành) | interp | **0** | `'hi\uFFFD\uFFFD!\n'` / rỗng | chỉ có dạng ngắn `(addr[, timeout])` |
| `connect_timeout.vis` | VM | **0** | `'hi\uFFFD\uFFFD!\n'` / rỗng | byte-bằng |
| `is_open.vis` — `net.is_open("C1")` | interp | **2** | rỗng / `VS0301: module \`std.net\` không có hàm \`is_open\`` | **`is_open` đã bỏ** |
| `is_open.vis` | VM | **2** | `VS0301` y hệt | byte-bằng |
| `connect_default.vis` — `net.connect("192.0.2.1:9")` | interp | **0** | `ERR: chỉ cho phép địa chỉ loopback … được \`192.0.2.1\`` | chính sách loopback chặn trước timeout — mặc định **1 s** chỉ có bằng chứng mã (§2.2) |
| `connect_default.vis` | VM | **0** | y hệt | byte-bằng |

**Đối chứng `vis check` không đáng tin cho vế này**: `check` trả `ok 1` / exit 0 cho
`std.net.connect(...)` **kể cả 4 đối số**, `std.net.connect(1,2,3)`, và `std.foo.bar("a",1,2)`
— tức check permissive với tên cấp module/dấu chấm (cùng họ nợ `#24`). Chỉ **runtime** là đường
nghiệm thu: ở đó `std.*` trap `VS0501` exit 101 ở **cả hai engine**.

## 2. Giải thích (đọc mã, **không sửa**)

### 2.1 `net.read` 3 đối số — ĐÃ CÓ
- `crates/vis-hir/src/stdlib/registry.rs:169`: `NetRead => "net.read": [Ty::Str, Ty::Int, Ty::Int] -> Ty::ResultStrStr`.
- `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:179-210`: đọc `args[0..2]` (`tay`, `toi_da`,
  `timeout`), `gioi_han_net_read` chặn âm/overflow/cap (ST-238), rồi
  `String::from_utf8_lossy(&b)` ở dòng 209 ⇒ **`str` lossy** đúng như repro §1.
- `agent/API-STD.txt:83`: `net.read (str, int, int) -> Result[str, Error]`.

### 2.2 `is_open` — ĐÃ BỎ; connect mặc định 1 s — ĐÃ CÓ
- `agent/API-STD.txt:75-84` liệt kê 10 hàm `std.net.*`, **không** có `is_open`; runtime trả `VS0301`
  (§1) — đúng trạng thái "bỏ `is_open`".
- `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:153-157`: `NetConnect | NetConnectTimeout` —
  `let timeout = if args.len() == 2 { so(&args[1]) } else { 1_000 }` với chú thích
  *"Mặc định 1 s — đủ rộng cho loopback, không treo chương trình"* ⇒ vế "connect mặc định 1 s"
  **đã hạ**. (Repro chọn địa chỉ TEST-NET-1 bị chính sách loopback từ chối trước khi tới deadline,
  nên không đo được wall-clock ~1 s; dùng bằng chứng mã làm chuẩn.)

### 2.3 `std.net.connect` dạng đầy đủ — **VẪN GAP**
- `crates/vis-hir/src/stdlib/registry.rs:167-168`: chỉ đăng ký tên ngắn
  `NetConnect => "net.connect": [Ty::Str]` và
  `NetConnectTimeout => "net.connect_timeout": [Ty::Str, Ty::Int]` — **không** có entry
  `std.net.connect(host, port, timeout)`.
- `crates/vis-runtime/src/stdlib/fs_net/dispatch.rs:149-175`: nhánh dispatch chỉ đọc `args[0]`
  (địa chỉ dạng `"host:port"`) + tuỳ chọn `args[1]` (timeout ms); không tách `host`/`port`.
- Gọi `std.net.connect(...)` (kể cả 1 đối số) bị chặn ở phân giải tên: `VS0501: tên \`std\` chưa hỗ trợ ở VS0`
  — ngôn ngữ chỉ nhận dạng ngắn sau `use std.net` (đúng cụm *"dùng dạng ngắn sau `use`"* trong
  R11/R12). Nguồn gốc nợ: `agent/reports/R11-viscript.md:115-116`,
  `agent/reports/R12-viscript.md:107-108`, `agent/SO-NO.md:110` — **vẫn `mở`**.

**Kết luận**: #23 là nợ **hỗn hợp** — 4 vế (`read` 3 đối số, `read` lossy `str`, bỏ `is_open`,
connect mặc định 1 s) **đã xong**; chỉ vế **`std.net.connect` dạng đầy đủ (host/port/timeout)
chưa hạ**. Không tái lập thành công toàn bộ nợ ⇒ **giữ `#23` nguyên trạng `mở`**, không tự đóng,
không tự sửa API/SPEC.

## 3. Blast radius — **DỪNG HOLD cho Builder**

Đụng cùng lúc nếu muốn hạ vế còn lại: `vis-hir/src/stdlib/registry.rs` (thêm StdId/chữ ký),
phân giải tên `std.*` + tyck `vis-types`, `vis-runtime/src/stdlib/fs_net/dispatch.rs`,
`vis-host-native/src/net` (tách host/port thay vì parse `"host:port"`), `agent/API-STD.txt`,
`docs/SPEC.md` + `SPEC-lex.md`, fixture/conformance + parity interp↔VM, `vis-diff` 100k và gate
3 OS. Ngoài ra **cần A0 chốt thiết kế**: (1) có đưa tên đủ `std.net.connect` vào grammar/tyck hay
giữ dạng ngắn sau `use`? (2) "đầy đủ" là 3 đối số `host, port, timeout_ms` hay chỉ là tên đủ với
địa chỉ `"host:port"` + timeout? Theo lệnh: gap kiểu ⇒ **KHÔNG** tự mở rộng API net/SPEC
(VD-289); blast radius lớn ⇒ **DỪNG HOLD**. Builder dừng ở đây: **0 dòng mã đổi**, không test mới,
không chạy `vis-diff` (`lech` = N/A khi 0 đổi mã), không đụng sổ nợ/DECISIONS/QUEUE, không merge/push.

## 4. Cổng xác nhận (`/home/ps/vislogs/st340a-gate-20261128T170713Z.log`)

| Kiểm | Kết quả |
|---|---|
| Build binary repro (1.100.0, jobs=2, TMPDIR đĩa) | `BUILD_EXIT=0`, sha binary `decdc567…c341c9e` |
| Repro 12 ca × 2 engine + sha binary + đối chứng `check` permissive | GAP `VS0501`/`VS0401` tái lập; 4 vế kia xanh/interp≡VM byte-bằng |
| `./vis-dev gate --fast` | **PASS**, `GATE_EXIT=0` — `fmt/clippy/luật R1..R10/DAG 5 tầng + self-test/toolchain/release/self-test case âm/explain/báo cáo 37 báo cáo · 456 hàng QUEUE/build/doc-examples 31 khối (26 xanh + 5 đỏ đúng)/readme-examples` đều **OK** |
| L0 nextest | **3956/3956 passed, 4 skipped** (100,5 s, 0 failed) |
| R8 | **39/40** (`vis-cli/tests` cấp 1 = **8** ≤ 15; 0 tệp `.rs` cấp 1 mới) |
| `vis-diff` | **KHÔNG chạy** — 0 đổi mã; `lech` = N/A (VD-289) |

sha256 log gate: `9dc954fec43586c03986c0ccb73d3ad20a318002f0bd7ff8092f577e27290483`.
`git status --porcelain` rỗng trước và sau gate (0 đổi mã). Đĩa đầu/cuối **18 G → 11 G**.

## 5. Đề xuất Agent 0 (không tự áp)

Giữ `#23` **mở**, tách thành 2 quyết định:

1. **Chốt 4 vế đã xong** bằng VD mới/ghi chú sổ: `net.read` 3 đối số `(tay, tối_đa, timeout_ms)`;
   `read` trả `str` lossy; `is_open` đã bỏ; connect mặc định 1000 ms — repro §1 + mã §2.1/2.2.
2. **Quyết vế còn lại**: **(a)** hạ `std.net.connect` dạng đầy đủ — thêm entry registry + nhận diện
   tên `std.*` + tách `host`/`port` ở runtime/host + SPEC/API-STD + conformance, kèm `vis-diff`
   100k/gate 3 OS; hoặc **(b)** chốt dạng ngắn `use std.net` + `net.connect(addr[, timeout_ms])`
   là thiết kế có chủ đích (VD mới), coi cụm "chưa hạ" trong R11/R12 là **hết hạn** và đóng riêng
   vế đó. Builder không tự chọn; chờ A0.

---

### Phụ lục — sha256 nguồn/log repro

| Tệp | sha256 |
|---|---|
| `read3.vis` | `e0b4e508bb1854729d38309738e2a0819f02e7cca300f1428da72d396a162846` |
| `connect_full.vis` | `abe1208c0a83f4b4e058eeb44ae95e4caba76ab9a97f480fbb0364cc7b7f6b4a` |
| `connect_short3.vis` | `143ed798172a33c1356ead0dd55b4ec6fe495cb2750eb71268d6d729c181a12a` |
| `connect_timeout.vis` | `897b4d7ffb22cfcf46ae49183048631370216af00775412068c1a34651d11de2` |
| `is_open.vis` | `56dc5fcaed414c51bca9b61f024f42c0481f7d804e385e149ff13747b5e023fe` |
| `connect_default.vis` | `f1b7d2e3f72a318028f4de10170586a4390ac340155d1908e198cc949f38954e` |
| `/home/ps/vislogs/st340a-repro-final.log` | `36b0b9c4592756943023c4d9e58a0c4a3388b8385c611775b8511da55e451b6c` |
| `/home/ps/vislogs/st340a-build.log` | `05490ecaf619bf89c15b331d21b17fd4a4cdbd2aecb465cbed1c016b9b0b537f` |
| `/home/ps/vislogs/st340a-gate-20261128T170713Z.log` | `9dc954fec43586c03986c0ccb73d3ad20a318002f0bd7ff8092f577e27290483` |
