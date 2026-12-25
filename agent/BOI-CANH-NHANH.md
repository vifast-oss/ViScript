<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BỐI CẢNH NHANH — ViScript (một tệp cho Agent 0 chat-only)

> **Dùng thế nào:** dán toàn bộ tệp này vào cuộc trò chuyện mới của agent phân tích chỉ trò chuyện (không đọc repo). Nó tự chứa: bối cảnh, trạng thái, bất biến, quyết định đã chốt và bằng chứng. Đường dẫn chỉ để truy nguyên, không bắt buộc mở.
> **Cập nhật:** 2026-12-25 (~10:00 JST) (`VD-945..VD-1057`) · **Người gửi:** Agent 2/Builder · **Trạng thái:** bản công khai hiện hành là **`v0.16.0`** (2026-12-25, `VD-1056`/`VD-1057`; tag annotated `751e366f…` → `e9cd19a34`; Release Latest 14 asset ký Ed25519; web `build-20261225095419`; không tag `1.0.0`, không retag tag cũ). Theo **`VD-1056`**: chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28**; bản tiếp theo dự kiến **`v0.17.0`** (`http.request_bytes` — chưa chốt VD). Theo **`VD-1054`**: **không dùng phiên bản `1.0.0`**.
> **Cảnh báo:** chỉ quyết định đã ghi trong `agent/DECISIONS.md` mới có hiệu lực; đề xuất mới phải qua phiếu Agent 0 (hoặc ghi `VD` của phiên chính theo uỷ quyền hiện hành).

## 0. Đọc nhanh 3 phút

- **ViScript** là ngôn ngữ lập trình kiểu tĩnh viết bằng Rust, cú pháp gọn, đơn vị đo trong kiểu, chẩn đoán 5 ngữ (`vi/en/ja/zh/ko`), runtime VM + interpreter, playground WebAssembly và website máy chủ viết bằng ViScript. Workspace 24 crate / 5 tầng DAG; 0 `unsafe`.
- **Bản công khai hiện hành `v0.16.0`** (2026-12-25, additive, không `vis migrate`):
  - `http.parse_multipart(content_type, body) -> Result[list[map[str,str]], Error]` (`ADR-046`): multipart/form-data văn bản UTF-8, boundary RFC 2046, mỗi phần `{name, filename, content_type, body}`, chống zip/param/header cap; hỗ trợ `filename*` RFC 5987 UTF-8 + obs-fold; từ chối CTL trong header, thân vẫn UTF-8 tự do; phần nhị phân vẫn non-goal.
  - `http.get_bytes(url)`/`http.get_bytes_timeout(url, ms) -> Result[bytes, Error]` (`ADR-047`): GET nhị phân giữ nguyên byte, redirect ≤5, cookie jar, gzip, trần 8 MiB, chỉ 2xx `Ok`; lỗi `Err(Error)` `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`; chạy blocking lẫn **frame async** qua reactor (`ThanBytes`, cap fail-closed, không fallback blocking); sync ≡ async thông điệp lỗi.
  - Hiệu năng: `json.get_path*` mượn node con (`jsonbench` VM 12→11 ms ~−8%); `toml.decode` tiêu thụ `Node` + `TenJson` (interp `tombbench` 18→17 ms); `stream.fold` VM `Host::call_2` + `TinyLambda` 2 tham số (`streambench` VM 88→63 ms ~−28%); `toml.encode` ghi trực tiếp (encode-only VM 51→38 ms ~−25%, interp 89→76 ms ~−15%).
  - Sửa lỗi/công cụ/ổn định: `std/ini` `parse` từ chối NUL kèm dòng + `encode` quote đôi giá trị mở đầu `'` (do fuzz phát hiện); `vis lint --fix` xoá `L003 unused-import` đơn dòng an toàn; `vis-state-check` khoá máy hằng đóng băng `VBC1 MAGIC=VBC1`/`VERSION=2`, `VIS_PLUGIN_ABI_V3=3`, `LOCK_PHIEN_BAN=4`; fuzz tất định decoder/runtime/TZif/HTTP/misc + 0-LLM fuzz dài; ổn định test `cache_fastpath`/`repl_term`/`http_signal`/`http_server`/`http_bytes` Windows/plugin stress/pkg tmp.
  - Tài liệu 5 ngữ + upgrade guide `docs/vi/nang-cap-0.15-len-0.16.md`; static web/reference 5 ngữ `597/35`.
- **Bất biến `main`**: `API-STD = 599` hàm / 35 module (`264 Result + 64 Option + 271 không kênh`; `v0.16.0`: 597/35; `v0.15.0`: 594/35), `API-CODES = 59`, catalog `MsgId` **631** mẫu 5 ngữ, `VBC1 MAGIC=VBC1` + `VERSION = 2`, `VIS_PLUGIN_ABI_V3 = 3` (nhận V1/V2/V3), `vis.lock` v4 (`LOCK_PHIEN_BAN = 4`), `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài workspace mới ngoài ngoại lệ lịch sử (`regex-lite`; `signal-hook-registry` bắc cầu bởi `tokio/signal` theo `ADR-043`/`VD-1032`), `R8 = 37/40`, max `src/` 975 dòng (`crates/vis-cli/src/repl.rs`), 0 tệp >1.000 dòng, không `vis migrate`.
- **Cuốn sổ**: `agent/QUEUE.md` **1879** hàng (cuối `ST-1481`), `agent/DECISIONS.md` tới `VD-1057` (`DECISIONS-INDEX` 1046 mục), báo cáo mới nhất `reports/R206-viscript.md` (v0.16.0), nhật ký `JOURNAL/2026-12-25-v0.16.0-release.md`, kế hoạch chuỗi phát hành `KE-HOACH-PHAT-HANH-0.16.0-0.17.0.md`.

## 1. Bằng chứng đã đo (0-LLM, log ngoài repo `/home/ps/vislogs/release-v0.16.0/`)

- **Pre-Freeze trên đúng commit phát hành `e9cd19a34`**:
  - Linux local: `./vis-dev gate --fast` PASS (`gate-tag.log` `badef8fa…`); clippy workspace `-D warnings` PASS (`clippy-tag.log` `f7119b3d…`); `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (`chay=94611`, seed `3523158054`, 89,7 s; `visdiff-100k.log` `ce64f7f4…`); `cargo test --workspace --no-fail-fast` PASS (`workspace-test.log` `99025928…`); `bin/vis-targets --wasm` PASS (sem 390/390, suite 30/30, conformance 404×2; `targets-wasm.log` `d9a13080…`).
  - macOS `mps`: `bin/vis-gate-macos --full` PASS 570,5 s (`gate-macos-full.log` `9ad3c481…`, WASI suite 30/30); Windows `psvn`: `bin/vis-gate-windows --full` PASS (`gate-windows-full.log` `a381cab0…`, core 49/49, sqlite 48+1 EXPECTED_RED).
  - `bin/vis-web-build --apply` PASS (`web-build-tag.log` `0f593561…`): wasm sha256 `14914a8c63bfd6006c631189a708a20038fe75733977189f4f58966c4bfd47ec`, gzip-9 `1.376.625 B` (≤1,80 MiB), search-index `2.719.369 B` (169 tài liệu, 5 ngữ); soak 10/10 OK 1001 s (`soak-10.log` `e02e3aac…`).
  - Fuzz dài 0-LLM trên mã 0.16 (`2fee2f7de`, khác tag chủ yếu version/docs/cache): parser 8h×3+4h, lex 2–8h, decoder JSON/TOML/INI 2–8h (~3,34 tỷ ca), runtime compress/shell/multipart 2–8h (~1,14 tỷ ca), TZif+POSIX footer 2h (2,456 tỷ ca), HTTP parser 2h×2 (~546M ca), misc 2h×2 (~542M ca), VBC1 2M + VM đột biến 10 phút — tất cả **0 vi phạm**. **Chưa chạy soak 24h**, chưa fuzz HTTP/2 server/TLS.
- **Phát hành `v0.16.0`**: tag annotated object `751e366f7d2f991fb2cbbfcae5684b29938fe2ec` trỏ `e9cd19a34`; 14 asset ký Ed25519 (`release-assets.log` `953b360b…`, `SHA256SUMS` `29c0b78c…`, `channel-stable.json` `ea64bae9…`, `.sig` `b422e8c7…`; archive Linux `3f66c18e…`, macOS arm64 `82ed0204…`, macOS x64 `0d87bf3e…`, Windows `85d1886d…`, VSIX `5f82de6a…`); GitHub Release `Latest` https://github.com/vifast-oss/ViScript/releases/tag/v0.16.0 14 asset (`gh-release-view.json` `7f3ee997…`, `latest-release.json` `f610977f…`); tải lại verify 13/13 + khớp local (`dl-verify.log` `26b14043…`, `dl-diff.log` rỗng); E2E live PASS (`visup 0.16.0 (+net-sig) (+embedded-key 6b8cd006…)`, `vis 0.16.0`, `visup verify 0.16.0` ok 3 tệp, `release e2e ok`; `live-release-e2e.log` `375ff2ab…`).
- **Web deploy**: `VIS_BIN=/home/ps/ViScript/target/release/vis web/server/deploy/vis-web-deploy.sh --apply` PASS (`web-deploy.log` `62b22c56…`), `build-20261225095419` healthy; live check (`web-live-check-0160.log` `2de1a748…`): 5 ngữ home 200/22 chỗ `0.16.0`/0 chỗ `0.15.0`, reference 5 ngữ `ViScript 0.16.0`/597/`std/time`, `/healthz {"ok":true}`, wasm `14914a8c…` khớp local, search-index `2.719.369 B` sha `7d613aa6…` khớp local, docs/guide 5 ngữ 200, redirect `/en/` + `/ko/`.

## 2. Quyết định mới (`VD-1042..VD-1057`)

- `VD-1043`/`ADR-046`: `http.parse_multipart` (+ `1461` `filename*`/obs-fold, `1468` chặn CTL header). `VD-1045`/`1046`/`1049`/`ADR-047`: `http.get_bytes*` + async reactor `ThanBytes` + đồng bộ thông điệp lỗi. `VD-1044`: `stream.fold` VM `call_2`. `VD-1047`: `json.get_path*` mượn node. `VD-1050`: `toml.decode` tiêu thụ `Node`. `VD-1055`: `toml.encode` ghi trực tiếp. `VD-1048`: lint `L003`. `VD-1051`: fuzz decoder + sửa 2 lỗi INI. `VD-1052`: `filename*` + obs-fold. `VD-1053`: `vis-state-check` khoá hằng đóng băng.
- `VD-1054`: **không dùng `1.0.0`**; nếu cần chu kỳ mới dùng `0.17.0`. `VD-1056`: chuỗi phát hành `0.x` tăng dần tới **10:00 JST thứ Hai 2026-12-28**. `VD-1057`: hoàn tất phát hành `v0.16.0`.
- Chưa có `VD` cho phạm vi `v0.17.0` (đề xuất `http.request_bytes`/`http.request_bytes_timeout` — cần ghi `VD` + `ADR-048`).

## 3. Non-goal/giới hạn còn lại (trung thực)

- Ngôn ngữ: `Future[T]` lười/`Task[T]` redesign, `Iterator[T]`/`Iterable`/`for await`, `Decimal`, attribute `@cfg`/`@json`, labeled break/continue/`break value`, named/default args std, coherence/orphan/object-safety, plugin bytes streaming, debugger DAP/coverage, ViShell job control, TLS/HTTP2 server, bounded blocking pool.
- HTTP: `http.parse_multipart` chưa nhận phần nhị phân (chỉ `str` UTF-8); `http.get_bytes*` chỉ GET, chưa trả `status`/`headers` kèm bytes.
- Chưa chạy soak 24h; chưa fuzz HTTP/2 server/TLS; flake hiếm `vis-up store::tests::st1113…` SIGKILL trên macOS (cô lập PASS 3/3, full PASS; chưa có bản sửa gốc).

## 4. Việc tiếp theo

1. Phát triển hướng `v0.17.0` trên nhánh `plan/phat-hanh-0.17.0` (dự kiến `http.request_bytes`/`request_bytes_timeout` → `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}`, sync + async reactor H1/H2, `API-STD = 599/35`, docs 5 ngữ/reference, test E2E/parity/cap).
2. Chạy Pre-Freeze đầy đủ trên đúng commit phát hành `v0.17.0` (3-OS full, gate/clippy/vis-diff/workspace/targets-wasm, web-build, soak 10 vòng, fuzz ngắn; cân nhắc thêm bằng chứng soak/fuzz dài nếu thời gian), tag/push, build 4 host + VSIX, ký 14 asset, GitHub Release, E2E live, deploy web + live check, cập nhật sổ/journal/báo cáo.
3. Nếu còn thời gian trước mốc dừng, lặp lại chu kỳ `v0.18.0`... với lát nhỏ an toàn; tuyệt đối không tag `1.0.0`, không retag tag đã phát hành, không tuyên bố khống.
