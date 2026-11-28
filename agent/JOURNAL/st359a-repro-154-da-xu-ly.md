<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-359a — Repro-first `#154`: tầng kiểu `Option`/`Result` dựng sẵn (VD-208 chốt **A**) — **đúng thiết kế**, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st359a`, worktree `/home/ps/viswt/st359a`, HEAD
  `57a1e31231bfb3f9fd657c205ed1d9ca99124822` (`[ST-00] VD-378: chot Song 47 ... + VD-379 mo Song 48`).
  Nền giao `aeaedfa3` (`[ST-00] QUEUE: them 4 hang ST-359a..d (VD-379)`) là **con trực tiếp** của
  HEAD; `main` hiện `c378afad` (HEAD **behind 3**, **ahead 0**) do các commit QUEUE/docs của A0 —
  **không** merge/rebase/push theo lệnh. `git diff --stat main...HEAD` rỗng ⇒ **0 dòng mã sản phẩm**
  trên nhánh. **Không** đụng repo chính, **không** merge/push/tag.
- **Lane**: journal này nằm trong repo; mọi driver/log **ngoài repo** (R7):
  `/home/ps/vislogs/st359a-repro-154-audit.log` (sha256
  `49cc5ebfc4243b6ccc2277d218a13bdcaa818efc6785cac5377968d06ca4a7a7`),
  `/home/ps/vislogs/st359a-gate-20261129T000000Z.log` (sha256
  `bc00b6884cd806f1cd5f576b191f5d63a3ec08a1c67ca0f4131258633e968afd`).
  `TMPDIR` đĩa riêng (không tmpfs) `/home/ps/vistmp/st359a/gate-tmp`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **0 test mới**, **không** chạy
  `vis-diff` (không đổi mã — theo lệnh), **không** build nặng/ssh, **không** đụng
  `agent/SO-NO.md` (`#154` giữ nguyên để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`.
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0` từ `/home/ps/.cargo/bin` với
  `RUSTUP_TOOLCHAIN=1.100.0`; `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vistmp/st359a/gate-tmp`. Đĩa **13 G → 7,7 G** sau gate (> ngưỡng dừng 5 G ⇒
  **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro / audit — nguồn nợ, quyết định và hiện trạng mã

Repro stdout đầy đủ: `/home/ps/vislogs/st359a-repro-154-audit.log`.

**Nguồn nợ** `agent/SO-NO.md:446`: *"**#154** thêm bởi **VD-208** (phương án B, không xếp lịch)
(18/11)"*. VD-208 (`agent/DECISIONS.md:1211`) viết rõ: *"**Phương án B** thành nợ mới, trạng thái
'không xếp lịch'. Chỉ mở lại khi có tính năng thật sự cần (ví dụ người dùng viết `impl` trait cho
Option). Ghi luôn chi phí và rủi ro ... (1 đến 2 ngày, 10 đến 20 golden đổi byte, hop_nhat chậm
thêm)"*. VD-208 (`DECISIONS.md:1194-1198`) chốt **A**: *"Tầng chạy (`Value::Enum`) giữ như ST-217.
Tầng kiểu giữ `Type::Opt` và kiểu dựng sẵn"*; tiêu chí là **hành vi người dùng quan sát được giống
enum khai trong std**, còn **cách cài đặt bên trong trình kiểm kiểu không bắt buộc**.

| # | Đối tượng audit | Bằng chứng trong worktree | Khớp VD-208 A? |
|---|---|---|---|
| 1 | `vis-hir/src/ty.rs` — `enum Type` | Có sẵn `Opt(Box<Type>)` và `Result(Box<Type>, Box<Type>)` **như biến thể dựng sẵn** cạnh `Int`/`Str`/`List`/`Map`; `is_opt()`, `skip_opt()`, `builtin(name)` xử lý trực tiếp. **Không** có bảng kiểu nội hàm hay intern lazy cho `Option`/`Result`. | **Có** |
| 2 | `vis-hir/src/stdlib/ty.rs` — `Ty` const-friendly | Các biến `OptInt`/`OptStr`/`OptFloat`/`OptListStr`/`ResultIntErr`/`ResultOptStrErr` … hạ qua `sang_type()` thành `Type::Opt`/`Type::Result`. Đây là **kiểu dựng sẵn** trong chữ ký `std.*`, không phải interner. | **Có** |
| 3 | `vis-types/src/lower/generic.rs` — chỗ duy nhất có `intern` | `Hop[int]`/`Or[int, str]` ⇒ `RecId`/`EnumId` riêng — intern **instantiation generic của kiểu người dùng**, hành vi bình thường. **Không** phải "bảng kiểu nội hàm + intern lazy" của phương án B cho `Option`/`Result`. | **Có** (không có B) |
| 4 | `vis-core/src/value/mod.rs:113,158` — tầng chạy | `pub enum Value` có `Enum(Rc<VisEnum>)` thật; dựng `Some`/`None`/`Ok`/`Err` bằng `Value::Enum(...)`. | **Có** |
| 5 | `docs/SPEC.md:383,417-434` | §4.1 "`T?`, `Result[T, E]`, `Error`, `AnyError`" là **kiểu dựng sẵn**; "`Option[T]` tương đương `T?`; `Result[T, E]` là enum thật"; §4.3 liệt `Result[T, E]`/`Option[T]` vào kiểu dựng sẵn. | **Có** |
| 6 | `docs/ViScript-thiet-ke.md:862` | Dòng 818 cũ đã sửa theo VD-208: *"Option/Result hành xử như enum std — tầng chạy là enum thật; trình kiểm kiểu xử lý như kiểu dựng sẵn để hiển thị `T?` và suy luận nhanh (VD-208)"*. | **Có** |
| 7 | `agent/API-STD.txt` | Chữ ký dùng `Result[_, Error]` với `Error` = bản ghi dựng sẵn (VD-222), `sqlite.schema_sql → Result[str?, Error]`; không có dấu vết bảng kiểu nội hàm. | **Có** |
| 8 | 4 ca khoá VD-208 | (1) `match` thiếu nhánh `VS0402`: `vis-types/tests/types_it/exhaustive.rs` (thiếu `None`/`Err`); (2) `Some`/`Ok` dùng như hàm, gán biến + `xs.map(Some)`, **cả interp lẫn VM**: `vis-cli/tests/lang_it/vd_208.rs::ctor_dung_nhu_ham_ca_hai_duong`; (3) không che tên toàn cục: `tests/vd_204.rs` (được trỏ ở `vd_208.rs:6`); (4) hover/error giữ `int?`: `tests/lsp.rs::lsp_hover_option_in_int` (`vd_208.rs:7`) + `hir.rs:541` (`Type::Opt(int).to_string() == "int?"`). | **Có** |

Mọi ca trên đều nằm trong L0 test và **xanh** trong cổng mục 3.

## 2. Kết luận: **đúng thiết kế VD-208 A** ⇒ KHÔNG sửa mã/SPEC

1. Tầng kiểu đang dùng **`Type::Opt` + `Type::Result` + kiểu dựng sẵn** (`Ty` const-friendly), đúng
   câu VD-208 chốt A. Tầng chạy là `Value::Enum` enum thật, đúng ST-217.
2. **Phương án B (bảng kiểu nội hàm + intern lazy) bị bác và KHÔNG được cài đặt** trong mã. Đây không
   phải gap/lỗi: `#154` là **nợ "không xếp lịch"** ghi nhận phương án bị bác, chỉ mở lại khi có tính
   năng thật sự cần (vd `impl` trait cho `Option`) — hiện **không có** tính năng đó.
3. SPEC/thiết kế/API-STD đã đồng bộ với A; dòng 818 của thiết kế đã sửa từ thời ST-217.
4. Theo lệnh: **không tự đổi kiểu/SPEC, không tự đóng sổ nợ**. Chỉ audit + gate + journal + đề xuất A0.

## 3. Cổng (bắt buộc, không đổi mã ⇒ không diff)

`./vis-dev gate --fast` với `TMPDIR` đĩa riêng, `CARGO_BUILD_JOBS=2`
(2026-11-28T21:55:12Z → 21:59:57Z UTC, 285 s):

| Bước | Kết quả |
|---|---|
| `fmt` / `clippy` / `luật R1..R10` / `DAG 5 tầng` / `DAG self-test` / `toolchain` / `release` / `self-test case âm` / `vis explain` / `build` / `doc-examples` / `readme-examples` / `báo cáo fixtures` | **OK** (từng dòng `--- …: OK` trong log) |
| `report-check` | **PASS** (37 báo cáo, 532 hàng QUEUE phủ đủ) |
| `L0 test` (cargo-nextest song song + doc-test) | **3965 tests run: 3965 passed (2 slow), 4 skipped**, `Summary [130.290s]` |
| `vis-dev gate --fast` | **PASS** — `GATE_EXIT=0` (`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`) |
| `git status --short` sau gate | sạch trước khi thêm journal; gate không sinh diff mã |
| R8 | **39/40** tệp `.rs` cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/` (≤40); `crates/vis-cli/tests` = **8** (≤15) |

Log: `/home/ps/vislogs/st359a-gate-20261129T000000Z.log`. **Không** chạy
`VIS_DIFF_N=100000 ./bin/vis-diff` (0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM);
**không** fuzz/soak/ssh. `git diff --stat main...HEAD` rỗng trước và sau gate.

## 4. Đề xuất A0 (VD-279/VD-289 — Builder chỉ đề xuất, không tự đóng)

- **Đóng `#154`** trong `agent/SO-NO.md` với nhãn **"đúng thiết kế VD-208 A / phương án B bị bác —
  kèm caveat"**: tầng kiểu đã giữ `Type::Opt` + kiểu dựng sẵn từ ST-217; tầng chạy `Value::Enum`;
  4 ca khoá VD-208 đều có test xanh. `#154` là nợ ghi nhận **phương án bị bác**, không phải việc cần
  làm — đóng là hợp lý **nếu A0 xác nhận không có tính năng nào cần `impl` trait cho `Option`**.
- **Caveat bắt buộc khi ghi nhãn**: (a) **KHÔNG** tự đổi kiểu/SPEC — phương án B (bảng kiểu nội hàm
  + intern lazy) vẫn bị bác theo VD-208; chỉ mở lại khi có tính năng thật sự cần, với chi phí ước lượng
  1–2 ngày / 10–20 golden đổi byte / `hop_nhat` chậm thêm; (b) "hành xử như enum std" là **tiêu chí
  quan sát được**, không phải yêu cầu cài đặt enum nội bộ — đừng đọc nhầm thành "tầng kiểu phải là
  EnumDef thật"; (c) 0 dòng mã đổi trong ST-359a ⇒ không có ca test mới hay diff hành vi để đối chứng
  — chỉ audit tĩnh + gate xanh; (d) `intern` trong `lower/generic.rs` là cho generic user-type,
  **không** phải phương án B, đừng nhầm khi audit lần sau; (e) HEAD nhánh behind `main` 3 commit
  QUEUE/docs-only — A0 merge theo luồng thường lệ, **không** tự rebase ở đây.
- Không bump `SPEC`, không mở VD/số mới; A0 quyết trong Sóng 48 theo luồng chốt thường lệ.

## 5. Bàn giao

- Commit: `[ST-359a] journal: #154 da xu ly` (chỉ tệp journal này).
- Repro: `/home/ps/vislogs/st359a-repro-154-audit.log` — **đúng phương án A (VD-208)**; B bị bác, không cài đặt.
- Gate: `/home/ps/vislogs/st359a-gate-20261129T000000Z.log` — PASS **3965/3965, 4 skip**, exit 0.
- Disk cuối **7,7 G** (> 5 G) ⇒ không HOLD. Không merge/push, repo chính nguyên vẹn.
