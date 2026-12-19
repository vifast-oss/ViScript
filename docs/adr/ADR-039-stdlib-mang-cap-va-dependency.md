<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ADR-039 — Thư viện chuẩn, mạng, capability, DoS và dependency

- **Trạng thái**: `ACCEPTED` (2026-12-19, `v0.13.0`, `VD-1006`/`VD-1007`).

## Quyết định

1. **Module mới**: `std/text` (Unicode grapheme/casefold/NFC/NFKC/word), `std/coll` (deque/heap/ordered map-set/bitset), `std/sync`, `std/testing`, `std/shell`, `std/compress` (gzip/zlib/zip giới hạn), `std/encoding`, `std/url` đủ HTTP/SSRF; giữ module chuyên biệt hiện có, không tách `std/fmt` trùng.
2. **I/O & mạng**: thêm `Read`/`Write`/`BufRead`/`Seek` sync/async; async I/O cho `fs`/`proc`/`io`/`sqlite` qua bounded blocking pool + SQLite pool; `std/net` UDP/DNS/TLS (client/TLS server theo phạm vi); `std/http` server async/đa kết nối/graceful/TLS, SSE/streaming, redirect policy, proxy env, timeout tách connect/read/total, multipart; HTTP/2 server chỉ nếu `h2` sạch.
3. **Capability & DoS**: cưỡng chế sâu `cap[Dir|File|Net|Proc|Env|Term]`; DNS pinning/SSRF cho `cap[Net]`; allowlist/secret env cho `cap[Proc]`; Windows handle/reparse-point guard & quoting; trần zip-bomb/ReDoS/JSON-TOML depth/body-header/plugin fuel-bộ nhớ.
4. **Shell an toàn**: `std/shell`/ViShell truyền `argv` riêng, không nội suy chuỗi `$x` vào dòng lệnh; escaping POSIX và `CreateProcess` Windows.
5. **Dependency & `0 unsafe`**: 0 `unsafe` trong crate ViScript (workspace); dependency ngoài phải qua ADR/audit (ưu tiên crate workspace hiện có: `sha2`, `unicode-normalization`, `rustls`, `ring`, `flate2`, `rusqlite`, `rustix`, `mio`, `h2`+`tokio`, `webpki-roots`). `h2` kéo `tokio/http/bytes` qua feature `http2`; `flate2` không có container ZIP (codec ZIP riêng hoặc crate qua ADR); `blake3` chưa có trong workspace (cần ADR nếu thêm, tắt SIMD/unsafe hay chấp nhận dependency có unsafe nội bộ). Không tự viết lại tokio/hyper.

## Hệ quả & kiểm chứng

- Kiểm kê 29 module/461 hàm trước khi thêm; API-STD/reference/docs 5 ngữ tái sinh; test negative security (zip-bomb/ReDoS/depth/DNS-pinning/Windows reparse/quoting/shell injection/plugin fuel); 3-OS/WASI; benchmark.
- Phần fallback (HTTP/2 server, full UCA/CLDR, full interactive job control, `Decimal`) ghi non-goal rõ nếu không đạt.

## Cập nhật `ST-1429` (0.15-3C, 2026-12-20; theo `VD-1014`, `VD-1026`)

- BLAKE3 thêm `keyed_hash` thuần Rust (0 dependency, 0 `unsafe`): `crypto.blake3_keyed(key: str, msg: str)`
  và `crypto.blake3_keyed_bytes(key: str, list[int]) -> Result[str, Error]`; khóa phải đúng 32 byte
  (sai độ dài/byte sai ⇒ `Err` kind `crypto`), vector chính thức `test_vectors.json` (rỗng/1/64/1024/
  1025/2048/4096/102400 byte); vẫn chưa derive-key/XOF/SIMD.
