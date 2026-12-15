<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-028 — Streaming I/O O(1) RAM: `fs.read_lines_stream`, `csv.stream`, `json.decode_lines_stream`

| Trường | Giá trị |
|---|---|
| **Trạng thái** | **`ACCEPTED`** — chốt bởi `VD-898` (Agent 0, 2026-12-15); thi công `ST-874` |
| **Căn cứ** | `VD-892` §Pha 4B (`ST-874`); [`ADR-024`](ADR-024-grouped-use-and-pub-test.md) (`use std/...`); `VD-897`/`ADR-027` (host streaming nền) |
| **Phạm vi** | **Additive**: `API-STD` **424 → 427** (thêm 3 hàm), module giữ **27**; **0** `API-CODES` mới (`59`); **0** package Cargo mới, **0** `unsafe`; giữ `VBC1 VERSION = 2`, `Value = 32 B` |

---

## 1. API mới

| `StdId` | Tên & chữ ký (`API-STD.txt`) | Ngữ nghĩa chuẩn tắc |
|---|---|---|
| `FsReadLinesStream` | `fs.read_lines_stream(str) -> Result[stream[str], Error]` | Mở tệp qua host **một lần** (cùng `FsGuard`/openat2/`O_NOFOLLOW`/cap như `fs.read_lines`), trả stream lười từng dòng — bỏ `\r` cuối dòng, không sinh dòng rỗng cuối, cùng ngữ nghĩa `chia_dong`/`fs.read_lines`. Thiếu tệp/lỗi mở ⇒ `Err(Error)`; vi phạm cap/symlink/thoát gốc ⇒ trap `VS0604`; lỗi đọc/UTF-8 **giữa luồng** ⇒ trap `VS0501` tại lần kéo. |
| `CsvStream` | `csv.stream(str) -> Result[stream[list[str]], Error]` | Mở tệp CSV qua host như trên rồi giải mã lười từng bản ghi RFC 4180 (quote kép, `""`, CRLF/LF, BOM đầu tệp, field chứa dấu phẩy/xuống dòng nhiều dòng). Mỗi phần tử stream là một bản ghi `list[str]`. Lỗi mở ⇒ `Err`; lỗi cú pháp CSV/quote chưa đóng **giữa luồng** ⇒ trap `VS0501` (hàng trước lỗi đã phát vẫn giữ — khác `csv.parse` all-or-nothing). |
| `JsonDecodeLinesStream` | `json.decode_lines_stream(str) -> Result[stream[Json], Error]` | Mở tệp NDJSON qua host rồi giải mã lười từng dòng strict (`decode_strict_boc`); bỏ dòng trắng/toàn khoảng trắng; lỗi nêu **dòng vật lý 1-based** (`dòng N`), trap `VS0501` giữa luồng; dòng trước lỗi đã phát. |

## 2. Thi công (O(1) RAM & bảo mật)

- `vis-core::host::FsHost::open_lines(&mut self, p) -> Result<Box<dyn LineReader>, String>`: host trả
  reader sở hữu fd đã mở; `vis-host-native::Runner` dùng `BufReader<File>` (RAM hằng số theo bộ đệm
  `BufReader`, không nạp cả tệp), `FsGuard` ưu tiên `quyen_mo::mo_doc_dong` (openat2
  `RESOLVE_BENEATH|RESOLVE_NO_SYMLINKS` / `O_NOFOLLOW` từng thành phần), fallback cap/mock giữ
  `kiem_fs_canon` + `HostFs` (`VecLines`); `WasiFs`/`FsMock` phục vụ qua `VecLines` (WASI giữ
  preopen; mock tất định).
- `vis-core::value::stream::StreamSrc` thêm `Lines { reader }`, `JsonLines { inner, line_no, done }`,
  `CsvRows { inner, state, done }`; `Value` vẫn 32 B (`Stream(Rc<RefCell<VisStream>>)`).
- `vis-runtime::builtin::stream_pull` tách tệp riêng (R1-mềm), nhận `host`/`span`, trả lỗi giữa luồng
  thành trap `VS0501` và đánh dấu `done`; stream `List/Set/Range` không đổi.
- Máy trạng thái CSV lười trong `stream_pull.rs` cùng luật `csv.parse_with`; NDJSON lười trong
  `stream_pull.rs` dùng `vis_core::json::decode_strict_boc`.

## 3. Kiểm chứng

- `crates/vis-cli/tests/stdlib_it/st874_stream_io.rs` (4 ca, parity interp ≡ VM): dòng CRLF/rỗng/
  không newline cuối/tệp rỗng/tệp thiếu, `take(3)` và `count()` trên 20.000 dòng, CSV quote nhiều
  dòng + `""`, NDJSON bỏ dòng trắng + lỗi dòng 2, cap/symlink ⇒ `VS0604`.
- `[ST-00]` cập nhật `agent/API-STD.txt` (427/27) sau `VD-898`; cổng `gate --fast`, `vis-diff 100k`
  (`lech=0`), clippy workspace, `vis-targets --wasm`.
