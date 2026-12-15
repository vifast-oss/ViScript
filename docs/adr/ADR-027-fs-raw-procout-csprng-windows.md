<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-027 — `fs.read_raw`/`fs.write_raw`, bản ghi `ProcOut` (`proc.run_out`/`run_with_out`) & CSPRNG Windows

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-897` (Agent 0, 2026-12-15); thi công `ST-873` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-873`); [`ADR-015`](ADR-015-csprng-crypto-random.md) (PA-B gọn); `VD-129`/`R10` (freeze `API-STD.txt`) |
| **Phạm vi** | **Additive**: `API-STD` **420 → 424** (thêm 4 hàm), module giữ **27**; thêm **1** bản ghi dựng sẵn `ProcOut` (`RecId(3)`) + 2 biến thể `Ty` (`ProcOut`, `ResultProcOutErr`); **0** `API-CODES` mới (`59`); **0** package Cargo mới (ring đã có trong workspace/lock), **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

---

## 1. `std.fs` — API byte thô dùng `bytes` thật

| `StdId` | Tên & chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `FsReadRaw` | `fs.read_raw(str) -> Result[bytes, Error]` | Đọc toàn bộ tệp thành `bytes` thật (`Value::Bytes`, không phải `list[int]`); thiếu tệp/lỗi I/O ⇒ `Err(Error)` dữ liệu; ra ngoài `cap`/symlink ⇒ trap `VS0604`. |
| `FsWriteRaw` | `fs.write_raw(str, bytes) -> Result[(), Error]` | Ghi/cắt tệp và ghi đúng nội dung `bytes`; lỗi I/O ⇒ `Err(Error)`; ngoài `cap` ⇒ `VS0604`. |

**Tương thích**: giữ nguyên `fs.read_bytes`/`fs.write_bytes` (`list[int]`) làm API di sản; `read_raw`/`write_raw`
liên kết trực tiếp với `HostFs::read_bytes`/`write_bytes` (lớp host đã dùng `Vec<u8>` sẵn) nên không thêm
syscall/cap mới. Lỗi host được `hop_nhat_fs` đổi: `DAU_QUYEN` ⇒ trap `VS0604`, còn lại ⇒ `Result.Err`.

## 2. `std.proc` — bản ghi dựng sẵn `ProcOut` & hai hàm trả record

| `StdId` | Tên & chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `ProcRunOut` | `proc.run_out(str, list[str], str) -> Result[ProcOut, Error]` | Cùng ngữ nghĩa `proc.run` (argv trực tiếp không shell, exit ≠ 0 vẫn `Ok`), nhưng trả record `ProcOut`. |
| `ProcRunWithOut` | `proc.run_with_out(str, list[str], str, str, map[str,str]) -> Result[ProcOut, Error]` | Cùng ngữ nghĩa `proc.run_with` (thêm `cwd` + `env`), trả record `ProcOut`. |

`ProcOut` là bản ghi dựng sẵn, **không** phải prelude toàn cục:
`ProcOut { code: int, stdout: str, stderr: str }` (`code == 0` tương đương `ok` cũ; bỏ trường chuỗi `ok`).
Thứ tự dựng: sau `Error`/`RowSet`/`Span` ⇒ `RecId(3)` trên `.vis`. Trên `.vish` (có prelude
`FileEntry`/`FileEntryLong`/`ProcEntry`), `declare_kieu_dung_san` được gọi **trước** `dang_ky_prelude`
để `Error`/`RowSet`/`Span`/`ProcOut` vẫn giữ `RecId(0..=3)` khớp `Ty::sang_type()`.

**Tương thích & hành vi**: giữ nguyên `proc.run`/`proc.run_with` trả `map[str,str]`. Cả hai hàm mới
cần `cap[Proc]`/host (thiếu ⇒ `VS0604`), frame `async` ⇒ `Err` dữ liệu (không fallback blocking),
`--no-extern` tắt host ⇒ `VS0604`; lỗi trap khác `VS0604` ⇒ `Err(Error)` dữ liệu.

## 3. CSPRNG trên Windows

- Thêm feature optional `windows-csprng = ["dep:ring"]` trong `vis-runtime`; dependency `ring` chỉ bật
  target `cfg(windows)`, optional (không kéo vào build Linux/macOS/WASI); `vis-cli` default features bật
  `windows-csprng` để binary phát hành có CSPRNG Windows; cross-check `vis-targets` không kéo ring.
- `doc_ngau_nhien` dùng `ring::rand::SystemRandom` khi `cfg(all(windows, feature = "windows-csprng"))`,
  giữ `/dev/urandom` trên Unix; nền còn lại (WASI/không bật feature) giữ trap `VS0604`.
- `ring` đã nằm trong `Cargo.lock` của workspace (dùng cho kiểm chữ ký gói) ⇒ **0 package mới**,
  `0 unsafe` trong mã dự án. Ngữ nghĩa 3 hàm `crypto.random_bytes`/`random_token`/`uuid_v4` không đổi:
  miền `1..=65536`, lỗi nguồn ⇒ `Err`, nền không hỗ trợ ⇒ `VS0604`.
- Gỡ skip `crypto_random.vis` trên Windows trong `stdlib_it/stdlib.rs`; test parity CLI chạy cả hai engine.

## 4. Ảnh hưởng API freeze & tài liệu

- `agent/API-STD.txt`: **420 → 424** dòng, module giữ **27** (`fs`, `proc` đã tồn tại). Regen bởi
  Agent 0/người được uỷ quyền theo `VD-129` (`VIS_FREEZE_REGEN=1 cargo test -p vis-conformance --test lib_api_it api_dong_bang`).
- `agent/API-CODES.txt`: **không đổi** (59); không thêm mã lỗi (dùng `Error` dữ liệu và `VS0604` sẵn có).
- Khoá đếm cập nhật cùng commit code: `stdid_tests.rs`/`stdlib_ty.rs` (424), `host_parity` `HOST_69` (105 → 107,
  thêm `fs.read_raw`/`fs.write_raw` + ca parity).

## 5. Phương án & lý do chọn

- **Vì sao thêm `fs.read_raw`/`write_raw` thay vì đổi `read_bytes`/`write_bytes`**: giữ tương thích di sản
  (`list[int]`) trong khi người dùng mới có `bytes` thật (tránh chi phí chuyển đổi và mơ hồ kiểu).
- **Vì sao thêm bản ghi `ProcOut` thay vì đổi `proc.run`**: thay map chuỗi bằng record có kiểu trường
  thật (`code: int`) mà không phá mã cũ; đánh đổi là thêm `RecId` dựng sẵn và phải giữ thứ tự với `.vish`.
- **Vì sao PA-B gọn (`ring` chỉ Windows)**: đáp ứng nhu cầu thật trên Windows mà không phá luật "1 dep ngoài"
  mới (ring đã nằm trong lock) và không kéo dependency vào WASI/Linux.

## 6. Kế hoạch test (đỏ-trước)

1. `st873_read_raw_write_raw_parity`: ghi byte `\x00\xffAB`, đọc lại hex/độ dài/starts_with, cắt tệp khi ghi đè,
   đọc tệp thiếu ⇒ `Err`, parity `--interp` ≡ `--vm`.
2. `st873_proc_out_parity`: `proc.run_out` exit 0/≠0, `proc.run_with_out` cwd/env, truy cập `o.code`/`o.stdout`/`o.stderr`,
   tham số `ProcOut` và parity hai engine.
3. `st873_crypto_random_parity`: `random_bytes` 16, `random_token`, `uuid_v4` cả hai engine; chạy trên Windows với
   `windows-csprng`.
4. `st873_vish_procout_thu_tu_record_dung_san`: `vis check` tệp `.vish` có `cmd` dùng `proc.run_out` + `o.stdout`
   (chống lệch `RecId` do prelude).
5. `host_parity::fs`: thêm lời gọi thật `fs.write_raw`/`fs.read_raw` + cập nhật kỳ vọng `walk_n`.

## 7. Rủi ro & giảm thiểu

| Rủi ro | Giảm thiểu |
|---|---|
| `ProcOut` lệch `RecId` trên `.vish` do prelude | Dựng builtin trước `dang_ky_prelude` + test `vis check` `.vish` |
| Ring kéo dependency vào build không-Windows | Optional + target `cfg(windows)`; feature chỉ default ở `vis-cli`; test cross-check |
| Windows thiếu nguồn khi không bật feature | `co_csprng()` giữ trap `VS0604`, giống WASI |
| Lặp biến đổi 420 → 424 lệch sổ | `vis-state-check` khoá mọi anchor + `api_dong_bang` khoá freeze |
