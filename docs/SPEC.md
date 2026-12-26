<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# SPEC — Đặc tả ngôn ngữ ViScript

**Trạng thái:** đặc tả chuẩn tắc cho **ViScript `v0.54.0`** (2026-12-26; bản **cache literal vô hướng + đường nhanh `x = x + rhs`**, không đổi API/ABI; API không đổi so với `v0.53.0`, additive, không phá vỡ tương thích, không `vis migrate`; **chỉ tag `v0.43.0`, không tag `1.0.0`**; `API-STD = 665` hàm / **35 module**, mô hình lỗi `665 = 273 Result + 70 Option + 322 không kênh`, `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` tương thích V1/V2, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (ngoại lệ lịch sử `regex-lite` + `signal-hook-registry` qua `tokio/signal` theo ADR-043); lịch sử `v0.42.0` (2026-12-26, `663/35`, `bytes.chunks`/`bytes.windows`), `v0.41.0` (2026-12-26, `661/35`, `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`), `v0.40.0` (2026-12-26, `657/35`, `bytes.is_empty`/`repeat`/`reverse`), `v0.39.0` (2026-12-25, `654/35`, `bytes.is_ascii_*` lớp phân loại), `v0.38.0` (2026-12-25, `648/35`, `bytes.is_ascii*`), `v0.37.0` (2026-12-25, `643/35`, `bytes.split_terminator`), `v0.36.0` (2026-12-25, `642/35`, `bytes.split_inclusive`), `v0.35.0` (2026-12-25, `641/35`, `bytes.rsplitn`), `v0.34.0` (2026-12-25, `640/35`, `bytes.count_ignore_ascii_case`), `v0.33.0` (2026-12-25, `639/35`, `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`), `v0.32.0` (2026-12-25, `637/35`, `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`), `v0.31.0` (2026-12-25, `635/35`, `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`), `v0.30.0` (2026-12-25, `632/35`, `bytes.splitn`/`bytes.replace_n`), `v0.29.0` (2026-12-25, `630/35`, `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`), `v0.28.0` (2026-12-25, `627/35`, `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`), `v0.27.0` (2026-12-25, `624/35`, `bytes.last_index_of`/`contains`/`count`), `v0.26.0` (2026-12-25, `621/35`, `bytes.trim`/`trim_start`/`trim_end`), `v0.25.0` (2026-12-25, `618/35`, `bytes.rsplit`/`replace_first`/`replace_last`), `v0.24.0` (2026-12-25, `615/35`, `bytes.join`/`split_once`/`rsplit_once`), `v0.23.0` (2026-12-25, `612/35`, `bytes.split`/`replace`), `v0.22.0` (2026-12-25, `610/35`, Base64 URL-safe cho `str`), `v0.21.0` (2026-12-25, `608/35`, mức nén `std/compress`), `v0.20.0` (2026-12-25, `605/35`, DEFLATE thô RFC 1951), `v0.19.0` (2026-12-25, `603/35`, base64 URL-safe bytes & tối ưu mã hoá), `v0.18.0` (2026-12-25, `601/35`, HTTP response bytes & base64 decode), `v0.17.0` (2026-12-25, `599/35`, HTTP request bytes), `v0.16.0` (2026-12-25, `597/35`, HTTP nhị phân/multipart), `v0.15.0` (2026-12-21, `594/35`), `v0.14.0` (2026-12-19, `565/34`), `v0.13.0` (`502/34`), `v0.12.0` (`461/29`), `v0.7.0` (`457/29`); xem [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)) đồng bộ tới **bản phát hành `v0.43.0`**. Tệp này mô tả **hành vi thực tế của `v0.43.0` hiện hành**; các hạng mục chỉ mới ở mức thiết kế hoặc non-goal **không** thuộc đặc tả chuẩn tắc và được liệt kê riêng ở §12.

**Thứ tự nguồn sự thật** (khi tệp này lệch): (1) mã + test trong repo; (2) [`SPEC-lex.md`](SPEC-lex.md)
cho từ vựng; (3) tệp này; (4) [`ViScript-thiet-ke.md`](ViScript-thiet-ke.md) (đích thiết kế).
Các từ **PHẢI**, **KHÔNG**, **NÊN** là yêu cầu chuẩn tắc. "Hiện thực" nghĩa là hành vi của
`crates/` ở bản phát hành `v0.43.0` (2026-12-26), không phải ý định thiết kế.

**Quy ước vị trí:** mọi offset là **byte** trong văn bản đã NFC; `line` 1-based; `col` đếm theo
**Unicode scalar**, 1-based; tab được tính **4 cột** (và phát `VS0107`).

**Tóm tắt lịch sử mốc phát hành `v0.12.0` (kế thừa `v0.11.0`; Module v2.1 `/`, `pub(pkg)`/`pub` + khoá cổng `entry`, hệ sinh thái gói v2; kiểu `path` + `PathLike` cho stdlib, website render toàn bộ `docs/` kèm tìm kiếm 5 ngữ, LSP/REPL mở rộng, tối ưu hiệu năng có đo, vá TOCTOU fsio và reset VM fuel; không đổi API/ABI/format):** `set[T]` (literal `set{...}`, 13 phương thức), `stream[T]` kéo lười (**8** phương thức lõi), ràng buộc generic `[T: Trait + ...]`, 23 phương thức lõi `Option`/`Result` (bao gồm `ok_or`/`or`/`get_or`/`and_then`/`or_else`/`map_err`), sugar `bytes`, pipe `|>` đa đối số + `_`, `with` lồng đường dẫn, format spec mở rộng, nối dòng `.method()`/`?.method()`, `in`/`not in`, cắt lát `xs[a..b]`/`..b`/`a..`/`a..=b`, `Config()` mặc định + unit variant theo `expect`, REPL v2, chẩn đoán đa ngữ `MsgId`, `dyn Trait`/`list[dyn Trait]` (0 `unsafe`), `Error.span: Span?`, `chan[T](0)` + `StealPool`, `--strict-caps` & `NamePolicy::Strict`, `vis.toml` + MVS + `vis.lock` v4 + Ed25519/SumDB fail-closed (`VS0708`), `VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V2 = 2`, `API-STD = 461` hàm / 29 module (tại `v0.12.0`; lịch sử; `v0.13.0`: 502/34), `API-CODES = 59`. Delta so với `v0.7.0` (457/29): thêm `proc.spawn_with`, `bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`; bỏ `path.is_abs` (dùng `path.is_absolute`); bổ sung kênh cập nhật `visup` ký Ed25519 fail-closed, `--allow-downgrade`/`--require-sign`, HTTP/1.1 server keep-alive/chunked, store lock. Các mốc hậu `v0.6.0` đã có trên `main`: `http.resp_bytes`, `fs.read_raw`/`write_raw`, `proc.run_out`/`run_with_out` (`ProcOut`), streaming I/O (`fs.read_lines_stream`/`csv.stream`/`json.decode_lines_stream`), `std/bit` + endian `bytes`, `sqlite.transaction`/`as_bool`/`row_map`, `fs.temp_dir`/`temp_file`, `proc.spawn`, `std/term`, `time.monotonic_ns`, `assert_eq`/`assert_ne`/`assert_err`, `bench fn`/`vis bench`, CSPRNG Windows (ring), HTTP server nhiều kết nối, HTTP async đủ method, timer hợp tác, `scope:` có cấu trúc, `spawn` closure, `async trait`, `spawn d.m()`, 9/12 bài benchmark thắng Python runtime (`R174`), `visup`.

**Bản phát hành `v0.54.0` (2026-12-26; chỉ tag `v0.54.0`, không tag `1.0.0`):** `API-STD = 665` hàm / **35 module** (`665 = 273 Result + 70 Option + 322 không kênh` — **không đổi API** so với `v0.53.0`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631, ghim `rusqlite =0.37.0`. Bản `v0.54.0` là bản **cache literal vô hướng + đường nhanh `x = x + rhs`** (`lit_cache: FnvMap<usize, Value>` theo địa chỉ HIR cho `Int`/`Float`/`Bool`/`Char`/`Size`/`Duration`/`Percent`; Str/Bytes/Path giữ giải mã mỗi lần; fast path `x = x + rhs` trong `HStmt::Assign` giữ thứ tự `vao_expr(Bin)` → `vao_expr(lhs)` → nạp ô → eval RHS → `checked_add`/fallback `builtin::bin` → charge → quyền ghi → chèn → `ghi_ngoai`; VM không đổi; đo A/B binary release 11 cặp interp: `listbench47` `132 → 126 ms` −4,55%, `showbench46` −1,15% không tuyên bố, `opt-bench`/`mapbench` 0,00%, stdout khớp; `ST-1595`, `ADR-085`); tài liệu 5 ngữ/upgrade guide `docs/vi/nang-cap-0.53-len-0.54.md` (`ST-1596`). **Non-goal:** không thêm API mới, không đổi semantics; chưa cache literal chuỗi/bytes/path; chưa mở rộng `-`/`*`/`Div`/`Rem`/float/percent/field/map; `std/base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal của `v0.53.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.53-len-0.54.md`.

**Lịch sử — mốc phát hành `v0.42.0` (2026-12-26; chỉ tag `v0.42.0`, không tag `1.0.0`):** `API-STD = 663` hàm / **35 module** (`663 = 273 Result + 70 Option + 320 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631, ghim `rusqlite =0.37.0`. Bản `v0.42.0` là **`bytes.chunks`/`bytes.windows`** additive: thêm 2 hàm chia khối/cửa sổ trượt vào `std/bytes` — `chunks(data, size)` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; khối liên tiếp dài `size`, khối cuối ngắn hơn; đúng `slice::chunks`), `windows(data, size)` (`size <= 0` trap `VS0501`; `size > len` ⇒ `[]`; cửa sổ trượt chồng nhau trái→phải; đúng `slice::windows`); vượt `MAX_LIST_ELEMS` trap; byte nhị phân thật, không kênh lỗi, không trần mới (`ST-1559`, `ADR-073`); tài liệu 5 ngữ/reference 5 ngữ 663/35 + upgrade guide `docs/vi/nang-cap-0.41-len-0.42.md` (`ST-1560`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode, chưa streaming/iterator cho `chunks`/`windows`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.41.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.41-len-0.42.md`.

**Lịch sử — mốc phát hành `v0.41.0` (2026-12-26; chỉ tag `v0.41.0`, không tag `1.0.0`):** `API-STD = 661` hàm / **35 module** (`661 = 273 Result + 70 Option + 318 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631, ghim `rusqlite =0.37.0`. Bản `v0.41.0` là **`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`** additive: thêm 4 hàm tiền tố/hậu tố vào `std/bytes` — `remove_prefix`/`remove_suffix` (khớp ⇒ phần còn lại; không khớp/rỗng ⇒ nguyên data; không lỗi), `strip_prefix`/`strip_suffix` (`bytes?`: `Some(phần còn lại)`/`None`; rỗng ⇒ `Some(data)`); đơn vị byte, nhị phân thật, không trần mới (`ST-1556`, `ADR-072`); tài liệu 5 ngữ/reference 5 ngữ 661/35 + upgrade guide `docs/vi/nang-cap-0.40-len-0.41.md` (`ST-1557`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.40.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.40-len-0.41.md`.

**Lịch sử — mốc phát hành `v0.40.0` (2026-12-26; chỉ tag `v0.40.0`, không tag `1.0.0`):** `API-STD = 657` hàm / **35 module** (`657 = 273 Result + 68 Option + 316 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631, ghim `rusqlite =0.37.0`. Bản `v0.40.0` là **`bytes.is_empty`/`repeat`/`reverse`** additive: thêm 3 hàm vào `std/bytes` — `bytes.is_empty(bytes) -> bool` (rỗng ⇔ `true`), `bytes.repeat(bytes, int) -> bytes` (`n < 0` trap `VS0501`; rỗng ⇒ `b""` mọi `n >= 0`; tổng vượt `MAX_BYTES` 10^7 ⇒ trap; quy ước `str.repeat`), `bytes.reverse(bytes) -> bytes` (đảo thứ tự byte, nhị phân thật); không kênh lỗi, không trần mới (`ST-1553`, `ADR-071`); tài liệu 5 ngữ/reference 5 ngữ 657/35 + upgrade guide `docs/vi/nang-cap-0.39-len-0.40.md` (`ST-1554`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.39.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.39-len-0.40.md`.

**Lịch sử — mốc phát hành `v0.39.0` (2026-12-25; chỉ tag `v0.39.0`, không tag `1.0.0`):** `API-STD = 654` hàm / **35 module** (`654 = 273 Result + 68 Option + 313 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631, ghim `rusqlite =0.37.0`. Bản `v0.39.0` là **`bytes.is_ascii_*` lớp phân loại** additive: thêm 6 vị từ ASCII trên `bytes` — `bytes.is_ascii_hexdigit` (`0-9A-Fa-f`), `is_ascii_lowercase` (`a-z`), `is_ascii_uppercase` (`A-Z`), `is_ascii_control` (`0x00..=0x1F`, `0x7F`), `is_ascii_graphic` (`0x21..=0x7E`), `is_ascii_punctuation` (graphic không chữ/số); không rỗng, mọi byte thuộc nhóm, Rust `u8::is_ascii_*`, không kênh lỗi, không trần mới, nhị phân thật (`ST-1550`, `ADR-070`); tài liệu 5 ngữ/reference 5 ngữ 654/35 + upgrade guide `docs/vi/nang-cap-0.38-len-0.39.md` (`ST-1551`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.38.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.38-len-0.39.md`.

**Lịch sử — mốc phát hành `v0.38.0` (2026-12-25; chỉ tag `v0.38.0`, không tag `1.0.0`):** `API-STD = 648` hàm / **35 module** (`648 = 273 Result + 68 Option + 307 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.38.0` là **`bytes.is_ascii*`** additive: 5 vị từ ASCII trên `bytes` — `bytes.is_ascii(bytes) -> bool` (mọi byte `< 0x80`; rỗng ⇒ `true`), `bytes.is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (không rỗng, mọi byte thuộc nhóm; Rust `u8::is_ascii_*`, whitespace = space/TAB/LF/FF/CR không gồm VT 0x0B; khớp quy ước `str.is_ascii*`); nhị phân thật kể cả `0x80..=0xFF`, không kênh lỗi, không trần mới (`ST-1547`, `ADR-069`); tài liệu 5 ngữ/reference 5 ngữ 648/35 + upgrade guide `docs/vi/nang-cap-0.37-len-0.38.md` (`ST-1548`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.37.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.37-len-0.38.md`.

**Lịch sử — mốc phát hành `v0.37.0` (2026-12-25; chỉ tag `v0.37.0`, không tag `1.0.0`):** `API-STD = 643` hàm / **35 module** (`643 = 273 Result + 68 Option + 302 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.37.0` là **`bytes.split_terminator`** additive: `bytes.split_terminator(bytes, bytes) -> list[bytes]` (tách trái→phải theo khớp không chồng, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep`; Rust `str::split_terminator` trên byte; `sep` rỗng theo bảng Rust; vượt `MAX_LIST_ELEMS` ⇒ trap); nhị phân thật, không kênh lỗi, không trần mới (`ST-1544`, `ADR-068`); tài liệu 5 ngữ/reference 5 ngữ 643/35 + upgrade guide `docs/vi/nang-cap-0.36-len-0.37.md` (`ST-1545`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; các non-goal HTTP/ngôn ngữ/tooling của `v0.36.0` giữ nguyên; soak 24h; chi tiết `docs/vi/nang-cap-0.36-len-0.37.md`.

**Lịch sử — mốc phát hành `v0.36.0` (2026-12-25; chỉ tag `v0.36.0`, không tag `1.0.0`):** `API-STD = 642` hàm / **35 module** (`642 = 273 Result + 68 Option + 301 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.36.0` là **`bytes.split_inclusive`** additive: `bytes.split_inclusive(bytes, bytes) -> list[bytes]` (tách trái→phải theo khớp không chồng, mỗi phần giữ `sep` ở cuối trừ phần cuối còn lại; như Rust `str::split_inclusive` trên byte; `sep` rỗng theo bảng Rust `str::split_inclusive`; `data` rỗng + `sep` khác rỗng ⇒ `[]`; vượt `MAX_LIST_ELEMS` ⇒ trap); không cấp phát thừa, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1541`, `ADR-067`); tài liệu 5 ngữ/reference 5 ngữ 642/35 + upgrade guide `docs/vi/nang-cap-0.35-len-0.36.md` (`ST-1542`). **Non-goal:** `std/bytes` chưa có `split_terminator`/charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.35-len-0.36.md`.

**Lịch sử — mốc phát hành `v0.35.0` (2026-12-25; chỉ tag `v0.35.0`, không tag `1.0.0`):** `API-STD = 641` hàm / **35 module** (`641 = 273 Result + 68 Option + 300 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.35.0` là **`bytes.rsplitn`** additive: `bytes.rsplitn(bytes, bytes, int) -> list[bytes]` (tách phải→trái tối đa `n` phần, trả theo thứ tự phải→trái như Rust `str::rsplitn` trên byte; `sep` rỗng theo bảng Rust `str::rsplitn`; `n < 0` trap `VS0501` nêu tên hàm; `n=0` ⇒ `[]`; `n=1` ⇒ `[data]`; vượt `MAX_LIST_ELEMS` ⇒ trap); không cấp phát thừa, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1538`, `ADR-066`); tài liệu 5 ngữ/reference 5 ngữ 641/35 + upgrade guide `docs/vi/nang-cap-0.34-len-0.35.md` (`ST-1539`). **Non-goal:** `std/bytes` chưa có `split_inclusive`/`split_terminator`/charset/chuẩn hoá Unicode; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.34-len-0.35.md`.

**Lịch sử — mốc phát hành `v0.34.0` (2026-12-25; chỉ tag `v0.34.0`, không tag `1.0.0`):** `API-STD = 640` hàm / **35 module** (`640 = 273 Result + 68 Option + 299 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.34.0` là **`bytes.count_ignore_ascii_case`** additive: `bytes.count_ignore_ascii_case(bytes, bytes) -> int` (số lần xuất hiện không chồng trái→phải theo `eq_ignore_ascii_case`; `needle` rỗng ⇒ `len(data)+1`, `b""` ⇒ `1`; không khớp/dài hơn ⇒ `0`); không cấp phát, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1535`, `ADR-065`); tài liệu 5 ngữ/reference 5 ngữ 640/35 + upgrade guide `docs/vi/nang-cap-0.33-len-0.34.md` (`ST-1536`). **Non-goal:** `std/bytes` chưa có tìm tất cả vị trí/charset/chuẩn hoá Unicode, `split_inclusive`/`split_terminator`/`rsplitn`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.33-len-0.34.md`.

**Lịch sử — mốc phát hành `v0.33.0` (2026-12-25; chỉ tag `v0.33.0`, không tag `1.0.0`):** `API-STD = 639` hàm / **35 module** (`639 = 273 Result + 68 Option + 298 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.33.0` là **`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`** additive: `bytes.find_ignore_ascii_case(data, needle) -> int?` (vị trí byte đầu tiên theo `eq_ignore_ascii_case`; `needle` rỗng ⇒ `Some(0)`; dài hơn/không khớp ⇒ `None`) và `bytes.contains_ignore_ascii_case(data, needle) -> bool` (`needle` rỗng ⇒ `true`); không cấp phát, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1532`, `ADR-064`); tài liệu 5 ngữ/reference 5 ngữ 639/35 + upgrade guide `docs/vi/nang-cap-0.32-len-0.33.md` (`ST-1533`). **Non-goal:** `std/bytes` chưa có `count_ignore_ascii_case`/charset/chuẩn hoá Unicode, `split_inclusive`/`split_terminator`/`rsplitn`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.32-len-0.33.md`.

**Lịch sử — mốc phát hành `v0.32.0` (2026-12-25; chỉ tag `v0.32.0`, không tag `1.0.0`):** `API-STD = 637` hàm / **35 module** (`637 = 273 Result + 67 Option + 297 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.32.0` là **`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`** additive: `bytes.starts_with_ignore_ascii_case(data, prefix) -> bool` và `bytes.ends_with_ignore_ascii_case(data, suffix) -> bool` kiểm đầu/cuối theo `eq_ignore_ascii_case` (hạ ASCII `A-Z`/`a-z`; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`; rỗng ⇒ `true`; ngắn hơn/không khớp ⇒ `false`; tuyến tính, không cấp phát, không kênh lỗi, không trần mới; `ST-1529`, `ADR-063`); tài liệu 5 ngữ/reference 5 ngữ 637/35 + upgrade guide `docs/vi/nang-cap-0.31-len-0.32.md` (`ST-1530`). **Non-goal:** `std/bytes` chưa có `contains_ignore_ascii_case`/charset/chuẩn hoá Unicode, `split_inclusive`/`split_terminator`/`rsplitn`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.31-len-0.32.md`.

**Lịch sử — mốc phát hành `v0.31.0` (2026-12-25; chỉ tag `v0.31.0`, không tag `1.0.0`):** `API-STD = 635` hàm / **35 module** (`635 = 273 Result + 67 Option + 295 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.31.0` là **`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`** additive: `bytes.eq_ignore_ascii_case(bytes, bytes) -> bool` (cùng độ dài, hạ ASCII `A-Z`/`a-z` rồi so khớp; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`), `bytes.to_ascii_lowercase(bytes) -> bytes` (`A-Z` → `a-z`), `bytes.to_ascii_uppercase(bytes) -> bytes` (`a-z` → `A-Z`); chỉ chữ cái ASCII đổi, tuyến tính, không kênh lỗi, không trần mới (`ST-1526`, `ADR-062`); tài liệu 5 ngữ/reference 5 ngữ 635/35 + upgrade guide `docs/vi/nang-cap-0.30-len-0.31.md` (`ST-1527`). **Non-goal:** `std/bytes` chưa có charset/chuẩn hoá Unicode, `split_inclusive`/`split_terminator`/`rsplitn`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.30-len-0.31.md`.

**Lịch sử — mốc phát hành `v0.30.0` (2026-12-25; chỉ tag `v0.30.0`, không tag `1.0.0`):** `API-STD = 632` hàm / **35 module** (`632 = 273 Result + 67 Option + 292 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.30.0` là **`bytes.splitn`/`bytes.replace_n`** additive: `bytes.splitn(data, sep, n) -> list[bytes]` tách tối đa `n` phần (phần cuối giữ nguyên kể cả sep chưa dùng; `sep` rỗng theo bảng Rust `str::splitn` trên byte; `n=0` ⇒ `[]`; `n=1` ⇒ `[data]`; `n < 0` trap `VS0501`; trần `MAX_LIST_ELEMS`) và `bytes.replace_n(data, old, new, n) -> bytes` thay tối đa `n` lần khớp không chồng trái→phải (`old` rỗng theo bảng Rust `replacen` trên byte; `n=0` ⇒ bản sao; `n < 0` trap `VS0501`; trần `MAX_BYTES`); nhị phân thật kể cả `0x00`/`0xFF`, tuyến tính (`ST-1523`, `ADR-061`); tài liệu 5 ngữ/reference 5 ngữ 632/35 + upgrade guide `docs/vi/nang-cap-0.29-len-0.30.md` (`ST-1524`). **Non-goal:** `std/bytes` chưa có `split_inclusive`/`split_terminator`/`rsplitn`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.29-len-0.30.md`.

**Lịch sử — mốc phát hành `v0.29.0` (2026-12-25; chỉ tag `v0.29.0`, không tag `1.0.0`):** `API-STD = 630` hàm / **35 module** (`630 = 273 Result + 67 Option + 290 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.29.0` là **`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`** additive: bỏ khoảng trắng ASCII đúng tập Rust `u8::is_ascii_whitespace` (space/TAB/LF/FF/CR; không gồm `0x0B`/`0x00`/`0x85`/`0xA0`/≥`0x80`) ở đầu+cuối/đầu/cuối; tuyến tính, nhị phân thật, không kênh lỗi, không trần mới (`ST-1520`, `ADR-060`); tài liệu 5 ngữ/reference 5 ngữ 630/35 + upgrade guide `docs/vi/nang-cap-0.28-len-0.29.md` (`ST-1521`). **Non-goal:** `std/bytes` chưa có `splitn`/`replace_n`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.28-len-0.29.md`.


**Lịch sử — mốc phát hành `v0.28.0` (2026-12-25; chỉ tag `v0.28.0`, không tag `1.0.0`):** `API-STD = 627` hàm / **35 module** (`627 = 273 Result + 67 Option + 287 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.28.0` là **`bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`** additive: cắt lặp `pattern` dãy byte ở đầu/cuối (`pattern` rỗng ⇒ nguyên `data`; không khớp/pattern dài hơn ⇒ nguyên `data`; `trim_matches` bỏ đầu trước rồi cuối phần còn lại, không cắt chồng `b"aaa"`/`b"aa"` ⇒ `b"a"`, `b"ababa"`/`b"aba"` ⇒ `b"ba"`) (`ST-1517`, `ADR-059`); tài liệu 5 ngữ/reference 5 ngữ 627/35 + upgrade guide `docs/vi/nang-cap-0.27-len-0.28.md` (`ST-1518`). **Non-goal:** `std/bytes` chưa có `splitn`/`replace_n`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.27-len-0.28.md`.


**Lịch sử — mốc phát hành `v0.27.0` (2026-12-25; chỉ tag `v0.27.0`, không tag `1.0.0`):** `API-STD = 624` hàm / **35 module** (`624 = 273 Result + 67 Option + 284 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.27.0` là **`bytes.last_index_of`/`contains`/`count`** additive: `bytes.last_index_of(bytes, bytes) -> int?` (vị trí byte cuối; `needle` rỗng ⇒ `Some(len)`; chồng lấn cho phép; không khớp/needle dài hơn ⇒ `None`), `bytes.contains(bytes, bytes) -> bool` (dãy con; `needle` rỗng ⇒ `true`), `bytes.count(bytes, bytes) -> int` (không chồng trái→phải; `needle` rỗng ⇒ `len+1`, `b""` ⇒ `1`); không cấp phát, tuyến tính, nhị phân thật kể cả `0x00`/`0xFF` (`ST-1514`, `ADR-058`); tài liệu 5 ngữ/reference 5 ngữ 624/35 + upgrade guide `docs/vi/nang-cap-0.26-len-0.27.md` (`ST-1515`). **Non-goal:** `std/bytes` chưa có `trim_matches` theo mẫu/`splitn`/`replace_n`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.26-len-0.27.md`.


**Lịch sử — mốc phát hành `v0.26.0` (2026-12-25; chỉ tag `v0.26.0`, không tag `1.0.0`):** `API-STD = 621` hàm / **35 module** (`621 = 273 Result + 66 Option + 282 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.26.0` là **`bytes.trim`/`trim_start`/`trim_end`** additive: `bytes.trim(bytes, bytes) -> bytes` (bỏ mọi byte ở đầu/cuối `data` có trong tập byte `cutset`; `cutset` rỗng ⇒ nguyên `data`; mọi byte thuộc tập ⇒ `b""`; bảng tra 256 byte, tuyến tính, nhị phân thật kể cả `0x00`/`0xFF`), `bytes.trim_start`/`bytes.trim_end(bytes, bytes) -> bytes` (chỉ đầu/cuối; cả ba không kênh lỗi, không cần trần tài nguyên mới) (`ST-1511`, `ADR-057`); tài liệu 5 ngữ/reference 5 ngữ 621/35 + upgrade guide `docs/vi/nang-cap-0.25-len-0.26.md` (`ST-1512`). **Non-goal:** `std/bytes` chưa có `trim_matches` theo mẫu/`splitn`/`replace_n`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.25-len-0.26.md`.

**Lịch sử — mốc phát hành `v0.25.0` (2026-12-25; chỉ tag `v0.25.0`, không tag `1.0.0`):** `API-STD = 618` hàm / **35 module** (`618 = 273 Result + 66 Option + 279 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.25.0` là **`bytes.rsplit`/`replace_first`/`replace_last`** additive: `bytes.rsplit(bytes, bytes) -> list[bytes]` (phải→trái thứ tự ngược, `sep` rỗng theo nghĩa Rust `rsplit`, vượt `MAX_LIST_ELEMS` ⇒ trap tài nguyên), `bytes.replace_first`/`bytes.replace_last(bytes, bytes, bytes) -> bytes` (thay lần khớp không chồng đầu/cuối, `old` rỗng chèn đầu/nối cuối, vượt `MAX_BYTES` ⇒ trap tài nguyên) (`ST-1508`, `ADR-056`); tài liệu 5 ngữ/reference 5 ngữ 618/35 + upgrade guide `docs/vi/nang-cap-0.24-len-0.25.md` (`ST-1509`). **Non-goal:** `std/bytes` chưa có `trim`/`splitn`/`replace_n`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.24-len-0.25.md`.

**Lịch sử — mốc phát hành `v0.24.0` (2026-12-25; chỉ tag `v0.24.0`, không tag `1.0.0`):** `API-STD = 615` hàm / **35 module** (`615 = 273 Result + 66 Option + 276 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.24.0` là **`bytes.join`/`split_once`/`rsplit_once`** additive: `bytes.join(list[bytes], bytes) -> bytes`, `bytes.split_once(bytes, bytes) -> list[bytes]?`, `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` (`ST-1505`, `ADR-055`; join rỗng ⇒ `b""`, vượt `MAX_BYTES` ⇒ trap tài nguyên; split_once/rsplit_once tách lần khớp không chồng đầu/cuối thành `Some([prefix, suffix])`/`None`, `sep` rỗng/data rỗng theo nghĩa Rust `split_once`/`rsplit_once`); tài liệu 5 ngữ/reference 5 ngữ 615/35 + upgrade guide `docs/vi/nang-cap-0.23-len-0.24.md` (`ST-1506`). **Non-goal:** `std/bytes` chưa có `rsplit`/`replace_first`/`trim`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.23-len-0.24.md`.

**Lịch sử — mốc phát hành `v0.23.0` (2026-12-25; chỉ tag `v0.23.0`, không tag `1.0.0`):** `API-STD = 612` hàm / **35 module** (`612 = 273 Result + 64 Option + 275 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.23.0` là **`bytes.split`/`bytes.replace`** additive: `bytes.split(bytes, bytes) -> list[bytes]`/`bytes.replace(bytes, bytes, bytes) -> bytes` (`ST-1502`, `ADR-054`; tách/thay nhị phân không chồng trái→phải, giữ phần rỗng; `sep` rỗng ⇒ từng byte một; `old` rỗng ⇒ chèn tại mọi biên byte kể cả đầu/cuối; vượt `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ trap tài nguyên như `concat`, không panic); tài liệu 5 ngữ/reference 5 ngữ 612/35 + upgrade guide `docs/vi/nang-cap-0.22-len-0.23.md` (`ST-1503`). **Non-goal:** `std/bytes` chưa có `split_once`/`rsplit`/`replace_first`/`trim`; `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.22-len-0.23.md`.

**Lịch sử — mốc phát hành `v0.22.0` (2026-12-25; chỉ tag `v0.22.0`, không tag `1.0.0`):** `API-STD = 610` hàm / **35 module** (`610 = 273 Result + 64 Option + 273 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.22.0` là **Base64 URL-safe cho `str`** additive: `base64.encode_url_str(str) -> str`/`base64.decode_url_str(str) -> Result[str, Error]` (`ST-1499`, `ADR-053`; URL-safe RFC 4648 §5 không padding cho UTF-8 bytes của `str`, `decode_url_str` cùng quy tắc/lỗi `decode_url`/`decode_url_bytes` rồi kiểm UTF-8 nghiêm ngặt, byte không phải UTF-8 ⇒ `Err(Error)` dữ liệu `"base64: byte giải mã không phải UTF-8"`, không panic/trap); tài liệu 5 ngữ/reference 5 ngữ 610/35 + upgrade guide `docs/vi/nang-cap-0.21-len-0.22.md` (`ST-1500`). **Non-goal:** `base64` chưa streaming; `std/compress` không streaming/zip archive/mức ngoài `0..=9`; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.21-len-0.22.md`.

**Lịch sử — mốc phát hành `v0.21.0` (2026-12-25; chỉ tag `v0.21.0`, không tag `1.0.0`):** `API-STD = 608` hàm / **35 module** (`608 = 272 Result + 64 Option + 272 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.21.0` là **Mức nén `std/compress`** additive: `compress.gzip_encode_level(bytes, int) -> Result[bytes, Error]`/`compress.zlib_encode_level(bytes, int) -> Result[bytes, Error]`/`compress.deflate_encode_level(bytes, int) -> Result[bytes, Error]` (`ST-1496`, `ADR-052`; mức `0..=9`, `0` stored, `9` tối đa, `6` khớp `*_encode` mặc định; ngoài khoảng ⇒ `Err(Error)` dữ liệu `"mức nén phải trong 0..=9"`, không panic/trap; decode/trần 64 MiB/chéo định dạng giữ nguyên); tài liệu 5 ngữ/reference 5 ngữ 608/35 + upgrade guide `docs/vi/nang-cap-0.20-len-0.21.md` (`ST-1497`). **Non-goal:** `std/compress` không thêm streaming/zip archive/mức ngoài `0..=9`; `base64` chưa streaming; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.20-len-0.21.md`.

**Lịch sử — mốc phát hành `v0.20.0` (2026-12-25; chỉ tag `v0.20.0`, không tag `1.0.0`):** `API-STD = 605` hàm / **35 module** (`605 = 269 Result + 64 Option + 272 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.20.0` là **DEFLATE thô RFC 1951** additive: `compress.deflate_encode(bytes) -> Result[bytes, Error]`/`compress.deflate_decode(bytes) -> Result[bytes, Error]` (`ST-1493`, `ADR-051`; không header zlib/gzip, không checksum; `flate2` `DeflateEncoder`/`DeflateDecoder` `Compression::default`; trần giải nén 64 MiB `COMPRESS_MAX_OUTPUT_BYTES`, dữ liệu hỏng/vượt trần ⇒ `Err(Error)` dữ liệu, không panic; ba định dạng gzip/zlib/deflate phân biệt, không nhận dạng chéo); tài liệu 5 ngữ/reference 5 ngữ 605/35 + upgrade guide `docs/vi/nang-cap-0.19-len-0.20.md` (`ST-1494`); thêm mẫu deflate vào fuzz decoder runtime. **Non-goal:** `std/compress` chưa streaming/zip archive/mức nén tuỳ biến; `base64` chưa streaming; `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.19-len-0.20.md`.

**Lịch sử — mốc phát hành `v0.19.0` (2026-12-25; chỉ tag `v0.19.0`, không tag `1.0.0`):** `API-STD = 603` hàm / **35 module** (`603 = 267 Result + 64 Option + 272 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.19.0` là **Base64 URL-safe bytes & tối ưu mã hoá** additive: `base64.encode_url_bytes(bytes) -> str`/`base64.decode_url_bytes(str) -> Result[bytes, Error]` (`ST-1489`, `ADR-050`, bảng URL-safe RFC 4648 §5 không padding, cùng lỗi `decode_url`); tối ưu mã hoá `base64.encode*` (Vec<u8> ASCII/from_utf8 khối 3 byte, A/B 12 KB × 1000 interp 20→13 ms, VM 18→11 ms ~−35%/−39%) và `hex_lower`/`hex_parse` bảng tra 256 byte (giữ nguyên output/vị trí lỗi; hex encode+decode interp 44→35 ms, VM 33→30 ms ~−20%/−9%) (`ST-1490`). **Non-goal:** `base64` chưa streaming, `get_resp_bytes*`/`request_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.18-len-0.19.md`.

**Lịch sử — mốc phát hành `v0.18.0` (2026-12-25; chỉ tag `v0.18.0`, không tag `1.0.0`):** `API-STD = 601` hàm / **35 module** (`601 = 266 Result + 64 Option + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.18.0` là **HTTP response bytes & tối ưu base64** additive: `http.get_resp_bytes`/`http.get_resp_bytes_timeout` (`ST-1485`, `ADR-049`: GET nhị phân, trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mọi mã HTTP, không tự theo redirect, gzip 2xx, cookie jar, H1/H2 sync + async reactor `DayDuBytes`, cap fail-closed); giải mã `std/base64` dùng bảng tra 256 byte (`ST-1486`, giữ nguyên padding/bit đệm/lỗi, A/B interp 89→21 ms, VM 85→20 ms ~−76%). **Non-goal:** `get_resp_bytes*` chưa streaming/redirect, binary multipart, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.17-len-0.18.md`.

**Lịch sử — mốc phát hành `v0.17.0` (2026-12-25; chỉ tag `v0.17.0`, không tag `1.0.0`):** `API-STD = 599` hàm / **35 module** (`599 = 264 Result + 64 Option + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.17.0` là **HTTP request bytes** additive: `http.request_bytes`/`http.request_bytes_timeout` (thân request nhị phân `bytes` ≤ 8 MiB, trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`, `Ok` cho mọi mã HTTP, không tự theo redirect; H1/H2 sync + async reactor `DayDuBytes`, cap fail-closed). **Non-goal:** `request_bytes` chưa streaming/redirect, multipart nhị phân, `get_bytes*` chỉ GET, TLS/HTTP2 server, `Future`/`Iterator`/`Decimal`/`@json`/`@cfg`, labeled break, named/default args std, coherence/orphan, plugin bytes streaming, DAP/coverage, ViShell job control, soak 24h; chi tiết `docs/vi/nang-cap-0.16-len-0.17.md`.

**Lịch sử — mốc phát hành `v0.16.0` (2026-12-25; chỉ tag `v0.16.0`, không tag `1.0.0`):** `API-STD = 597` hàm / **35 module** (`597 = 262 Result + 64 Option + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.16.0` là **HTTP nhị phân/multipart, hiệu năng & hardening** additive: `http.get_bytes`/`http.get_bytes_timeout` (GET nhị phân, sync + frame async reactor), `http.parse_multipart` (văn bản UTF-8, `filename*` RFC 5987, obs-fold, chặn CTL header), tối ưu `stream.fold` VM/`json.get_path*`/`toml.decode`/`toml.encode`, sửa 2 lỗi INI, `vis lint --fix` L003 đơn dòng, khoá hằng đóng băng trong `vis-state-check`, fuzz dài 2–8h và soak 10 vòng; chi tiết `docs/vi/nang-cap-0.15-len-0.16.md`.

**Lịch sử — mốc phát hành `v0.15.0` (2026-12-21; chỉ tag `v0.15.0`, không tag `1.0.0`):** `API-STD = 594` hàm / **35 module** (`594 = 259 Result + 64 Option + 271 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `size_of::<Value>() == 32`, 0 `unsafe`, dependency ngoại lệ theo `ADR-043`, `MsgId` catalog 631. Bản `v0.15.0` là **hardening & production readiness** additive: `select:` kênh/task/timer/else/guard, `Error.kind`/`code`/context, `std/sync` 26 hàm, `defer` trap, Drop lặp/CycleTracker `ref`, stream `zip`/`try_*`/`flat_map`, SSRF guard, HTTP SSE/drain/poll thích nghi/tín hiệu + huỷ hợp tác, plugin fuel/memory + stress, tooling/REPL/wasm; chi tiết `docs/vi/nang-cap-0.14-len-0.15.md`.

**Lịch sử — mốc phát hành `v0.14.0` (2026-12-19; chỉ tag `v0.14.0`, không tag `1.0.0`):** `API-STD = 565` hàm / **34 module** (`565 = 248 Result + 64 Option + 253 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V3 = 3` (tương thích V1/V2), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới, `MsgId` catalog **631** mẫu 5 ngữ. Bản `v0.14.0` là **bổ sung** (không breaking) tập trung vào **7 kiểu thời gian hạng nhất** (`Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`) + **63 hàm `std/time`** mới (`time` 85 hàm; `ST-1393`), chính sách DST gap/fold `reject|earlier|later|compatible`, provider tzdb IANA + fallback nhúng 33 múi giờ native (WASM không nhúng), method sugar `time_method_alias`, `std/toml` local date/time/local date-time dạng chuỗi canonical. **Non-goal trong `v0.14.0`:** không phải toàn bộ Temporal (chỉ 7 kiểu, mili-giây, năm `0000..=9999`, lịch Gregorian, chưa có format tuỳ biến); `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `DateTime` không lưu `-00:00`; parser TZif subset; bảng nhúng 33 múi giờ native-only, WASM thiếu tzdb ⇒ `Err`; `sleep_ms` vẫn đồng bộ; các hạng mục hardening/đồng thời/HTTP/plugin runtime của kế hoạch `0.14.0` rộng hơn chưa làm; soak 24h/fuzz 8h chưa chạy trên bản này. Không tuyên bố `1.0.0`; không có `vis migrate`.

**Lịch sử — mốc phát hành `v0.13.0` (2026-12-19; chỉ tag `v0.13.0`, không tag `1.0.0`):** `API-STD = 502` hàm / **34 module** (`502 = 216 Result + 64 Option + 222 không kênh`), `API-CODES = 59`, `VBC1 VERSION = 2` (55 thẻ), `VIS_PLUGIN_ABI_V3 = 3` (tương thích V1/V2), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới (dùng `unicode-normalization`/`flate2` đã có trong workspace), `MsgId` catalog **631** mẫu 5 ngữ. Bản `v0.13.0` gồm: `ref[T]`/`weak[T]` thật (`ST-1369`), `defer` (`ST-1370`), `std/text`+`std/compress` (`ST-1373`), `time` RFC 3339 + `toml` offset date-time (`ST-1375`), `std/coll`+`std/testing` (`ST-1376`), `net` UDP/DNS (`ST-1379`), `std/shell` (`ST-1380`), `crypto.blake3*` (`ST-1382`), `vis lint` L001–L005 (`ST-1371`), REPL giữ trạng thái/`:load`/không tự chạy `fn main`/top-level `await` (`ST-1372`), LSP tách `goi_y` + auto-import `use std/<module>` (`ST-1374`), `vis test` JUnit XML (`ST-1377`) + snapshot `.snap`/`--update-snapshots` (`ST-1383`), `vis check --format text|json|sarif` (`ST-1378`), plugin ABI v3 (`ST-1384`, vẫn nhận v1/v2; manifest v3 `timeout_ms`/`memory_max`/`fuel`), IANA timezone/DST cho `std/time` qua `time.zone_offset`/`format_rfc3339_zone` (`ST-1385`, 2 hàm `Result`), adapter lười + tiêu thụ `stream[T]` (`ST-1386`, thêm 12 phương thức, tổng 20; tổng phương thức lõi 97), cưỡng chế `cap[Env]`/`cap[Term]` (`ST-1387`), derives `Default`/`Ord`/`Hash` (`ST-1388`), `vis run --profile <tệp>` (`ST-1390`, subset JSON tối thiểu). **Non-goal trong `v0.13.0`:** `Future[T]` lười/`Task[T]` redesign, trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, cú pháp `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` và TOML local date/time/local date-time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; `ref` chưa tích hợp `CycleTracker`, `defer` chưa chạy khi trap/`Pending`, `flat_map` chỉ nhận callback trả `list[U]`, derives chưa có `#[default]` và chưa dò sâu instantiation generic lồng, plugin ABI v3 chưa có bytes streaming/fuel runtime; soak 24h/fuzz 8h chưa chạy trên bản này. Không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`; không có `vis migrate`.
---

## 1. Tổng quan

ViScript là ngôn ngữ **kiểu tĩnh**, có hai chế độ cú pháp dùng chung một HIR, một bộ kiểm kiểu và
hai engine chạy (interpreter cây và VM bytecode):

| Chế độ | Tệp | Vai trò |
|---|---|---|
| Script | `.vis` | chương trình thông thường: khai báo, biểu thức, câu lệnh, `fn main` |
| Lệnh | `.vish`, REPL, khối `cmd { … }` | pipeline lệnh; hạ bằng **cùng** bảng chữ ký (`cmd_lower`) rồi vào HIR |

Nguyên tắc bắt buộc:

1. Tệp nguồn là **UTF-8**, được chuẩn hoá **NFC toàn tệp trước khi lex**.
2. Không có kiểu `any`, không có `null`; dữ liệu chưa rõ cấu trúc dùng `Json` và chuyển đổi tường minh.
3. Chữ ký hàm cấp tệp và trường bản ghi **phải ghi kiểu**; thân hàm suy kiểu cục bộ.
4. Ngữ nghĩa **giá trị** (gán là sao chép về ngữ nghĩa; cài đặt bằng chia sẻ + copy-on-write).
5. Không quyền ngầm: mọi truy cập hệ thống đi qua `cap[...]` do host trao.
6. Lỗi là giá trị (`Result`/`T?`); `panic`/`assert` chỉ cho lỗi lập trình.
7. Thứ tự đánh giá **trái sang phải**, tất định; `and`/`or`/`??` ngắn mạch.
8. Thay đổi ngữ nghĩa ngôn ngữ phải qua Agent 0 (VD-08).

---

## 2. Từ vựng

Phần này tóm tắt **chuẩn tắc** của [`SPEC-lex.md`](SPEC-lex.md) và bổ sung các điểm mã hiện tại
đã chốt. Nếu mâu thuẫn, `SPEC-lex.md` thắng cho từ vựng.

### 2.1 Tệp, mã hoá, định danh

- Dòng đầu tuỳ chọn `#!/usr/bin/env vis` là chú thích.
- Định danh theo **UAX #31** cộng `_`; chữ số không đứng đầu; so sánh sau NFC.
- Ví dụ hợp lệ: `số_lượng`, `tính_tổng`, `_tmp`, `User`.
- Từ khoá là tiếng Anh (danh sách §2.2). `test`, `bench`, `assert`, `spawn`, `defer` là **từ khoá mềm** theo ngữ cảnh.

### 2.2 Từ khoá

Lexer có **40** token từ khoá; **39** từ khoá hiện hành (xếp ABC) — token còn lại là dạng viết thường của `None`, bị từ chối:

```text
alias and async await break cmd const continue derives dyn elif else enum extern false fn for
has if impl in let loop match newtype not or pub ref return scope self trait true type use
var while with
```

Quy tắc đặc biệt:

- `test`/`bench` **không** nằm trong bảng; chỉ là từ khoá khi đứng đầu item và token kế là `fn`
  (`test fn tên():`, `bench fn tên():`). Ở chỗ khác `test`/`bench` là định danh.
- `assert` là từ khoá mềm ở đầu câu lệnh (xem §3.3); `assert(...)`, `assert_eq`, `assert_ne`, `assert_err` là lời gọi builtin.
- `defer` là từ khoá mềm ở đầu câu lệnh (`defer <expr>`, xem §3.2); ở chỗ khác (`defer` làm biến/tham số/tên trường, `defer(...)`, `defer.x`, `defer = …`) vẫn là định danh.
- `spawn` là định danh mềm: `spawn f(args)` là biểu thức spawn; `spawn(args)` là lời gọi hàm tên `spawn`.
- `alias`, `newtype` và literal viết thường của `None` vẫn là từ khoá của lexer nhưng **bị từ chối** khi dùng (xem §3.1).
- `Some`, `None`, `Ok`, `Err` là **định danh** (constructor/biến thể), không phải từ khoá.

### 2.3 Bảng token

| Kind | Luật | Ví dụ |
|---|---|---|
| `IDENT` | UAX #31 + `_`, NFC | `số_lượng` |
| `KW` | bảng §2.2 | `let`, `fn` |
| `INT` | `[0-9](_?[0-9])*`, `0x…`, `0b…`; `_` chỉ giữa hai chữ số | `42`, `1_000`, `0xff`, `0b101` |
| `FLOAT` | `INT '.' [0-9]+ ([eE][+-]?[0-9]+)?` hoặc `INT [eE][+-]?[0-9]+` | `3.14`, `1e-9` |
| `CHAR` | `'` đúng một scalar `'` | `'a'`, `'ố'` |
| `STRING` | `"…"` có escape + nội suy | `"xin {name}"` |
| `RAW_STRING` | `r"…"` không escape/nội suy | `r"C:\raw"` |
| `MULTI_STRING` | `"""…"""` có escape/nội suy | `"""a\nb"""` |
| `RAW_MULTI` | `r"""…"""` thô | |
| `BYTES` | `b"…"` ASCII + `\xNN` | `b"\x00"` |
| `PATH` | `p"…"` **không** escape (giữ `\` cho đường dẫn Windows), **có** nội suy; kiểu `path` | `p"./a.txt"`, `p"C:\tmp"` |
| `SIZE` | `INT` + `b\|kb\|mb\|gb\|tb\|kib\|mib\|gib\|tib`, không cách | `5kb`, `5kib` |
| `DURATION` | `INT` + `ns\|us\|ms\|s\|m\|h\|d\|w`, ghép giảm dần, không cách | `250ms`, `2h30m` |
| `PERCENT` | `(INT\|FLOAT)` + `pct` | `50pct`, `12.5pct` |
| `PUNCT` | dấu câu trong §2.4 | `??`, `\|>`, `..=` |
| `NEWLINE` / `INDENT` / `DEDENT` | theo §2.6 | |
| `COMMENT` / `DOC_COMMENT` | `#…` / `##…` đầu dòng | |
| `WORD`, `DOLLAR`, `CARET`, `SET_LBRACE` | chỉ chế độ lệnh / `set{` dính liền | `-la`, `$x`, `^git`, `set{` |

`0b` đứng một mình là `SIZE(0,b)`, không phải tiền tố số; `0x` đứng một mình là lỗi cú pháp.

### 2.4 Dấu câu

```text
( ) [ ] { } , : . .. ..= ; -> => = == != < <= > >= + - * / // % ** & | |> ? ?. ?? ! @ # ## ^ ~ \
```

Quy tắc maximal munch:

| Cặp | Luật |
|---|---|
| `.` / `..` / `..=` | dài nhất thắng; `1..2` là `INT RANGE INT` |
| `?` / `?.` / `??` | dài nhất; `x??y` = `x ?? y`; `x?.y` = optional field |
| `\|` / `\|>` | dài nhất; `\|>` pipe biểu thức, `\|` or-pattern/pipe lệnh |
| `*` / `**` | `**` luỹ thừa; `*` nhân/glob |
| `%` | chỉ modulo; `50pct` là percent; `50%` bị từ chối (`VS0202`) |
| `set{` | dính liền là `SET_LBRACE`; `set {` là `IDENT(set)` + `{` |
| `#` | script luôn là chú thích; lệnh chỉ khi đứng đầu từ |
| `@` | luôn là `PUNCT(@)`; ngữ cảnh `cap` do parser/kiểm kiểu quyết |

### 2.5 Literal

- **`int`**: `i64`; tràn literal là **lỗi biên dịch** `VS0104`. `-9223372036854775808` là
  `i64::MIN` hợp lệ (dấu `-` được gộp với literal); `9223372036854775808` dương là `VS0104`.
- **`float`**: `f64`; bắt buộc có chữ số sau `.`; không có literal `NaN`/`inf`. `1.` sai;
  `1..2` là range. `float` in `NaN`, `inf`, `-inf` theo IEEE.
- **`bool`**: `true`, `false`.
- **`char`**: đúng một Unicode scalar sau NFC.
- **Chuỗi**: năm dạng `"…"`, `r"…"`, `"""…"""`, `r"""…"""`, `b"…"`, cộng literal `p"…"` cho `path`.
  Escape hợp lệ: `\n \t \r \0 \\ \" \' \{ \} \u{X..X}` (1–6 hex, ≤ `0x10FFFF`, không surrogate).
  `\xNN` **chỉ** trong `b"…"`. Nội suy `{expr}` hoặc `{expr:spec}` (với `spec` dạng
  `[fill][<|>|^][0][width][,][.prec][x|X|b|o]`, `ST-819`/`VD-852`); `{{`/`}}` cho ngoặc thật.
  `r"…"`/`r"""…"""` không escape, không nội suy.
- **`bytes`**: `b"…"` chỉ ASCII + `\xNN`; ký tự > `0x7F` là `VS0106`.
- **`size`**: byte; hậu tố `b kb mb gb tb kib mib gib tib`; `kb`=1000, `kib`=1024.
- **`duration`**: nanosecond; hậu tố `ns us ms s m h d w`, ghép **giảm dần** trong một token.
- **`percent`**: tỉ lệ lưu trong `0..1`; literal dùng `pct` (`50pct` = 0.5).
- **`None`** là constructor của `Option`; literal viết thường của `None` bị từ chối `VS0203`.
- **List/map/set/record**:
  - `[a, b]` → `list[T]`;
  - `{k: v}` → map nếu mọi khoá là biểu thức/chuỗi; **record** nếu mọi khoá là định danh trần;
  - trộn hai chế độ → `VS0207`; `{[k]: v}` (khoá là list) → cảnh báo `VS0208`;
  - `{}` là map rỗng; `set{a, b}` tạo tập hợp kiểu `set[T]` (khử trùng theo `==`, giữ thứ tự chèn).

### 2.6 NEWLINE, INDENT, DEDENT

Thuật toán lexer (chuẩn, `SPEC-lex` §4):

1. Đơn vị thụt lề = mức thụt **đầu tiên > 0** trong tệp; mọi mức sau phải là bội của nó; sai `VS0109`.
2. Dòng trống/chỉ có chú thích **không** sinh NEWLINE/INDENT/DEDENT.
3. Trong `() [] {}` bỏ qua NEWLINE/INDENT/DEDENT; đóng ngoặc trả trạng thái ngoài.
4. Chuỗi nhiều dòng nuốt newline bên trong trước khi tính cột.
5. Dòng bắt đầu bằng `|>` ở độ sâu 0 được nối với dòng trước (không sinh NEWLINE).
6. `DEDENT` ngầm ở EOF và cuối mỗi input REPL.
7. Tab phát `VS0107` (cảnh báo-lỗi), tính 4 cột, **vẫn lex tiếp**.

### 2.7 Chế độ lệnh — từ vựng

- Metachar: khoảng trắng, `( ) [ ] { } ; & $ ' " |`; `#` khi đứng đầu từ; `^` ở đầu stage.
- `word` là chuỗi không chứa metachar; `"…"` có nội suy; `'…'` thô; `\` chỉ có nghĩa trong chuỗi.
- `$x` biến phiên; `$env.NAME` biến môi trường (cả hai hiện `VS0604` — VS1); `--` kết thúc cờ; `-5` là số nếu tham số kiểu số,
  ngược lại là cờ; `>` `<` là so sánh, **không** redirect.
- `.vish` và REPL: `shell_item := use | let | fn | cmd | pipeline`.

---

## 3. Cú pháp

Ký hiệu EBNF: `?` tuỳ chọn, `*` lặp 0+, `+` lặp 1+, `|` tuyển, `(* … *)` chú thích. Token viết
HOA do lexer sinh; phần còn lại là terminal.

### 3.1 Tệp và item

```ebnf
file        := NEWLINE* (item | stmt)* EOF
item        := use_decl | from_use_decl | fn_decl | cmd_decl | extern_decl | type_item
             | enum_decl | trait_decl | impl_decl | const_decl | test_decl | bench_decl

use_decl      := ['pub'] 'use' (use_prefix ':' use_group | use_path_list)
use_path_list := use_target (',' use_target)*
use_target    := use_path ['as' IDENT]
use_prefix    := '..' ('/' '..')* ['/' IDENT ('/' IDENT)*]
               | './' IDENT ('/' IDENT)*
               | IDENT ('/' IDENT)*
use_group     := use_entry (',' use_entry)*
               | NEWLINE INDENT use_line+ DEDENT
use_line      := use_entry (',' use_entry)* [','] NEWLINE
use_entry     := IDENT ('/' IDENT)* ['as' IDENT]
from_use_decl := ['pub'] 'from' use_path 'use' from_group
from_group    := from_item (',' from_item)*
               | NEWLINE INDENT from_line+ DEDENT
from_line     := from_item (',' from_item)* [','] NEWLINE
from_item     := IDENT ['as' IDENT]
use_path      := (['..' '/'] | './')* IDENT ('/' IDENT)*
dotted_path   := IDENT ('.' IDENT)*

visibility  := 'pub' | 'pub' '(' 'pkg' ')'
fn_decl     := [visibility] ['async'] 'fn' IDENT generics? '(' params? ')' ['->' type] ':' suite
cmd_decl    := [visibility] ['async'] 'cmd' IDENT '(' params? ')' ['->' type] ':' suite
extern_decl := 'extern' 'cmd' IDENT '(' params? ')'
test_decl   := 'test' 'fn' IDENT '(' ')' ':' suite
bench_decl  := 'bench' 'fn' IDENT '(' ')' ':' suite
const_decl  := [visibility] 'const' IDENT ':' type '=' expr

params      := param (',' param)*
param       := ['...'] IDENT ':' type ['@' path_lit] ['(' grant_list ')'] ['=' expr]
             | ['--'] IDENT ':' type ['@' path_lit] ['(' grant_list ')'] ['=' expr]
             | ['var'] 'self' | '&' 'self'
grant_list  := IDENT (',' IDENT)*

generics    := '[' generic (',' generic)* ']'
generic     := IDENT [':' (dotted_path | 'has' record_type)]

type_item   := [visibility] 'type' IDENT generics? derives? (
                 '=' type
               | '(' type ')'
               | ':' NEWLINE INDENT field+ DEDENT
               )
field       := IDENT ':' type ['=' expr] NEWLINE
derives     := 'derives' dotted_path (',' dotted_path)*

enum_decl   := [visibility] 'enum' IDENT generics? derives? (
                 '=' type
               | '(' type ')'
               | ':' NEWLINE INDENT variant+ DEDENT
               )
variant     := IDENT ['(' variant_field (',' variant_field)* ')'] [','] NEWLINE
variant_field := [IDENT ':'] type

trait_decl  := [visibility] 'trait' IDENT generics? ':' [supertraits ':'] NEWLINE INDENT trait_item+ DEDENT
supertraits := dotted_path (',' dotted_path)*
trait_item  := ['pub'] 'fn' IDENT '(' params? ')' ['->' type] [':' suite] NEWLINE

impl_decl   := 'impl' [dotted_path 'for'] type generics? ':' NEWLINE INDENT impl_item+ DEDENT
impl_item   := ['async'] fn_decl
```

Ghi chú cú pháp:

- `type X = T` là **alias trong suốt**; `type X(T)` là **newtype trong suốt**; `type X:` là bản ghi.
  `alias` và `newtype` (hai từ khoá cũ) bị từ chối bằng `VS0203` kèm gợi ý.
- `enum X = T` / `enum X(T)` được parser chấp nhận như alias/newtype (cùng node), nhưng cách viết
  chuẩn là `type`.
- `pub`/`pub(pkg)`/`async` đứng trước `fn/cmd/type/enum/trait/const`; `pub(pkg)` là tầm nhìn
  cùng gói (`ChuSoHuu`, xem §8.1), nội dung khác trong `pub(...)` — kể cả `pub(test)` đã bỏ ở
  `v0.7.0` — ⇒ `VS0201` (gợi ý `test fn` cùng tệp hoặc `pub(pkg)`). `async` trên
  `type`/`enum`/`trait`/`const` bị kiểm kiểu từ chối (`VS0415`).
  `async` được hỗ trợ cho `fn` cấp tệp, `fn` trong `impl` và `cmd`.
- `const` **bắt buộc** ghi kiểu (`const N = 1` là `VS0204`, chốt ở `VD-291`); chu trình phụ thuộc
  giữa các `const` bị bắt tĩnh bằng **`VS0304`** (`ST-315d`, Tarjan lặp; runtime vẫn giữ hàng rào sâu).
- `test fn` và `bench fn` không nhận tham số, không có kiểu trả; thân là `suite`. `test fn` chạy bởi `vis test`; `bench fn` chạy bởi `vis bench` (không chạy bởi `vis run`/`vis test`).
- Trường bản ghi bất biến; `= expr` là giá trị mặc định.
- Biến thể enum có thể mang trường **vị trí** (`Circle(float)`) hoặc **có tên** (`Circle(r: float)`);
  nhiều biến thể cùng dòng ngăn bằng `,` (`Circle(float), Empty`).
- `impl` chỉ nhận `type` đã khai trong tệp/đơn vị nạp (record/enum); `impl Trait for Type` và
  `impl Type` (phương thức nội tại) đều hợp lệ. Phương thức trong `impl` không nhận `pub`; chỉ
  `async` được đặt trước `fn`.
- `derives` nhận **`Eq`, `Show`, `Json`, `Default`, `Ord`, `Hash`** (derive lạ ⇒ `VS0403`); với kiểu
  generic phải gọi theo instantiation cụ thể (vd `Hop.default[int]()`); `Type.default()` /
  `Type.default[T]()` là lời gọi tĩnh kiểu `Type.method` (tương tự `Type.from_json(...)`).
  Phương thức phổ quát `x.cmp(y)` / `x.hash()` và ràng buộc generic `[T: Ord]`/`[T: Hash]` dùng
  cùng hệ trait dựng sẵn; chi tiết ở §4.2/§4.7.
- **Module v2.1**: mọi đường dẫn `use`/`from` dùng duy nhất dấu `/` (`std/fs`, `pkg/web/router`,
  `./util`, `../lib/auth`); dạng dấu chấm cũ (`use std.fs`, `use pkg.foo`, `from std.math`) bị từ
  chối bằng `VS0201` kèm gợi ý `use std/fs`. Mọi `use` ràng **một namespace mặc định** (đoạn cuối
  đường dẫn hoặc tên sau `as`): `use std/fs` ⇒ `fs.*`; `use ./util` ⇒ `util.*`;
  `use ./lib/math as m` ⇒ `m.*`; `use pkg/tên/module` ⇒ namespace đoạn cuối. Có thể gọi nhóm
  `use std: fs, str as s` / khối thụt lề; `from <module> use <item> [as <local>]` nhập chọn lọc.
  `pub use <sub> [as x]` và `pub from <mod> use <item> [as x]` mở facade re-export chỉ mục `pub`
  (`pub(pkg) use`/`pub(pkg) from` tạo facade nội bộ gói: `pub(pkg) from` chỉ re-export mục
  `pub`/`pub(pkg)` cùng gói, mang tầm nhìn `Package`; không truyền bắc cầu với `use`/`from`
  thường; mục private/không đủ tầm nhìn ⇒ `VS0301`; trùng facade ⇒ `VS0302`). Cấm `{}`/`*`, hậu
  tố `.vis`/`.vish`; `use ../` hợp lệ trong gốc dự án/thư mục thành viên workspace (xem §8).

### 3.2 Khối và câu lệnh

```ebnf
suite       := simple_stmt NEWLINE
             | NEWLINE INDENT stmt+ DEDENT
simple_stmt := let_stmt | var_stmt | return_stmt | break_stmt | continue_stmt
             | assert_stmt | defer_stmt | assign_or_expr
stmt        := simple_stmt | for_stmt | while_stmt | loop_stmt | scope_stmt
             | if_stmt | match_stmt

let_stmt    := 'let' pattern [':' type] '=' expr ['else' [IDENT] ':' suite]
var_stmt    := 'var' ('self' | IDENT) [':' type] '=' expr
assign_or_expr := expr ('=' expr | aug_op expr)?
aug_op      := '+=' | '-=' | '*=' | '/=' | '//=' | '%='
return_stmt := 'return' [expr]
break_stmt  := 'break'
continue_stmt := 'continue'
assert_stmt := 'assert' expr [',' expr]
defer_stmt  := 'defer' expr

for_stmt    := 'for' pattern 'in' expr ':' suite
while_stmt  := 'while' if_cond ':' suite
loop_stmt   := 'loop' ':' suite
scope_stmt  := 'scope' [IDENT] ':' suite
if_stmt     := 'if' if_cond ':' suite ('elif' if_cond ':' suite)* ['else' ':' suite]
if_cond     := 'let' pattern '=' expr | expr
match_stmt  := 'match' expr ':' NEWLINE INDENT match_arm+ DEDENT
match_arm   := pattern ['if' expr] ':' suite
```

- Khối một dòng (`if x: return x`) **không** sinh INDENT/DEDENT. Trong ngoặc, khối một dòng kết
  thúc ngầm ở `) ] } ,` hoặc đầu dòng vật lý mới (VD-266).
- `let` nhận **pattern** (tuple/record/list/enum). `else` của `let` phải **thoát trên mọi nhánh**
  (`return`/`break`/`continue`/`panic` hoặc `if`/`match` mọi nhánh thoát), nếu không `VS0206`.
- `var` chỉ nhận một tên (hoặc `self` trong `impl`); không nhận pattern.
- Gán: vế trái là **đường** (`x`, `a.b`, `xs[i].f`) trên gốc `var`; gán vào `let`/tham số là `VS0413`.
- `assert` nhận 1–2 biểu thức; `assert cond, "msg"`; sai ⇒ trap `VS0501` (exit `101`). `assert_eq(a, b[, msg])`/`assert_ne(a, b[, msg])`/`assert_err(r[, msg])` là builtin kiểm thử; `assert_eq` sai in diff cấu trúc theo đường dẫn (`$`, `[i]`, `["k"]`, `.field`, `::Variant.i`, bytes), cả ba sai ⇒ trap `VS0501`.
- `defer <expr>` (từ khoá mềm đầu câu lệnh, `ST-1370`): chụp **snapshot** giá trị biến tại thời điểm gặp
  `defer` (như closure 0 tham số) và chạy **LIFO** khi rời phạm vi lexical (khối `if`/`for`/`while`/`loop`,
  thân hàm, hoặc cấp tệp khi chương trình kết thúc) trên mọi đường thoát thông thường (`return`/`break`/
  `continue`/`?` với `Err`/`None`), parity interp ↔ VM ↔ frame. Từ `ST-1416` (`0.15-1A`), trap runtime/`panic`
  cũng chạy toàn bộ `defer` còn treo theo LIFO xuyên khối/hàm (khung trong → ngoài): trap gốc thắng và
  không bị thay bởi trap của `defer` (defer lỗi vẫn chạy tiếp defer còn lại); khi thoát thường mà một
  `defer` trap, defer đầu tiên theo LIFO thắng kết quả và các defer còn lại vẫn chạy. `Abort::Pending` chỉ là
  **treo** để resume nên không chạy `defer`; huỷ tác vụ ở tầng frame purge sâu chưa gỡ defer (ghi §12).
  `return`/`break`/`continue`/`?` **trong biểu thức `defer`** bị từ chối tĩnh bằng `VS0412` (lambda lồng là
  hàm riêng nên không bị cấm). `defer` ở chỗ khác vẫn là định danh; `fmt`/`check`/`run` hỗ trợ.
- `match` phải có ít nhất một nhánh; guard `if` **không** tính vào phủ.
- `scope` (nhãn tuỳ chọn) là **structured concurrency**: task tạo trong khối là con của scope;
  ra khối bình thường thì join theo thứ tự tạo, `return`/`break`/trap xuyên khối thì huỷ anh em
  (không surface `VS0506` cho task bị scope huỷ). Xem §5.1.

### 3.3 Biểu thức

```ebnf
expr        := lambda | pipe_expr
lambda      := 'fn' '(' [lambda_param (',' lambda_param)*] ')' ['->' type] ':' suite
             | '(' [lambda_param (',' lambda_param)*] ')' ['->' type] '=>' expr
             | IDENT '=>' expr
lambda_param := IDENT [':' type]

pipe_expr   := or_expr ('|>' or_expr)*                    (* ST-817: x |> f(a, b) / x |> f(a, _, b) *)
or_expr     := and_expr ('or' and_expr)*
and_expr    := not_expr ('and' not_expr)*
not_expr    := 'not' not_expr | cmp_expr
cmp_expr    := coalesce [cmp_op coalesce]                 (* không kết hợp *)
cmp_op      := '==' | '!=' | '<' | '<=' | '>' | '>=' | 'in' | 'not' 'in'
coalesce    := range_expr ['??' coalesce]                 (* kết hợp phải *)
range_expr  := add_expr [('..' | '..=') add_expr]         (* không kết hợp *)
add_expr    := mul_expr (('+' | '-') mul_expr)*
mul_expr    := unary_expr (('*' | '/' | '//' | '%') unary_expr)*
unary_expr  := '-' unary_expr | power_expr
power_expr  := postfix ['**' unary_expr]                  (* kết hợp phải *)

postfix     := primary postfix_op*
postfix_op  := '.' (IDENT | KW) | '?.' (IDENT | KW)
             | '[' type (',' type)* ']' args              (* gọi generic *)
             | args | '[' slice_or_expr ']' | '?'
             | 'with' with_field (',' with_field)*
slice_or_expr := [expr] ('..' | '..=') [expr] | expr      (* ST-822: cắt lát list/str/bytes *)
with_field  := IDENT ('.' IDENT)* ':' or_expr             (* ST-818: lồng đường dẫn chấm *)

literal     := INT | FLOAT | CHAR | 'true' | 'false'
             | STRING | RAW_STRING | MULTI_STRING | RAW_MULTI
             | BYTES | PATH | SIZE | DURATION | PERCENT
path_lit    := PATH | STRING
map_or_record := '{' [entry (',' entry)* [',']] '}'
entry       := IDENT ':' expr | expr ':' expr
match_body  := NEWLINE INDENT match_arm+ DEDENT
             | (* trong ngoặc: nhánh theo dòng vật lý/cột, VD-266 *)

args        := '(' [arg (',' arg)* [',']] ')'
arg         := expr | '--' IDENT [':' expr] | IDENT ':' expr

primary     := literal | 'self' | IDENT | 'ref' '(' expr ')'
             | 'weak' '(' expr ')'            (* builtin hạ cấp ref[T] -> weak[T] *)
             | 'await' postfix | 'spawn' postfix
             | 'if' if_cond ':' suite ('elif' if_cond ':' suite)* 'else' ':' suite
             | 'match' expr ':' match_body
             | 'cmd' '{' pipeline '}'
             | '(' ')' | '(' expr ')'
             | '(' expr ',' expr (',' expr)* [','] ')'
             | '[' [expr (',' expr)* [',']] ']'
             | 'set{' [expr (',' expr)* [',']] '}'
             | map_or_record
```

Quy tắc phân biệt (lookahead):

- `{ IDENT ':' … }` là **record literal**; nếu mọi khoá là biểu thức/chuỗi thì **map**; trộn ⇒ `VS0207`.
  Khoá tính toán chính thức là `(expr)`; `{[k]: v}` cảnh báo `VS0208`.
- `name[types](args)` là **gọi generic** khi sau `]` là `(`; ngược lại `name[expr]` là index.
- `'(' … ')' '=>'` (hoặc `-> type =>`) là lambda; ngược lại là nhóm/tuple.
- `set{` dính liền là set literal; `set {` là định danh + khối/map.
- `cmd` + `{` là khối lệnh; `cmd` khác là định danh.
- `spawn` chỉ là spawn khi token kế là định danh, `self`, hoặc `(` (lambda inline
  `spawn (fn…)(…)`); `spawn(...)` với định danh hàm tên `spawn` vẫn là lời gọi hàm.
- `if`/`match` dùng như biểu thức **phải có `else`/đủ nhánh**; dạng câu lệnh thì `else` tuỳ chọn.
- `|` **không** là toán tử nhị phân trong biểu thức; chỉ có trong `or_pattern` và pipeline lệnh.

### 3.4 Pattern

```ebnf
pattern     := range_pattern ('|' range_pattern)*
range_pattern := atom_pattern [('..' | '..=') [atom_pattern]]
atom_pattern := [IDENT '.'] IDENT ['(' [pattern (',' pattern)*] ')']
              | 'true' | 'false' | literal | '-' INT
              | '(' [pattern (',' pattern)*] ')'
              | '[' [pattern (',' pattern)*] [',' '..' [IDENT]] ']'
              | '{' [record_pat (',' record_pat)*] [','] '}'
record_pat  := IDENT [':' pattern] | '..'
```

- `None`, `Some(x)`, `Ok(v)`, `Err(e)` là **định danh** được phân giải thành biến thể; viết
  thường của `None`/`Some` là `VS0203`.
- Pattern biến thể enum hỗ trợ cả tên trần (`Circle(r)`) lẫn dạng có tiền tố kiểu (`Shape.Circle(r)`).
- List rest: `[a, ..]`, `[a, ..rest]` cần ≥1 phần tử; `[..]`/`[..rest]` khớp mọi list kể cả rỗng;
  `..` phải ở cuối.
- Pattern bản ghi `{name, age}` / `{name: n, ..}`; `..` bỏ các trường còn lại.
- Range pattern chỉ dùng cho kiểu sắp được; `for` chỉ nhận range `int` (`VS0416`).

### 3.5 Kiểu

```ebnf
type        := type_primary ('?' | '??')*
type_primary := dotted_path ['[' type (',' type)* ']']
              | 'dyn' dotted_path
              | 'ref' '[' type ']'          (* ST-1369: ô nhớ heap; xem §4.1/§4.9 *)
              | 'weak' '[' type ']'         (* ST-1369: tham chiếu yếu *)
              | 'cap' '[' dotted_path ']'
              | 'fn' '(' [type (',' type)*] ')' '->' type
              | '(' [type (',' type)*] ')'
              | '{' record_type '}'
record_type := IDENT ':' type (',' IDENT ':' type)*
```

- `T?` = `Option[T]`; `T??` = `Option[Option[T]]`; mỗi token `?` thêm **một** lớp, token `??`
  thêm **hai** lớp. `T???` hợp lệ. Không làm phẳng optional.
- `cap[Kind]` chỉ nhận `Kind` ∈ {`Dir`, `File`, `Net`, `Proc`, `Env`, `Term`}; `(write)` chỉ hợp lệ
  trên `Dir`/`File`; `@ path`/`@ "host"` chỉ xuất hiện trên **tham số**, không trong kiểu.
- `fn(T, …) -> U` là kiểu hàm; `()` là unit; `(A, B)` là tuple; `{a: A, b: B}` là record ẩn danh.
- `list[T]`, `set[T]`, `map[K, V]`, `stream[T]`, `Result[T, E]`, `Option[T]`, `Chan[T]`, `Task[T]`,
  `ref[T]`, `weak[T]` là các kiểu tham số dựng sẵn; `dyn Trait` là kiểu đối tượng trait động (dispatch tra
  theo tên kiểu runtime + tên method, 0 `unsafe`). Thiếu tham số kiểu cho `ref`/`weak` (vd `weak` trần) báo
  `VS0401`; sai số lượng đối số phương thức cũng là `VS0401`/`VS0412`.

### 3.6 Chế độ lệnh

```ebnf
shell_file  := shell_item*
shell_item  := use_decl | from_use_decl | fn_decl | cmd_decl | shell_let | pipeline NEWLINE
shell_let   := 'let' IDENT [':' type] '=' pipeline

pipeline    := stage ('|' stage)* ['&']
stage       := word_cmd arg* | '(' expr ')'
word_cmd    := WORD | '^' WORD | '$' IDENT ('.' IDENT)*
arg         := WORD | flag | STRING | RAW_STRING | '(' expr ')' | closure_arg | '[' word ']'
flag        := '--' IDENT ['=' expr] | '-' IDENT ['=' expr] | '--'
closure_arg := IDENT '=>' closure_body | field_shorthand
closure_body := expr            (* parser cắt tới | ; & NEWLINE ở độ sâu 0 *)
field_shorthand := expr         (* biểu thức dùng `it` ngầm; cmd_lower phân giải *)
```

- Pipeline nối bằng `|` ở **độ sâu ngoặc 0**; `;` tách nhiều pipeline trong một dòng; `&` chỉ ở
  **cuối dòng** (chạy nền — hiện `VS0605`).
- `^tên` buộc gọi chương trình ngoài (hiện `VS0606` nếu không có host); tên lạ là chương trình ngoài
  (trừ `--no-extern`).
- `|>` trong chế độ lệnh là **lỗi cú pháp**.
- Tham số `--name`/`-n` bind vào tham số `--name` của `cmd`; `--` kết thúc cờ.
- `$x` biến phiên; `$env.NAME` biến môi trường; biến chưa bind là lỗi.
  **Hiện thực VS0**: `$x`/`$env.NAME` báo `VS0604` (tính năng VS1); khai báo (`use`/`let`/`fn`/
  `cmd`/…) phải đứng **trước pipeline đầu tiên** (`VS0201`) — dù văn phạm dưới đây không ràng buộc
  thứ tự.
- `.vish`: dòng cột 1 bắt đầu bằng `use/fn/cmd/type/enum/trait/impl/const/...` là khai báo; `let`
  ở cột 1 là khai báo nếu RHS là biểu thức script và mọi tên đã bind, ngược lại là shell-let.
- `fn main` trong `.vish` chỉ dùng để khai báo `cap`; nếu thân có câu lệnh ⇒ `VS0201` (ST-93b).

---

## 4. Hệ kiểu và ngữ nghĩa tĩnh

### 4.1 Kiểu dựng sẵn

| Nhóm | Kiểu |
|---|---|
| Số | `int` (`i64`), `float` (`f64`) |
| Logic/ký tự | `bool`, `char` |
| Văn bản | `str` (UTF-8, bất biến), `bytes` |
| Hệ thống | `path`, `size`, `duration`, `percent`, `Span` |
| Thời gian | `Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime` |
| Tập hợp & luồng | `list[T]`, `set[T]`, `map[K, V]`, `stream[T]`, tuple `(A, B, …)` |
| Rỗng/lỗi | `()`, `never`, `T?`, `Result[T, E]`, `Error`, `AnyError` |
| Bất đồng bộ | `Task[T]`, `Chan[T]` |
| Tham chiếu | `ref[T]` (ô nhớ heap), `weak[T]` (tham chiếu yếu) |
| Đa hình động | `dyn Trait` (và `list[dyn Trait]`) |
| Động | `Json`, `SqlValue`, `RowSet` (chỉ khi `from std/sqlite use SqlValue, RowSet`) |
| Quyền | `cap[Dir]`, `cap[File]`, `cap[Net]`, `cap[Proc]`, `cap[Env]`, `cap[Term]` |
| Hàm | `fn(A, B) -> C` |

- `Option[T]` tương đương `T?` (10 phương thức lõi: `is_some`, `is_none`, `unwrap_or`,
  `unwrap_or_else`, `map`, `and_then`, `filter`, `ok_or`, `expect`, `unwrap`); `Result[T, E]` là enum thật
  (13 phương thức lõi: `is_ok`, `is_err`, `ok`, `err`, `unwrap_or`, `unwrap_or_else`, `map`,
  `map_err`, `and_then`, `context`, `expect`, `unwrap`, `unwrap_err`); `Span` là bản ghi dựng sẵn
  (`{file: str, line: int, col: int, end_line: int, end_col: int}`, có `.to_str() -> str`);
  `Error` là bản ghi dựng sẵn `{message: str, source: Error?, span: Span?, kind: str, code: str}`;
  `AnyError` là **alias** của `Error`. Từ `ST-1417`, `kind`/`code` là metadata máy đọc được ổn định
  (không bản địa hoá; mặc định `kind = "error"`, `code = ""` khi viết dạng cũ `Error(message:, source:,
  span:)` hoặc literal có annot, nhờ mặc định HIR trong lowering; `kind`/`code` tường minh/`with` dùng
  bình thường; JSON encode có thêm hai trường; một số lỗi `std/*` gắn `kind` theo nhóm module và
  `code = "<module>.<fn>"`: mọi lỗi `std/*` (`fs/net/http/io/env/sqlite/json/time/crypto/coll/shell/testing/...`) đã gắn qua `hop_nhat_fs_ten`/`err_std` (`ST-1419`, `ST-1422`, `ST-1427`; kể cả helper dùng chung `crypto::err_res`, `shell::tra_kq`, `testing::loi_assert`, `time_json::err_res`, `coll::boc_list` và mọi nhánh `fs_net/dispatch.rs`). Từ `ST-1411`, `Result.context(msg)` khi lỗi
  là bản ghi `Error` giữ nguyên bản gốc trong `.source` (chuỗi lồng truy được `source.source.message`)
  trong khi `.message` vẫn gộp `msg: gốc`; từ `ST-1417` `.context` kế thừa `kind`/`code` của `Error`
  gốc (nguồn không phải `Error` mang `kind = "context"`, `code = ""`); lỗi `str` giữ `source: None` như cũ. `ProcOut` là bản ghi dựng sẵn `{code: int, stdout: str, stderr: str}` (`RecId(3)`,
  trả bởi `proc.run_out`/`proc.run_with_out`, chỉ hiện qua kết quả/chú thích kiểu, không phải prelude).
- `set[T]` là kiểu tập hợp tách biệt (literal `set{…}`, 13 phương thức nội tại: `len`, `is_empty`,
  `has`, `add`, `remove`, `union`, `intersect`, `diff`, `symmetric_diff`, `is_subset`,
  `is_superset`, `to_list`, `stream`).
- `stream[T]` là kiểu luồng kéo lười (khởi tạo từ `.stream()`, **22** phương thức nội tại: 8 gốc
  `map`, `filter`, `filter_map`, `take`, `skip`, `collect`, `count`, `first` và 12 adapter/tiêu thụ
  `flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`,
  `last`, `nth`; từ `ST-1415` thêm `try_collect`/`try_for_each` cho `stream[Result[T, E]]` dừng sớm ở
  `Err` — `Ok` gom thành `Ok(list[T])`/gọi callback `fn(T) -> ()`, gặp `Err(E)` trả `Err(E)` ngay và
  đánh dấu stream cạn, không kéo tiếp; phần tử không phải `Result` trap `VS0501`; hỗ trợ vòng lặp
  `for` lười). `flat_map` nhận callback trả `list[U]` hoặc `stream[U]` (stream con được bung lười
  từng phần tử, `ST-1423`; stream con dùng chung qua nhiều phần tử tiêu thụ một lần); `enumerate` sinh cặp `tuple[int, T]` như `list.enumerate` (in dạng `[i, x]`); `chain`/
  `zip` nhận `stream[T]` hoặc `list[T]`; `fold(init, fn(acc, x) -> U)`; từ `ST-1409` `zip` ước lượng
  chặn trên độ dài (List/Set/Range + Map/Filter/FilterMap/Enumerate/TakeWhile/DropWhile/Take/Skip/
  Chain/Zip) và kéo phía ngắn hơn trước nên **không kéo thừa** phần tử phía dài khi ước lượng được
  (vd `stream(0..1e9).zip([10,20])` chỉ kéo trái 2 lần); khi không ước lượng được vẫn có thể kéo thừa
  một phần tử phía dài như trước.
- `Json` là enum dựng sẵn `Null | Bool(bool) | Num(int|float) | Str(str) | Arr(list[Json]) | Obj(map[str, Json])`.
- `SqlValue`/`RowSet` chỉ hiện khi `from std/sqlite use SqlValue` / `from std/sqlite use RowSet` (hoặc qua namespace `sqlite`; `use std/sqlite` một mình không đổ tên trần).
- `never` là kiểu của `panic(...)` và biểu thức phân kỳ (`return`, `break`, `continue`).
- **`ref[T]` / `weak[T]`** (`ST-1369`, từ `v0.13.0`; từ `ST-1407` ô nhớ bọc `VisRef` để Drop
  lặp — `Value::Ref(Rc<VisRef>)` chỉ là chi tiết cài đặt, ngữ nghĩa/API ngôn ngữ không đổi): `ref(expr)` tạo ô
  nhớ heap mới, thay hẳn hành vi identity cũ; `weak(r)` (chỉ nhận
  `ref[T]`) hoặc `r.weak()` tạo `weak[T]`. Phương thức lõi: `ref[T]` có `get() -> T`, `set(v: T)`,
  `replace(v: T) -> T`, `weak() -> weak[T]`, `is_alive() -> bool` (luôn `true`); `weak[T]` có
  `upgrade() -> ref[T]?` (`Some` khi ô nhớ còn sống, `None` sau khi `ref` cuối bị huỷ) và
  `is_alive() -> bool`. `==`/`!=` so theo **danh tính ô nhớ**; `Show`/`str` in `<ref>`/`<weak>`; mượn động
  xung đột trả trap `VS0501` (mẫu catalog `t0626`) ở cả interp lẫn VM, không panic Rust; `ref`/`weak` không
  `Sendable` — gửi sang worker bị từ chối `VS0508`. `weak` phá được vòng chu trình; từ `ST-1425`
  (`0.15-1A`) `CycleTracker` theo dõi thêm ô `ref` nên vòng `ref` thuần (và vòng qua `Env`/`Chan`/container/
  closure) được thu tự động khi không còn gốc ngoài (xem §4.9/§12).
- **Quyền `cap[...]`** (`ST-1387`): `cap[Env]` nhận `@ "TÊN"` hoặc `@ "*"` (**str literal**; `@ p"…"` ⇒ `VS0412`,
  mẫu `t0627`); `cap[Term]` **không** nhận `@` (`cap[Term] @ "x"` ⇒ `VS0412`, mẫu `t0044`); `(write)` chỉ
  cho `Dir`/`File`; nhiều tham số `cap[Env]` hợp thành allowlist. Cưỡng chế `cap[Env]`/`cap[Term]` ở §6.2/§6.3.
- **Kiểu thời gian hạng nhất (`v0.14.0`, `ST-1393`)**: `Instant` (mốc UTC mili-giây từ epoch),
  `DateTime` (instant + offset cố định ±23:59), `TimeZone` (`Utc`/offset cố định/tên IANA),
  `ZonedDateTime` (instant + `TimeZone` + offset hiện tại), `PlainDate`, `PlainTime`,
  `PlainDateTime` (lịch dân sự không múi giờ). Lịch proleptic Gregorian năm `0000..=9999`, chính xác
  mili-giây; `==`/`!=` theo giá trị, `cmp`/`hash`, `show`/`str` (format canonical); gán sai kiểu ⇒
  `VS0412`; gửi worker qua `SendValue::Time`. Phương thức ngắn qua `time_method_alias` (ví dụ
  `d.format()`, `i.epoch_ms()`, `zdt.format()`, `pd.add_days(1)`, `p.in_zone(z, "reject")`); gọi đầy đủ
  `time.*` vẫn giữ nguyên. `PlainDateTime.epoch_ms()`/`from_ms()` hiểu là giờ dân sự **giả định UTC**;
  `DateTime` không phân biệt `-00:00`/`+00:00`; DST gap/fold qua `zoned_from_plain(pdt, zone, policy)`
  với `reject|earlier|later|compatible` (gap: `earlier` sớm nhất, `later`/`compatible` muộn nhất; fold:
  `earlier`/`compatible` sớm nhất, `later` muộn nhất; `reject` ⇒ `Err`) xem §8.3/§12.
- **Không** có trong `v0.14.0`: `Future[T]`, `Iterator[T]`, `Service[P]`, `decimal`, `bigint`,
  `select {}`, `std/sync` (xem §12). Các kiểu thời gian `Instant`/`DateTime`/`TimeZone`/
  `ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` **đã có từ `v0.14.0`**; hàm
  `time.zone_offset`/`time.format_rfc3339_zone` đã có từ `v0.13.0`.

### 4.2 Kiểu người dùng

```text
type User derives Eq, Show, Json:
    name: str
    age: int?
    email: str? = None

enum Shape derives Show:
    Circle(r: float)
    Rect(w: float, h: float)
    Empty

type UserId = int          # alias trong suốt
type Email(str)            # newtype trong suốt; Email("a@b") / let Email(s) = e
```

- Trường bản ghi bất biến; `u with age: 21` trả bản ghi mới.
- Tạo bản ghi: `User(name: "An", age: 20)` (tham số **có tên**, có thể bỏ trường có mặc định);
  literal `{name: "An", age: 20}` cần kiểu đích.
- Enum: dựng bằng `Circle(2.0)` hoặc `Circle(r: 2.0)`; pattern hỗ trợ cả tên trần (`Circle(r)`) lẫn
  có tiền tố kiểu (`Shape.Circle(r)`).
- `derives` nhận **`Eq`, `Show`, `Json`, `Default`, `Ord`, `Hash`** (derive khác ⇒ `VS0403`, mẫu
  `t0080`). `Eq` từ chối trường `float`/hàm; `Json` từ chối `cap`/`Chan`/`Task`/hàm. Trên
  `type[T]`/`enum[T]`, `derives` được sinh theo **instantiation thật** (`ST-871`, `ST-1388`): `Eq`
  kiểm `float`/hàm sau khi thay thế (`Hop[float]` ⇒ `VS0403` khi instantiate); `Json` dựng
  descriptor riêng cho từng tổ hợp và từ chối instantiation chứa kiểu đệ quy; gọi tĩnh
  `Type.from_json[T](j)` có thể ép tường minh instantiation.
- **`derives Default`** (`ST-1388`, `ADR-038`): sinh method tĩnh `default() -> Self`; gọi
  `T.default()` hoặc `T.default[int]()` (generic theo instantiation cụ thể). Giá trị mặc định:
  `int` 0, `float` 0.0, `bool` false, `str` `""`, `bytes` `b""`, `path` `p""`, `char` `'\0'`,
  `size` 0b, `duration` 0ms, `percent` 0pct, `()` (), `list`/`set`/`map` rỗng, `Option` `None`,
  `Result` ưu tiên `Ok(default T)` nếu `T` có mặc định, ngược lại `Err(default E)`, record dựng đủ
  trường (bản ghi/enum lồng nhau), enum chọn **biến thể đầu tiên** theo thứ tự khai báo dựng được
  mặc định. Từ chối trường/biến thể kiểu hàm, `cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait`
  hoặc đệ quy vô hạn / enum không có biến thể dựng được ⇒ `VS0403` (mẫu `t0630` cho trường,
  `t0631` cho enum). **Chưa có** attribute `#[default]` để chọn biến thể khác; việc dò trường là
  instantiation generic lồng chưa sâu. `impl Default` người dùng được ưu tiên hơn derives.
- **`derives Ord`** (`ST-1388`): sinh `cmp(self, other) -> int` trả `-1/0/1`; so **lexicographic**
  theo thứ tự trường/variant khai báo (enum so thứ tự biến thể rồi tới các trường/vị trí đối số);
  hỗ trợ lồng `list`/`set`/`map`/`Option`/`Result`/record/enum (set/map không phụ thuộc thứ tự chèn).
  Từ chối `float`/hàm/`cap`/`Chan`/`Task`/`ref`/`weak`/`stream`/`dyn Trait` ở mọi độ sâu ⇒ `VS0403`
  (mẫu `t0628`). Phương thức phổ quát `x.cmp(y)` và ràng buộc `[T: Ord]` dùng cùng ngữ nghĩa; kiểu
  không `Ord` gọi `cmp` ⇒ `VS0412`; `impl Ord` người dùng được ưu tiên.
- **`derives Hash`** (`ST-1388`): sinh `hash(self) -> int` dùng FNV-1a 64-bit, trả `int` không âm
  63-bit (`hash & 0x7fff_ffff_ffff_ffff`), ổn định và thỏa `a == b ⇒ hash(a) == hash(b)`; hỗ trợ
  lồng `list`/`set`/`map`/`Option`/`Result`/record/enum; set/map băm **không phụ thuộc thứ tự
  chèn**. Từ chối `float`/hàm/kiểu không băm ổn định ở mọi độ sâu ⇒ `VS0403` (mẫu `t0629`).
  Phương thức phổ quát `x.hash()` và ràng buộc `[T: Hash]` dùng cùng ngữ nghĩa; kiểu không `Hash`
  gọi `hash` ⇒ `VS0412`; `impl Hash` người dùng được ưu tiên.
- `type`/`enum` generic dùng `[T]`; khởi tạo `Hop[int]`. Trường đệ quy kiểu generic
  (`next: Node[T]?`) được chuẩn hoá về đúng instantiation `Node[int]` nên danh sách/cây generic
  chạy bình thường (`ST-871`).
- Alias/newtype **trong suốt**: cùng kiểu, cùng runtime; không có kiểm kiểu mới.

### 4.3 Suy kiểu và chuyển đổi

- Suy kiểu **cục bộ hai chiều** trong một hàm; không suy toàn chương trình.
- Bắt buộc ghi: chữ ký hàm cấp tệp (kiểu trả khi khác `()`), trường bản ghi, `const`, kiểu khai
  báo `type`/`enum`.
- `let`/`var` có thể bỏ kiểu nếu RHS đủ thông tin. Literal rỗng `[]`/`{}` tự nó không mang kiểu
  phần tử: khi phần tử/kiểu của nó còn là `{error}` (chưa suy được) và **không có nguồn generic**,
  việc ép tới một kiểu cuối cụ thể tại một trong 23 biên ép-kiểu-cuối (kể cả lá `Var`) bị chối
  `VS0412` kèm gợi ý chú thích kiểu tường minh tại điểm khai báo (cổng kiểu-cuối ST-514i/m/n).
  Vẫn được chấp nhận khi: literal rỗng có chú thích đích (`let xs: list[int] = []`), rỗng-sinh-từ-rỗng
  (container dựng từ container rỗng, vd `let xs = []`), hoặc phần tử suy từ tham số generic
  (vd `fn wrap[T](x: T) -> list[int]: let xs = [x]`). Đối chiếu: các fixture `prov-*` trong
  `test/sem/generic/` và test `crates/vis-cli/tests/lang_it/dyn_ret_bprime.rs`.
- Không chuyển đổi ngầm giữa số. Ngoại lệ chuẩn tắc (VD-599, mở rộng VD-617): literal `int`
  **trần** — kể cả literal phủ định `-1`/`--1` — được nới tại mọi biên `float` đã nhận
  (`let`/`var`, đối số, `return`, phần tử container, trường enum/bản ghi, `Some(…)`, đối số qua
  `dyn`) và được hạ thành `Float` thật ở runtime (không lưu `Int` trá hình; `json.encode` ra
  `1.0`). Literal trần vào `float?` (**một lớp** `Opt`) cũng được nhận; auto-lift `T → T?` bọc
  `Some(Float)` tại `let`/gán/return. Biến `int`, `int? → float?`, `float?? = 1` và biểu thức
  không-phải-literal vẫn bị chối `VS0412`.
- `str(x)` = `x.show()`; in dùng `Show`. Hàm chuyển đổi tường minh `int(x)` và `float(x)` hỗ trợ
  `int`/`float`/`bool` (chuyển từ `str` dùng `str.parse_int`/`str.parse_float`); `path(x)` chuyển
  tường minh `str -> path` — chỉ nhận `str`, sai kiểu `VS0412`, sai arity `VS0401`, tương đương
  literal `p"..."` kể cả khi `p"..."` có nội suy (`ST-1292`/`VD-950`).
- `str` không có `s[i]`; dùng `.chars()`, `.byte_len()`, `.char_at(i)`, `.split(...)` (các hàm
  hiện có trong API `std/str`).

### 4.4 Optional và `Result`

- Tự nâng `T → T?` **một lớp** ở: `let`, gán lại `var`, đối số, `return`, biểu thức cuối thân hàm
  (hoặc closure `fn(…) -> T?:`) và trường của constructor bản ghi `T(...)`. **Không** nâng bên
  trong literal `{…}`, phần tử `list`, hay entry `map` — ở đó phải bọc `Some(…)` cho đồng nhất.
  Không nâng lặp nhiều lớp.
- Với đích `T??`:

  | Nguồn | Kết quả |
  |---|---|
  | `None` | `None` lớp ngoài |
  | `Some(None)` | giữ `Some(None)` |
  | `Some(Some(x))` | giữ |
  | `Some(x)` | nâng một lớp → `Some(Some(x))` |
  | `x` (không optional) | `VS0412` (không nâng hai lớp) |

- `?` trên `T?` chỉ trong hàm trả `U?`; trên `Result[T, E]` chỉ trong hàm trả `Result[U, F]`.
- `?.` trên `T?` trả `T?`; gọi method qua `?.` không đánh giá đối số khi `None`.
- `??` nhận vế phải cùng kiểu đã bỏ optional; ngắn mạch.
- `xs[i]` panic (`VS0503`) khi ngoài phạm vi/âm; `xs[i]?` trả `T?`; `.get(i)` trả `T?`.
- `if let PAT = EXPR:` / `while let PAT = EXPR:` nhận pattern; pattern không khớp thì rẽ nhánh
  `else`/thoát vòng.
- `let PAT = EXPR else: …` dùng cho pattern có thể không khớp; khối `else` phải thoát.

### 4.5 `match` và phủ

- Phải xét hết; thiếu nhánh là `VS0402` (liệt kê nhánh thiếu).
- Guard `if` **không** chứng minh phủ; kiểu vô hạn (`int`, `float`, `str`, …) bắt buộc có `_`.
- Range pattern không dùng để chứng minh phủ kiểu vô hạn.
- Or-pattern `A(x) | B(x)`; guard, pattern lồng, list rest, record pattern.
- `match` là biểu thức khi mọi nhánh cho giá trị; dùng làm câu lệnh cũng được.

### 4.6 Số học và toán tử

Bảng ưu tiên (cao → thấp):

| Mức | Nhóm | Toán tử | Kết hợp |
|---|---|---|---|
| 1 | postfix | `.` `?.` `()` `[]` `?` `with` `[T]` | trái |
| 2 | luỹ thừa | `**` | phải |
| 3 | một ngôi | `-` | phải |
| 4 | nhân | `* / // %` | trái |
| 5 | cộng | `+ -` | trái |
| 6 | khoảng | `.. ..=` | không kết hợp |
| 7 | coalesce | `??` | phải |
| 8 | so sánh | `== != < <= > >=` | không kết hợp |
| 9 | phủ định | `not` | phải |
| 10 | hội | `and` | trái, ngắn mạch |
| 11 | tuyển | `or` | trái, ngắn mạch |
| 12 | nối | `\|>` | trái |

Hệ quả: `-2 ** 2` = `-(2 ** 2)` = `-4`; `2 ** 3 ** 2` = `512`; `1 < x < 10` là lỗi cú pháp;
`a ?? b == c` = `(a ?? b) == c`; `not a == b` = `not (a == b)`.

Kiểu kết quả (bảng chuẩn của `tyck/num.rs`):

| Toán tử | Kiểu hợp lệ | Kết quả |
|---|---|---|
| `+ -` | `int`, `float`, `size`, `duration`, `percent` cùng kiểu; `str + str` | cùng kiểu / `str` |
| `*` | `int*int`, `float*float`, `size*int`, `size*percent`, `duration*int`, `duration*percent`, `percent*int` | kiểu đơn vị tương ứng |
| `/` | `int/int` | **luôn `float`** |
| `//` | `int/int` | `int` (làm tròn **xuống**) |
| `%` | `int%int`, `size%int`, `size%size`, `duration%int`, `duration%duration`, `percent%percent` | cùng kiểu |
| `**` | `int**int`, `float**float` | cùng kiểu; mũ âm với `int` là trap `VS0501` |
| `size / size`, `duration / duration` | | `float` |
| `size / int`, `duration / int`, `percent / int` | | cùng kiểu |
| `percent / percent` | | `float` |

Ngữ nghĩa số:

- `int` tràn lúc chạy = trap `VS0507`; literal tràn = lỗi biên dịch `VS0104`.
- `/0`, `//0`, `%0` với `int` = trap `VS0502`; `float / 0.0` theo IEEE (±inf/NaN, không trap).
- `//` làm tròn xuống; `%` cùng dấu **số chia** (`-7 % 2 == 1`, `7 % -2 == -1`).
- `NaN == NaN` là `false`; float không có `Eq`; so sánh thứ tự dùng `total_cmp` trong sắp xếp.
- `size`/`duration`/`percent` hiển thị theo R10: `size` thang thập phân (`1024` → `1.02kb`),
  `duration` ghép giảm dần (`150m` → `2h30m`), `percent` dạng `50pct`; phép khác đơn vị là
  `VS0412`/`VS0414`.
- Bit: `std/bit` đã có 7 phép bit `bit.band/bor/bxor/bnot/shl/shr/ushr` trên `int` 64-bit bù hai (`ST-875`/`VD-899`). `|` **không** phải bit-or.

### 4.7 Hàm, closure, generic, trait

- Tham số: vị trí, mặc định `= expr`, có tên `--x: T` (script truyền `f(--x: 1)`), variadic
  `...rest: T` đặt cuối. Đối số có tên `b: 5` khớp theo tên, phải đứng sau đối số vị trí.
- Biểu thức cuối thân hàm là giá trị trả về; `return` trả sớm; `never` tương thích mọi kiểu.
- Tham số bất biến; chỉ `var self` được gán. `&self` được chấp nhận và hạ như `self`.
- Closure: `x => expr`, `(a, b) => expr`, `(x: T) -> U => expr`, `fn(x: T) -> U: suite`.
  Closure bắt biến theo giá trị; không có closure đa hình.
- Generic: `fn f[T](x: T) -> T`; ràng buộc `[T: Show]`, `[R: has {size: size}]` được kiểm tại
  điểm gọi (`ST-810`: kiểu cụ thể không impl ⇒ `VS0412`, gọi method ngoài bound ⇒ `VS0403`);
  dùng `dyn Trait` cho đa hình động; gọi tường minh `f[int](x)`. Upcast `kiểu cụ thể → dyn Trait`
  và `T → dyn Trait` khi `T` có bound (kể cả qua `list`/`set`/`map`/`Option`/`Result`/tuple và
  tham số/return hàm generic) được kiểm tĩnh (`ST-872`); `T` không bound ép sang `dyn` ⇒ `VS0412`.
- Trait: `trait T:` + method chữ ký (có thể có thân mặc định); `impl T for X:`; `impl X:` method
  nội tại. Hỗ trợ đa hình động **`dyn Trait`** / **`list[dyn Trait]`** bằng dispatch tra theo tên
  kiểu runtime + tên method (0 `unsafe`) cho trait đối tượng an toàn (phương thức nhận `self`,
  không generic phương thức); không có kế thừa cài đặt ngoài method mặc định.
- Gọi method qua `dyn Trait` kiểm đối số theo chữ ký trait: đúng arity (sai ⇒ `VS0401`) và đúng
  kiểu từng đối số so với chữ ký tại điểm gọi (sai ⇒ `VS0412`). Method thừa hưởng của siêu-trait
  gọi được qua `dyn` của trait con (hàng chữ ký tổ tiên được làm phẳng — flatten — vào khóa trait
  con). `dyn Eq` và `dyn Error` **trực tiếp** bị chối `VS0301` (theo VD-597 Q4 / VD-600). Dispatch
  lúc chạy tra theo **tên kiểu runtime + tên method**; chiều trait được lấy tĩnh tại điểm gọi,
  không nằm trong khóa runtime (theo VD-600).
- Trait dựng sẵn: `Show` (`fn show(self) -> str`; `Error: Show` với `message/source/span`; `Error` còn có trường `kind`/`code`),
  `Default` (`fn default(self) -> Self`), `Ord` (`fn cmp(self, other) -> int`), `Hash`
  (`fn hash(self) -> int`); có thể `impl` tay và dùng làm ràng buộc generic `[T: Default]` /
  `[T: Ord]` / `[T: Hash]`.
- `derives Show/Eq/Json/Default/Ord/Hash` sinh method thật (kể cả kiểu generic theo instantiation
  thật — `ST-871`, `ST-1388`); `impl` người dùng thắng derives. `Json` sinh `to_json() -> Json` và
  `Type.from_json(j: Json) -> Result[Type, Error]`, hỗ trợ `Type.from_json[T](j)` khi cần chọn
  instantiation generic; `Default` sinh `T.default()` / `Type.default[T]()`; `Ord`/`Hash` sinh
  `cmp`/`hash` và mở phương thức phổ quát `x.cmp(y)` / `x.hash()`.
- Không có overload theo kiểu; khai trùng tên cùng phạm vi là `VS0302`.

### 4.8 Phạm vi, che tên, bất biến

- `let` bất biến; `var` đổi được; `let` **được che tên** trong cùng phạm vi; `var` khai lại cùng
  phạm vi là `VS0302`.
- **`NamePolicy::Strict`** bật mặc định: tên biến/tham số không được trùng tên kiểu/hàm dựng sẵn
  cố định ở các vị trí gây mơ hồ.
- Tham số, biến `for`, binding `match`/`if let` cũng là khai báo; che tên ngoài, không khai lại
  trong cùng phạm vi.
- Gán cho `let`/tham số là `VS0413`; gán lồng `a.b.f = v`/`xs[i].f = v` chỉ trên gốc `var`.

### 4.9 Giá trị, bộ nhớ, thứ tự

- Mọi kiểu trừ `cap`/`chan`/`task`/`fn`/`stream` có **ngữ nghĩa giá trị**; gán/sao chép độc lập về
  ngữ nghĩa.
- Cài đặt **RC + copy-on-write** (`size_of::<Value>() == 32`) kết hợp **`CycleTracker`** (bộ thu
  hồi chu trình Bacon–Rajan 0 `unsafe` cho `Env <-> Closure`, `Chan` tự giữ và (từ `ST-1425`) ô `ref`,
  gọi tự động khi dọn cuối chạy). Không có GC dừng toàn cục (stop-the-world). **Drop lặp (`ST-1407`)**: payload
  `VisList`/`VisMap`/`VisSet`/`VisRecord`/`VisEnum`/`VisRef` cài `Drop` dùng worklist — giải phóng
  đồ thị `list`/`map`/`set`/`record`/`enum`/`ref` lồng 50 000 tầng trên thread stack 1 MiB không tràn
  (test `drop_iter::tests::drop_lap_*`); `Value` vẫn `size_of == 32`, `Deref` của `VisList`/`VisRef`
  giữ thao tác cũ. **`ref`/`weak` & chu trình** (`ST-1369`, cập nhật `ST-1425`): `ref[T]` là
  `Value::Ref(Rc<VisRef>)`, `weak[T]` là `Value::Weak`; `weak` phá được vòng; `CycleTracker` theo dõi
  `Env`/`Chan`/`Ref` nên vòng `ref` thuần (kể cả qua list/map/record/enum/closure) được thu khi không còn
  gốc ngoài (`gc::collect`, stress 10k vòng `ref` 0 rò rỉ). Vòng `ref` đi qua container trung gian có
  refcount ngoài vẫn được giữ bảo thủ (không thu nhầm). Mọi thao tác dùng `try_borrow`/`try_borrow_mut`; xung đột mượn trả trap
  `VS0501` (`t0626`), không panic Rust. `ref`/`weak` so sánh theo danh tính ô nhớ, `Show` in `<ref>`/`<weak>`,
  và không gửi được sang worker (`VS0508`).
- `map` giữ **thứ tự chèn** (`Value::Map(Rc<VisMap>)` CoW + chỉ mục băm lười); khoá trùng trong
  literal tĩnh là `VS0412`, khoá tính toán trùng thì runtime **last-wins** (giữ khoá gốc và vị trí
  chèn đầu; `remove` giữ thứ tự còn lại, `set` lại chèn cuối). So sánh map theo ánh xạ, không theo
  thứ tự.
- `set{…}` tạo kiểu **`set[T]`** thật (khử trùng theo `==`, giữ thứ tự chèn ổn định, hỗ trợ 8
  phương thức nội tại và `for x in s:`).
- Đánh giá trái sang phải: toán hạng, phần tử literal, trường bản ghi, đối số (vị trí trước, tên sau).
- `and`/`or`/`??` ngắn mạch; toán hạng phải không được đánh giá khi trái quyết định.
- `print(a, b, …)` in từng giá trị bằng `show`, cách nhau **một** dấu cách; `print()` in dòng trống.
  `print(cap)` bị kiểm kiểu từ chối `VS0412`; dùng `str(cap)` nếu cần chuỗi hiển thị.
- `show`: `str` in nguyên văn; `char` bọc `'…'` và escape điều khiển; `bytes` bọc `b"…"`;
  list `[a, b]`; set `set{a, b}`; map `{k: v}`; record `Tên(f: v, …)`; enum `BiếnThể(v, …)`;
  `Error` chỉ in `message`; task `<tác vụ>`, kênh `<kênh>`, stream `<stream>`, `ref[T]` `<ref>`,
  `weak[T]` `<weak>`, cap `<cap[Kind] root>` (qua `str(cap)`).

---

## 5. Bất đồng bộ, ngân sách, worker

### 5.1 `async`, `Task`, `await`, `spawn`

- `async fn` cấp tệp, `async fn` trong `impl`/`trait`, và `async cmd` được hỗ trợ; `async` trên
  biến/thân hàm khác là `VS0415`.
- Gọi `async fn` **không chạy thân**; trả `Task[T]`. `await t` chạy/hoàn tất task và trả `T`.
- `spawn f(args)` / `spawn obj.m(args)` / `spawn <closure>` (kể cả lambda inline
  `spawn (fn…)(…)`) tạo task đã đăng ký. Closure chỉ đọc capture: ghi vào biến ngoài closure là
  `VS0413` tĩnh; đối số `--tên` của closure xếp theo tham số khai báo (sai/thiếu ⇒ `VS0412`).
  Closure không `Sendable` ⇒ `VS0508` khi `--workers > 1` (closure cục bộ trong thân task worker
  vẫn chạy).
- `Task[T]` có `cancel()` (idempotent), `await_timeout(ms)`; hàm lõi `task_all`/`task_race`.
- `scope:` là structured concurrency: con join khi ra khối; `return`/`break`/trap huỷ anh em;
  chạy đúng với `--workers > 1`.
- Chương trình có `async` hoặc kênh chạy trên **runtime frame suspend/resume + reactor/timer**
  (cả interp và VM); thứ tự khởi tạo/enqueue tất định, kênh FIFO.
- Cú pháp `select:` (`ST-1441`/`ST-1442`/`ADR-045`): nhánh `recv`/`send`/`await`/`timeout`/`else`/guard
  trên nhiều `Chan[T]` (kể cả khác kiểu) và `Task[T]`, quét xoay vòng tất định, deadlock `VS0505`,
  huỷ dọn sạch; nhánh `Future` lười trong `select` còn là non-goal. Vẫn giữ `recv_timeout`/`send_timeout`
  + `select_recv*`/`select_send*`.
- Lỗi trong thân task bọc `VS0506` (kèm mã gốc); `await`/join ném lại.

### 5.2 Kênh

- `chan[T](n)` trả `Chan[T]`: hỗ trợ cả **`chan[T](0)` rendezvous** (truyền trực tiếp không đệm +
  wait-set drain mặc định qua định tuyến `hir_can_frame` trên cả interp và VM) lẫn **`n >= 1`** đệm
  hữu hạn.
- Method/hàm kênh: `send(v)`, `recv() -> T?`, `close()`, `recv_timeout`/`send_timeout`, và
  `select_recv*`/`select_send*`; gửi sau `close` là `VS0504`; recv sau close trả hết hàng rồi `None`.
- Kênh đầy/rỗng mà không còn task chạy được ⇒ deadlock `VS0505` (không treo).
- Kênh truyền được qua tham số/`Chan[T]` và xuyên worker (`SharedChan`); giá trị gửi phải
  `Sendable` (`SendValue` zero-copy `Arc<str>`/`Arc<[u8]>`); vi phạm `VS0508`.

### 5.3 Ngân sách thực thi

- Mặc định **40.000.000** đơn vị ngữ nghĩa cho mỗi lần chạy (`--max-budget N` để đổi; `N > 0`).
- `--unlimited-budget` tắt ngân sách ngữ nghĩa; hàng rào fuel nội bộ của VM vẫn giữ.
- Vượt ngân sách ⇒ `VS0510`, exit `101`.
- Ngân sách dùng chung (`SharedBudget`) cho mọi worker/task khi `--workers > 1` hoặc `VIS_WORKERS > 1`;
  worker reserve theo lô, trả dư.

### 5.4 Worker song song (M:N `StealPool`)

- `--workers N` hoặc biến môi trường **`VIS_WORKERS=N`** (`N ≥ 1`) chọn số luồng worker cho tác vụ
  song song (`N = 1` chạy tuần tự một luồng; `wasm32` luôn một luồng).
- `N > 1` dùng bộ lập lịch **M:N work-stealing `StealPool`** thuần `std` (0 `unsafe`, 0 phụ thuộc
  ngoài); mỗi worker có heap riêng, trao đổi dữ liệu qua `SendValue`/`SharedChan` và chia sẻ ngân
  sách qua `SharedBudget`.
- Ghi biến cấp tệp từ worker khác worker sở hữu ⇒ `VS0509` (không có chia sẻ ngầm).
- `ref[T]`/`weak[T]` là ô nhớ một luồng (`Rc<RefCell<…>>`), không `Sendable`: gửi sang worker bị từ chối
  rõ bằng `VS0508` (cả interp lẫn VM, không panic/không rò heap).

---

## 6. Quyền `cap[...]` và host

### 6.1 Mô hình

- Không hàm toàn cục nào chạm hệ thống; thư viện nhận `cap[Dir]`/`cap[File]`/`cap[Net]`/`cap[Proc]`/`cap[Env]`/`cap[Term]`.
- Nguồn quyền: tham số `main` khai `cap`, hoặc `ctx` của phiên (khi có), hoặc dẫn xuất hẹp hơn.
- `print`/stdout là của tiến trình, không phải cap; `io.eprint`/`io.eprintln` và `std/log` ghi stderr nên
  **không** cần `cap[Term]`. `std/fs`/`std/net`/`std/http` cần cap tương ứng khi cưỡng chế; thao tác tệp
  của `std/sqlite` cũng đi qua kiểm tra FS của host khi siết; `std/env`/`std/term`/`std/io` (phần terminal)
  cần `cap[Env]`/`cap[Term]` theo §6.3.
- `cap` không so sánh được (`==` là `VS0412`); không truyền quyền ngầm cho plugin.

### 6.2 Khai báo trên `main`

```text
fn main(data: cap[Dir] @ p"./data", out: cap[Dir] @ p"./out" (write), net: cap[Net] @ "api.example.com") -> Result[(), Error]:
    Ok(())
```

- `@` trên `cap[Dir]`/`cap[File]` là `path` literal (`p"…"` hoặc `"…"`); trên `cap[Net]` là host
  string; trên `cap[Env]` là **str literal** tên biến hoặc `"*"` (`cap[Env] @ p"…"` ⇒ `VS0412`, mẫu
  `t0627`). `cap[Term]` không nhận `@` (`cap[Term] @ "x"` ⇒ `VS0412`, mẫu `t0044`); `(write)` chỉ cho
  `Dir`/`File` (`cap[Net] (write)` hoặc `(write)` trên `Env`/`Term` ⇒ `VS0412`, mẫu `t0045`).
- `cap[Env]` trần hoặc `cap[Env] @ "*"` = mọi biến; `cap[Env] @ "NAME"` = đúng tên `NAME` (khớp chính
  xác); nhiều tham số `cap[Env]` hợp thành allowlist. `cap[Term]` là quyền terminal, không có root con.
- `--grant tên=đường-dẫn` **thay root** của cap đã khai, không thêm quyền mới; tên không khai là
  lỗi dùng (exit 2). `cap[Proc]` nhận nhiều `--grant` làm allowlist lệnh; với `cap[Env]`, `--grant`
  thay allowlist/root đã khai (vd `--grant e=HOME`).
- `--dry` in danh sách cap (stderr) rồi thoát 0, không chạy.

### 6.3 Cưỡng chế

- **Mặc định bật `--strict-caps`**: mọi truy cập fs/net/proc/sqlite tệp/env/term đều yêu cầu `cap[...]`
  hợp lệ ngay cả khi chương trình không khai báo `cap` trên `main`.
- `cap[Net]` khai host cụ thể không tự kèm loopback (ST-935/VD-917); cần loopback thì khai tường minh `localhost`/`127.0.0.0/8`/`::1`.
- **SSRF/DNS pinning tùy chọn (`ST-1432`)**: env `VIS_SSRF_GUARD=1` (giá trị khác rỗng/`0`/`false`/`no`/`off`) chặn mọi đích loopback/private/link-local/unspecified/multicast/CGNAT/tài liệu, kể cả IPv4-mapped IPv6 (`::ffff:127.0.0.1`); kiểm **sau khi phân giải DNS** và nối đúng `SocketAddr` đã duyệt (SNI giữ nguyên); một tên phân giải ra bất kỳ IP bị chặn nào ⇒ từ chối cả tập; `net.resolve` cũng fail-closed khi guard bật; mặc định tắt để tương thích test loopback.
- **`cap[Env]`** (`ST-1387`, `ADR-039`): `env.get`/`env.has`/`env.get_or`/`env.require` kiểm theo **đúng
  tên biến** (`cap[Env]` trần hoặc `@ "*"` cho phép mọi tên; allowlist nhiều `cap[Env] @ "NAME"` khớp
  chính xác); thiếu tên được phép ⇒ trap `VS0604` (exit 2), thông điệp chỉ nêu **tên biến**, không nêu
  giá trị. `env.vars` yêu cầu ít nhất một `cap[Env]`; dưới allowlist chỉ trả các biến được phép (lọc
  trong `EnvGuard`, không rò biến khác). `env.os`/`env.arch` cần một `cap[Env]` bất kỳ. `env.home_dir`
  cần `cap[Env]` toàn quyền (trần/`"*"`) hoặc allowlist khớp `HOME`/`USERPROFILE`; `env.temp_dir` cần
  toàn quyền hoặc allowlist khớp `TMPDIR`/`TMP`/`TEMP`. `env.parse` là hàm thuần nên **không** cần cap.
- **`cap[Term]`** (`ST-1387`): toàn bộ `std/term.*` (`supports_color`, `width`, `paint`, `table`) và
  `io.is_tty`/`io.read_line`/`io.read_stdin` cần `cap[Term]`; thiếu ⇒ trap `VS0604` (exit 2).
  `io.eprint`/`io.eprintln`, `print`/stdout và `std/log` (ghi stderr) **không** cần `cap[Term]`.
  `std/log` và `std/term` đọc 6 biến cấu hình nội bộ cố định (`VIS_LOG_LEVEL`, `VIS_LOG_FORMAT`,
  `NO_COLOR`, `CLICOLOR`, `TERM`, `COLORTERM`) qua `EnvHost::get_cau_hinh` để không đổi hành vi; chương
  trình gọi `env.get("TERM")` vẫn cần `cap[Env]` cho `TERM`.
- **Chế độ kiểm quyền**: `bat=true` khi `--strict-caps` (mặc định) **hoặc** chương trình có khai ít nhất
  một `cap` (kể cả `siet=false` do `--no-strict-caps`/`--audit-caps` nhưng có cap loại khác) — khi đó mọi
  truy cập thiếu cap chuyên biệt đều fail-closed (`VS0604`), không có ngoại lệ cho `Env`/`Term`. `bat=false`
  chỉ xảy ra khi `--no-strict-caps` (hoặc `--audit-caps`) và chương trình **không** khai cap nào; khi đó
  giữ hành vi cũ (không chặn) và `--audit-caps` chỉ ghi log `[audit-caps] thiếu cap[Env]`/`cap[Term]` ra
  stderr mà không chặn. `--audit-caps` mâu thuẫn với `--strict-caps` tường minh ⇒ exit **2**.
- `--no-strict-caps` tắt siết quyền tường minh (in cảnh báo stderr).
- Vi phạm quyền ở biên host ⇒ message có dấu `[quyền]`, mã `VS0604`, exit **2**.
- `--sandbox` áp Landlock trên Linux cho **hệ tệp** (đàm phán mềm `[ABI::V5, ABI::V3]`, xử lý
  `REFER`/`TRUNCATE`/`IOCTL_DEV` trên kernel ≥ 6.10, fail-closed nếu `< V3`); `cap[Net]`/`cap[Proc]`
  vẫn cưỡng chế runtime. Nền khác Linux: `--sandbox` không cưỡng chế được ⇒ exit **3**.
- `--sandbox-check` in 3 dòng (landlock kèm `ABI=V<n>` trên Linux / cưỡng chế runtime / cap điều
  kiện; thêm dòng `strict-caps: bật|tắt` khi truyền tường minh `--strict-caps`/`--no-strict-caps`)
  và thoát `0` (Linux có Landlock), `3` (không có/nền khác), `4` (không đọc được LSM), không chạy.
- `--dry`: giữ nguyên đầu ra stderr mặc định; khi truyền tường minh `--strict-caps`/`--no-strict-caps`
  in thêm dòng cuối `strict-caps: bật|tắt`.
- Đường đọc, ghi và truy vấn siêu dữ liệu (`size`/`list`/`exists`/`walk`/`read_link`/`canonicalize`)
  trên Unix dùng `openat`/`openat2` + `statat`/`readlinkat` theo `fd` (0 `unsafe`); Windows chỉ kiểm
  theo đường dẫn (`FsGuard`), không có danh tính tệp.

### 6.4 Mức bảo đảm theo nền (`v0.2.0`)

| Nền | Cưỡng chế runtime | Kernel sandbox | Trạng thái |
|---|---|---|---|
| Linux x86_64 | `FsGuard`/`NetGuard` (`openat2`/`statat`), `VS0604`, `--strict-caps` mặc định | Landlock đàm phán mềm `[ABI::V5, ABI::V3]` (`--sandbox`, `crates/vis-host-linux`, 21/21 ca) | **Tier 1** — cổng Linux + phát hành `.tar.gz` & `visup` |
| Windows x86_64 | cùng mã, **chỉ theo đường dẫn** | không | **Tier 1** — cổng Windows + phát hành `.zip` & `visup.exe`; caveat `FsGuard` |
| macOS arm64 | cùng mã (`openat`/`statat`, `FsGuard`/`NetGuard`) | không (Darwin không có Landlock) | **Tier 1** (arm64; không Landlock) |
| `wasm32-wasip1` | `WasiHost` preopen; từ chối net/proc/sqlite | preopen của runtime | runner thật có phạm vi (`vis-wasm-suite` 30/30, `vis-wasm-sem` 390/390, `vis-wasm-conformance` 404×2) |
| `wasm32-unknown-unknown` | — | — | **chỉ `cargo check` biên dịch chéo**, không chạy |

Không được viết "macOS/Windows có Landlock" hoặc "wasm32-unknown-unknown chạy được".

---

## 7. Chẩn đoán, mã lỗi, mã thoát

### 7.1 Định dạng

```text
tệp.vis:dòng:cột: error VS0412: kiểu không khớp
```

- `dòng`/`cột` 1-based; cột theo scalar; `vis check --json` phát một object JSON nén.
- Mỗi tệp lỗi cú pháp chỉ báo **một** lỗi đầu (không dồn).
- `vis explain VSxxxx` giải thích mã; `--lang vi|en|ja|zh|ko|all`; `--list` in toàn bộ sổ; `--json`.
- Catalog `MsgId::Catalog` Tier-1 hiện có **631 mẫu** 5 ngữ; các lỗi derive dùng riêng
  `t0628` (`Ord`), `t0629` (`Hash`), `t0630` (`Default` — trường), `t0631` (`Default` — enum);
  `t0627` là thông điệp `cap[Env] @` của `ST-1387`, không dùng cho derive; `t0626` là mượn `ref` xung đột.

### 7.2 Sổ mã

Sổ đóng băng **59 mã** đồng bộ theo `VD-292` (nguồn máy đọc: `agent/API-CODES.txt`; luật `R10`
của `vis-dev` đối chiếu bảng này ↔ tệp, gồm mức và số lượng — `ST-317c`/`#75`):

| Mã | Mức | Nghĩa ngắn |
|---|---|---|
| `VS0101` | error | chuỗi chưa đóng |
| `VS0102` | error | escape không hợp lệ |
| `VS0103` | error | ký tự lạ ngoài bảng token |
| `VS0104` | error | literal số sai/tràn `i64` |
| `VS0105` | error | char literal không đúng 1 scalar |
| `VS0106` | error | byte string có ký tự > `0x7F` |
| `VS0107` | warning | tab (cảnh báo-lỗi; tab = 4) |
| `VS0108` | error | nội suy `{` không đóng |
| `VS0109` | error | thụt lề không khớp đơn vị/DEDENT sai |
| `VS0110` | error | `^` sai ngữ cảnh |
| `VS0201` | error | lỗi cú pháp: token không mong đợi/thiếu vế |
| `VS0202` | error | `%` dùng như phần trăm — viết `50pct` |
| `VS0203` | error | từ khoá đã bỏ — dùng cú pháp mới |
| `VS0204` | error | `const` cần ghi kiểu tường minh — ví dụ `const A: int = 1` *(chuỗi sổ đóng băng `API-CODES.txt`; thông điệp cập nhật theo `VD-563`)* |
| `VS0206` | error | khối `else` của `let … else` phải thoát |
| `VS0207` | error | trộn loại khoá trong `{…}` |
| `VS0208` | warning | `{[k]: …}` khoá là danh sách |
| `VS0211` | warning | tên `X` trùng module std đã import |
| `VS0301` | error | tên không tồn tại |
| `VS0302` | error | khai báo trùng trong cùng phạm vi |
| `VS0303` | error | kiểu không tồn tại |
| `VS0304` | error | chu trình phụ thuộc hằng số (`const`) *(cấp ở `VD-291`/`ST-315d`)* |
| `VS0401` | error | sai số lượng hoặc thứ tự đối số |
| `VS0402` | error | `match` không xét hết trường hợp |
| `VS0403` | error | trường, kiểu hoặc phương thức không tồn tại (cũng dùng khi derive không dùng được: `Eq`/`Json` hoặc `Ord`/`Hash`/`Default` với `t0628`..`t0631`) |
| `VS0405` | error | không có trường này trên kiểu bản ghi |
| `VS0412` | error | kiểu không khớp (cũng dùng khi `return`/`break`/`continue`/`?` nằm trong biểu thức `defer`; `@`/`(...)` sai trên `cap[...]`: `t0627` cho `cap[Env] @ p"…"`, `t0044` cho `cap[Term] @ …`; và gọi `cmp`/`hash` trên kiểu không `Ord`/`Hash`) |
| `VS0413` | error | gán vào ràng buộc bất biến (`let`) |
| `VS0414` | error | toán tử không hỗ trợ cho kiểu này |
| `VS0415` | error | `async` sai chỗ |
| `VS0416` | error | range chỉ nhận `int` (cho `for`) |
| `VS0417` | warning | bỏ qua giá trị trả về của lời gọi/phương thức thuần (must_use) |
| `VS0418` | warning | biểu thức mẫu của `if let` luôn khớp (irrefutable) |
| `VS0501` | error | lỗi runtime: phép toán/tính năng chưa hỗ trợ (gồm `panic`/`assert`; mượn `ref` xung đột dùng mẫu `t0626`) |
| `VS0502` | error | chia hoặc lấy dư cho 0 |
| `VS0503` | error | chỉ số ngoài phạm vi |
| `VS0504` | error | gửi vào kênh đã `close` |
| `VS0505` | error | deadlock kênh |
| `VS0506` | error | tác vụ `async fn` lỗi (kèm mã gốc) |
| `VS0507` | error | tràn `i64` lúc chạy |
| `VS0508` | error | giá trị không gửi được sang tác vụ khác (gồm `ref`/`weak`) |
| `VS0509` | error | ghi biến cấp tệp chéo worker (`W > 1`) |
| `VS0510` | error | vượt ngân sách thực thi ngữ nghĩa |
| `VS0511` | error | VM safety fuel cạn (hàng rào an toàn bytecode, không phải ngân sách ngữ nghĩa) *(VD-585)* |
| `VS0512` | error | VM hết thời gian chạy tối đa (deadline wall-clock) *(VD-585)* |
| `VS0601` | error | không có lệnh này trong bảng chữ ký |
| `VS0602` | error | sai đối số lệnh |
| `VS0603` | error | pipeline không nối được |
| `VS0604` | error | tính năng chưa hỗ trợ (gồm vi phạm quyền `cap[Dir]`/`File`/`Net`/`Proc`/`Env`/`Term`) |
| `VS0605` | error | chạy nền `&` chưa hỗ trợ |
| `VS0606` | error | chương trình ngoài `^…` chưa hỗ trợ |
| `VS0701` | error | không thấy tệp module |
| `VS0702` | error | vòng phụ thuộc module |
| `VS0703` | error | `use` trùng hoặc mơ hồ |
| `VS0704` | error | không giải được ràng buộc gói |
| `VS0705` | error | `std` chưa hỗ trợ |
| `VS0706` | error | `pkg` chưa hỗ trợ |
| `VS0707` | error | hash gói không khớp `vis.lock`/sổ |
| `VS0708` | error | chữ ký/khoá tin cậy registry không hợp lệ |

### 7.3 Mã thoát

| Mã | Nghĩa |
|---|---|
| `0` | thành công; `main` trả `Ok`/giá trị thường; trợ giúp `--help`/`-h`/`help` |
| `1` | `main` trả `Err`; `vis check`/`vis fmt --check` có chẩn đoán; `vis test` có ca đỏ |
| `2` | lỗi dùng, lỗi cú pháp/kiểu **trước khi chạy**, vi phạm quyền `[quyền]` |
| `3` | `--sandbox`/`--sandbox-check` trên nền không cưỡng chế được |
| `4` | `--sandbox-check` không đọc được trạng thái LSM |
| `101` | trap runtime (`VS05xx`), `panic`, `assert` sai, vượt ngân sách |
| `126`/`127`/`130` | dự phòng POSIX cho chương trình ngoài/bị huỷ (khi host tương ứng có) |

`main -> int` **không** phải mã thoát: trả `3` vẫn thoát `0`. Chỉ `Err` của `main` mới thoát `1`.

---

## 8. Module, gói, thư viện chuẩn

### 8.1 Module (Module System v2)

- Mỗi tệp là một **module cô lập** (`mod_id` riêng): hai module được phép cùng có `fn helper()` /
  `pub fn parse()` / `type Config` / `enum Status` mà không `VS0302`; import không truyền bắc cầu.
  Ba mức tầm nhìn: `Private` mặc định (chỉ trong tệp), `Package` khi `pub(pkg)` (mọi tệp cùng
  gói `ChuSoHuu`: `Goc`, cùng thành viên workspace hoặc cùng gói phụ thuộc), `Public` khi `pub`
  (mọi nơi). Gọi mục không visible ⇒ `VS0301`; `pub(pkg)` bị ẩn tuyệt đối xuyên `use pkg/...`,
  thành viên workspace khác (kể cả `vis test`/`vis bench`) với thông điệp
  ``mục `<tên>` là `pub(pkg)` — chỉ dùng nội bộ trong cùng gói, không thấy từ ngoài gói``;
  `vis doc --public-only` ẩn hoàn toàn `pub(pkg)` (kể cả `pub (pkg)`) và `pub(pkg) use/from`.
  Tầm nhìn áp cho cả `fn`/`async fn`/`cmd`/`const`/`type` alias/`type X(T)` newtype (gồm
  constructor và pattern `X(x)`/`ns.X(x)`)/`enum` và biến thể (`ns.Enum.Variant`)/`trait` xuyên
  `use ./`/`use ../` (`ST-872`, `ST-880d`).
- **Namespace-by-default**: `use std/fs`, `use ./util`, `use ../lib/auth as a`,
  `use pkg/tên/module` đều ràng **đúng một namespace** (đoạn cuối hoặc sau `as`) — gọi
  `fs.exists(...)`, `util.fn()`, `a.verify()`, `math.Vector(...)`, `math.Shape.Circle(...)`,
  `dyn math.Area`, `impl math.Area for ...`. Gọi trần khi chưa nhập ⇒ `VS0301`; che namespace đã
  `use` bằng biến/let ⇒ `VS0211`.
- **Gom nhóm & bí danh theo ngữ cảnh**: `use std: fs, math` / khối thụt lề INDENT/DEDENT;
  `use ./lib: db as d, util`; `as` giữ 40 từ khoá. Trùng namespace trong cùng tệp hoặc trùng đích
  `use` ⇒ `VS0703` (gợi ý `as`); hợp lệ khi kết hợp `use ./math` với `from ./math use PI`.
- **Nhập chọn lọc**: `from <module> use item [as local], ...` (1 dòng hoặc khối thụt lề) đưa
  `fn`/`const`/`type`/`enum`/`trait` (và chức năng biến thể enum) vào tầm nhìn trần. Trùng tên
  tệp cục bộ/giữa hai `from` ⇒ `VS0302` (gợi ý `as`/namespace); mục thiếu hoặc không `pub` ⇒
  `VS0301`. `from std/sqlite use SqlValue, RowSet` mới mở tên trần `SqlValue`/`RowSet` (kèm hàm
  `from std/math use sin as s`).
- **Đường dẫn & cấm**: `use` giải tương đối theo thư mục tệp đang nhập, thử `.vis` rồi `.vish`;
  mọi đường dẫn module dùng `/` (`std/`, `pkg/`, `./`, `../`), dạng dấu chấm cũ bị từ chối bằng
  `VS0201` kèm gợi ý `/`; `use ../` hợp lệ khi nằm trong gốc dự án (`.git`/`vis.lock`) hoặc
  thư mục gốc của thành viên workspace đang nạp, ghi `rel` theo tương đối để không va chạm
  (`../a/auth` ≠ `../b/auth`); thoát biên/symlink ra ngoài (kể cả `use ../other_member/...` giữa
  hai thành viên workspace) ⇒ `VS0701`. Cấm `{}`, wildcard `*`, hậu tố `.vis`/`.vish`, trộn `,`
  với `:`, mục con tương đối sau `:`, `pub(test) use`/`pub(test) from` ⇒ `VS0201`.
- **Facade `pub` / `pub(pkg)`**: `pub use ./router [as r]` lộ sub-namespace công khai
  (`a.b.c.Item` nhiều tầng); `pub from ./http use Request, Status as HttpStatus` lộ tên trực tiếp
  và **chỉ** re-export mục `pub` (mục private/`pub(pkg)` ⇒ `VS0301`); `pub(pkg) from ./m use x`
  cho phép mục `pub` hoặc `pub(pkg)` cùng gói và mang tầm nhìn `Package` (khác gói/private ⇒
  `VS0301`); `pub(pkg) use ./m` tạo sub-namespace nội bộ gói (ngoài gói ⇒ `VS0301`); trùng mặt
  tiền ⇒ `VS0302`; `vis doc --public-only` ẩn `pub(pkg) use/from` và completion LSP hiển thị
  facade theo đúng biên gói.
- Nạp đa tệp: DFS hậu duyệt theo thứ tự `use`, mỗi tệp một lần; cấm vòng (`VS0702`), `use` trùng
  (`VS0703`), thiếu tệp (`VS0701`).
- Hàm `std/<module>` chỉ thuộc các module chuẩn có trong §8.3; module khác là `VS0705`.
- `pkg.*` nạp theo `vis.lock` v4 (tìm từ thư mục tệp chính đi ngược tối đa 8 bậc cha tới
  `vis.toml`/`vis.lock`, dừng ở `.git`/`$HOME`/gốc, cấm symlink thoát biên): `path` live-read
  nguồn thật, `./vendor/<name>@<ver>/` khi chạy vendored/`.visb`, hoặc kho toàn cục
  `$VIS_HOME/store/pkg/<name>@<ver>-<tree_sha16>/`; strict dependency isolation cấm nhập gói
  bắc cầu không khai (`VS0706`), lệch toàn vẹn ⇒ `VS0701`/`VS0706`. **Khoá cổng `entry`**
  (Phương án A): `use pkg/<alias>` giải thẳng `goi.entry`; `use pkg/<alias>/<s1>[/...]` chỉ theo
  chuỗi binding `UseMode::Namespace` mức `Public` (`pub use ... as ...`) từ `entry` (chống chu
  trình tối đa 16 bước ⇒ `VS0702`), không dò tệp nội bộ trên đĩa; đi trượt/qua `pub(pkg)` hoặc
  `private` ⇒ `VS0301` ``module `<s1/...>` là nội bộ của gói `<alias>` — chỉ nhập qua cổng công
  khai `entry` hoặc khai `pub use` ở entry``. Mọi kết quả vẫn mang `from_pkg = true` nên item
  `Private`/`Package` bên trong bị chặn `VS0301`.

### 8.2 Gói (`vis.toml` + `vis.lock` v4 + 4 nguồn)

- **Manifest duy nhất `vis.toml`** (0 `manifest.json`, 0 thư mục ẩn `.vis/`): parser thuần Rust khai
  báo `[package]` (`name` chuẩn `[a-z][a-z0-9_-]*`, `version` SemVer chặt 3 thành phần, `entry`,
  `license`, `description`, `include`/`exclude`), `[dependencies]`/`[dev-dependencies]` (version,
  `path`, `url`, bí danh `package`), `[toolchain].vis` (cho `visup`), `[trust]` (`keys`, `sumdb`),
  `[diagnostics].lang = "vi"|"en"|"ja"|"zh"|"ko"`, `[workspace]`/`[workspace.dependencies]`.
- **Bốn nguồn gói đồng nhất** (0 dependency Cargo mới):
  1. `path` (`{ path = "../mylib" }`): đọc trực tiếp cây nguồn, live-read 0 copy.
  2. `url` `.tar.gz` hoặc viết tắt `github:owner/repo@tag` → URL archive GitHub; tải qua `vis-http`
     HTTPS (cấm hạ cấp HTTP), bóc một thư mục gốc chuẩn, kiểm an toàn tar (chống
     path-traversal/symlink/hardlink/device/zip-bomb), ghim `archive_sha256` + `tree_sha256`.
  3. **Sparse Index `vispkg-sparse2`** HTTPS/cục bộ + `.tar.gz`: đường dẫn
     `index/1/<name>.json`, `index/2/<name>.json`, `index/3/<c0>/<name>.json`,
     `index/<c0c1>/<c2c3>/<name>.json`; nội dung `{format:"vispkg-sparse2", name, versions:[{version,
     entry, deps, yanked, archive, archive_sha256, tree_sha256, signature_ed25519}]}`; ETag/
     `If-None-Match` (`304 Not Modified`) cache `$VIS_HOME/cache/index/`, archive cache
     `$VIS_HOME/cache/downloads/`; chữ ký Ed25519 thông điệp
     `vispkg-sig2:<name>@<version>:<archive_sha256>:<tree_sha256>`, xoay khoá
     (`--registry-key`/`[trust].keys`/`VIS_PKG_KEYS`); HTTPS hoặc `--require-sig` bắt buộc khoá;
     `--allow-unsigned-local` chỉ miễn cho registry thư mục cục bộ hoặc host loopback
     (`localhost`/`127.0.0.1`/`[::1]`), sai/thiếu chữ ký khi đã có khoá ⇒ `VS0708`.
  4. Sparse Index cục bộ (`--registry ./dir`): cùng cấu trúc `vispkg-sparse2` + `.tar.gz`.
- **Bộ giải MVS đa major**: khoá `(name, compat_major)` (`major ≥ 1` → `(major, 0)`; `0.x` tách
  theo minor); trong cùng compat major chọn bản nhỏ nhất không `yanked` (quay lui tất định);
  các major khác nhau cùng tồn tại và cô lập theo `mod_id`; xung đột ⇒ `VS0704`.
- **`vis.lock` v4 (`lock_version = 4`, TOML nhiều dòng, 0 `files[]`)**: ghi `manifest_hash`,
  `checksum_db`, `[root]` (`deps`/`dev_deps = ["alias = name@ver", …]`), `[workspace_member.<tên>]`,
  `[[package]]` (`name`, `version`, `source`, `entry`, `archive_sha256`, `tree_sha256`, `sig`,
  `deps`); lock `< 4` hoặc JSON cũ bị từ chối (`VS0706`). `vis sync` sinh/cập nhật lock từ
  `vis.toml`; `--locked` chặn lệch manifest; `--frozen` chặn cả mạng/ghi.
- **Auto-sync minh bạch**: `vis run`/`check`/`test`/`bench` tự đồng bộ gói còn thiếu vào Global
  Store trước khi chạy (fail-closed với `--offline`/`--frozen`/`--locked`), hỗ trợ workspace
  `-p <member>`; chỉ kiểm chữ ký khi thực sự tải từ registry.
- **Lệnh cấp 1**: `vis add`, `vis remove`, `vis sync`, `vis update` — cập nhật nguyên tử
  `vis.toml` + `vis.lock` (rollback `vis.toml` khi lỗi); entry-point trùng `vis install` và
  `vis pkg add|remove|install|sync|update` đã gỡ ở 0.8 (báo lỗi rõ, exit 2).
- **Lệnh xuất bản/quản trị kho** (`vis pkg ...`): `pack` (đọc thẳng `vis.toml`, `include`/`exclude`,
  `.tar.gz` + `archive_sha256`/`tree_sha256` + ký Ed25519 tuỳ chọn), `publish` (kiểm dữ liệu trước,
  cập nhật Sparse Index nguyên tử, không ghi đè index hỏng), `vendor` (chép vào
  `./vendor/<name>@<ver>/` kèm `.vis-tree.sha256`, bắt buộc marker), `list`/`tree`/`outdated`
  (cùng compat major, `--json`), `verify` (manifest/tree/chữ ký), `keygen` (khoá bí mật `0600`,
  không ghi đè), `gc`. Bộ giải nén chặn symlink/hardlink/device/fifo/path-traversal; `kiem_path`
  trong lock chỉ nhận component thường (cấm rỗng/`.`/`..`/`//`/`\`/NUL/tuyệt đối).

### 8.3 Thư viện chuẩn (`API-STD = 665` tại `v0.43.0`; lịch sử `v0.42.0`: 663/35; `v0.41.0`: 661/35; `v0.40.0`: 657/35; `v0.39.0`: 654/35; `v0.38.0`: 648/35; `v0.37.0`: 643/35; `v0.36.0`: 642/35; `v0.35.0`: 641/35; `v0.34.0`: 640/35; `v0.33.0`: 639/35; `v0.32.0`: 637/35; `v0.31.0`: 635/35; `v0.30.0`: 632/35; `v0.29.0`: 630/35; `v0.28.0`: 627/35; lịch sử `v0.27.0`: 624/35; lịch sử `v0.26.0`: 621/35; lịch sử `v0.25.0`: 618/35; lịch sử `v0.24.0`: 615/35; lịch sử `v0.23.0`: 612/35; lịch sử `v0.22.0`: 610/35; lịch sử `v0.21.0`: 608/35; lịch sử `v0.20.0`: 605/35, `v0.19.0`: 603/35; lịch sử `v0.18.0` 601/35, `v0.17.0` 599/35, `v0.16.0` 597/35, `v0.15.0` 594/35, `v0.14.0` 565/34, `v0.13.0` 502/34, `v0.12.0` đóng băng 461/29)

Gọi `module.hàm(...)` sau `use std/module` (quy ước chuẩn: `use std/<module>` + `<module>.<fn>`; dạng dấu
chấm cũ `use std.fs` bị từ chối `VS0201`). Danh sách chữ ký đầy đủ ở `agent/API-STD.txt` (**665 hàm**
trên **35 module** tại `v0.43.0`; lịch sử `v0.42.0`: 663/35; `v0.41.0`: 661/35; `v0.40.0`: 657/35; `v0.39.0`: 654/35; `v0.38.0`: 648/35; `v0.37.0`: 643/35; `v0.36.0`: 642/35; `v0.35.0`: 641/35; `v0.34.0`: 640/35; `v0.33.0`: 639/35; `v0.32.0`: 637/35; `v0.31.0`: 635/35; `v0.30.0`: 632/35; `v0.29.0`: 630/35; `v0.28.0`: 627/35; `v0.27.0`: 624/35; `v0.26.0`: 621/35; `v0.25.0`: 618/35; `v0.24.0`: 615/35; `v0.23.0`: 612/35; `v0.22.0`: 610/35; lịch sử `v0.21.0`: 608/35; `v0.20.0`: 605/35; `v0.19.0`: 603/35; `v0.18.0`: 601/35; `v0.17.0`: 599/35; `v0.16.0`: 597/35; `v0.15.0`: 594/35; `ST-1418`..`ST-1424` thêm 26 hàm `std/sync` (`AtomicInt`/`AtomicBool`/`Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`) + `ST-1429` thêm `crypto.blake3_keyed`/`blake3_keyed_bytes` + `ST-1433` thêm `http.sse` + `ST-1449` thêm `http.parse_multipart` + `ST-1452` thêm `http.get_bytes`/`http.get_bytes_timeout` + `ST-1482` thêm `http.request_bytes`/`http.request_bytes_timeout` + `ST-1485` thêm `http.get_resp_bytes`/`http.get_resp_bytes_timeout` + `ST-1489` thêm `base64.encode_url_bytes`/`base64.decode_url_bytes`; `ST-1393` thêm 63 hàm kiểu thời gian hạng nhất vào `std/time` ⇒ `time`
có 85 hàm; lịch sử `v0.13.0` 502/34; `v0.12.0` 461/29; `v0.7.0` freeze 457, `ST-975/VD-922` thêm 4 hàm;
`ST-1493` (0.20) thêm `std/compress` 2 hàm `deflate_encode`/`deflate_decode`; `ST-1496` (0.21) thêm `std/compress` 3 hàm `gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`; `ST-1499` (0.22) thêm `std/base64` 2 hàm `encode_url_str`/`decode_url_str`; `ST-1502` (0.23) thêm `std/bytes` 2 hàm `split`/`replace`; `ST-1505` (0.24) thêm `std/bytes` 3 hàm `join`/`split_once`/`rsplit_once`; `ST-1508` (0.25) thêm `std/bytes` 3 hàm `rsplit`/`replace_first`/`replace_last`; `ST-1511` (0.26) thêm `std/bytes` 3 hàm `trim`/`trim_start`/`trim_end`; các bổ sung của `v0.13.0`: `ST-1373` thêm `std/text` 4 hàm + `std/compress` 4 hàm, `ST-1375` thêm 6 hàm
`time.*` RFC3339/số học, `ST-1376` thêm `std/coll` 5 hàm + `std/testing` 6 hàm, `ST-1379` thêm 6 hàm
UDP/DNS `net.*`, `ST-1380` thêm `std/shell` 6 hàm, `ST-1382` thêm `crypto.blake3*` 2 hàm, `ST-1385`
thêm `time.zone_offset`/`time.format_rfc3339_zone` 2 hàm). Mô hình lỗi `API-STD` tại `v0.43.0`:
`665 = 273 Result[_, Error] + 70 Option/T? + 322 không kênh lỗi` (lịch sử `v0.42.0`: `663 = 273 + 70 + 320`; `v0.41.0`: `661 = 273 + 70 + 318`; `v0.40.0`: `657 = 273 + 68 + 316`; `v0.39.0`: `654 = 273 + 68 + 313`; `v0.38.0`: `648 = 273 + 68 + 307`; `v0.37.0`: `643 = 273 + 68 + 302`; `v0.36.0`: `642 = 273 + 68 + 301`; `v0.35.0`: `641 = 273 + 68 + 300`; `v0.34.0`: `640 = 273 + 68 + 299`; `v0.33.0`: `639 = 273 + 68 + 298`; `v0.32.0`: `637 = 273 + 67 + 297`; `v0.31.0`: `635 = 273 + 67 + 295`; `v0.30.0`: `632 = 273 + 67 + 292`; `v0.29.0`: `630 = 273 + 67 + 290`; `v0.28.0`: `627 = 273 + 67 + 287`; `v0.27.0`: `624 = 273 + 67 + 284`; `v0.26.0`: `621 = 273 + 66 + 282`; `v0.25.0`: `618 = 273 + 66 + 279`; `v0.24.0`: `615 = 273 + 66 + 276`; `v0.23.0`: `612 = 273 + 64 + 275`; `v0.22.0`: `610 = 273 + 64 + 273`; `v0.21.0`: `608 = 272 + 64 + 272`; `v0.20.0`: `605 = 269 + 64 + 272`; `v0.19.0`: `603 = 267 + 64 + 272`; `v0.18.0`: `601 = 266 + 64 + 271`; `v0.17.0`: `599 = 264 + 64 + 271`; `v0.16.0`: `597 = 262 + 64 + 271`; `v0.15.0`: `594 = 259 + 64 + 271`;
`v0.14.0`: `565 = 248 + 64 + 253`; `v0.13.0`: `502 = 216 + 64 + 222`; `v0.12.0`: `461 = 181 + 64 + 216`).

| Module | Hàm |
|---|---|
| `std/fs` | `append canonicalize copy current_dir exists glob is_dir is_file is_symlink list mkdir mkdir_all read read_bytes read_json read_lines read_link modified remove remove_dir remove_all rename replace size walk write write_bytes write_json write_lines copy_all read_raw write_raw read_lines_stream temp_dir temp_file` (`list`/`walk` **không** gồm `.`/`..`; `read_raw`/`write_raw` (**ST-873**) dùng `bytes` thật, giữ `read_bytes`/`write_bytes` (`list[int]`) làm API di sản; `walk` bỏ symlink, DFS + sắp byte; `remove_dir` chỉ thư mục **rỗng**, `remove_all` **đệ quy** (gốc phải thư mục thật; symlink bên trong bị xoá chính nó, không đi theo); `replace` ghi/đổi tên nguyên tử đích đã tồn tại; `read_json`/`write_json`: JSON **strict**/compact, không newline; lỗi cú pháp/mã hoá/IO ⇒ `Err` dữ liệu; `write_json` từ chối NaN/inf; **ST-877**: `temp_dir`/`temp_file` tạo độc quyền 0700/0600 trong thư mục tạm OS, tiền tố cấm `/`, `\`, NUL, `..`; dưới `--strict-caps`, `temp_dir`/`temp_file` là thao tác ghi và thư mục đích phải nằm trong `cap[Dir]` ghi đã khai (ST-939); **ST-1297/VD-952**: đối số đường dẫn nhận `PathLike = str \| path` (`path(...)`/`p"..."` hoặc `str`; `int`/`bool` ⇒ `VS0412`), còn tiền tố `temp_dir`/`temp_file`, mẫu `glob` và nội dung ghi vẫn là `str`) |
| `std/path` | `ancestors basename components dirname ext is_absolute is_relative join join_all normalize relative stem strip_prefix with_extension with_file_name with_stem` (đối số đường dẫn nhận `PathLike = str \| path` theo **ST-1297/VD-952**; `with_extension`/`with_file_name`/`with_stem` giữ `ext`/`name`/`stem` là `str`; `join_all` nhận `list[str \| path]` (`ST-1304/VD-952`); **ST-1300/VD-952**: method sugar trên giá trị `path`, vd `p.basename()`, `p.normalize()`, `p.join("b")`, `p.with_extension("md")` — kiểm `PathLike` cho đối số phụ) |
| `std/str` | `split rsplit splitn split_once rsplit_once split_inclusive split_terminator join upper lower title trim trim_start trim_end trim_matches trim_start_matches trim_end_matches replace remove_prefix remove_suffix replace_first replace_last replace_n reverse escape_html parse_int parse_int_or parse_float parse_float_or parse_bool_or repeat starts_with ends_with contains strip_prefix strip_suffix find rfind count matches lines split_whitespace pad_left pad_right center byte_len char_at char_count slice is_empty is_ascii is_ascii_digit is_ascii_alphabetic is_ascii_alphanumeric is_ascii_whitespace is_alphabetic is_blank parse_bool to_fixed chars from_chars` (`parse_bool` chỉ đúng `true`/`false`; `to_fixed(f, n)` với `n` trong `0..=17`, `Err` dữ liệu ngoài miền, làm tròn nhị phân, `NaN`/`±inf` in `NaN`/`inf`/`-inf`; `chars` tách **scalar Unicode** (không grapheme), `from_chars` ghép và đòi đúng 1 scalar/phần tử, sai ⇒ `Err` nêu chỉ số; **ST-518a**: `slice(s, start, end)` nửa mở theo **scalar Unicode**, âm tính từ cuối, clamp `0..=char_count`, `start >= end` ⇒ `""` — **không trap**) |
| `std/list` | `sort sort_by take drop min_by max_by remove_at drop_last repeat split_at insert sum_by take_last first last all any find position stdev count take_while drop_while slice chunk chunks_exact windows concat flatten reverse unique dedup zip min max min_max sum product mean median sum_float min_float max_float is_empty index_of last_index_of contains binary_search frequency group_by partition sort_desc sort_by_desc reduce get_or` (`dedup` khử trùng phần tử kề nhau; `min_max` trả `(min, max)?`, rỗng ⇒ `None`; `frequency` đếm theo `==` cấu trúc, giữ thứ tự xuất hiện đầu; `get_or(xs, i, mac_dinh)` trả phần tử thứ `i` hoặc mặc định khi ngoài biên (ST-975); `group_by(xs, f)` gọi `f` một lần/phần tử, khoá **phải `str`**, giữ thứ tự khoá xuất hiện đầu; `partition(xs, f)` với `f` trả `bool`, trả `[đúng, sai]` giữ thứ tự; `sort_desc`/`sort_by_desc` là bản **giảm dần ổn định** của `sort`/`sort_by`, cùng phép so và cùng trap phần tử không so được; `reduce(xs, init, f)` fold **trái**, gọi `f(acc, x)` một lần/phần tử, rỗng ⇒ `init`; `f` phải trả **cùng kiểu** với `init` — lambda chú thích lệch kiểu ⇒ `VS0412`, lambda chưa chú thích bị trap `VS0501` tại runtime; `sum`/`product` rỗng ⇒ `0`/`1`, tràn (kể cả trung gian) ⇒ trap `VS0507`; `sum_float` rỗng ⇒ `0.0`, NaN lan truyền; `min`/`max` trả `T?`, rỗng ⇒ `None`, gặp NaN/không so được ⇒ trap `VS0501`; `mean` rỗng ⇒ `None` (NaN lan truyền), `median`/`min_float`/`max_float` rỗng-NaN ⇒ `None`; `take`/`drop` với `n` âm ⇒ trap `VS0501`, `n=0` ⇒ rỗng; **ST-518a**: `slice(xs, start, end)` nửa mở theo **phần tử**, âm tính từ cuối, clamp `0..=len`, `start >= end` ⇒ `[]` — **không trap**, khác `take`/`drop`) |
| `std/map` | `keys keys_sorted values values_sorted merge remove insert get get_or is_empty contains_key invert filter from_entries` (`get` vắng khoá ⇒ `None` (không trap); `insert(m, k, v)`: upsert — khoá cũ giữ vị trí + cập nhật giá trị, khoá mới nối cuối; map gốc không đổi; gán lại đúng ô (`m = m.insert(k, v)` / `m = map.insert(m, k, v)`) tách ô nên upsert **tại chỗ O(1)** (alias khác vẫn giữ bản cũ); `invert`: giá trị → khoá; giá trị trùng ⇒ **khoá cuối thắng**, giữ vị trí xuất hiện đầu; khoá/giá trị bất kỳ; `filter(m, f)`: giữ cặp khi `f(k, v)` trả `true`, giữ thứ tự; lambda phải đủ 2 tham số (sai ⇒ `VS0401`), tham số chú thích sai kiểu ⇒ `VS0412`, `f` trả không phải `bool` ⇒ trap `VS0501`) |
| `std/json` | `encode encode_lines decode decode_lines decode_lines_stream encode_pretty get_path get_path_str get_path_list get_path_map set_path remove_path set_pointer remove_pointer get_path_int get_path_bool get_path_float pointer_str pointer_int pointer_bool pointer_float as_str as_int as_float as_bool as_list as_map is_null pointer merge_patch` (helper trên `Json`; `get_path` dot-path `a.b.0`, gốc rỗng, sai/thiếu ⇒ `None`; `as_int` chỉ `Num(Int)`, `as_float` nhận cả `Num(Int)`/`Num(Float)` hữu hạn; `as_list`/`as_map` trả `Option`; `pointer` RFC 6901 (`~0`/`~1`, `""` gốc, chỉ số chính tắc), `merge_patch` RFC 7386 (`Null` trong patch ⇒ xoá khoá); `decode_lines` NDJSON: bỏ dòng trắng, parse strict từng dòng, lỗi nêu **dòng vật lý 1-based**, all-or-nothing, BOM bị từ chối; `encode`/`encode_pretty` trần độ sâu 512 (ST-935): strict ⇒ lỗi dữ liệu, không-nghiêm ⇒ cây con quá sâu thay bằng `null`); **ST-1302/VD-952**: `json.decode_lines_stream` nhận `PathLike = str hoặc path` cho đối số đường dẫn |
| `std/time` | `now_ms monotonic_ms monotonic_ns format format_utc parse_utc parse_with from_utc sleep_ms parse_duration format_duration weekday add_days parts parse_rfc3339 format_rfc3339 format_rfc3339_offset add_ms start_of_day now_rfc3339 zone_offset format_rfc3339_zone instant_now instant_from_ms instant_ms instant_add_ms instant_diff_ms instant_format_utc datetime_now datetime_from_ms datetime_parse datetime_format datetime_instant datetime_ms datetime_offset datetime_plain datetime_add_ms datetime_weekday zone zone_utc zone_fixed zone_name zone_is_fixed zone_offset_at in_zone zoned_from_ms zoned_from_plain zoned_instant zoned_ms zoned_zone zoned_offset zoned_format zoned_plain zoned_datetime zoned_with_zone zoned_add_ms zoned_start_of_day date date_parse date_year date_month date_day date_weekday date_format date_add_days date_diff_days plain_time plain_time_parse plain_time_hour plain_time_minute plain_time_second plain_time_ms plain_time_format plain_time_add_ms plain_datetime plain_datetime_parts plain_datetime_parse plain_datetime_date plain_datetime_time plain_datetime_weekday plain_datetime_format plain_datetime_add_ms plain_datetime_at_offset plain_datetime_ms plain_datetime_from_ms` (85 hàm; thuần UTC + kiểu thời gian hạng nhất, lịch Gregory dải `0000..=9999`, ISO-8601 + offset `±HH:MM`; `weekday`/`add_days`/`parts` theo `ADR-017`/`VD-765`; `sleep_ms` **sync-only**, validate âm/trần 24 h, frame async ⇒ `Err` dữ liệu — không block scheduler; `parse_duration` nhận `1h30m`/`500ms` (d/h/m/s/ms, số nguyên không âm), `format_duration` dạng gọn tất định; `monotonic_ns` cùng mốc đơn điệu nano-giây cho micro-benchmark; **ST-1375**: `parse_rfc3339`/`format_rfc3339`/`format_rfc3339_offset`/`add_ms`/`start_of_day`/`now_rfc3339` — offset bắt buộc `Z`/`z`/`±HH:MM` tới `±23:59`, phân số giây 1–9 chữ số lấy 3 chữ số đầu (cắt ms, không làm tròn), `format_rfc3339` in `...Z`, `format_rfc3339_offset` in `±HH:MM` (offset 0 ⇒ `+00:00`), kiểm tràn `i64`/dải năm `0000..=9999`; **ST-1385** IANA/DST: `zone_offset(ms: int, tz: str) -> Result[int, Error]` trả offset **phút** tại mốc UTC (dương = đông UTC; `Asia/Tokyo` 540, `America/New_York` đông -300/hè -240; `"UTC"`/`"utc"` luôn 0), `format_rfc3339_zone(ms: int, tz: str) -> Result[str, Error]` in `YYYY-MM-DDTHH:MM:SS.mmm±HH:MM` (UTC in `+00:00`, không in `Z`; đổi ngày/nhuận/tràn năm ⇒ `Err`). Provider đọc TZif trong `/usr/share/zoneinfo`, override `VIS_TZDIR` rồi `TZDIR` (bắt buộc đường dẫn tuyệt đối); hỗ trợ TZif v1/v2/v3/v4, ưu tiên khối 64-bit, footer POSIX TZ cơ bản (trước transition đầu dùng type 0; sau transition cuối dùng footer nếu parse được, footer lạ fallback offset transition cuối/type 0; giây lẻ LMT cắt về phút); tên múi giờ tương đối gồm `[A-Za-z0-9_+-]` ngăn bởi `/` (tối đa 255 byte/16 thành phần), canonicalize + chặn traversal/symlink thoát gốc, chỉ tệp thường ≤ 1 MiB, cache theo luồng tối đa 32 mục; **ST-1393** kiểu thời gian hạng nhất: 7 kiểu + 63 hàm; `ZoneOffsetMinutes`/`zone_offset` dùng thêm fallback tzdb nhúng **33 múi giờ phổ biến** cho target native khi provider hệ thống lỗi/thiếu (WASM không nhúng); `zoned_from_plain` DST gap/fold policy `reject\|earlier\|later\|compatible`; `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `zoned_start_of_day` dùng `compatible`; method sugar `time_method_alias` khớp tyck/runtime; `--interp`≡VM) |
| `std/crypto` | `sha256 sha256_bytes sha512 sha512_bytes hmac_sha256 hmac_sha512 ct_eq hex_encode hex_decode random_bytes random_token uuid_v4 blake3 blake3_bytes blake3_keyed blake3_keyed_bytes` (SHA-256/SHA-512, RFC 2104 HMAC, so sánh thời gian hằng, hex thường; CSPRNG `random_bytes`/`random_token`/`uuid_v4`: Unix đọc `/dev/urandom` (`ADR-015`/`VD-765`), Windows dùng `ring::rand::SystemRandom` qua feature `windows-csprng` (`ADR-027`/`VD-897`), WASI/không bật feature trả `VS0604`; **ST-1382**: `crypto.blake3(str) -> str` và `crypto.blake3_bytes(list[int]) -> Result[str, Error]` — BLAKE3 32 byte hex thường viết thuần Rust, 0 dependency mới; byte ngoài `0..=255`/không phải `int` ⇒ `Err(Error)`; **ST-1429**: `crypto.blake3_keyed(key: str, msg: str) -> Result[str, Error]` và `crypto.blake3_keyed_bytes(key: str, data: list[int]) -> Result[str, Error]` — BLAKE3 `keyed_hash`, khóa phải đúng 32 byte (sai độ dài/byte sai ⇒ `Err` kind `crypto`), vector chính thức; còn chưa derive-key/XOF/SIMD) |
| `std/bit` | `band bor bxor bnot shl shr ushr` (7 phép bit trên `int` 64-bit bù hai; `shl/shr/ushr` trả `Result[int, Error]`; số đếm ngoài `0..=63` ⇒ `Err` dữ liệu; `shr` số học, `ushr` logic) |
| `std/hash` | `crc32` (CRC-32/ISO-HDLC IEEE, cùng giá trị Python `zlib.crc32`; không dùng cho bảo mật) |
| `std/net` | `listen connect read write accept close close_listen local_addr accept_timeout connect_timeout udp_bind udp_local_addr udp_send_to udp_recv_from udp_close resolve` (TCP qua `cap[Net]` theo host đã khai (ST-935: khai host cụ thể thì không tự phát thêm loopback; host được chuẩn hoá trước khi đối chiếu), thiếu host/cap ⇒ `VS0604`; tay cầm mờ `C<n>`/`L<n>`; `connect` mặc định **1000 ms** (`connect_timeout(addr, ms)`), `accept` mặc định **chặn vô hạn** (`accept_timeout(h, ms)`), `read(h, max_bytes, timeout_ms)` trả `str` UTF-8 lossy, `max_bytes` ≤ **8 MiB** nếu không `Err`, **EOF ⇒ `Ok("")`**; `write(h, str)` ghi UTF-8; `close` đóng cả kết nối lẫn listener; mọi lỗi mạng ⇒ `Err(Error)` dữ liệu; **ST-1379** UDP/DNS: tay cầm UDP mờ `U<n>`, `udp_bind(addr)`/`udp_local_addr(h)`/`udp_send_to(h, addr, data)` (payload ≤ 65507 byte)/`udp_recv_from(h, max_bytes, timeout_ms)` (max_bytes `1..=65507`, timeout_ms `0` = chặn, trả map `{data, from, bytes}` đều `str`, dữ liệu non-UTF8 ⇒ `Err`, phần dư datagram bị cắt đúng ngữ nghĩa UDP)/`udp_close(h)`/`resolve(host)` (IP literal ⇒ 1 phần tử; tên miền qua resolver OS, lọc trùng, IPv4 trước; không nhận `host:port`); `cap[Net]` áp cho `udp_bind`, `udp_send_to` (đích) và `resolve`; `net.close` đóng được cả `U<n>`; host native, WASI ⇒ `VS0604`) |
| `std/http` | `get get_bytes get_bytes_timeout get_json get_json_timeout head get_timeout head_timeout get_resp get_resp_bytes get_resp_bytes_timeout get_resp_timeout request request_timeout request_bytes request_bytes_timeout post post_json put patch delete serve serve_once resp resp_bytes sse json parse_multipart` (HTTP/1.1 & HTTP/2; `http://` chỉ loopback, `https://` qua TLS; giải nén `Content-Encoding: gzip` có trần chống zip-bomb `MAX_HTTP` trên cả sync H1, async H1 & H2 + HTTP/1.1 keep-alive pool theo phiên; `res.headers` kiểu `map[str, str]` áp **last-wins** cho header trùng tên, cookie jar nội bộ vẫn xử lý đủ toàn bộ `Set-Cookie` thô; **ST-1433**: `http.sse(stream[str]) -> HttpResp` trả `text/event-stream` (HTTP/1.1 chunked, HTTP/1.0 thô), kéo lười từng sự kiện `data: …\\n\\n`, xong stream ghi chunk `0` rồi đóng (`HEAD` không kéo stream); **ST-1449**: `http.parse_multipart(content_type, body) -> Result[list[map[str, str]], Error]` parse `multipart/form-data` (boundary RFC 2046, `Content-Disposition: form-data`, mỗi phần `{name, filename, content_type, body}`; bỏ preamble/epilogue; trần 8 MiB/64 KiB/100 header/1024 phần/64 tham số mỗi header; chỉ phần UTF-8; **ST-1461**: hỗ trợ `filename*` RFC 5987 UTF-8 (ưu tiên hơn `filename`, charset khác/percent hỏng/CRLF ⇒ `Err`) + obs-fold gấp dòng (nối dòng SP/HTAB bằng một khoảng trắng); chưa hỗ trợ nhị phân); **ST-1452**: `http.get_bytes(url)`/`http.get_bytes_timeout(url, ms)` trả `Result[bytes, Error]` giữ nguyên byte nhị phân (GET theo redirect ≤5, cookie jar, gzip, trần 8 MiB; chỉ 2xx ⇒ `Ok`, lỗi mạng/HTTP/cap như `http.get`; frame async dùng chung state machine reactor với `http.get` nhưng trả `bytes`, không fallback blocking); **ST-1482**: `http.request_bytes(method, url, body: bytes, headers)`/`http.request_bytes_timeout(..., ms)` trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mọi mã HTTP (không theo redirect), thân request nhị phân ≤ 8 MiB, H1 + H2 sync + async reactor (`DayDuBytes`), `Err` `kind="network"`/`code=<tên hàm>`, thiếu cap ⇒ `VS0604`; **ST-1485**: `http.get_resp_bytes(url)`/`http.get_resp_bytes_timeout(url, ms)` GET nhị phân trả cùng map `HttpRespBytes` cho mọi mã HTTP (không theo redirect), gzip 2xx, cookie jar, H1+H2 sync + async `DayDuBytes`; **ST-1434**: handler đặt header `X-Vis-Shutdown: 1` (bị strip) ⇒ `http.serve` ngừng accept, đóng keep-alive nhàn rỗi, drain request đang xử lý tối đa 5 s rồi `Ok(())`; **ST-1436**: native `vis run` (feature `http2`) hook `SIGINT`/`SIGTERM`/Ctrl-C: đang có `http.serve` ⇒ tín hiệu đầu drain mềm rồi thoát `0`, tín hiệu hai thoát ngay `130`/`143`; không có HTTP ⇒ thoát ngay `130`/`143`; **ST-1438**: interp/VM trap huỷ `t0558` tại safe point 1024 bước khi cờ dừng bật (handler dài trả 500 rồi drain nhanh); **v2**: `HttpResp = {status: int, headers: map[str,str], body: str}`, `request`/`get_resp` trả `Ok` cho **mọi** mã HTTP và **không tự theo redirect** (an toàn cho POST/PUT/PATCH/DELETE), `post_json` đặt `Content-Type: application/json`, thân request ≤ 8 MiB, header chống CR/LF; server `serve`/`serve_once`/`resp`/`json` theo `ADR-018`/`VD-766`/`VD-779`; ST-953/ST-972: đếm header theo dòng, khung HEAD/204/304 không-thân (client sync+async coi 1xx/204/304 là không-thân), server keep-alive + chunked request + pipelining có trần (1000 request/kết nối, hạn header/thân 5s, idle 20s, ghi 30s; header 64 KiB/100 header, body 8 MiB, trailer 64 KiB); method mới trên đường async trả `Err` rõ, không fallback blocking) |
| `std/sqlite` | `open open_with close execute execute_batch query query_one row_maps row_map as_int as_str as_float as_bool explain tables table_exists index_exists columns indexes index_columns primary_keys schema_sql data_version schema_version user_version application_id journal_mode database_list last_insert_rowid changes begin commit rollback in_transaction transaction` (`transaction` tự `BEGIN`/`COMMIT`/`ROLLBACK` quanh callback `fn() -> Result[T, Error]`, trả nguyên `Result[T, Error]`; `as_bool` chỉ `Integer(0/1)`; `row_map(rs, i)` hàng `i` hoặc `None`; **ST-1306/VD-953**: `sqlite.open`/`open_with` nhận `PathLike = str \| path` cho đối số đường dẫn, sai kiểu ⇒ `VS0412`) |
| `std/math` | `abs abs_int min_int max_int clamp_int signum_int min max clamp floor ceil round signum trunc sqrt pow exp ln log10 log2 sin cos tan tanh sinh cosh asinh acosh atanh exp2 asin acos atan atan2 cbrt hypot is_nan is_inf is_finite pi e gcd lcm is_prime` (thuần `f64`/`i64`, 0 host; `abs_int(i64::MIN)` trap `VS0507`, `clamp` không panic; `gcd`/`lcm` nhận `i64::MIN` qua `unsigned_abs`, `gcd`/`lcm` tràn ⇒ trap `VS0507`; `min`/`max` theo minNum (một đối số `NaN` ⇒ đối số còn lại), `clamp`/`abs` lan truyền `NaN`; `is_prime` Miller–Rabin **tất định** 12 cơ số, đúng mọi `u64`, âm/0/1 ⇒ `false`) |
| `std/base64` | `encode encode_url decode decode_url encode_str decode_str encode_bytes decode_bytes encode_url_bytes decode_url_bytes encode_url_str decode_url_str` (bảng chuẩn có padding + URL-safe không padding; decode sai trả `Err`, encode/encode_url trả `Result` (byte ngoài 0..=255 là `Err`); `encode_bytes(bytes) -> str`/`decode_bytes(str) -> Result[bytes, Error]` cho kiểu `bytes` thật (ST-975); từ `ST-1486` `decode*` tra bảng 256 byte; **ST-1489**: `encode_url_bytes(bytes) -> str`/`decode_url_bytes(str) -> Result[bytes, Error]` URL-safe không padding cho `bytes`; **ST-1490**: encode ghi `Vec<u8>`/from_utf8 khối 3 byte, giữ nguyên output/lỗi; `ST-1499/VD-1068/ADR-053`: `encode_url_str`/`decode_url_str` URL-safe không padding cho `str`, UTF-8 nghiêm ngặt) |
| `std/bytes` | `len slice concat from_str from_list from_hex to_str hex list starts_with ends_with index_of split replace join split_once rsplit_once rsplit replace_first replace_last trim trim_start trim_end chunks windows chunks_exact rchunks get read_u16_le read_u16_be read_u32_le read_u32_be read_u64_le read_u64_be write_u16_le write_u16_be write_u32_le write_u32_be write_u64_le write_u64_be` (kiểu `bytes` thật; `slice` nửa mở kiểu Python, âm tính từ cuối, clamp; `to_str` UTF-8 **nghiêm ngặt** ⇒ `Err`; `hex` chữ thường; `index_of` tìm dãy con, mẫu rỗng ⇒ `Some(0)`; `from_list` kiểm từng phần tử `0..=255`, sai ⇒ `Err`, là cầu `fs.read_bytes` → `bytes`; `get(b, i) -> int?` trả `None` khi âm/ngoài biên (ST-975); **ST-1502/VD-1070/ADR-054**: `split(data, sep)` tách không chồng giữ phần rỗng (`sep` rỗng ⇒ từng byte), `replace(data, old, new)` thay không chồng (`old` rỗng ⇒ chèn tại mọi biên byte), vượt `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ trap tài nguyên; **ST-1505/VD-1072/ADR-055**: `join(parts, sep)` nối bằng `sep` (rỗng ⇒ `b""`, vượt `MAX_BYTES` ⇒ trap), `split_once`/`rsplit_once(data, sep) -> list[bytes]?` tách lần khớp không chồng đầu/cuối thành 2 phần, không khớp ⇒ `None`, `sep` rỗng/data rỗng theo nghĩa Rust; **ST-1508/VD-1074/ADR-056**: `rsplit` phải→trái thứ tự ngược (`sep` rỗng theo nghĩa Rust), `replace_first`/`replace_last` thay lần khớp đầu/cuối (`old` rỗng chèn đầu/nối cuối), vượt `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ trap tài nguyên; **ST-1511/VD-1076/ADR-057**: `trim(data, cutset)` bỏ mọi byte ở đầu/cuối có trong tập byte `cutset` (`cutset` rỗng ⇒ nguyên `data`; mọi byte thuộc tập ⇒ `b""`; bảng tra 256 byte, tuyến tính, nhị phân thật kể cả `0x00`/`0xFF`, không kênh lỗi), `trim_start`/`trim_end` chỉ đầu/cuối; **ST-1514/VD-1078/ADR-058**: `last_index_of(data, needle) -> int?` vị trí byte cuối cùng (`needle` rỗng ⇒ `Some(len)`, chồng lấn cho phép), `contains(data, needle) -> bool` dãy con (`needle` rỗng ⇒ `true`), `count(data, needle) -> int` không chồng trái→phải (`needle` rỗng ⇒ `len+1`, `b""` ⇒ `1`), không cấp phát; **ST-1517/VD-1080/ADR-059**: `trim_start_matches`/`trim_end_matches(data, pattern)` bỏ lặp `pattern` ở đầu/cuối (`pattern` rỗng ⇒ nguyên `data`), `trim_matches(data, pattern)` bỏ đầu trước rồi cuối phần còn lại, không cắt chồng (`b"aaa"`/`b"aa"` ⇒ `b"a"`), tuyến tính, không kênh lỗi; **ST-1520/VD-1082/ADR-060**: `trim_ascii(data)` bỏ khoảng trắng ASCII đúng tập Rust `u8::is_ascii_whitespace` (space/TAB/LF/FF/CR; không gồm 0x0B/0x00/0x85/0xA0/≥0x80) ở đầu/cuối, `trim_ascii_start`/`trim_ascii_end` chỉ đầu/cuối; **ST-1523/VD-1084/ADR-061**: `splitn(data, sep, n) -> list[bytes]` tách tối đa `n` phần, phần cuối giữ nguyên kể cả sep chưa dùng (`sep` rỗng theo bảng Rust `str::splitn` trên byte; `n=0` ⇒ `[]`; `n=1` ⇒ `[data]`; `n < 0` trap `VS0501` nêu tên hàm; trần `MAX_LIST_ELEMS`), `replace_n(data, old, new, n) -> bytes` thay tối đa `n` lần khớp không chồng trái→phải (`old` rỗng theo bảng Rust `replacen` trên byte; `n=0` ⇒ bản sao; `n < 0` trap `VS0501`; trần `MAX_BYTES`), nhị phân thật kể cả `0x00`/`0xFF`; **ST-1526/VD-1086/ADR-062**: `eq_ignore_ascii_case(a, b) -> bool` so khớp không phân biệt hoa-thường ASCII (cùng độ dài; `A-Z`/`a-z`; byte khác giống hệt kể cả `0x00`/`0x80..=0xFF`), `to_ascii_lowercase(data) -> bytes` (`A-Z` → `a-z`), `to_ascii_uppercase(data) -> bytes` (`a-z` → `A-Z`); chỉ chữ cái ASCII đổi, tuyến tính, không trần mới; **ST-1529/VD-1088/ADR-063**: `starts_with_ignore_ascii_case(data, prefix) -> bool` và `ends_with_ignore_ascii_case(data, suffix) -> bool` kiểm đầu/cuối theo `eq_ignore_ascii_case` (byte khác giống hệt kể cả `0x00`/`0x80..=0xFF`; rỗng ⇒ `true`; tuyến tính, không cấp phát); **ST-1532/VD-1090/ADR-064**: `find_ignore_ascii_case(data, needle) -> int?` vị trí byte đầu tiên theo `eq_ignore_ascii_case` (`needle` rỗng ⇒ `Some(0)`; dài hơn/không khớp ⇒ `None`), `contains_ignore_ascii_case(data, needle) -> bool` (`needle` rỗng ⇒ `true`); không cấp phát, nhị phân thật; **ST-1535/VD-1092/ADR-065**: `count_ignore_ascii_case(data, needle) -> int` đếm không chồng trái→phải theo `eq_ignore_ascii_case` (`needle` rỗng ⇒ `len+1`, `b""` ⇒ `1`; không khớp/dài hơn ⇒ `0`); không cấp phát, nhị phân thật; **ST-1538/VD-1094/ADR-066**: `rsplitn(data, sep, n) -> list[bytes]` tách phải→trái tối đa `n` phần, trả thứ tự phải→trái (Rust `str::rsplitn` trên byte; `sep` rỗng theo bảng Rust; `n < 0` ⇒ trap `VS0501` nêu tên hàm, `n=0` ⇒ `[]`, `n=1` ⇒ `[data]`; vượt `MAX_LIST_ELEMS` ⇒ trap); không cấp phát thừa, nhị phân thật; **ST-1541/VD-1096/ADR-067**: `split_inclusive(data, sep) -> list[bytes]` tách trái→phải theo khớp không chồng, giữ `sep` cuối mỗi phần (trừ phần cuối; Rust `str::split_inclusive` trên byte; `sep` rỗng `b"abc"` ⇒ `[b"", b"a", b"b", b"c"]`, `b""` ⇒ `[b""]`; `data` rỗng + `sep` khác rỗng ⇒ `[]`; vượt `MAX_LIST_ELEMS` ⇒ trap); nhị phân thật; **ST-1544/VD-1098/ADR-068**: `split_terminator(data, sep) -> list[bytes]` tách trái→phải theo khớp không chồng, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep` (Rust `str::split_terminator` trên byte; `b"a,b,"`/b","` ⇒ `[b"a", b"b"]`; `sep` rỗng theo bảng Rust; vượt `MAX_LIST_ELEMS` ⇒ trap); nhị phân thật; **ST-1547/VD-1100/ADR-069**: `is_ascii` (mọi byte `< 0x80`; rỗng ⇒ `true`), `is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (không rỗng, mọi byte thuộc nhóm; Rust `u8::is_ascii_*`, whitespace không gồm VT 0x0B); nhị phân thật; **ST-1550/VD-1102/ADR-070**: thêm `is_ascii_hexdigit`/`is_ascii_lowercase`/`is_ascii_uppercase`/`is_ascii_control`/`is_ascii_graphic`/`is_ascii_punctuation` (không rỗng, mọi byte thuộc nhóm; Rust `u8::is_ascii_*`); nhị phân thật; **ST-1553/VD-1104/ADR-071**: `is_empty` (rỗng ⇔ true), `repeat(data, n)` (`n < 0` trap `VS0501`, rỗng ⇒ `b""` mọi `n >= 0`, vượt `MAX_BYTES` trap), `reverse` (đảo byte, nhị phân thật); **ST-1556/VD-1106/ADR-072**: `remove_prefix`/`remove_suffix` (khớp ⇒ phần còn lại, không khớp/rỗng ⇒ nguyên, không lỗi), `strip_prefix`/`strip_suffix` (`bytes?`: `Some`/`None`, rỗng ⇒ `Some(data)`); **ST-1559/VD-1108/ADR-073**: `chunks(data, size) -> list[bytes]` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; khối liên tiếp dài `size`, cuối ngắn hơn; đúng `slice::chunks`; vượt `MAX_LIST_ELEMS` trap), `windows(data, size) -> list[bytes]` (`size <= 0` trap `VS0501`; `size > len` ⇒ `[]`; cửa sổ trượt chồng nhau trái→phải; đúng `slice::windows`; vượt `MAX_LIST_ELEMS` trap); byte nhị phân thật, không kênh lỗi; **ST-1562/VD-1110/ADR-074**: `chunks_exact(data, size) -> list[bytes]` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size > len` ⇒ `[]`; `floor(len/size)` khối liên tiếp dài đúng `size`, bỏ dư cuối; đúng `slice::chunks_exact`; vượt `MAX_LIST_ELEMS` trap), `rchunks(data, size) -> list[bytes]` (`size <= 0` trap `VS0501`; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; chia phải→trái, khối đầu bên trái có thể ngắn hơn; đúng `slice::rchunks`; vượt `MAX_LIST_ELEMS` trap); byte nhị phân thật, không kênh lỗi) |
| `std/toml` | `decode encode` (subset: bảng `[a.b]`, mảng bảng `[[a]]`, dotted key, string basic/literal + multiline, số thập phân/hex/oct/bin, float, bool, array, inline table, comment; **ST-1375**: decode offset date-time RFC 3339 thành chuỗi chuẩn hoá `YYYY-MM-DDTHH:MM:SS[.frac](Z\|±HH:MM)`, encode chuỗi RFC 3339 hợp lệ thành date-time không quote; **ST-1393**: decode/encode thêm local date (`YYYY-MM-DD`), local time (`HH:MM:SS[.f]`), local date-time (`YYYY-MM-DDTHH:MM:SS[.f]`, dấu cách ⇒ `T`) dạng chuỗi canonical trong `Json.Str`; encode hợp lệ không quote, không hợp lệ quote như chuỗi; local date/time không còn trả `Err`; encode root phải `Obj`, `Null` ⇒ `Err`, khoá sắp tất định) |
| `std/ini` | `parse encode` (INI thuần: `[section]`, `key=value`, comment `;`/`#`, value trần/`'…'`/`"…"` + escape, trùng khoá last-wins; biểu diễn phẳng `section.key` — section chứa `.`, khoá không; parse từ chối NUL (`ST-1459`); encode sắp xếp tất định, NUL/khoá sai ⇒ `Err`) |
| `std/semver` | `is_valid compare` (SemVer 2.0.0: `major.minor.patch` không leading zero, prerelease `-`, build `+`; `is_valid` chỉ kiểm cú pháp; `compare` trả `Result[int, Error]` với `-1/0/1` theo **thứ tự ưu tiên**, bỏ qua build metadata; chuỗi không hợp lệ ⇒ `Err` dữ liệu) |
| `std/log` | `debug info warn error with_fields` (ghi **stderr** qua `IoHost`; lọc `VIS_LOG_LEVEL` debug<info<warn<error/off, mặc định info, sai ⇒ `Err`; `VIS_LOG_FORMAT=text|json`, mặc định text, sai ⇒ `Err`; text `[level] msg k=v` fields sắp khoá, json `{"level","msg","fields"}` một dòng; **không timestamp**; thiếu host ⇒ `VS0604`; **ST-1387**: không cần `cap[Term]`; đọc 2 biến cấu hình qua `EnvHost::get_cau_hinh`) |
| `std/args` | `parse help` (`parse(argv, spec) -> Result[Json, Error]`: spec `"long|short:kind=default"` với `kind ∈ flag/str/int/float`; trả `Json.Obj {positionals: Arr[Json.Str], flags: Obj{bool}, values: Obj{Json}}`; `--` dừng, `--k=v`/`--k v`/`-sV`/`-s V`/gộp `-abc`; lỗi unknown/thiếu giá trị/sai kiểu ⇒ `Err(Error)`; `help(program, spec) -> str` tất định theo thứ tự spec) |
| `std/proc` | `run`, `run_with`, `pid`, `exit`, `run_out`, `run_with_out`, `spawn`, `spawn_with` (`ST-950b`: `spawn_with(cmd, args, stdin, timeout_ms, idle_timeout_ms, stderr) -> Result[stream[str], Error]`, `timeout_ms`/`idle_timeout_ms = 0` ⇒ không hạn, `stderr` ∈ `inherit|discard|pipe`, kill cả nhóm tiến trình khi hết hạn/drop) (chạy chương trình ngoài **không qua shell** qua `Host::ngoai_day_du`; `run(cmd, args, stdin)` trả `Result[map[str,str], Error]` với `stdout/stderr/code/ok`, `code`/`ok` dạng chuỗi; `run_with(cmd, args, stdin, cwd, env)` đặt thêm thư mục làm việc và biến môi trường, `cwd=""` ⇒ giữ nguyên; **ST-1309/VD-954**: `cwd` của `run_with`/`run_with_out` nhận `PathLike = str \| path`, sai kiểu ⇒ `VS0412`; **ST-1319/VD-960**: `cmd` (đối số đầu) của toàn bộ `run`/`run_with`/`run_out`/`run_with_out`/`spawn`/`spawn_with` cũng nhận `PathLike`, sai kiểu ⇒ `VS0412`; **ST-873**: `run_out(cmd, args, stdin)` và `run_with_out(cmd, args, stdin, cwd, env)` trả `Result[ProcOut, Error]` với bản ghi dựng sẵn `ProcOut { code: int, stdout: str, stderr: str }` (`RecId(3)`, không phải prelude toàn cục; `code == 0` tương đương `ok`), giữ hai hàm map cũ; `pid()`/`exit(code)` theo `ADR-016`/`VD-765`; exit ≠ 0 vẫn `Ok`; timeout/allowlist/cap stdin do host; thiếu host/`cap[Proc]` từ chối ⇒ `VS0604`; frame async ⇒ `Err` dữ liệu (không block scheduler); `--no-extern` tắt; **ST-877**: `spawn(cmd, args, stdin) -> Result[stream[str], Error]` streaming stdout theo dòng, reap/kill con khi EOF/drop, cùng cap/allowlist/trần stdin; ST-950 Phần A: `run` đọc stdout/stderr song song, trần 8 MiB mỗi chiều, vượt trần ⇒ `Err` thay vì timeout oan) |
| `std/term` | `supports_color paint table width` (tái dùng `vish-term`; tôn trọng `NO_COLOR`/`CLICOLOR=0`/`TERM=dumb` đọc qua `EnvHost::get_cau_hinh` cho 6 biến cấu hình nội bộ cố định; `paint(text, spec)` với `bold/dim/italic/underline/reverse`, màu `black..white`/`bright_*`, nền `bg_*`/`on_*`, token lạ ⇒ `Err`; `table(headers, rows)` rule dưới header, độ rộng NFC; `width` theo `display_width`; **ST-1387**: toàn bộ hàm cần `cap[Term]`, thiếu ⇒ trap `VS0604`) |
| `std/text` | `normalize casefold graphemes word_count` (`ST-1373/VD-1007`: `normalize(s, form)` NFC/NFD/NFKC/NFKD, `form` lạ ⇒ `Err(Error)`; `casefold(s)` **xấp xỉ** full casefold — lowercase Unicode + `ß`/`ẞ`→`ss`, `ς`→`σ`, chưa gộp ligature `ﬁ`/`ﬀ` và lớp hiếm; `graphemes(s)` **xấp xỉ** UAX #29 — combining mark/variation selector/emoji modifier/tag/ZWJ/cặp regional indicator/CRLF, giới hạn đã biết: Hangul jamo, Indic conjunct, keycap lạ, GB9c có thể tách nhiều cụm hơn; `word_count(s)` đếm từ theo khoảng trắng Unicode, không word-break) |
| `std/compress` | `deflate_encode deflate_decode deflate_encode_level gzip_encode gzip_decode gzip_encode_level zlib_encode zlib_decode zlib_encode_level` (`ST-1373/VD-1007`: gzip RFC 1952 dùng `MultiGzDecoder` nhận nhiều member nối tiếp; zlib RFC 1950; `ST-1493/VD-1064/ADR-051`: `deflate_encode`/`deflate_decode` luồng DEFLATE thô RFC 1951 không header/checksum; `ST-1496/VD-1066/ADR-052`: `gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` chọn mức nén `0..=9` (`6` khớp `*_encode`; ngoài khoảng ⇒ `Err(Error)` dữ liệu, không panic); trên `bytes`; ba định dạng phân biệt, không nhận dạng chéo; đầu ra giải nén trần **64 MiB** `COMPRESS_MAX_OUTPUT_BYTES` chống zip-bomb, dữ liệu hỏng/vượt trần ⇒ `Err(Error)`) |
| `std/coll` | `sorted_insert sorted_remove merge_sorted rotate_left rotate_right` (`ST-1376/ADR-039`: thuần trên `list[T]`; `sorted_insert`/`sorted_remove`/`merge_sorted` trả `Result[list[T], Error]` — list không sắp tăng/`NaN`/không so được/tràn `LIST_MAX_ELEMS` ⇒ `Err(Error)` dữ liệu, kiểm trước khi dựng kết quả; `sorted_insert` biên dưới, `sorted_remove` xoá một lần xuất hiện đầu (không có ⇒ list y hệt), `merge_sorted` ổn định (bằng nhau lấy từ `a` trước); `rotate_left`/`rotate_right` trả `list[T]`, xoay modulo độ dài, `n` âm đảo chiều, rỗng ⇒ `[]`, không panic kể cả `i64::MIN`) |
| `std/testing` | `assert_eq assert_ne assert_true assert_false assert_ok assert_err` (`ST-1376/ADR-039`: mọi hàm trả `Result[(), Error]`; đạt ⇒ `Ok(())`; sai ⇒ `Err(Error)` dữ liệu **không panic/trap**; `assert_eq`/`assert_ne` dùng `==` ngữ nghĩa; `assert_ok`/`assert_err` kiểm biến thể `Result[T, Error]`; thông điệp định dạng giá trị gọn có trần độ sâu 6 / ~240 ký tự) |
| `std/shell` | `quote_posix quote_windows join_posix join_windows split_posix split_windows` (`ST-1380/ADR-039`: thuần Rust, không chạy shell; tất cả trả `Result[..., Error]`, gặp NUL ⇒ `Err`; `quote_posix` tập an toàn `[A-Za-z0-9_@%+=:,./-]`, rỗng ⇒ `''`, bọc nháy đơn; `quote_windows` theo `CommandLineToArgvW`/MSVCRT (không phải escaping `cmd.exe`); `join_*` quote từng phần tử nối bằng dấu cách, rỗng ⇒ `""`; `split_posix` tokenize nhẹ `'...'`/`"..."`/backslash, khoảng trắng space/tab/newline/CR, **không** expansion/command substitution (giữ nguyên `$x`/backtick/`;\|&`), không line-continuation/glob/`~`; `split_windows` chỉ tách space/tab như `CommandLineToArgvW`; trần `STR_MAX_BYTES` 10^7 byte) |
| `std/sync` | `atomic_int_new atomic_int_load atomic_int_store atomic_int_add atomic_int_sub atomic_int_swap atomic_int_cas atomic_bool_new atomic_bool_load atomic_bool_store atomic_bool_swap atomic_bool_cas mutex_new mutex_with rwlock_new rwlock_read rwlock_write once_new once_with waitgroup_new waitgroup_add waitgroup_done waitgroup_wait semaphore_new semaphore_available semaphore_with` (`ST-1418`..`ST-1424`, 0.15-2B: `AtomicInt`/`AtomicBool` (`Ordering::SeqCst`, `store` trả giá trị cũ), `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore` closure-scoped non-poison, RAII nhả khi trap, tái nhập cùng thread ⇒ `Err`, callback `Pending` ⇒ trap; `once_with` lỗi reset để chạy lại, `Result[bool, Error]`; `waitgroup_add/done/wait(timeout_ms)` (`Result[int/ bool, Error]`); `semaphore_new(n) -> Result[Semaphore, Error]`, `semaphore_available(s) -> int`, `semaphore_with(s, timeout_ms, f) -> Result[T, Error]` (timeout không treo vô hạn, `timeout_ms<0`/`n<0` ⇒ `Err` argument; tái nhập ⇒ `Err` sync); `Value::Sync(Arc<SyncHandle>)` 32B, `SendValue::Sync`; chưa có `Mutex[T]`/`try_with`) |
| `std/regex` | `is_valid is_match find find_all group replace_first replace_all split captures captures_all escape` (qua `regex-lite` 0.1.9 — ngoại lệ dependency đã duyệt `VD-521`; mẫu hỏng ⇒ `Err` dữ liệu trừ `is_valid` trả `false`; `replace_*` hỗ trợ `$1`/`${name}`; `split` giữ đoạn rỗng ở biên; `captures`/`captures_all` trả nhóm bắt (nhóm 0 = toàn khớp, nhóm không tham gia ⇒ `None`, không khớp ⇒ list rỗng); `escape` escape 19 ký tự meta của `regex-lite` để dùng literal); đầu ra các họ `replace`/danh sách bị trần khuếch đại `max(16 MiB, 8×input)` (ST-935), quá trần ⇒ `Err` dữ liệu |
| `std/csv` | `parse encode parse_with encode_with column column_index records encode_records stream` (RFC 4180 dấu phẩy; quote kép `""`, field chứa `,`/`"`/CR/LF; CRLF hoặc LF; BOM UTF-8 bỏ qua; `parse` lỗi quote/UTF-8 ⇒ `Err` dữ liệu; `encode` dùng CRLF, không thêm CRLF cuối; `parse_with`/`encode_with` nhận delimiter một ký tự (không `"`/CR/LF/NUL), sai ⇒ `Err`); **ST-1302/VD-952**: `csv.stream` nhận `PathLike = str hoặc path` cho đối số đường dẫn |
| `std/url` | `encode decode parse parse_query build_query join` (percent-encode giữ unreserved RFC 3986 `A-Z a-z 0-9 - . _ ~`, byte khác ⇒ `%XX` chữ hoa; `decode` không đổi `+`, lỗi `%`/UTF-8 ⇒ `Err`; query dùng `+` = space, last-wins, `build_query` sắp khoá tất định; `parse` trả map 7 thành phần `scheme/userinfo/host/port/path/query/fragment` (thiếu ⇒ chuỗi rỗng, port ngoài `0..=65535` ⇒ `Err`, ST-975); `join` theo RFC 3986 §5.2, base phải tuyệt đối) |
| `std/rand` | `seeded int float bool bytes uuid choice shuffle` (PRNG Xoshiro256** qua `RandHost`, **không phải CSPRNG**; `seeded(n)` đặt lại state; `int(min,max)` khoảng **đóng**, rejection sampling không lệch modulo; `float` `[0,1)`; `bytes(n)` ≤ 1 MiB; `uuid` hình thức v4; `choice`/`shuffle` generic, `choice` trả `T?` với `choice([])` ⇒ `None`; thiếu host/WASI ⇒ `VS0604`) |
| `std/env` | `get has vars os arch home_dir temp_dir get_or require parse` (native qua `EnvHost`; `get`/`home_dir` trả `str?` — thiếu biến **hoặc** giá trị non-UTF-8 ⇒ `None`; `vars` sắp theo tên; `temp_dir` trả `Result[str, Error]`; `get_or` mặc định khi thiếu; `require` thiếu ⇒ `Err`; `parse` đọc `.env` (comment `#`, `export`, quote đơn/kép, escape, trùng khoá last-wins) ⇒ `Result[map[str,str], Error]`; thiếu host/WASI ⇒ `VS0604`; **ST-1387**: dưới chế độ quyền, `get`/`has`/`get_or`/`require` cần `cap[Env]` khớp đúng tên (hoặc trần/`"*"`), `vars` cần ít nhất một `cap[Env]` và lọc theo allowlist, `os`/`arch` cần cap bất kỳ, `home_dir`/`temp_dir` cần toàn quyền hoặc allowlist khớp `HOME`/`USERPROFILE`/`TMPDIR`/`TMP`/`TEMP`; thiếu ⇒ trap `VS0604` chỉ nêu tên biến; `parse` thuần không cần cap) |
| `std/io` | `eprint eprintln is_tty read_line read_stdin` (native qua `IoHost`; ghi **stderr thật**, không đụng buffer `stdout`; `is_tty` xét **stdout** — pipe/tệp ⇒ `false`; `read_line` đọc một dòng (bỏ `\n` rồi `\r` cuối; EOF trả `Ok("")`; trên WASM đọc từ hàng đợi nhập do host truyền vào); `read_stdin` đọc tới EOF, cap 8 MiB, UTF-8 lossy, frame async ⇒ `Err` dữ liệu cho cả hai hàm đọc; thiếu IoHost ⇒ `VS0604`; **ST-1387**: dưới chế độ quyền, `is_tty`/`read_line`/`read_stdin` cần `cap[Term]` (thiếu ⇒ trap `VS0604`), còn `eprint`/`eprintln` không cần cap) |

Method sugar (`s.f(args)` ≡ `str.f(s, args)` cho hàm nhận kiểu đó đầu) có cho `str`, `list`, `map`,
`bytes` (`ST-816`); hàm `std/<module>` chỉ nhận đối số **vị trí**, không nhận `--named`. Riêng `set[T]` (13
phương thức), `stream[T]` (**22** phương thức), `Option[T]` (10 phương thức), `Result[T, E]` (13
phương thức) và `ref[T]`/`weak[T]` (5/2 phương thức lõi ở §4.1) là phương thức nội tại của kiểu, không
thuộc bảng hàm `std/<module>`.

---

## 9. CLI `vis`

### 9.1 Tổng quan

```text
vis --version | vis -V
vis explain [--json] [--lang vi|en|ja|zh|ko|all] <VSxxxx> | vis explain --list [--json]
vis run -e '<mã>'
vis run [cờ] <tệp.vis> [-- args…]
vis <tệp.vis|.vish|.visb> [-- args…]
vis check [--syntax] [--no-extern] [--json [--with-help] | --format text|json|sarif] [--lang vi|en|ja|zh|ko] <tệp…>
vis check --fix [--dry-run] <tệp…> | vis fix [--dry-run] <tệp…> | vis check --stdin [--format text|json|sarif]
vis lint [--json] [--format text|json|sarif] [--allow <rule>] [--deny <rule>] [--fix] [--lang vi|en|ja|zh|ko] <tệp|thư-mục>...
vis test [cờ] [--reporter tap|json|junit] [--junit] [--junit-out <tệp>] [--update-snapshots|--snapshot-update] [thư mục|tệp]
vis bench [cờ] [--compare <baseline.json> [--threshold <pct>]] [thư mục|tệp]
vis add <spec> … | vis remove <tên> | vis sync [--locked|--frozen|--offline] | vis update [<tên>]
vis fmt ... | vis lsp --stdio | vis completion <bash|zsh|fish> | vis pkg ... | vis cache ... | vis plugin ...
vis init [--lib|--bin] | vis new <dir> [--template bin|lib|cli|http|etl] | vis doc [<path>|--std] [--format md|json|html] [--out <thư-mục>] [--module <tên>] [--public-only] | vis repl
vis bundle [<tệp.vis>] [-o ra.visb] [--verify|--list] [--force]
vis watch [--poll <ms>] [--once] <check|run|test> <tệp|thư-mục> [-- args…]
vis doctor [--json] | vis version [--json]
```

Từ `v0.1.1`, `vis run`/`vis test`/`vis bench` mặc định chạy **VM (+cache)**; `--interp` chọn engine
thông dịch HIR (tham chiếu/debug). Cờ legacy `--vm` **đã bị gỡ** (bị từ chối như cờ lạ, exit 2; help
không còn `--vm`). Dòng đầu `#!...` trong script mode là chú thích `#` (shebang được bỏ qua).
`--help`/`-h`/`help` và `vis <lệnh> --help` in trợ giúp ra **stdout**, exit **0** (không phải lỗi
dùng); đối số sau `--` không bị nuốt.

### 9.2 `vis run`

Cờ chính: `--tap`, `--interp`, `--workers N`, `--stdin`, `--time`, `--profile <tệp>` (`--profile=<tệp>`),
`--max-budget N`, `--unlimited-budget`, `--dump-bytecode`, `--dump-deps`, `--dry`, `--sandbox`,
`--sandbox-check`, `--strict-caps`, `--no-strict-caps`, `--audit-caps`, `--grant tên=path`,
`--no-cache`, `--sqlite-debug`.

- Mặc định chạy **VM (+cache)**; `--interp` chọn engine thông dịch HIR (tham chiếu/debug); `--vm`
  đã gỡ (exit 2) — giữ `--vm` sau `--` khi là đối số chương trình.
- `--stdin`: đọc UTF-8 từ stdin như tệp ảo `-`; không đọc/ghi cache; không đi với `--dump-*`/`--dry`.
- `-e '<mã>'`: biên dịch/chạy mã nguồn inline như tệp ảo `-`; **không** đọc/ghi cache bytecode; không đi với tệp/`--stdin`.
- **Tự định tuyến**: `vis <tệp.vis|.vish|.visb> [-- args…]` tương đương `vis run <tệp> [-- args…]` (cờ `vis run` đứng trước tệp vẫn được nhận).
- **Shebang**: dòng đầu `#!...` bị bỏ qua vì `#` là chú thích trong script mode (ST-426).
- `--time`: một dòng `# time: <ms> ms` (hoặc `us`) ra stderr, chỉ khi runtime đã chạy.
- **`--profile <tệp>` / `--profile=<tệp>`** (`ST-1390`, `ADR-040`): ghi báo cáo hồ sơ JSON
  **một dòng + newline** sau khi runtime chạy, khoá cố định đúng thứ tự:
  `{"schema_version":1,"engine":"vm"|"interp","steps":N,"elapsed_us":N,"exit_code":N,"stdout_bytes":N,"stderr_bytes":N,"functions":[{"name":"...","calls":N}]}`.
  `steps` là bước thật của engine; `elapsed_us` là micro-giây đồng hồ tường quanh đúng lời gọi
  runtime; `exit_code` là mã thoát chương trình (0 sạch, 1 `Result::Err`, 101 trap); `stdout_bytes`
  đếm byte stdout chương trình; `stderr_bytes` chỉ đếm dòng chẩn đoán/trap của engine (không gồm
  TAP, `--time`, cảnh báo quyền); `functions` đếm lời gọi hàm người dùng thật, sắp theo **byte
  tên**, bỏ tiền tố module/kiểu (`A::f` → `f`) và hậu tố `$async`, closure/lambda ẩn danh ghi
  `<lambda>`. Cờ lặp, đường dẫn rỗng/thiếu, hoặc đi với `--dry`/`--dump-bytecode`/`--dump-deps` ⇒
  exit **2**; cho phép `--interp`, `--stdin`, `-e`, `--tap`, `--time`, `--sandbox`; lỗi nạp/parse/
  tyck/codegen trước runtime **không ghi** tệp; lỗi ghi tệp ⇒ stderr + exit **2**; khi thành công
  không đổi stdout/stderr/mã thoát chương trình. Bật/tắt bộ đếm theo thread-local nên không đổi
  `VBC1`/cache key. **Từ `ST-1398`**: đếm đủ lời gọi worker (`--workers > 1`) và entry async
  (`async fn main`); đây vẫn là subset hồ sơ tối thiểu, chưa có debugger
  DAP/coverage lcov.
- `--tap`: `TAP version 13`, `1..1`, `ok|not ok 1 - <tên> (steps=…)`.
- `--workers` (hoặc biến môi trường `VIS_WORKERS`): xem §5.4; `--max-budget`: xem §5.3.
- **`--strict-caps` bật mặc định** (§6.3); dùng `--no-strict-caps` để tắt tường minh (in cảnh báo
  stderr) hoặc `--audit-caps` để chỉ ghi nhật ký thiếu `cap` ra stderr (mâu thuẫn với `--strict-caps`,
  exit 2).
- `--dry`: in cap ra stderr (thêm `strict-caps: bật|tắt` khi truyền tường minh `--strict-caps`/
  `--no-strict-caps`) rồi thoát 0; `--sandbox-check`: in 3 dòng chẩn đoán (kèm `ABI=V<n>` trên
  Linux và dòng `strict-caps` khi truyền tường minh), không chạy.
- Cache bật mặc định cho đường VM; `--no-cache` tắt; bytecode luôn qua `load_verified` và đối
  chiếu `source_hash` VBC1 với nguồn hiện hành, lệch ⇒ tự biên dịch lại.
- `main(args: list[str])` nhận các đối số sau `--`. Chữ ký entry được tyck tĩnh từ một nguồn
  (`crates/vis-types/src/tyck/main_sig.rs`), chỉ áp cho tệp chính: không có `cap` ⇒ tham số non-`cap`
  đầu phải `list[str]`, mỗi tham số sau phải có `default`; có `cap` ⇒ tối đa một tham số non-`cap`
  và phải `list[str]`. Sai ⇒ `VS0412`/`VS0401`, `vis check` exit 2 ở cả interp lẫn VM.
- **`--` và `--list`**: `--` đứng riêng là **dấu phân cách** — mọi thứ sau nó là đối số của chương
  trình (`main(args)`), không phải cờ của `vis`. `--list` (chỉ `vis test`) là **một** cờ boolean,
  không có dạng `-- list`; muốn truyền chuỗi `--list` cho chương trình thì viết
  `vis run app.vis -- --list`.

### 9.2b `vis bundle`

`vis bundle [<tệp.vis|tệp.vish>] [-o <ra.visb>] [--force]` đóng gói **cả đồ thị module** (mọi tệp
đã nạp, kể cả `use pkg/...` thì kèm `vis.toml` + `vis.lock` + `vendor/<name>@<ver>/…`) thành **một** tệp `.visb`.
Trong dự án có `vis.toml`, bỏ trống đường dẫn sẽ dùng `entry` và sinh `<name>.visb`.

- Container `VISB` v1, little-endian: `magic(4) · version u16=1 · kind u8 · flags u8 · main_rel ·
  n_files · [(rel, text)…] · sha256(32)`. `kind = 1` là **nguồn** (phase 1); `kind = 2` dành cho
  bytecode về sau. `rel` tương đối so với gốc khoá, dùng `/`; bundle v2 có `rel` dạng
  `vendor/<name>@<ver>/…` cùng `vis.toml`/`vis.lock` (header `VISB` v1 `PHIEN_BAN=1`, payload `kind=1`).
- Đóng gói **từ chối** khi nạp còn lỗi, khi `rel` tuyệt đối/`..`/ổ đĩa/NUL, trùng tên (không phân
  biệt hoa/thường), tên thiết bị Windows, hoặc quá trần 8192 tệp / 32 MiB mỗi tệp / 128 MiB tổng.
  Ghi qua tệp tạm + `rename`; đã tồn tại ⇒ exit 2 trừ khi `--force`; `-o` trùng tệp đầu vào
  (kể cả `--force`) ⇒ exit 2 để không ghi đè nguồn. Gói có sha256 toàn khối —
  **toàn vẹn**, không phải chữ ký.
- `--verify <gói>`: chỉ giải mã + kiểm sha/định dạng, in `OK — <n> tệp, <byte>, main=<rel>`,
  exit 0; hỏng ⇒ exit 2. `--list <gói>`: in `<rel>\\t<số byte>` mỗi tệp (stdout), dòng
  `# main=… · n tệp · byte` ra stderr; cả hai **không** đi với `-o`/`--force`.
- `vis run <gói>.visb` giải mã + kiểm sha, giải nén vào thư mục tạm `0700` (kèm sentinel `.git`
  để `tim_goc_khoa` không leo ra ngoài), rồi chạy lại **chính binary `vis`** với nguyên cờ/argv
  (chỉ thay token tệp gói bằng tệp chính đã giải nén) — giữ cwd, stdin/stdout/stderr, caps,
  ngân sách, `--interp`, `--workers`, `.vish`. Chẩn đoán hiển thị `<gói>!<rel>` thay vì đường tạm;
  thoát theo mã của chương trình (chết vì tín hiệu ⇒ `128+sig`). Thư mục tạm được dọn sau khi con
  thoát; `SIGKILL` có thể để lại (giới hạn đã biết).

### 9.3 `vis check` và `vis fix`

- `--syntax`: chỉ lex/parse/hạ cấu trúc, bỏ kiểm kiểu; `--no-extern`: tắt chương trình ngoài;
  `--json [--with-help]`: object JSON nén (kèm trường `help`/`fix` khi bật); `--stdin`: đọc stdin như `-`.
- `--lang vi|en|ja|zh|ko`: ngôn ngữ chẩn đoán; `--fix [--dry-run]`: áp gợi ý sửa có cấu trúc
  (`suggestion`/`use std`); `--dry-run` chỉ liệt kê (exit 1 nếu còn gợi ý).
- `--format text|json|sarif` (`ST-1378`): `text` = TAP 13 (mặc định), `json` = `--json` (schema v2),
  `sarif` = SARIF 2.1.0 một dòng JSON (`runs[0].tool.driver.name = "vis"`, `rules` kèm
  `shortDescription`, `results` có `ruleId`/`level`/`message`/`locations`, `fixes` khi có `suggestion`);
  hỗ trợ `--stdin` (`artifactLocation.uri = "-"`), `--format=<v>` tương đương, cùng exit/`--lang` như
  TAP/`--json`. Giá trị lạ/`--format` lặp, `--json` đi với `--format text|sarif`, `--with-help`
  ngoài chế độ JSON, `--fix` đi với `--json`/`--format sarif` ⇒ exit 2 (stdout rỗng).
- `vis fix [--dry-run] [--syntax] [--no-extern] [--lang …] <tệp…>` là alias thân của
  `vis check --fix`: áp sửa vào tệp (tệp phải NFC/LF; không đi với `--json`/`--stdin`/`--format json|sarif`);
  help riêng `vis fix --help`; cờ sai ⇒ exit 2.
- Exit: `0` sạch, `1` có chẩn đoán, `2` dùng sai/không đọc được/không phải UTF-8.

### 9.3b `vis lint`

- Cú pháp `vis lint [--json] [--format text|json|sarif] [--allow <rule>] [--deny <rule>] [--fix] [--lang vi|en|ja|zh|ko] <tệp|thư-mục>...` (`ST-1371`, `0.13-6a`; `--json` = `--format json`).
- Rule ổn định: `L001 unused-var` (chỉ biến ràng buộc bởi `let`/`var`, kể cả destructuring trong `let`; không kiểm tham số hàm/lambda, biến `for`, mẫu `match`/`if let`; tên `_*` bỏ qua), `L002 unreachable-code` (sau `return`/`break`/`continue`/`panic` hoặc nhánh `if`/`match` luôn thoát), `L003 unused-import` (`use`/`from ... use` không dùng; bỏ qua `pub use`/`pub(pkg) use`), `L004 trailing-whitespace` (khoảng trắng/tab cuối dòng; `L001` có gợi ý đổi tên thành `_tên`, `L003` có gợi ý xoá dòng `use`/`from ... use` khi mục duy nhất chiếm trọn dòng (`ST-1455`), `L004` có gợi ý xoá; `--fix` sửa cả ba, `ST-1431`), `L005 must-use` (bỏ kết quả lời gọi/phương thức thuần — lấy trực tiếp từ chẩn đoán `VS0417` của bộ kiểm kiểu). Tệp có lỗi cú pháp/kiểu báo `VSxxxx` (rule `compile`, mức `error`) và không chạy rule HIR.
- Định dạng: text `tệp:dòng:cột: mức[mã tên-rule]: thông điệp`; `--format json` = object JSON nén `schema_version: 1` (`ok`, `files[].diagnostics[]` với `code`/`rule`/`severity`/`line`/`col`/`message`/`fix` tuỳ chọn); `--format sarif` = SARIF 2.1.0 một dòng (`vis-lint`). `--allow`/`--deny` nhận `L001`..`L005`, tên rule hoặc `all` (danh sách phân tách dấu phẩy), lặp lại thì cờ sau thắng; cờ CLI thắng `[lint] allow/deny` trong `vis.toml` gần đường dẫn đầu vào; rule lạ ⇒ exit 2. `--fix` áp sửa an toàn (L001 `x` → `_x` chỉ khi tên chưa dùng, L003 xoá dòng import đơn chiếm trọn dòng, L004 xoá khoảng trắng/tab cuối dòng), lint lại và in số lỗi đã sửa ra stderr; không đi với `--json`/`--format json|sarif`.
- Thư mục duyệt đệ quy `.vis`/`.vish` (bỏ thư mục ẩn, `vendor`, `target`, `node_modules`; không đi symlink). `--lang` theo `--lang` > `VIS_LANG` > `[diagnostics] lang` > `vi`; rule có thông điệp vi/en (ngôn ngữ khác rơi về vi), chẩn đoán trình biên dịch đủ 5 ngữ. Exit: `0` sạch, `1` có chẩn đoán (warning/error, kể cả lỗi cú pháp/kiểu), `2` dùng sai/không đọc được tệp hoặc `vis.toml`/thư mục không có `.vis`/`.vish`.

### 9.4 `vis test`

- Chạy `test fn` trong tệp/thư mục và fixture `<tên>.vis|.vish` + `.out`/`.err`.
- `test fn` chạy trên **đường dẫn tệp gốc** (không chép ra thư mục tạm) nên giữ nguyên `use ./`,
  `use ../`, `vis.lock`/`pkg.*`; tệp có đồng thời `fn main()` vẫn chạy test mà không trùng `VS0302`.
  `[dev-dependencies]` mở trong `vis test` và tệp có `test fn`/`bench fn` (mã sản phẩm vẫn
  chặn `VS0301`); `pub(pkg)` vẫn ẩn xuyên `pkg.*` kể cả trong `vis test`.
- **Fixture setup/teardown MVP (`ST-1402`)**: trong tệp có `test fn`, hàm thường cấp tệp tên đúng
  `before_each()` / `after_each()` (không `async`, gọi 0 đối số) được chèn quanh mỗi test theo thứ tự
  `before_each` → test → `after_each` (từ `ST-1426` `after_each` sinh dạng `defer after_each()` nên
  vẫn chạy khi thân test trap/`panic`; trap trong `after_each` khi test bình thường ⇒ ca đỏ, còn khi test
  đã trap thì trap gốc thắng); test được đổi tên nội bộ `__vis_fixture_test_than`, `fn main()`
  người dùng vẫn đổi tên `__vis_test_main_goc`, wrapper `fn main()` sinh thêm. Hook lỗi ⇒ ca đỏ;
  `--filter`/`--list` không chạy hook; không khai hook ⇒ byte-identical hành vi cũ; hook chỉ áp cho
  `test fn`, không áp cho fixture không có `test fn`. **Giới hạn:** trap trong `before_each` vẫn bỏ qua
  `after_each` (setup thất bại); chưa có `before_all`/`after_all`.
- Fixture không có `.err`: exit 0 và stdout byte-khớp `.out` (bỏ dòng SPDX đầu của `.out`), **hoặc**
  byte-khớp `.snap` nếu có (`.snap` ưu tiên hơn `.out` khi cả hai tồn tại; `.snap` là stdout thô
  byte-chính-xác, không bỏ dòng SPDX, kể cả newline cuối; lệch ⇒ đỏ kèm gợi ý `--update-snapshots`;
  `.err`/`.trap`/`.out_prefix` giữ hành vi cũ và không dùng `.snap`).
- `--update-snapshots` (bí danh `--snapshot-update`, `ST-1383`): ghi đè `.snap` đã có bằng stdout thô (chỉ
  khi exit khớp) hoặc tạo `.snap` mới cho fixture chưa có `.out/.snap/.err/.trap/.out_prefix`; ghi nguyên
  tử, từ chối symlink/đích ngoài gốc test; báo `# snapshots: đã ghi N tệp .snap` ra stderr; không đi với
  `--list` hoặc `--jobs > 1` (exit `2`); fixture chỉ có `.out` không tự chuyển sang `.snap`.
  **Giới hạn:** stdout đọc theo UTF-8 lossy trước khi so/ghi `.snap`, nên byte không hợp lệ UTF-8 có thể bị
  thay — không dùng `.snap` làm khoá output nhị phân thô.
- Có `.err`: phải đỏ đúng mã; `VS05xx` ⇒ exit `101`, còn lại `2`.
- Cờ: `--interp`, `--lang vi|en|ja|zh|ko`, `--strict-caps`, `--no-strict-caps`,
  `--timeout <ms>` (≥50), `--json`, `--json-out <path>`, `--reporter tap|json|junit`, `--junit`,
  `--junit-out <path>`, `--update-snapshots`/`--snapshot-update`, `--filter <từ khoá>` (tên `test fn` hoặc đường dẫn hiển thị; không phân biệt
  hoa/thường, nhiều từ khoảng trắng là AND; `ST-1337`), `--fail-fast`, `--list`, `--repeat N`,
  `--shuffle [--seed u64]`, `--shard I/N`, `--jobs N`, `--slowest N`. `--reporter json` in kết quả
  JSON thay TAP; `--reporter junit` (hoặc bí danh `--junit`) in **JUnit XML** một `<testsuite
  name="viscript" tests="N" failures="F" errors="0" skipped="0" time="…">`, mỗi ca một `<testcase
  name="…" time="…">` (giây, 3 chữ số lẻ), ca đỏ có `<failure message="…">…</failure>`; `--junit-out
  <path>`/`--junit-out=<path>` ghi XML ra tệp độc lập stdout reporter; `--junit`/`--junit-out` không
  đi với `--list`, `--reporter` lặp/giá trị lạ, `--junit`/`--reporter junit` với `--json`, `--junit-out`
  rỗng/lặp ⇒ exit 2. `--lang` chuyển tiếp xuống tiến trình con để chẩn đoán/diff theo ngôn ngữ.
- `--list`: chỉ in tên các ca đã chọn, **không chạy**; không đi với `--json-out`/`--slowest`/`--junit`/`--junit-out`.
- `vis test` không nhận `--`/đối số chương trình: nó chạy test, không chạy `main`.
- TAP: `TAP version 13`, `1..N`, `ok|not ok <i> - <tên>`; exit `0`/`1`/`2`.
- Trong dự án có `vis.toml`: mặc định chạy `tests/` (hoặc `test/`, entry) của gói; ngoài dự án:
  leo lên tìm `test/sem` từ cwd. Truyền đường dẫn để đổi.

### 9.4b `vis bench`

- Chạy mọi `bench fn` khai báo cấp tệp trong `.vis` thuộc tệp/thư mục (quét đệ quy, bỏ
  `.git`/`target`/`node_modules`/`.vis`/`vendor`), theo thứ tự tệp đã sắp rồi thứ tự khai báo.
- Cờ: `--interp`, `--lang vi|en|ja|zh|ko`, `--strict-caps`/`--no-strict-caps`, `--cap <spec>`,
  `--filter <từ khoá>` (tên bench hoặc đường dẫn; không phân biệt hoa/thường, nhiều từ khoảng trắng
  là AND; `ST-1332`), `--list`, `--json`, `--json-out <path>`,
  `--compare <baseline.json>` (đọc baseline cùng shape `--json-out`, in delta `median_ns` ra
  stderr; không đổi stdout/exit; không đi với `--list`, không lặp cờ),
  `--warmup <N>` (mặc định 2), `--iters <N>` (bỏ trống ⇒ tự hiệu chỉnh tới ~50 ms/mẫu),
  `--samples <N>` (mặc định 5, 1..=10000).
- Đo **trong tiến trình** (`time.monotonic_ns()` quanh `N` vòng gọi bench, sau `W` vòng khởi
  động) nên không tính thời gian nạp/khởi động; mỗi mẫu là tiến trình con `vis run --no-cache`
  trên đường dẫn tệp gốc (giữ `use ./`, `../`, `vis.lock`, `pub(pkg)` cùng gói, `[dev-dependencies]`); `fn main` trong tệp không
  chạy (được đổi tên khi sinh runner).
- Bảng stdout: `bench <tên> (<tệp>): iters=<n> samples=<s> min=<ns>ns median=<ns>ns p95=<ns>ns
  max=<ns>ns mean=<ns>ns`; `--json`: `{"total","ok","failed","benchmarks":[{"name","file","ok",
  "iters","samples","min_ns","median_ns","p95_ns","max_ns","mean_ns","message"}]}` (`p95` theo
  thứ hạng gần nhất trên mẫu đã sắp; `min`/`median`/`p95`/`max`/`mean` tất định theo mẫu). Exit:
  `0` thành công, `1` có bench trap/lỗi, `2` lỗi dùng/không tìm thấy đường dẫn.

### 9.5 `vis fmt`

- Đọc CST, chuẩn hoá mặc định: NFC, CRLF→LF, tab→4 dấu cách, bỏ khoảng trắng cuối dòng, đúng một
  newline cuối; **không** đổi token/chú thích; `.vish` chỉ chuẩn hoá an toàn (không tự đổi độ sâu khối).
- `--normalize-space` (opt-in): chuẩn hoá thêm khoảng trắng biểu thức an toàn và gom tối đa 1 dòng
  trống liên tiếp (bảo toàn chuỗi/chú thích/`list[T]`/`-1`/`0..10`/`.`/`?`, idempotent); không truyền
  cờ thì giữ nguyên khoảng trắng biểu thức gốc.
- `--normalize-use` (opt-in, 0 đổi mặc định): chuẩn hoá và gom danh sách `use`/`from`/`pub use`/
  `pub from`/`pub(pkg) use`/`pub(pkg) from` — sắp xếp + khử trùng mục, gom tiền tố chung
  (`use std: …`), giữ ranh giới từng nhóm tầm nhìn (không gộp lẫn `use`/`pub use`/`pub(pkg) use`),
  giữ node có chú thích bên trong và không gom qua chú thích/dòng trống/khai báo khác
  (idempotent). `pub ( pkg )` được chuẩn hoá mặc định thành `pub(pkg)` (không cần cờ);
  `--normalize-space` cũng thu `pub(pkg)` và chuẩn hoá khoảng trắng quanh `from`/`test`/`bench`/`weak`.
- `--line-width <N>` / `--line-width=<N>` (`ST-1405`, opt-in, 0 đổi mặc định): ngắt dòng tham lam
  khi vượt `N` scalar (20..=1000) tại điểm an toàn ngữ pháp — sau `,` trong ngoặc hoặc trước
  `|>`/`.`/`?.` — thụt lề `4 × (độ sâu khối + độ sâu ngoặc)`, không cắt token/comment, lossless token,
  idempotent; chỉ `Mode::Script` (`.vish` giữ nguyên; `--stdin --mode command` + cờ ⇒ exit 2). Cờ lặp
  /thiếu/ngoài miền ⇒ exit 2; dùng được với `--stdin`, `--check`, `--write`, `--json`, `--list`,
  `--diff`, `--stat`, `--normalize-space`, `--normalize-use`.
- `vis fmt <tệp|thư-mục>` in ra stdout; `--write` ghi đè; `--check` exit 0/1/2;
  `--json`, `--list`, `--diff`, `--stat`; `--stdin [--check] [--mode script|command]`;
  `--indent-report`.
- Tệp lỗi cú pháp: không sửa, exit 2.

### 9.6 `vis add|remove|sync|update` và `vis pkg`

```text
vis add <tên>[@<req>] [--dev] [--path <dir> | --url <https://…>] [--as <alias>] [--registry <dir|https://…>] [--registry-key <64-hex>]…
vis add github:<owner>/<repo>@<tag> | vis add --url <https://…> [--as <alias>]
vis remove <tên>
vis sync                     [--locked | --frozen | --offline] [--verify-store]
vis update [<tên>] [--registry …] [--registry-key …]…

vis pkg pack [-o <file.tar.gz>] [--sign-key <file>]
vis pkg publish --registry <dir|https://…> [--sign-key <file>]
vis pkg vendor [--out ./vendor]
vis pkg list [--json] | tree [--json] | outdated [--json] | verify
vis pkg keygen [-o <dir>] | gc [--dry-run] [--root <dir>]... | add|remove|install|sync|update (chuyển tiếp)
```

- `add`/`remove`/`update` từ chối `--locked`/`--frozen`; `add --registry-key` ghi bền vào
  `[trust].keys`; registry `http://` từ xa bị từ chối; `remove` rollback `vis.toml` khi lỗi.
- `vis pkg keygen` sinh cặp Ed25519 (công khai 64 hex, bí mật `0600`), không ghi đè.
- Mọi lỗi gói là `vis pkg: …` / `vis add: …` + exit 2 (trừ lỗi ngôn ngữ `VS07xx` khi nạp).
  Chi tiết mô hình `vis.toml`/`vis.lock`/4 nguồn ở §8.2.

### 9.7 `vis cache`

- `vis cache --path` in thư mục cache (`$XDG_CACHE_HOME/vifast/vis` hoặc `~/.cache/vifast/vis`).
- `vis cache --clear` xoá tệp cache; in số tệp đã xoá ra stderr.
- Cache khoá theo **hash closure**: nội dung tệp chính + phụ thuộc + phiên bản compiler
  (`PHIEN_BAN` = `CARGO_PKG_VERSION + "+v080-2026-12-17-0.8-hardening-signing-f3f4f5-st888stdvalue-st1214pathabs-stdslash"`, định nghĩa tại `crates/vis-loader/src/cache.rs`; nhãn đổi theo mốc phát hành, kể cả ST-888) + VBC1 + bảng thẻ + chế độ; khi nạp luôn xác minh qua
  `load_verified` **và** đối chiếu `source_hash` của VBC1 với nguồn hiện hành để chặn tráo artifact
  `.vbc` — bytecode hỏng/lệch tự biên dịch lại, không bao giờ chạy chưa xác minh.

### 9.8 `vis plugin`

- `vis plugin check <plugin.wasm> [--cap-dir <path>[=ro|rw]]… [--strict-caps] [--sandbox]`.
- `vis plugin run <plugin.wasm> <hàm> [giá trị…] [--cap-dir …]…`.
- Hỗ trợ ABI **v1/v2/v3** (`VIS_PLUGIN_ABI_V3 = 3`, handshake `VIS_PLUGIN_ABI_V3=3`, manifest `abi=3`);
  `vis plugin check` in `plugin:`, `abi: <1|2|3>`, `runtime:`, danh sách hàm, `cap yêu cầu:` và thêm
  `timeout_ms:`/`memory_max:`/`fuel:` khi manifest v3 khai các khoá này.
- Giá trị: `int:5`, `str:abc`, `bool:true`, `float:1.5`, `bytes:<hex>`, `unit`; không tiền tố ⇒ `str`.
- `--cap-dir` trao `cap[Dir]` tại guest `/cap0`, `/cap1`, …; mặc định `ro` (WASI vẫn chỉ trao `Dir`).
- `--strict-caps`/`--sandbox` tắt cứng plugin động (`VS0604`) trước khi đọc tệp.
- Exit 0 sạch; 2 lỗi dùng/quyền/ABI (ABI lệch/lạ/không hỗ trợ, manifest/handshake/wasm sai ⇒ `VS0501`).

### 9.9 `vis new`, `vis doc`, `vis repl`

- `vis new <dir> [--template bin|lib|cli|http|etl]`: tạo dự án chạy được (`vis.toml`, `.gitignore`,
  `README.md`, `src/main.vis` hoặc `src/lib.vis` + `src/greet.vis`, `tests/smoke.vis`);
  từ chối thư mục đã có; exit 2 khi lỗi.
- `vis init [--lib|--bin]`: khởi tạo `vis.toml` + `.gitignore` tại thư mục hiện tại, không ghi đè
  mã nguồn; cờ sai ⇒ exit 2.
- `vis doc <path>|--std [--format md|json|html] [--out <thư-mục>] [--module <tên>] [--public-only]`:
  trích `##` gắn với item cấp tệp bằng CST (kể cả `cmd` cắt chuẩn trước `NodeKind::Suite` không
  nuốt thân lệnh); hỗ trợ tệp đơn (`path` + `items`) lẫn thư mục đệ quy (mục lục, liên kết chéo
  `use ./`, JSON `dir` + `files[{path, uses[], items[]}]`); `--std` tra bảng `FUNCS` (`--module`
  chỉ đi với `--std`); `--search <từ khoá>` với `<path>` lọc item nguồn (CI, nhiều từ AND trên path +
  chữ ký + chú thích `##`; thư mục bỏ tệp rỗng kết quả; `ST-1347`), với `--std` lọc hàm; `--out` chỉ
  đi với `--format html` (ghi `index.html` + mỗi tệp một trang); `--public-only` lọc mục công khai
  (ẩn cả `pub(pkg)`); lỗi parse ⇒ exit 2.
- `vis repl`: đọc từng dòng; chỉ commit khi nạp + kiểm kiểu + chạy sạch; lệnh `:help`, `:type <expr>`,
  `:doc <tên>` (chữ ký std/builtin/method, trường `Type.field`, biến thể `Enum.Variant`, vd `:doc str.split`),
  `:doc <receiver>.` liệt kê thành viên khớp (std/method lõi/trường + phương thức phiên, sắp theo byte;
  `ST-1327`), `:reset`, `:quit`; lỗi không làm mất trạng thái trước. Trạng thái cấp tệp được giữ qua
  lượt, kể cả đột biến trong `if`/`for`/biểu thức/gọi hàm; initializer `let`/`var` không chạy lại;
  `fn main` chỉ là hàm thường, không tự chạy mỗi lượt (gọi `main()` thủ công nếu cần); `:load <tệp>`
  nạp cả tệp như một khối nguyên tử vào cùng phiên (lỗi kiểu/runtime không phá biến đã có và đột biến
  của lượt lỗi không commit); `await` cấp tệp chạy được, kể cả task tạo ở lượt trước (`ST-1372`).
  **Lịch sử REPL (`ST-1412`)**: trên TTY, lịch sử lệnh append vào `$VIS_HOME/repl-history` (mặc định
  `$HOME/.vis/repl-history`, quyền tệp mới `0600`) và nạp lại ở phiên sau; `--history <tệp>` chọn tệp
  khác, `--no-history` tắt; non-TTY không ghi lịch sử (trừ khi tự gọi `History` trong thư viện).

### 9.10 `vis lsp`, `vis doctor`, `vis version`, `vis explain`

- `vis lsp --stdio`: JSON-RPC, incremental sync UTF-16; completion (gồm module `std/<module>` và phương thức sau
  `.` cho `str`/`list`/`map`/`set`/`stream`/`dyn`; auto-import `use std/<module>` với
  `additionalTextEdits` chèn sau pragma/comment `#` đầu tệp, không thêm trùng — `ST-1374`), hover, definition, references (cục bộ + xuyên
  workspace), rename (cục bộ + đa tệp), codeAction `quickfix` chèn `use std/<module>` (dùng chung helper, phủ HIR và `VS0301`), signatureHelp,
  foldingRange, workspace symbol, highlight, selectionRange, formatting, inlayHint, typeDefinition,
  implementation, semanticTokens (kèm `bin/vis-vscode-check` và `bin/vis-vscode-pack` đóng gói
  `.vsix` ngoại tuyến tái lập SHA-256).
- `vis doctor [--json]`: 5 dòng tất định `vis/os/arch/sqlite/features` hoặc object JSON 5 khoá
  `version/os/arch/sqlite/features`; không đọc môi trường/tệp/mạng.
- `vis version [--json]`: `vis <version>` hoặc `{"name":"vis","version":"<version>"}`.
- `vis explain`: xem §7.1.

### 9.11 `visup` v2 — Trình quản lý đa phiên bản

- Binary đồng hành `visup` (`crates/vis-up`, Tầng 4 DAG, `#![forbid(unsafe_code)]`) quản lý nhiều
  phiên bản `vis` trong **một gốc duy nhất** `$VIS_HOME` (mặc định `~/.vis` /
  `%USERPROFILE%\.vis`; bỏ `VISUP_HOME`, `~/.visup`, `vis-toolchain.toml`, `.vis-version`).
  Cung cấp shim multi-call `bin/vis(.exe)` phân giải 5 bậc: `+<spec>` > `VIS_TOOLCHAIN` >
  `override` theo thư mục > `vis.toml [toolchain].vis` (parent-walk tối đa 8 bậc, dừng ở
  `.git`/`$HOME`/gốc/symlink) > `default_toolchain` trong `settings.toml`.
- Lệnh chính: `install <ver|channel> [--dist-server <url>] [--key <64-hex>]...` (alias
  `toolchain install`; mặc định tải trực tuyến từ `visup-channel2`, vẫn hỗ trợ
  `--from-dir`/`--from-archive`), `check [<spec>]`, `update [<spec>]` (idempotent, không 404 khi
  default là số phiên bản), `doctor [--json]`, `toolchain uninstall|list`, `default`,
  `override set|unset|list`, `show [--json]`, `which vis`, `run`, `verify`,
  `self update [--dist-server <url>] [--key …] | --from-file <path> | --url <url> [--sha256 <64-hex>]`
  (`--url` không có `--key`/`VISUP_DIST_KEY` bắt buộc `--sha256`, fail-closed exit 2),
  `self uninstall --yes`, `cache clean`, `component list|add|remove`, `shim sync`.
- `settings.toml` có thêm `auto_install` (hoặc `VIS_AUTO_INSTALL=1`): proxy tự tải toolchain chưa
  cài theo `vis.toml [toolchain]`; mặc định tắt, báo lỗi gợi ý `visup install <spec>`.
- Kênh phân phối **`visup-channel2`**: `format:"visup-channel2"`, `version` cấp 1,
  `targets[triple] = { vis: {url, archive, sha256, size}, visup: {url, file, sha256, size} }`;
  kênh v1 bị từ chối. `visup --version` in thêm `(+net-sig)` khi build có `net-sig`; xác thực
  SHA-256 + Ed25519 (`visup-sig1`) + HTTPS (`rustls` + `webpki-roots`, CA tuỳ chỉnh qua
  `VISUP_CA_CERT`) dưới feature `net-sig`, fail-closed khi tắt. `bin/vis-release --with-visup`
  build kèm `visup --features net-sig`; `bin/vis-release-assets` gộp 4 host + VSIX; `install.sh`/
  `install.ps1` thuần `$VIS_HOME` (chọn profile theo `$SHELL`, thay `.old` trên Windows); VS Code
  ưu tiên `configuredPath` → `$VIS_HOME/bin/vis` → `~/.vis/bin/vis` → `PATH`. Chi tiết tại
  [`docs/VISUP.md`](VISUP.md).

### 9.12 `vis watch`

- `vis watch [--poll <ms>] [--once] <check|run|test> <tệp|thư-mục> [-- args…]`: `test` nhận
  **thư mục**, còn `check`/`run` cần **tệp** (thư mục ⇒ exit 2 nêu rõ, không để lệnh con báo
  `VS0201` khó hiểu); polling metadata
  (đường dẫn + `mtime` + kích thước; thư mục đệ quy, bỏ `target`/`.git`/`.vis`/`node_modules`)
  rồi chạy lại **cùng binary `vis`**; debounce một nhịp cho thay đổi liên tiếp; thông báo watcher
  ra stderr. `--poll` mặc định 300 ms, tối thiểu 50 ms; `--once` chạy một lần, trả mã thoát của
  lệnh con (CI/test). Ctrl-C để dừng; exit 2 khi tham số/path sai.

## 10. ABI plugin

### 10.1 Plugin tĩnh — `VIS_PLUGIN_ABI_V3` (tương thích ngược `V2`/`V1`)

Crate `vis-plugin-abi` + `vis-plugin-macros` cung cấp ABI Rust **ổn định** cho plugin liên kết tĩnh
(`VIS_PLUGIN_ABI_V3 = 3`, vẫn chấp nhận plugin khai báo `VIS_PLUGIN_ABI_V2 = 2` hoặc
`VIS_PLUGIN_ABI_V1 = 1`; `abi_duoc_ho_tro(1|2|3)`):

- ABI v3 **không đổi** `PluginValue`/`Error`/`FuncDef`/chữ ký macro so với v2 (nên plugin v2 tương thích
  nguồn); bổ sung thương lượng ba lớp export/handshake/manifest, `CAP_KINDS`
  (`Dir|File|Net|Proc|Env|Term`, `cap_kind_hop_le`) và giới hạn tài nguyên khai trong manifest (xem §10.2).
- `PluginValue`: `Unit | Bool | Int | Float | Str | Bytes | List | Set | Map | Option | Result | Cap`
  (`Set` bổ sung ở ABI v2, không phẳng hoá về `List`). Chuyển đổi tường minh với `Value`; hàm/task/
  kênh/stream không qua biên.
- `PluginCtx`: **chỉ** chứa các `Cap` host truyền vào; `read_text`/`write_text` mở từ fd gốc qua
  `openat`/`RESOLVE_BENEATH|NO_SYMLINKS` kiểm root và cờ `write`; không đọc env, không tự mở tệp
  ngoài cap.
- `Error` (`vis::Error` phía Rust): `code`, `message` và trường tuỳ chọn `span: Option<PluginSpan>`
  (`{file, line, col, end_line, end_col}`, bổ sung ở ABI v2); thiếu quyền `VS0604`, lỗi I/O/kiểu
  `VS0501`.
- Macro `#[vis::module(name = "…")]` + `#[vis::func]` sinh `__vis_module() -> PluginModule`,
  chữ ký ViScript và wrapper chuyển kiểu lúc build; tham số đầu `ctx: &PluginCtx` không lộ vào
  chữ ký ViScript.
- Crate `#![forbid(unsafe_code)]`. Bản `vis` phát hành **không** kèm plugin tĩnh nào; tích hợp
  cần người dùng tự build (xem §12).

### 10.2 Plugin động — WASI/WASM (ABI v1/v2/v3)

- Plugin là **WASI command** (`wasm32-wasip1`, export `_start`) và đúng **một** export marker
  `vis_plugin_abi_v1`, `vis_plugin_abi_v2` hoặc `vis_plugin_abi_v3`. Host kiểm marker/magic/version trên
  byte wasm **trước khi chạy**, gọi chế độ `abi` để đọc đúng một dòng handshake
  `VIS_PLUGIN_ABI_V1=1` / `VIS_PLUGIN_ABI_V2=2` / `VIS_PLUGIN_ABI_V3=3`, rồi chế độ `manifest` (`abi=1|2|3`).
  **Thương lượng ABI v3** (`ST-1384`, `ADR-040`): chấp nhận đúng phiên bản plugin khai báo khi **cả ba lớp**
  export = handshake = manifest, đều thuộc v1/v2/v3; thiếu/đa marker, marker/handshake lạ hoặc không khớp,
  phiên bản ngoài `{1,2,3}` hay manifest lệch ⇒ `VS0501` rõ ràng (không panic).
- Giao thức stdout: chế độ `abi` → một dòng `VIS_PLUGIN_ABI_V<1|2|3>=<n>` đúng marker; chế độ `manifest` →
  các dòng `module=<tên>` (bắt buộc), `abi=<1|2|3>` (bắt buộc), `func=<tên>;<p1,p2>;<ret>`,
  `cap=<Kind>;ro|rw` (hoặc `read`/`write`; `Kind` ∈ `Dir|File|Net|Proc|Env|Term`, **cấm kind lạ, khai
  trùng hoặc quyền lạ**), dòng kết `ok` (bắt buộc); chế độ `call` → `ok` + giá trị mã hoá hoặc `err` + mã + hex thông
  điệp (kèm `PluginSpan` ở ABI v2).
- **Manifest ABI v3** thêm 3 khoá tuỳ chọn, **chỉ hợp lệ khi `abi=3`** (manifest v1/v2 dùng khoá v3 ⇒
  `VS0501`):
  - `timeout_ms=1..=120000` (ms): hạn thực thi **thật** cho mỗi lượt `call` qua runner (thay mặc định
    20 s; hết hạn ⇒ kill tiến trình con và trả `VS0501`); mặc định khi không khai là 20 000 ms.
  - `memory_max=1..=4294967296` (byte, tối đa 4 GiB): **kiểm tĩnh** trên section 5 của wasm (memory
    tối thiểu/max khai báo vượt trần ⇒ `VS0501`) và **cưỡng chế động** theo runtime (`ST-1401`): wasmtime
    `-W max-memory-size=N`, Python `Store.set_limits(memory_size=N)`, Node V8 `--wasm-max-mem-pages=<trang 64 KiB>`.
    Hàm xin vượt trần bị runtime chặn (trap/abort) ⇒ host trả `VS0501`.
  - `fuel=1..=1000000000000`: **cưỡng chế động** ở wasmtime CLI (`-W fuel=N`) và Python wasmtime
    (`Config.consume_fuel` + `Store.set_fuel(N)`); runtime không cưỡng chế được (Node `node:wasi`) bị
    **fail-closed** `VS0501` khi nạp plugin hoặc gọi runner (`ST-1401`), không âm thầm bỏ qua giới hạn.
  Khoá lạ, giá trị ngoài miền, khoá khai trùng hoặc thiếu `ok`/`module=`/`abi=` ⇒ `VS0501`; lỗi cấu trúc
  manifest v1/v2 cũng là `VS0501`.
- `vis plugin check` in `abi: 3` kèm `timeout_ms:`, `memory_max:`, `fuel:` khi manifest v3 khai; `vis plugin`
  giữ mặc định `--cap-dir` chỉ trao `cap[Dir]` (xem Sandbox).
- Codec văn bản tự tả: `u:`, `b:1:`, `i:5:`, `f:1.5:`, `s:<n>:<hex>`, `y:<n>:<hex>`,
  `l:<n>:` + phần tử, `t:<n>:` + phần tử `Set`, `m:<n>:` + cặp, `o:1:`/`o:0:`,
  `r:1:`/`r:0:<n>:<hex>`, `r:2:…` (mang `PluginSpan`), `c:<klen>:<hex>:<rlen>:<hex>:<0|1>:`. ABI v3
  **không thêm** định dạng giá trị mới; **bytes streaming chưa làm** (bytes vẫn truyền trọn giá trị qua
  codec, không streaming).
- Sandbox: chỉ preopen đúng `cap[Dir]` được trao tại `/cap0`, `/cap1`, …; không quyền ngầm;
  đường ngoài preopen bị WASI từ chối (`VS0604`). Các kind `File`/`Net`/`Proc`/`Env`/`Term` chỉ được kiểm
  cấu trúc trong manifest ABI v3 (host tương lai), **WASI vẫn chỉ trao `cap[Dir]`**; không cấp
  net/proc/env/term/sqlite. Streaming bytes vẫn là non-goal; `fuel`/`memory_max` đã được cưỡng chế động
  (fail-closed nếu runtime không hỗ trợ fuel).
- Giới hạn: wasm ≤ 64 MiB; một lượt chạy mặc định 20 s (đổi bằng `timeout_ms` v3, trần 120 s); output mỗi
  luồng ≤ 8 MiB; runtime dò `wasmtime` CLI → Python `wasmtime` → Node `node:wasi`, ghim bằng
  `VIS_WASI_RUNTIME`.
- Tắt cứng khi `--strict-caps`/`--sandbox`; không có đường vòng.
---

## 11. Nền tảng và kiểm chứng

### 11.1 Bảng nền tảng

Xem §6.4. Tóm tắt: Linux x86_64 Tier 1 + Landlock (`crates/vis-host-linux`); Windows x86_64 Tier 1
(path-only `FsGuard`); macOS arm64 Tier 1 (không Landlock); WASI preopen (runtime có phạm vi,
`vis-wasm-sem` 390/390 với stack 12 MiB + Node 4096 KiB, `vis-wasm-conformance` 404×2);
`wasm32-unknown-unknown` chỉ `cargo check`. Artifact web (`vis-host-wasm`) build release với
`opt-level="z"` + `lto="fat"` + `codegen-units=1` (`ST-1403`): gzip-9 **1.335.798 B** (từ 2.055.526 B,
−35,0%), cổng `vis-web-build` cảnh báo > 1,80 MiB và lỗi > 1,90 MiB.

### 11.2 Bộ kiểm trong repo

| Bộ | Nội dung |
|---|---|
| `test/sem/**` | ca ngữ nghĩa `.vis`/`.vish` + `.out`/`.err`, chạy cả interp và VM |
| `test/conformance/**` & `crates/vis-conformance` | corpus kiểm chuẩn dữ liệu `.vis` (+ `.out`/`.out_prefix`/`.err`/`.trap`/`.exit`/`.fmt`/`.skip-windows`), chạy thẳng API thư viện cả interp và VM (`vis-wasm-conformance` 404×2 WASI) |
| `test/expr`, `crates/vis-syntax/tests` | golden từ vựng/parser/biểu thức; NFC, cột scalar, lỗi đầu |
| `test/doc-examples` | mọi khối `vis`/`vish-session` trong `docs/*.md` phải parse/check được (trừ allowlist) |
| `test/cmd`, `test/modules`, `test/pkg`, `test/plugin-wasi` | chế độ lệnh, module, gói, plugin WASI |
| `crates/*/tests` | unit/integration toàn bộ 24 crate (gồm `crates/vis-host-linux/tests`), host conformance, LSP, security, Landlock (`R8 ≤ 40`, hiện `37/40`) |
| `./vis-dev gate --fast` | fmt + clippy + luật R1..R10 + DAG 5 tầng + rustdoc + readme-examples + vscode-check + self-test + build + doc-examples + L0 + `test/examples-smoke.sh` |
| `./vis-dev nightly` | gate + fuzz parser + vòng tròn fmt |

### 11.3 Cách kiểm chứng bản đặc tả này

- Từ vựng đối chiếu `crates/vis-syntax/src/lex/token.rs` (`Kind::ALL` 25, `KEYWORDS` 40,
  `PUNCTS` 39) và `docs/SPEC-lex.md`.
- Cú pháp đối chiếu `crates/vis-syntax/src/parse/{mod,expr,khai_bao,cmd}.rs`; mọi EBNF ở §3 có
  luật sinh tương ứng trong parser (trừ các mục ghi “cú pháp nhưng tyck từ chối”).
- Ngữ nghĩa đối chiếu `crates/vis-hir/src/**` (HIR/Type/`StdId`+`FUNCS`), `crates/vis-types/src/tyck/**`,
  `crates/vis-core/src/**`, `crates/vis-http/src/**`, `crates/vis-runtime/src/**`,
  `crates/vis-interp/src/**`, `crates/vis-bytecode/src/**`, `crates/vis-vm/src/**`,
  `test/sem/**` và `test/conformance/**`.
- `./vis-dev doc-examples` kiểm toàn bộ 31 khối `vis`/`vish-session` trong `docs/*.md`, gồm cả các
  ví dụ ở Phụ lục B của tệp này.
- `python3 test/report/check_report.py --all` kiểm toàn vẹn báo cáo đợt trong `agent/reports/`.
- `git diff --check` kiểm khoảng trắng cuối dòng.

### 11.4 Giới hạn của bản đặc tả

Bản này **không** thay thế:

- `docs/SPEC-lex.md` — chuẩn từ vựng chi tiết (bảng token, 60 golden, mã `VS01xx`).
- `agent/API-STD.txt` — chữ ký thư viện chuẩn (`v0.14.0` có `API-STD = 565` hàm / 34 module; lịch sử `v0.13.0` 502/34, `v0.12.0` 461/29; `v0.11.0` 461/29; `v0.7.0` đóng băng 457, `v0.4.0` đóng băng 318); §8.3 chỉ liệt kê tên hàm.
- `agent/API-VBC1.txt` — bảng thẻ bytecode VBC1 (`VERSION = 2`, 55 thẻ); định dạng nhị phân không thuộc đặc tả ngôn ngữ.
- `docs/COMPATIBILITY.md` — hợp đồng ổn định & tương thích công khai (hiện hành `v0.14.0`, phát hành 2026-12-19; các mốc trước: `v0.13.0`, `v0.12.0`, `v0.11.0`, `v0.10.0`, `v0.9.0`, `v0.8.0`, `v0.7.0`, `v0.6.0`, `v0.5.1`, `v0.5.0`, SemVer `0.x`).
- `agent/DECISIONS.md` — lịch sử quyết định thiết kế (`VD-01` trở đi).

---

## 12. Phần chưa đặc tả đầy đủ / chỉ có thiết kế

Mục này **không** mô tả tính năng như đã có. Đây là các hạng mục thiết kế **chưa** được triển khai
tại mốc phát hành công khai **`v0.1.0`** (2026-12-08). Bảng được **rà soát lại tại mốc `v0.4.0`
(2026-12-11) và mốc chuẩn bị `v0.5.0` (2026-12-13)**: các ứng viên lệch tiềm năng đã kiểm và khớp đặc tả — literal `150` là `int`, không phải `percent` (percent cần dạng
`150pct`), và tràn biểu diễn lúc chạy báo `VS0507` (exit `101`); `path(x)` đã được triển khai ở
`v0.12.0` (`ST-1292`/`VD-950`) nên không còn trong bảng chưa hỗ trợ. Cột trạng thái dưới đây giữ mốc
`v0.1.0` gốc; các hàng đã có ở `v0.4.0`/`v0.5.0` được ghi rõ trong cột ghi chú; các hàng cập nhật
theo kế hoạch `v0.12.0` được ghi rõ `VD-950`. Tại mốc phát hành `v0.14.0` (2026-12-19), đã có thêm **bảy kiểu thời gian hạng nhất** (`Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`), 63 hàm `std/time` mới, DST gap/fold policy tường minh, fallback tzdb 33 múi giờ native và TOML local date/time/local date-time (`ST-1393`). Lịch sử `v0.13.0` đã có `ref[T]`/`weak[T]` thật, `defer`, `std/text`/`std/compress`/`std/coll`/`std/testing`/`std/shell`, `time` RFC3339 + IANA/DST (`zone_offset`/`format_rfc3339_zone`), adapter lười `stream[T]`, derives `Default`/`Ord`/`Hash`, `vis run --profile`, `net` UDP/DNS, `crypto.blake3*`, `toml` offset date-time, plugin ABI v3 (`VIS_PLUGIN_ABI_V3 = 3`) và cưỡng chế `cap[Env]`/`cap[Term]`. Các hạng mục còn ghi "Kế hoạch `0.13.0`"/"Kế hoạch `0.14.0`" (hoặc "đang làm") vẫn **chưa** có trong `v0.14.0` (non-goal) và không được trích dẫn như hành vi đã có.

| Hạng mục | Trạng thái thực tế (`v0.1.0`) | Ghi chú |
|---|---|---|
| `ref[T]`, `weak[T]`, `defer` | **Đã có trong `v0.13.0`** (`ST-1369`/`ST-1370`): ô nhớ heap `Value::Ref`/`Value::Weak`, phương thức `get/set/replace/weak/is_alive`, `upgrade/is_alive`, `ref(expr)` bỏ hẳn identity cũ; `defer <expr>` từ khoá mềm đầu câu, LIFO theo phạm vi lexical; từ `ST-1416` (`0.15-1A`) `defer` cũng chạy LIFO khi trap/`panic` (interp/VM/frame, giữ trap gốc; `Pending` chỉ treo nên không chạy) | **Giới hạn:** mượn xung đột `VS0501` (`t0626`), `ref`/`weak` không `Sendable` (`VS0508`); `CycleTracker` đã thu vòng `ref`/`Env`/`Chan` (`ST-1425`) nhưng không quét dừng toàn cục, vòng qua ô ngoài chưa theo dõi (nếu có) giữ bảo thủ; huỷ tác vụ ở frame purge sâu chưa gỡ defer; `return`/`break`/`continue`/`?` trong biểu thức `defer` bị từ chối tĩnh `VS0412`. Xem §3.2/§4.1/§4.9 |
| `Future[T]`, `Iterator[T]`, `.lazy()` | Không có; `VS0303` | `stream[T]` kéo lười (**22** phương thức lõi: 8 gốc + 12 adapter/tiêu thụ từ `ST-1386` + `try_collect`/`try_for_each` từ `ST-1415`) và `for` lười trên range **đã có**; chưa có `Future[T]`/`Iterator[T]` tổng quát. **Non-goal trong `v0.13.0`:** `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`, `.lazy()`, `for await`, `select {}` (`ADR-036`) |
| `stream[T]` adapter lười (`ST-1386`, `ST-1415`) | **Đã có**: `v0.13.0` thêm 12 phương thức (tổng 20) — lười `flat_map(fn(T) -> list[U] \| stream[U])` (callback trả `stream[U]` được bung lười từng phần tử, `ST-1423`), `take_while(fn(T) -> bool)`, `drop_while(fn(T) -> bool)`, `enumerate()` (cặp `tuple[int,T]` như `list.enumerate`), `chain(stream\|list)`, `zip(stream\|list)`; tiêu thụ `fold(init, fn(U,T)->U)`, `any(fn)`, `all(fn)`, `find(fn)->T?`, `last()->T?`, `nth(int)->T?`; `ST-1415` thêm `try_collect() -> Result[list[T], E]` và `try_for_each(fn(T) -> ()) -> Result[(), E]` cho `stream[Result[T, E]]` (dừng sớm ở `Err`, không kéo tiếp, giữ payload `Err`); tyck kiểm callback/arity/kiểu (`VS0412`/`VS0401`), parity interp≡VM, GC xử lý op mới, `Value` vẫn 32B | **Giới hạn:** `flat_map` nhận callback trả `list[U]` hoặc `stream[U]` (stream con dùng chung được tiêu thụ một lần), chưa có trait `Iterator[T]`/`Iterable`, `.lazy()`, `for await`; `zip` đã kéo phía ngắn hơn trước/không kéo thừa phía dài khi ước lượng được độ dài (`ST-1409`), còn 1 phần tử khi không ước lượng được |
| `datetime`, `instant`, IANA timezone/DST | **Đã có trong `v0.14.0`** (`ST-1393`): bảy kiểu thời gian hạng nhất (`Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`) + 63 hàm `std/time` (tổng 85; `API-STD = 565/34`, mô hình lỗi `248 Result + 64 Option + 253 không kênh`); DST gap/fold `reject\|earlier\|later\|compatible`; provider tzdb IANA hệ thống/`VIS_TZDIR`/`TZDIR` + fallback nhúng 33 múi giờ native, WASM không nhúng; `std/toml` local date/time/date-time dạng chuỗi canonical. Lịch sử `v0.13.0`: 6 hàm RFC 3339/số học + 2 hàm IANA/DST `time.zone_offset`/`time.format_rfc3339_zone` (`ST-1375`/`ST-1385`) | **Giới hạn:** không phải toàn bộ Temporal — chỉ 7 kiểu trên, mili-giây (không nano), năm `0000..=9999`, chỉ lịch Gregorian, chưa có format tuỳ biến; `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `DateTime` không lưu `-00:00`; parser TZif subset (footer POSIX TZ cơ bản); bảng nhúng 33 múi giờ native-only, tên IANA khác cần tzdb hệ thống/`VIS_TZDIR`, WASM thiếu tzdb ⇒ `Err`; `sleep_ms` vẫn đồng bộ |

| Derives `Default` / `Ord` / `Hash` (`ST-1388`) | **Đã có trong `v0.13.0`** (`ADR-038`): `type`/`enum` concrete + generic nhận thêm `Default`/`Ord`/`Hash` (derive lạ vẫn từ chối); `T.default()`/`T.default[int]()` dựng giá trị mặc định (enum chọn biến thể đầu tiên dựng được; record/enum/container/Option/Result lồng nhau); `Ord` sinh `cmp(self, other) -> int` (-1/0/1, lexicographic theo thứ tự trường/variant khai báo, hỗ trợ lồng list/set/map/Option/Result/record/enum); `Hash` sinh `hash(self) -> int` FNV-1a 64-bit trả int 63-bit không âm, set/map không phụ thuộc thứ tự chèn; thêm phương thức phổ quát `x.cmp(y)`/`x.hash()` và ràng buộc `[T: Ord]`/`[T: Hash]`; impl người dùng ưu tiên | **Giới hạn:** `float`/`fn` và kiểu không so/băm được bị chối `VS0403` cho `Ord`/`Hash` (`t0628`/`t0629`), `Default` chối trường fn/đệ quy vô hạn/enum không dựng được (`t0630`/`t0631`); chưa có attribute `#[default]` để chọn biến thể enum; trường là instantiation generic lồng chưa dò sâu. `t0627` là thông điệp `cap[Env] @`, không dùng cho derive |
| `vis run --profile <tệp>` (`ST-1390`, cập nhật `ST-1398`) | **Đã có subset trong `v0.13.0`** (`ADR-040`): ghi báo cáo JSON một dòng sau runtime (`schema_version:1`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`, `functions[{name,calls}]` sắp theo byte tên; lambda `<lambda>`, bỏ tiền tố module/`$async`); `--profile=<tệp>` cũng nhận; không đi với `--dry`/`--dump-bytecode`/`--dump-deps`; lặp/rỗng/thiếu ⇒ exit 2; lỗi trước runtime không ghi; lỗi ghi ⇒ stderr + exit 2; không đổi stdout/stderr/exit; bộ đếm toàn cục (`ST-1398`) đếm đủ worker/async task/`async fn main`, không đổi VBC1/cache | **Giới hạn:** debugger DAP/coverage lcov vẫn non-goal |
| `scope` structured concurrency | **Đã có** (ST-844b/b2): join con khi ra khối, huỷ anh em khi `return`/`break`/trap, đúng ở `--workers > 1` | Có `chan(0)` rendezvous, timeout kênh, `select_recv*`/`select_send*` và cú pháp `select:` (`ST-1441`/`ADR-045`, kênh/timer/else/guard); nhánh `Future` lười trong `select` còn non-goal hiện tại (`Task` hỗ trợ từ `ST-1442`) |
| `spawn` closure/lambda inline | **Đã có** (ST-844c/c2): `spawn f(…)`, `spawn (fn…)(…)`, `spawn obj.m(…)`; `--tên` cho closure; capture chỉ đọc `VS0413`; `VS0508` khi `--workers > 1` | `spawn f` không gọi vẫn là lỗi cú pháp/kiểu |
| `async` trait method | **Đã có** (ST-845/845b): khai báo `async` trong trait + `await` trên `dyn`; `spawn d.m()` | `async` chỉ hỗ trợ trên `fn`/method, không trên biến |
| `path(x)` | **Đã có** (`ST-1292`/`VD-950`, `0.12-1`): `path(str) -> path` tường minh | Chỉ nhận `str` (sai kiểu `VS0412`, sai arity `VS0401`); tương đương literal `p"..."`, kể cả `p"…{expr}…"` có nội suy. `str(x)`, `int(x)`/`float(x)` (`int`/`float`/`bool`) đã có; chuỗi sang số dùng `str.parse_int`/`str.parse_float` |
| `std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`, `time`/`net`/`crypto`/`toml` mở rộng | **Đã có trong `v0.13.0`**: `std/text` 4 hàm (`ST-1373`), `std/compress` 4 hàm (trần 64 MiB, `MultiGzDecoder`), `std/coll` 5 hàm (`ST-1376`), `std/testing` 6 hàm (`ST-1376`), `std/shell` 6 hàm thuần (`ST-1380`), `time` thêm 6 hàm RFC3339 (`ST-1375`) + 2 hàm IANA/DST `zone_offset`/`format_rfc3339_zone` (`ST-1385`), `net` thêm 6 hàm UDP/DNS (`ST-1379`), `crypto.blake3`/`blake3_bytes` (`ST-1382`), `toml` offset date-time RFC 3339 (`ST-1375`) | Đưa `API-STD` lên **502/34** (`502 = 216 Result + 64 Option + 222 không kênh`). `casefold`/`graphemes` xấp xỉ Unicode/UAX #29; `std/coll` trả `Err` khi không sắp/`NaN`; `std/testing` không panic; `std/shell` không expansion/không phải `cmd.exe`; `blake3` thuần Rust chưa keyed/derive/XOF/SIMD; `time` có hàm IANA/DST nhưng chưa có kiểu hạng nhất `datetime`/`instant`/`timezone`; `toml` local date/time chưa hỗ trợ. **Non-goal trong `v0.13.0`:** `std/stream`, `std/fmt`, `std/sync` (`sync.Mutex[T]`), keyed BLAKE3 |
| `cap[Env]`, `cap[Term]` | **Đã có trong `v0.13.0`** (`ST-1387`): `cap[Env]` trần/`"*"` mọi biến, `@ "NAME"` allowlist; `env.get/has/get_or/require` kiểm đúng tên (thiếu ⇒ trap `VS0604`, chỉ nêu tên biến, không lộ giá trị), `env.vars` lọc theo allowlist, `env.os/arch` cần cap bất kỳ, `env.home_dir`/`temp_dir` cần toàn quyền hoặc allowlist khớp `HOME`/`USERPROFILE`/`TMPDIR`/`TMP`/`TEMP`; `env.parse` thuần không cần cap; `cap[Term]` cưỡng chế toàn bộ `term.*` + `io.is_tty`/`read_line`/`read_stdin`; `io.eprint`/`eprintln`, `print`/stdout, `std/log` không cần `cap[Term]`; `std/log`/`std/term` đọc 6 biến cấu hình nội bộ qua `EnvHost::get_cau_hinh`; `bat=true` fail-closed kể cả `siet=false` có cap loại khác; `bat=false` (`--no-strict-caps`/`--audit-caps` không khai cap) giữ hành vi cũ; `--audit-caps` chỉ ghi log | **Giới hạn:** `cap[Term]` không nhận `@` (`VS0412`, `t0044`); `@` trên `cap[Env]` phải str literal (`VS0412`, `t0627`); `--grant` chỉ thay allowlist/root của cap Env đã khai. Xem §6.2/§6.3 |
| Named args/default cho std, debugger DAP/coverage lcov, ViShell job control và non-goal khác | **Non-goal trong `v0.13.0`** | Hàm `std/<module>` mới nhận đối số vị trí (chưa có named args/default cho std); chưa có debugger DAP hay coverage lcov (chỉ có subset `vis run --profile`); chưa có `@cfg`, `Decimal`; ViShell chưa hỗ trợ job control (`&`, `jobs`/`fg`/`bg`/`kill`); async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS chưa có; `std/stream`, `std/fmt`, `std/sync` (`sync.Mutex[T]`) chưa có; soak 24h/fuzz 8h chưa chạy trên bản này. Không được trích dẫn như đã có |
| `std/fs`/`std/path`/`std/sqlite`/`std/proc` nhận `path` | **Đã có** (`ST-1297`/`VD-952`, `0.12-5`; mở rộng `ST-1306`/`VD-953`, `ST-1309`/`VD-954`, `ST-1319`/`VD-960`): đối số đường dẫn nhận `PathLike = str \| path` | `path(...)`/`p"..."`/`str` đều nhận ở đối số đường dẫn (`std/fs`, `std/path`, `sqlite.open`/`open_with`, `csv.stream`, `json.decode_lines_stream`, `proc.*` `cmd`/`cwd`); đuôi/tên/stem, mẫu `glob`, tiền tố `temp_*` và nội dung vẫn `str`; `path.join_all` nhận `list[str \| path]` (`ST-1304`); sai kiểu ⇒ `VS0412`; thêm biến kiểu nội bộ `Ty::PathLike`, runtime nhận `Value::Str`/`Value::Path`, không thêm/xoá hàm tại `v0.12.0` (`API-STD = 461`; `main` 502/34 (34 module) sau `ST-1373`..`ST-1385`) |
| `from json`, `save`, `walk` trong pipeline | Chưa có như lệnh shell | Chỉ `to json` là sugar; còn lại gọi hàm `std/<module>` |
| `if let v = x` irrefutable | Được chấp nhận, phát cảnh báo `VS0418` (exit 0) | Khác thiết kế “phải là pattern”; pattern `Some(v)`/`Ok(v)`/`Err(e)` không cảnh báo; dùng `let` khi luôn khớp |
| `let xs = []`/`let m = {}` | Chấp nhận khi có chú thích đích, rỗng-sinh-từ-rỗng, hoặc suy từ generic; phần tử `{error}` không nguồn generic tới kiểu cuối bị chối `VS0412` | Gợi ý chú thích kiểu tại điểm khai báo (cổng kiểu-cuối ST-514i/m/n; xem §4.3) |
| `vis plugin` ABI v3 và liên kết tĩnh | **Đã có ABI v3 trong `v0.13.0`** (`ST-1384`; `VIS_PLUGIN_ABI_V3 = 3`, nhận v1/v2, thương lượng export/handshake/manifest, manifest v3 `timeout_ms`/`memory_max`/`fuel`); bản `vis` phát hành vẫn không đăng ký sẵn plugin tĩnh | Cần bản build tuỳ biến cho plugin tĩnh. **Giới hạn ABI v3:** `timeout_ms` thực thi thật, `memory_max` kiểm tĩnh + cưỡng chế động, `fuel` cưỡng chế động ở wasmtime/Python và fail-closed ở Node (`ST-1401`); bytes streaming **chưa làm**; WASI vẫn chỉ trao `cap[Dir]`; chưa có test 3-OS đầy đủ cho mọi host plugin |
| `vis lsp` đặc tả giao thức đầy đủ | **Đã có** tài liệu canonical [`lsp-jsonrpc.md`](vi/lsp-jsonrpc.md) (`ST-1294`, 0.12.0): khung `Content-Length`, vòng đời, capabilities, method/params/result, giới hạn | Nguồn sự thật vẫn là `crates/vis-lsp`; tài liệu liên kết mã/test để đối chiếu |
| `size`/`duration`/`percent` biên | Có giới hạn biểu diễn/làm tròn (R10); ca cực trị cần kiểm riêng | Tràn phép tính `percent` báo `VS0507` |
| `bit_and`/`bit_or`/`bit_xor`/`bit_not`/`shl`/`shr`/`ushr` | **Đã có** `std/bit` (`ST-875`) với tên `band`/`bor`/`bxor`/`bnot`/`shl`/`shr`/`ushr` | Bảy hàm trên `int`; đếm dịch chuyển ngoài `0..63` ⇒ `Err` dữ liệu (`Result[int, Error]`); `|` không phải bit-or (xem §4.6) |

Các mục trên **không** được trích dẫn như hành vi chuẩn tắc. Mọi thay đổi ngữ nghĩa hoặc mở rộng
từ bảng này cần đi qua quyết định thiết kế (`agent/DECISIONS.md`).

### 12.1 Phạm vi phát hành `v0.14.0` và lịch sử kế hoạch (dòng `0.x`, chưa vội `1.0.0`)

**`ViScript v0.14.0`** (phát hành 2026-12-19; tag `v0.14.0`, **không tag `1.0.0`**; SemVer `0.x`, hợp đồng [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)): bản **bổ sung** (không phá vỡ tương thích, không `vis migrate`) phát hành **bộ kiểu thời gian hạng nhất + múi giờ IANA/DST + TOML local date-time** (`ST-1393`, `VD-1010`/`VD-1011`), nâng `API-STD` lên **565/34** (`565 = 248 Result + 64 Option + 253 không kênh`), giữ `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency ngoài workspace mới. **Non-goal trong `v0.14.0`** ghi rõ ở §12 và [`docs/vi/nang-cap-0.13-len-0.14.md`](vi/nang-cap-0.13-len-0.14.md) (không phải toàn bộ Temporal, mili-giây, năm `0000..=9999`, parser TZif subset, bảng nhúng 33 múi giờ native-only, WASM không nhúng, `sleep_ms` vẫn đồng bộ; các hạng mục hardening/đồng thời/HTTP/plugin runtime của kế hoạch `0.14.0` rộng hơn chưa làm; soak 24h/fuzz 8h chưa chạy). `1.0.0` chỉ xét sau chu kỳ dùng thử/ổn định thực tế dài, quyết định mở được chốt và đủ soak 24h/fuzz 8h + 3-OS/WASI trên đúng commit phát hành.

**Lịch sử — `ViScript v0.13.0`** (phát hành 2026-12-19; tag `v0.13.0`, **không tag `1.0.0`**; SemVer `0.x`, hợp đồng [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)): bản feature-complete hướng `1.0.0`, phá vỡ tương thích có kiểm soát, không shim và **không có `vis migrate`**. Đã triển khai các phần đã ghi: `ref[T]`/`weak[T]` thật + `defer`, derives `Default`/`Ord`/`Hash`, stream adapter lười (20 phương thức), `vis lint` L001–L005, `vis test` JUnit + snapshot `.snap`, `vis check --format text|json|sarif`, `vis run --profile <tệp>`, REPL giữ trạng thái/`:load`/top-level `await`, LSP tách `goi_y` + auto-import, `std/text`/`std/compress`/`std/coll`/`std/testing`/`std/shell`, `time` RFC 3339 + IANA/DST, `std/net` UDP/DNS, `std/crypto` BLAKE3, `std/toml` offset date-time, cưỡng chế `cap[Env]`/`cap[Term]`, plugin ABI v3; giữ `API-STD = 502/34`, `API-CODES = 59`, `VBC1 VERSION = 2`, `vis.lock` v4, `Value` 32B, 0 `unsafe`. **Non-goal trong `v0.13.0`** được liệt kê ở bảng §12 (gồm `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`, TOML local date/time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; soak 24h/fuzz 8h chưa chạy). `1.0.0` chỉ xét sau chu kỳ dùng thử/ổn định thực tế dài, quyết định mở được chốt và đủ soak 24h/fuzz 8h + 3-OS/WASI trên đúng commit phát hành.

**Lịch sử `ViScript v0.12.0`** (phát hành 2026-12-19; SemVer `0.x`, hợp đồng [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)): kiểu `path` + `PathLike` cho stdlib và method sugar `std/path.*`; website render toàn bộ `docs/` động 5 ngữ kèm tìm kiếm tĩnh; mở rộng LSP (hover/completion/signatureHelp/definition/documentLink/foldingRange/semanticTokens range/codeAction/workspace symbol), REPL (`:doc` mở rộng, Tab) và CLI (`vis doc --std --methods`, `--search` AND, `vis explain --search --long`, lọc `vis test`/`vis bench` CI+AND); tối ưu hiệu năng có đo; vá TOCTOU fsio và reset VM fuel; không có thay đổi phá vỡ API/format và không có `vis migrate`.

**`ViScript v0.11.0`** (phát hành 2026-12-18; SemVer `0.x`, hợp đồng [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)): bản dọn tài liệu ưu tiên tiếng Việt (giữ bản dịch Anh/Nhật/Trung/Hàn), cấu trúc lại `docs/vi|en|ja|zh|ko` + `docs/archive`, tối ưu kiến trúc web và loại bỏ thành phần trùng lặp sau `v0.10.0`; giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`; sửa lỗi biên runtime/CLI/LSP/REPL, tăng cường an toàn gói/vis-up/release-assets (chữ ký registry thư mục, đường dẫn Windows, symlink cache/atomic, marker khoá nhúng, SemVer prerelease), siết HTTP header/target/date, đồng bộ tooling/installer; không có thay đổi phá vỡ API/format và không có `vis migrate`.

**Chi tiết các hạng mục đã phát hành trong `v0.13.0` (2026-12-19):** gồm `ref[T]`/`weak[T]` thật (`ST-1369`), `defer` (`ST-1370`), `std/text` + `std/compress` (`ST-1373`; `API-STD` 502/34 cùng `std/coll` + `std/testing` `ST-1376`, `std/shell` `ST-1380`, `time` RFC3339 + `toml` offset date-time `ST-1375`, `time.zone_offset`/`format_rfc3339_zone` IANA/DST `ST-1385`, `net` UDP/DNS `ST-1379`, `crypto.blake3*` `ST-1382`), `vis lint` (`ST-1371`; L001..L005, JSON/SARIF, allow/deny, fix an toàn L004, `[lint]` trong `vis.toml`), REPL giữ trạng thái qua `if`/`for`/biểu thức, `:load` nguyên tử, không tự chạy `fn main`, top-level `await` (`ST-1372`), tách `goi_y.rs` + LSP auto-import `use std/<module>` (`ST-1374`), `vis test` JUnit XML (`ST-1377`) + snapshot `.snap` (`ST-1383`), `vis check --format text|json|sarif` (`ST-1378`), adapter lười `stream[T]` (`ST-1386`, +12 phương thức), derives `Default`/`Ord`/`Hash` (`ST-1388`), `vis run --profile <tệp>` (`ST-1390`), plugin ABI v3 (`ST-1384`; `VIS_PLUGIN_ABI_V3 = 3`, vẫn nhận v1/v2), cưỡng chế `cap[Env]`/`cap[Term]` (`ST-1387`). `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B giữ nguyên. **Non-goal trong `v0.13.0`:** `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, `select {}`/`std/sync`, kiểu hạng nhất `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime` và TOML local date/time/local date-time, async I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`, ViShell job control, debugger DAP/coverage lcov; soak 24h/fuzz 8h chưa chạy trên bản này. Không tuyên bố `1.0.0`; không có `vis migrate`.

**Kế hoạch `v0.13.0` (lịch sử; `VD-1006`, thay thế phạm vi `VD-1001`, đã triển khai các phần đã ghi; các phần còn lại là non-goal trong `v0.13.0`):** bản **feature-complete theo nghĩa `1.0.0`** nhưng chỉ đánh tag **`v0.13.0`**, **phá vỡ tương thích có kiểm soát** (không shim, không `vis migrate`; được phép đổi `Value`/VBC1/plugin ABI/lock/API/ngữ nghĩa). Kế hoạch chi tiết 9 sóng `0.13-0..0.13-8` tại [`../agent/KE-HOACH-0.13.0.md`](../agent/KE-HOACH-0.13.0.md): ADR-035..ADR-041 trước khi code; `0.13-1` bộ nhớ/`ref[T]`/`weak[T]` thật + `defer`; `0.13-2` hệ kiểu/lỗi/công thái học (derive `Ord/Hash/Default`, named args, generic/HOF, dọn API trùng); `0.13-3` `Future[T]`/`Task[T]`/`Iterator[T]`/stream lỗi/`for await`/`select {}`/`std/sync`; `0.13-4` `instant`/`datetime`/`timezone`/DST, TOML date-time, `std/text` Unicode, `std/coll`, `std/compress`, crypto mở rộng; `0.13-5` async I/O, `std/net` UDP/DNS/TLS, HTTP server sản xuất, `std/testing`, `std/shell`/ViShell, cap[Env]/cap[Term]; `0.13-6` `vis lint`, formatter canonical, LSP full, REPL sửa lỗi, snapshot/property/coverage, debug/profiler, ABI v3; `0.13-7` hiệu năng/3-OS/WASI/soak 24h/fuzz 8h; `0.13-8` phát hành `v0.13.0` (không tag `1.0.0`; đã phát hành 2026-12-19). Lịch sử kế hoạch `v0.12.0` (`VD-950`): bốn sóng `0.12-0` an toàn/ổn định (TOCTOU fsio, flake/NIT), `0.12-1` kiểu `path`, `0.12-2` hiệu năng đo, `0.12-3` web toàn bộ docs + DX; chi tiết [`../agent/KE-HOACH-0.12.0.md`](../agent/KE-HOACH-0.12.0.md). `1.0.0` chỉ xét sau `0.13.0`, sau chu kỳ dùng thử/ổn định thực tế dài, quyết định mở được chốt và soak 24h/fuzz 8h + 3-OS/WASI trên đúng commit phát hành.

**Sóng bổ sung `0.12-5`** (`VD-952`, trước khi phát hành `0.12.0`): hoàn thiện trải nghiệm `path` và web/CLI —
`std/fs`/`std/path` (gồm `csv.stream`, `json.decode_lines_stream`) nhận `PathLike = str hoặc path`
(`ST-1297`/`ST-1302`, `API-STD` vẫn 461/29); method sugar trên giá trị `path` (`p.basename()`,
`p.normalize()`, `p.join(...)`, `ST-1300`); LSP completion/hover cho method `path` (`ST-1301`); tìm
kiếm tài liệu website 5 ngữ từ chỉ mục tĩnh `docs/` (`ST-1298`); tối ưu hiệu năng Pha 8 (`set_ops`,
`json_roundtrip`, băm chuỗi) + ảnh chụp `docs/BENCHMARKS.md` 0.12.0 (`ST-1299`, ghi trung thực giới
hạn đo và `str_transform` nghi layout drift). Chi tiết: [`../agent/KE-HOACH-0.12.0.md`](../agent/KE-HOACH-0.12.0.md).

**Sóng bổ sung `0.12-6`** (`VD-953`/`VD-954`, trước khi phát hành `0.12.0`): hoàn thiện `PathLike` cho `sqlite.open`/`open_with` (`ST-1306`) và `cwd` của `proc.run_with`/`run_with_out` (`ST-1309`), thêm LSP `textDocument/documentLink` cho module địa phương trong `use`/`from` (`ST-1307`), `vis doc --std --search <từ khoá>` lọc theo tên/chữ ký (`ST-1308`) và LSP `textDocument/semanticTokens/range` (`ST-1310`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, không thêm dependency.

**Sóng bổ sung `0.12-7`** (`VD-956`, trước khi phát hành `0.12.0`): REPL `:doc` tra thêm khai báo người dùng trong phiên (`ST-1312`), LSP `textDocument/signatureHelp` hỗ trợ phương thức `impl`/trait (`ST-1313`), LSP `textDocument/documentLink` nhận URL `http(s)` trong chú thích/chuỗi (`ST-1314`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, không thêm dependency.

**Sóng bổ sung `0.12-8`** (`VD-957`, trước khi phát hành `0.12.0`): REPL Tab hoàn thành đối số `:doc` cho tên std/builtin/method và khai báo/phương thức trong phiên, kể cả sau dấu chấm (`ST-1315`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, không thêm dependency.

**Sóng bổ sung `0.12-9`** (`VD-958`, trước khi phát hành `0.12.0`): `vis explain --search` (`ST-1316`) và `vis doc --std --search` (`ST-1317`) hỗ trợ nhiều từ khoá cách nhau bởi khoảng trắng theo AND; giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-10`** (`VD-959`, trước khi phát hành `0.12.0`): `vis explain --search` tìm thêm trong mô tả dài `--long` (`cause`/`fix`) của 5 ngôn ngữ (`ST-1318`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-11`** (`VD-960`, trước khi phát hành `0.12.0`): `cmd` của toàn bộ `proc.*` nhận `PathLike = str | path` (`ST-1319`), thêm LSP completion đường dẫn module trong `use`/`from` (`std/` từ `MODULES` và đường dẫn tương đối theo thư mục tệp, `ST-1320`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-12`** (`VD-961`, trước khi phát hành `0.12.0`): `vis doc --std --methods` xuất 85 phương thức lõi từ `builtin_method::METHODS` + `SHOW_UNIVERSAL` (md/json/html, `--search` AND, 5 ngữ) (`ST-1321`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-13`** (`VD-962`, trước khi phát hành `0.12.0`): `vis doc --std --methods --module <receiver>` lọc một nhóm receiver (`ST-1322`), LSP `workspace/symbol` lọc query không phân biệt hoa/thường và nhiều từ AND (`ST-1323`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-14`** (`VD-963`, trước khi phát hành `0.12.0`): LSP `textDocument/foldingRange` gộp cụm ≥2 dòng chú thích đứng riêng liên tiếp với `kind: "comment"` (`ST-1324`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-15`** (`VD-964`, trước khi phát hành `0.12.0`): LSP `textDocument/signatureHelp` hỗ trợ hàm `std/<module>` gọi qua module và phương thức lõi/sugar trên biến đã khai báo kiểu (`ST-1325`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-16`** (`VD-965`, trước khi phát hành `0.12.0`): LSP `textDocument/hover` hiển thị chữ ký + mô tả 5 ngôn ngữ cho hàm `std/<module>` gọi qua module (`str.trim`, `fs.read`) (`ST-1326`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-17`** (`VD-966`, trước khi phát hành `0.12.0`): REPL `:doc <receiver>.` liệt kê thành viên khớp (hàm `std/<receiver>.*`, phương thức lõi `METHODS` kể cả `*.`, trường bản ghi + phương thức `impl`/trait của phiên; khử trùng, sắp theo byte) (`ST-1327`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-18`** (`VD-967`, trước khi phát hành `0.12.0`): LSP `textDocument/definition` trên đường dẫn module địa phương trong `use`/`from` nhảy tới tệp module ở `0:0` (`ST-1328`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-20`** (`VD-969`, trước khi phát hành `0.12.0`): REPL `:doc Type.field` và `:doc Enum.Variant` tra trường bản ghi/biến thể enum trong phiên (`ST-1330`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-21`** (`VD-970`, trước khi phát hành `0.12.0`): REPL Tab sau `:doc` hoàn thành thêm trường bản ghi `Type.field` và biến thể enum `Enum.Variant` (`ST-1331`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-22`** (`VD-971`, trước khi phát hành `0.12.0`): `vis bench --filter` lọc không phân biệt hoa/thường, nhiều từ khoảng trắng là AND trên tên bench/đường dẫn (`ST-1332`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-23`** (`VD-972`, trước khi phát hành `0.12.0`): LSP `textDocument/hover` hiển thị mô tả tên module chuẩn trong `use std/<module>` hoặc receiver `.hàm` của `FUNCS` (5 ngôn ngữ, số hàm + gợi ý `vis doc --std --module`) (`ST-1333`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-24`** (`VD-973`, trước khi phát hành `0.12.0`): LSP `textDocument/hover` hiển thị chữ ký + nguồn module cho thành viên namespace đã `use` (`u.tinh`, mô tả 5 ngôn ngữ) (`ST-1334`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-25`** (`VD-974`, trước khi phát hành `0.12.0`): LSP `textDocument/signatureHelp` hỗ trợ hàm nhập từ module (`from ./util use cong` ⇒ `cong(`, `use ./util as u` ⇒ `u.cong(`), tách tiền tố nguồn khỏi `detail` (`ST-1335`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-26`** (`VD-975`, trước khi phát hành `0.12.0`): LSP `textDocument/foldingRange` thêm vùng gấp cho khối điều khiển nhiều dòng từ CST (`if`/`for`/`while`/`loop`/`scope`/`match`, gồm dạng biểu thức) (`ST-1336`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-27`** (`VD-976`, trước khi phát hành `0.12.0`): `vis test --filter` lọc không phân biệt hoa/thường, nhiều từ khoảng trắng là AND trên tên `test fn`/đường dẫn hiển thị (`ST-1337`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-28`** (`VD-977`, trước khi phát hành `0.12.0`): LSP completion gợi ý tên hàm sau `from std/<module> use ` (kể cả `pub`/`pub(pkg)`, nhiều mục sau dấu phẩy) từ `FUNCS` (`ST-1338`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-29`** (`VD-978`, trước khi phát hành `0.12.0`): LSP completion gợi ý item `pub`/`pub(pkg)` sau `from <module-địa-phương> use ` (đọc tệp `.vis`/`.vish` theo thư mục tài liệu; tách `nhap_goi_y`) (`ST-1339`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-30`** (`VD-979`, trước khi phát hành `0.12.0`): LSP `hover` và `signatureHelp` hỗ trợ builtin có chữ ký `panic` (`panic(str) -> never`, mô tả 5 ngôn ngữ cho hover) (`ST-1340`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-31`** (`VD-980`, trước khi phát hành `0.12.0`): LSP `textDocument/hover` hiển thị tên module địa phương trong `use`/`from` cùng tệp đích (5 ngôn ngữ) (`ST-1341`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-32`** (`VD-981`, trước khi phát hành `0.12.0`): LSP `workspace/symbol` trả cả ký hiệu lồng trong cây ký hiệu (trường/variant/phương thức trait) theo thứ tự nguồn, trần toàn cục 200 (`ST-1342`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-33`** (`VD-982`, trước khi phát hành `0.12.0`): LSP `textDocument/foldingRange` thêm nhánh `elif`/`else`/`match arm` nhiều dòng (`ST-1343`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-34`** (`VD-983`, trước khi phát hành `0.12.0`): LSP `textDocument/hover` cho item nhập từ module (`from ./util use cong`) tách tiền tố nguồn thành chữ ký sạch + mô tả nguồn 5 ngôn ngữ (`ST-1344`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-35`** (`VD-984`, trước khi phát hành `0.12.0`): LSP `textDocument/hover` cho namespace alias `use … as` hiển thị module nguồn theo 5 ngôn ngữ (`ST-1345`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-36`** (`VD-985`, trước khi phát hành `0.12.0`): LSP detail/hover/signatureHelp giữ đúng loại khai báo `cmd`/`async fn`/`test fn`/`bench fn` (`ST-1346`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-37`** (`VD-986`, trước khi phát hành `0.12.0`): `vis doc <path> --search <từ khoá>` lọc item tài liệu nguồn (không phân biệt hoa/thường; nhiều từ khoảng trắng AND trên path + chữ ký + chú thích `##`; thư mục bỏ tệp không có item khớp) (`ST-1347`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-38`** (`VD-987`, trước khi phát hành `0.12.0`): LSP `textDocument/completion` gợi ý biến thể enum sau `TenEnum.` (kind `20` EnumMember, `detail` dạng `Enum.Variant`, lọc theo tiền tố, giữ thứ tự khai; `ST-1348`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-39`** (`VD-988`, trước khi phát hành `0.12.0`): LSP hover/signatureHelp cho `extern cmd` hiển thị đủ `extern cmd tên(thamsố)` với `--tên`/`...rest: T` (`ST-1349`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-40`** (`VD-989`, trước khi phát hành `0.12.0`): REPL `:doc <Enum>.` liệt kê đủ biến thể enum trong phiên (rỗng hoặc kèm trường, cùng nhãn `Enum.Variant` và thứ tự byte) (`ST-1350`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-41`** (`VD-990`, trước khi phát hành `0.12.0`): REPL `:doc <extern cmd>` hiển thị đủ tham số `--tên` và `...rest: T` (bỏ lớp `list[T]` của variadic) (`ST-1351`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-42`** (`VD-991`, trước khi phát hành `0.12.0`): LSP hover/signatureHelp của hàm/cmd giữ `--tên` cho tham số có tên và `...rest: T` cho variadic (không in `list[T]` của HIR) (`ST-1352`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-43`** (`VD-992`, trước khi phát hành `0.12.0`): REPL `:doc std.` liệt kê mọi module chuẩn kèm số hàm dạng `std.<module>  std/<module> (N hàm)` (`ST-1353`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-44`** (`VD-993`, trước khi phát hành `0.12.0`): LSP completion gợi ý trường bản ghi trong literal `Ten { ...` (kind `5` Field, `detail` dạng `x: int`, lọc tiền tố, chỉ ở vị trí tên trường) (`ST-1354`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-45`** (`VD-994`, trước khi phát hành `0.12.0`): LSP hover trường bản ghi trong literal `Ten { x: ... }` xác định đúng chủ bản ghi (kể cả nhiều bản ghi trùng tên trường), hiện kiểu + `trường của <Ten>` (`ST-1355`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-46`** (`VD-995`, trước khi phát hành `0.12.0`): LSP `definition` trên nhãn trường trong literal `Ten { x: ... }` trỏ đúng khai báo trường của `Ten` dù bản ghi khác trùng tên trường (`ST-1356`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-47`** (`VD-996`, trước khi phát hành `0.12.0`): LSP `signatureHelp` cho hàm dựng biến thể enum có trường (`Mau.Cap(r: int, g: int, b: int)`, `activeParameter` theo trường; `ST-1357`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-48`** (`VD-997`, trước khi phát hành `0.12.0`): LSP hover biến thể enum có trường trong `Mau.Cap(...)` hiện chữ ký `Mau.Cap(r: int, g: int, b: int)` + `biến thể của Mau` 5 ngôn ngữ (`ST-1358`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-49`** (`VD-998`, trước khi phát hành `0.12.0`): LSP `definition` trên `Mau.Cap(...)` trỏ đúng biến thể `Cap` của enum `Mau` dù enum khác trùng tên biến thể (`ST-1359`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**Sóng bổ sung `0.12-50`** (`VD-999`, trước khi phát hành `0.12.0`): REPL `:doc std.<module>` / `:doc std.<module>.<fn>` là bí danh của `:doc <module>[.]` / `:doc <module>.<fn>` (`ST-1360`); giữ nguyên `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`.

**`ViScript v0.9.0`** (phát hành 2026-12-18; SemVer `0.x`, hợp đồng [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)): bản đóng băng bề mặt công khai tiền-`1.0`; giữ `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`; hoàn thiện kiến trúc nội bộ (`fsio`/`limits`/`vis-core::parse`/tách tệp), `MsgId::Catalog` 625 mẫu 5 ngữ Tier-1, tag `proc.spawn_with` + `/bin/kill` trực tiếp, `vis completion powershell`, error model 461 hàm + `vis doc --std --lang` 5 ngữ; không có thay đổi phá vỡ API/format và không có `vis migrate`.

**`ViScript v0.8.0`** (phát hành 2026-12-17; SemVer `0.x`, xem hợp đồng chi tiết tại [`docs/COMPATIBILITY.md`](COMPATIBILITY.md)) kế thừa nền tảng `v0.7.0` và bổ sung: kênh cập nhật `visup` ký Ed25519 fail-closed (có `--allow-unsigned` chỉ khi tường minh, `--allow-downgrade`, và cờ `--require-sign` ở quy trình phát hành asset), `proc.spawn_with`, bốn hàm bổ sung (`bytes.get`, `list.get_or`, `base64.encode_bytes`, `base64.decode_bytes`), HTTP/1.1 server keep-alive/chunked, store lock; đồng thời loại bỏ `path.is_abs` (dùng `path.is_absolute`). `API-STD = 461` hàm / 29 module; `API-CODES = 59`.

**`ViScript v0.7.0`** (2026-12-15) đã đóng băng API chuẩn tại `457/29`, bổ sung Module v2.1 (`/`, `pub(pkg)`, khoá cổng `entry`) và hệ sinh thái gói v2 0-legacy.

Toàn bộ nền tảng lõi có trong `v0.13.0`:

- **Module v2.1 & tầm nhìn**: đường dẫn `/` thống nhất (`std/fs`, `pkg/x`, `./x`, `../x`; dấu `.` cũ ⇒ `VS0201`); ba mức `private`/`pub(pkg)`/`pub` thay `pub(test)` (`VS0201`); `pub use`/`pub from` facade công khai; **khoá cổng `entry`** (Phương án A): `use pkg/<alias>/<đường-dẫn>` chỉ theo chuỗi `pub use ... as ...` từ `entry` (chống chu trình 16 bậc `VS0702`, trượt cổng `VS0301`); biên workspace `VS0701`; `[dev-dependencies]` mở trong `vis test`/`bench fn`.
- **Ngôn ngữ & Hệ kiểu**: `set[T]` (literal `set{...}`, 13 phương thức), `stream[T]` kéo lười (**8** phương
  thức lõi gồm `filter_map`), ràng buộc generic `[T: Trait + ...]` (`ST-810`), 23 phương thức lõi
  `Option`/`Result` (`ST-814..815`), sugar `bytes` (`ST-816`), pipe `|>` đa đối số + `_` (`ST-817`),
  `with` lồng đường dẫn (`ST-818`), format spec mở rộng (`ST-819`), nối dòng `.method()`/`?.method()`
  (`ST-820`), `in`/`not in` (`ST-821`), cắt lát `xs[a..b]` (`ST-822`), `Config()` mặc định + unit
  variant theo `expect` (`ST-823`), `dyn Trait` / `list[dyn Trait]` (dispatch tra tên kiểu + method,
  0 `unsafe`), `Error.span: Span?` (`e.span?.to_str()`), `int(x)`/`float(x)`, pattern enum tiền tố
  `Shape.Circle(r)`, `cmd` tự sinh `--help`/`-h`, `NamePolicy::Strict` mặc định.
- **Đồng thời & Bộ nhớ**: `chan[T](0)` rendezvous + wait-set drain, bộ lập lịch M:N `StealPool`
  (`VIS_WORKERS`), `SendValue`/`SharedChan`, `Rc + CycleTracker` thu hồi chu trình cục bộ (0 `unsafe`),
  `size_of::<Value>() == 32`, `VBC1 VERSION = 2` (55 thẻ).
- **An ninh, gói và công cụ**: `--strict-caps` bật mặc định (`--no-strict-caps` tắt tường minh, `--audit-caps` ghi nhật ký), Landlock Linux `[ABI::V5, ABI::V3]`, `vis.toml` + MVS Multi-Major + `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`, không `files[]`) + 4 nguồn `path`/`url`/`github:`/Sparse Index `vispkg-sparse2` + `$VIS_HOME` Atomic Store (`~/.vis`) + auto-sync + `vis add`/`remove`/`sync`/`update` + `vis bundle` v2 + Ed25519/SumDB fail-closed (`VS0708`). Thư viện chuẩn `API-STD = 502`/34 module tại `v0.13.0` (lịch sử `v0.12.0` 461/29; `v0.7.0` đóng băng 457/29) gồm `time`, `crypto` (CSPRNG Unix/Windows; BLAKE3), `http` (client/server), `proc`, `hash`, `math`, `base64`, `env`, `io`, `bytes`, `bit`, `term`, `sqlite`, `json`, `csv`, `fs`, `path`, `str`, `list`, `map`, `rand`, `url`, `toml`, `args`, `log`, `ini`, `semver`, `regex`, `text`, `compress`, `coll`, `testing`, `shell`. Mã chẩn đoán `API-CODES = 59`; `VIS_PLUGIN_ABI_V3 = 3` (tương thích `V1 = 1`/`V2 = 2`); `vis fmt --normalize-space`/`--normalize-use`; `vis doc` thư mục/`--public-only`/`--std`; REPL v2; chẩn đoán đa ngữ `MsgId` (`--lang`); LSP + VS Code extension `.vsix`; `visup` v2 (`$VIS_HOME`, kênh `visup-channel2`, cập nhật ký Ed25519 fail-closed).

Các hạng mục chưa làm ở bảng §12 sẽ được đánh giá và bổ sung dần qua các mốc `0.x` kèm ghi chú rõ
trong `CHANGELOG.md`.

---

## Phụ lục A — Bảng ưu tiên và tương thích cú pháp

Bảng ưu tiên ở §4.6 là bản chuẩn. Các ghi chú tương thích:

- `else` của `if` biểu thức là **bắt buộc**; `else` của `if` câu lệnh là tuỳ chọn.
- `elif` lặp được; `else` chỉ một.
- `match` dạng biểu thức dùng cùng cú pháp thân; trong ngoặc, ranh giới nhánh theo dòng vật lý
  và cột (VD-266).
- `|>` nối dòng ở độ sâu 0; dòng bắt đầu `|>` không sinh NEWLINE.
- `?`/`??` trong kiểu là hậu tố lặp; `T???` = 3 lớp.
- `?` trong biểu thức là postfix try; `?.` là optional field/method; `??` là coalesce.
- `..`/`..=` không kết hợp; `**` kết hợp phải; so sánh không kết hợp.
- `with` bám chặt hơn `|>`; `u with age: 21 |> f` = `(u with age: 21) |> f`.

## Phụ lục B — Ví dụ tổng hợp

```vis
# Chương trình: đếm tần suất từ, in ra màn hình.
use std/str
use std/map

fn main():
    let cau = "viết một lần, chạy nhiều nơi"
    let tu = cau.split(" ")
    let dem = map.keys({})
    print("có {tu.len()} từ")
```

```vis
type User derives Eq, Show, Json:
    name: str
    age: int?
    email: str? = None

enum Shape:
    Circle(r: float)
    Rect(w: float, h: float)
    Empty

fn area(s: Shape) -> float:
    match s:
        Circle(r): 3.14 * r * r
        Rect(w, h): w * h
        Empty: 0.0

let u: User = User(name: "An", age: None, email: None)
print(u)
print(area(Circle(2.0)))
```

```vis
fn first[T](xs: list[T]) -> T?:
    if xs.is_empty(): None else: Some(xs[0])

fn main():
    let a = first([10, 20]) ?? 0
    let b = first([])
    if let Some(v) = b:
        print(v)
    else:
        print("rỗng")
    print(a)
```

```vis
trait Chào:
    fn chao(self) -> str

type Người derives Show:
    ten: str
    tuoi: int

impl Chào for Người:
    fn chao(self) -> str:
        "Xin chào {self.ten}"

fn main():
    let n: Người = Người(ten: "An", tuoi: 20)
    print(n.chao())
```

```vis
async fn cong(a: int, b: int) -> int:
    a + b

async fn gui(c: Chan[int], n: int) -> ():
    let _ = c.send(n)

fn main():
    let t = cong(1, 2)
    print(await t)
    let c = chan[int](1)
    let w = spawn gui(c, 7)
    let _ = await w
    match c.recv():
        Some(v): print(v)
        None: print("hết")
```

```vis
fn main(data: cap[Dir] @ p"./data", out: cap[Dir] @ p"./out" (write)) -> Result[(), Error]:
    Ok(())
```

```vis
cmd mot_dong(p: str) -> list[str]:
    cmd { echo p | lines | take 1 }

fn main():
    print(mot_dong("xin chào"))
```

## Phụ lục C — Bảng đối chiếu nhanh

| Tính năng | Cú pháp | Test tiêu biểu |
|---|---|---|
| `let`/`var` | `let x = 1`, `var y = 2` | `test/sem/pham-vi` |
| Hàm/closure | `fn f(...)`, `x => x + 1` | `test/sem/ham`, `test/sem/so-hoc` |
| Optional | `T?`, `T??`, `??`, `?.`, `?` | `test/sem/optional`, `test/sem/result` |
| Record/enum | `type U: …`, `enum E: …` | `test/sem/enum`, `test/sem/long-du-lieu` |
| Match/pattern | `match`, `\|`, `..`, `[a, ..r]` | `test/sem/match-nang-cao` |
| Generic/trait | `fn f[T]`, `impl T for X`, `dyn Trait` | `test/sem/generic`, `test/sem/trait` |
| Tập hợp & luồng | `set{…}`, `set[T]`, `stream[T]` | `crates/vis-cli/tests/lang_it/` |
| Async/kênh | `async fn`, `spawn`, `await`, `chan[T](0)` | `test/sem/async`, `test/sem/kenh` |
| Quyền | `cap[Dir]`, `@`, `(write)`, `--strict-caps` | `test/sem/cap` |
| Chế độ lệnh | pipeline, `cmd { … }` | `test/sem/vish`, `test/cmd` |
| Gói/module | `use ./x`, `use pkg/x`, `vis.toml`, `vis pkg` | `test/modules`, `test/pkg` |
| Plugin | ABI V3/V2/V1, WASI | `crates/vis-plugin-abi`, `test/plugin-wasi` |
| Time zone/DST | `time.zone_offset(ms, tz)`, `time.format_rfc3339_zone(ms, tz)` | `crates/vis-core/src/tzif/tests.rs`, `crates/vis-cli/tests/cli_it/stdlib_v13.rs` |
| Stream adapter | `stream[T]` 22 phương thức, `fold`/`zip`/`flat_map`/`try_collect`/`try_for_each`… | `crates/vis-cli/tests/stdlib_it/stream_adapters.rs` |
| Derives | `derives Default, Ord, Hash`, `T.default()`, `x.cmp(y)`, `x.hash()` | `crates/vis-cli/tests/lang_it/st1388_derive.rs` |
| Profile | `vis run --profile <tệp>` (JSON một dòng) | `crates/vis-cli/tests/cli_it/vis_run_profile.rs` |
| Host/nền | fs/net/proc, Landlock/FsGuard | `test/host`, `crates/vis-host-linux`, `vis-host-wasm` |

---

*Hết `docs/SPEC.md` — đồng bộ `ViScript v0.13.0` (phát hành 2026-12-19; chỉ tag `v0.13.0`, không tag `1.0.0`; `API-STD = 502/34`, `API-CODES = 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3`, `vis.lock` v4, `Value` 32B; kế thừa lịch sử `v0.12.0`/`v0.11.0`/`v0.9.0`/`v0.8.0`/`v0.7.0`) với `ref`/`weak` thật, `defer`, `std/text`/`std/compress`/`std/coll`/`std/testing`/`std/shell`, IANA/DST `std/time`, stream adapter lười, derives `Default`/`Ord`/`Hash`, `vis lint`, JUnit/snapshot/SARIF, `vis run --profile`, plugin ABI v3 và cưỡng chế `cap[Env]`/`cap[Term]`; các non-goal được liệt kê tại §12.*
