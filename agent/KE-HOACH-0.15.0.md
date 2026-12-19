<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# KẾ HOẠCH `v0.15.0` — HARDENING & PRODUCTION READINESS (HƯỚNG `1.0.0`)

> **Trạng thái**: **ĐANG TRIỂN KHAI** (2026-12-19, `VD-1013`/`VD-1014`): chủ dự án giao Agent 0/Agent 2 quyền quyết định và triển khai cải tiến hiệu năng/ổn định/công thái học/bảo mật, cho phép refactor không cần tương thích cũ. Đã xong baseline 0.15-0c (`ST-1397`) và lát đầu `ST-1398` (`vis run --profile` worker/async). Các hạng mục còn lại triển khai dần tới mốc dừng **10:00 JST thứ Hai 2026-12-21**, phần chưa kịp ghi non-goal trung thực.
> **Nguyên tắc**: additive-first; mọi thay đổi phá vỡ/ngữ nghĩa/API/`VBC1`/plugin ABI phải có `VD` + ADR trước khi chạm mã; giữ `size_of::<Value>() == 32`, 0 `unsafe`, 0 dependency Cargo ngoài mới chưa ADR; parity interp↔VM↔WASI; tài liệu 5 ngữ (`vi/en/ja/zh/ko`); số liệu phải đo thật, không tuyên bố khống.
> **Mốc thời gian**: phiên làm việc hiện tại chạy tới mốc dừng **10:00 JST thứ Hai 2026-12-21**; các sóng dưới đây là lộ trình nhiều phiên, phần nào chưa kịp phải ghi `non-goal`/trạng thái trung thực.

---

## 1. Định vị & mục tiêu nghiệm thu `v0.15.0`

`v0.14.0` đã bổ sung bộ kiểu thời gian hạng nhất, nhưng nút thắt còn lại để vận hành thực tế là độ đúng mép runtime, đồng thời/mạng an toàn, HTTP sản xuất, cưỡng chế plugin runtime và độ bền đa nền. `v0.15.0` đặt trọng tâm **“chạy trơn tru thực tế”** thay vì thêm nhiều bề mặt mới.

| Nhóm | Tiêu chí nghiệm thu đề xuất |
|---|---|
| Bộ nhớ & runtime | Iterative `Drop` cho đồ thị `Value` đệ quy (test 50k lồng trên thread stack 1 MiB trên Linux); `defer` chạy LIFO cả trap/panic/pending theo ADR; chu kỳ `ref`/`weak` có chính sách/kiểm chứng rõ |
| Stream/I/O seam | `stream.zip` không kéo thừa; `try_*`/`stream[Result[T,E]]` short-circuit `Err`; seam sync `Read`/`Write`/`BufRead` ghép `fs`/`compress`/`net`/`http` body |
| Lỗi máy đọc được | `Error` có `kind`/`code`/`context`/`source` ổn định (giữ tương thích tối đa bản ghi `Error{message, source, span}`); audit các hàm `Result` |
| Đồng thời | `select { ... }` nhiều kênh/timer/timeout/`else`/guard (fairness, kênh đóng, arm thua không mất message, WASI đơn luồng, deadlock `VS0505`); `std/sync` MVP (`Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`/`AtomicInt`/`AtomicBool` closure-scoped, non-poisoning); bounded blocking pool; signal hook `SIGINT`/`SIGTERM`; `vis run --profile` đếm đủ worker + async `main` |
| Mạng/HTTP | HTTP server async đa kết nối, timeout tách header/body/read/write/idle, giới hạn header/body (413), keep-alive, graceful shutdown, SSE/streaming MVP; TLS client hợp nhất + chống SSRF/DNS pinning (bao gồm IPv4-mapped IPv6); multipart MVP; `cap[Net]` fail-closed toàn bộ UDP/DNS/TLS/HTTP |
| Plugin ABI v3 | Cưỡng chế **runtime** `fuel` + `memory_max` fail-closed nếu engine không enforce được; giữ `timeout_ms`; test plugin ác ý (vòng vô hạn/xin RAM/treo) 3-OS, 0 rò fd/RAM |
| DX/LSP/REPL | REPL hết span `0:0`, history/multiline, `:type`/`:doc` cho kiểu mới; LSP inlay hints/rename xuyên file MVP/quickfix; `vis bench --compare <baseline>`; `vis fmt` wrap idempotent; `vis test` fixture setup/teardown MVP |
| Wasm/web | Tách catalog/feature-gate dữ liệu tĩnh để lấy lại dung lượng; đặt cổng cảnh báo 1,80 MiB và fail 1,90 MiB gzip-9 (0.14.0 đang `2.055.526 B`, trần cứng 2 MiB); `vis-web-build --apply` + browser QA |
| Đa nền & bằng chứng | `cargo test --workspace` ổn định, clippy `-D warnings`, `vis-targets`/`--wasm` (Linux và Windows), 3-OS native full `ps`/`mps`/`psvn`, `vis-diff 100k lech=0`; soak 10 vòng mỗi bản; ghi rõ nếu chưa chạy soak 24h/fuzz 8h (đặt mục tiêu dài trước `1.0.0`) |
| Phát hành | Bump `0.15.0`, tài liệu 5 ngữ + upgrade guide `0.14→0.15`, `API-STD`/reference 5 ngữ đồng bộ, tag annotated `v0.15.0` (không `1.0.0`, không retag cũ), Release `Latest` 14 asset ký Ed25519, E2E live, deploy web + live check |

---

## 2. Sóng công việc & phân bổ (tối đa 8 subagent nếu dùng)

Nguyên tắc chống xung đột giữ như 0.13/0.14: các **file nóng** (`vis_hir::stdlib::FUNCS`, bảng opcode `VBC1`, catalog `MsgId` 5 ngữ, aggregator test cấp 1, `agent/API-STD.txt`, `agent/STATE.md`/`ACTIVE.md`) chỉ do phiên chính cập nhật theo lô; subagent chạm crate/domain tách biệt trên worktree sạch, merge `--ff-only` tuần tự.

### 0.15-0 — Kiểm kê & Freeze 1 (ADR-042+)
| Việc | Nội dung | Tiêu chí xong |
|---|---|---|
| 0.15-0a | Kiểm kê đọc-only: mô hình `Error` hiện tại + 248 hàm `Result`; `cap[Net]` ở UDP/DNS/TLS/HTTP; plugin runtime/webassembly engine thực tế; chu kỳ `ref/weak`/`CycleTracker`; `stream` seam; phân bổ dung lượng `.wasm` theo crate/section | **Đã có bản kiểm kê** [`JOURNAL/2026-12-19-kiem-ke-015.md`](JOURNAL/2026-12-19-kiem-ke-015.md) (0.15-0a); các đề xuất ADR ở §8 cùng journal chờ chốt |
| 0.15-0b | Chốt ADR cho: `Error.kind/code/context`, `select`, `std/sync`, blocking pool/signal, plugin fuel/memory runtime, wasm catalog split, `defer` trap/pending + cycle `ref`; đặt cổng cảnh báo wasm 1,80 MiB/fail 1,90 MiB | `VD` + ADR `ACCEPTED`; `AGENTS`/sổ đồng bộ |
| 0.15-0c | Hạ tầng chống flake: helper retry `ETXTBSY` dùng chung; test drop sâu trên thread `stack_size(1 MiB)` ngay Linux; helper cổng ephemeral; dọn cache test `vs3-w2-bin-cache-*`/`vs3-w2-h2-*`; `cargo test --workspace` song song 10/10 vòng | **Baseline 10/10 vòng rc=0** trên `ead387e33` (`/home/ps/vislogs/prep-015-workspace-10x-lan2.log` sha256 `9922acf8…`; `TMPDIR` ngoài tmpfs — lần đầu đỏ giả do `/tmp` đầy cache); còn helper dùng chung/cleanup/drop test cho `0.15` |

### 0.15-1 — Runtime correctness & bộ nhớ
| Việc | Nội dung | Tiêu chí xong |
|---|---|---|
| A. Bộ nhớ & cleanup | Iterative `Drop` cho đồ thị `Value` đệ quy (`list`/`map`/`record`/`enum`/`ref`); `defer` chạy trên trap/`panic`/`pending` (và dạng khối nếu ADR duyệt); tích hợp `CycleTracker`/trial-deletion cho `ref/weak` hoặc quyết định non-goal có lý do | **Đã làm `ST-1407`**: iterative Drop cho list/map/set/record/enum/ref, 50k lồng xanh trên stack 1 MiB (`Value` 32B); còn `defer` trap/pending và chu kỳ `ref`/CycleTracker |
| B. Stream & seam I/O | `stream.zip` không kéo thừa nhánh dài; `flat_map` linh hoạt hơn nếu ADR cho phép; `try_*`/`stream[Result[T,E]]` dừng sớm ở `Err`; seam `Read`/`Write`/`BufRead` sync ghép `fs`/`compress`/`net`/`http` body | **Đã làm `ST-1409`**: `zip` ước lượng độ dài và kéo phía ngắn trước (không kéo thừa phía dài khi ước lượng được; test callback calls + range vô hạn parity interp/VM); còn `try_*`, seam I/O, `flat_map` stream |
| C. `Error` máy đọc được | Thiết kế/bổ sung `Error.kind`/`code`/`context`/`source` ổn định (heap-backed giữ `Value == 32B`), helper `.context(...)`, audit các hàm `Result`; giữ tương thích tối đa bản ghi `Error{message, source, span}` | Test match theo kind/context chain/5 ngữ; audit API-STD; docs 5 ngữ |
| D. `cap[Net]` fail-closed | Rà toàn bộ UDP/DNS/TLS/HTTP client-server qua `cap[Net]`, negative tests thiếu cap ⇒ `VS0604`, không lộ secret/chi tiết nội bộ | Test cap âm/dương toàn module; docs bảo mật 5 ngữ |
| E. Plugin ABI v3 runtime | Cưỡng chế runtime `fuel` và `memory_max` theo engine thực tế; fail-closed khi manifest yêu cầu mà engine không enforce được; `timeout_ms` giữ nguyên; bytes streaming làm sau khi fuel/memory ổn (P1) | **Đã làm `ST-1401`**: `memory_max` cưỡng chế động cả 3 runtime (wasmtime/Python/Node), `fuel` wasmtime/Python, Node fail-closed; test `phinh` 128 MiB + fuel patched; còn stress 100 plugin ác ý/3-OS và bytes streaming |

### 0.15-2 — Đồng thời & mạng an toàn
| Việc | Nội dung | Tiêu chí xong |
|---|---|---|
| A. `select` | Cú pháp `select { ... }` nhiều kênh khác kiểu + timer/timeout + `else`/guard theo ADR; fairness, kênh đóng, arm thua không mất message, WASI đơn luồng | **Đã làm một phần `ST-1441`/`ST-1442`** (`ADR-045`): `select:` kênh `recv`/`send` khác kiểu, `timeout`, `else`, guard, fairness, kênh đóng, deadlock `VS0505`, huỷ dọn sạch; test tất định 13 ca interp≡VM, CLI frame routing, fmt; từ `ST-1442` thêm `await <Task[T]>` (task xong, chọn cạnh kênh, timeout khi task chờ, lỗi lan `VS0506`); **còn non-goal:** nhánh `Future` lười, `select` làm biểu thức; WASI đơn luồng tất định |
| B. `std/sync` MVP | `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`/`AtomicInt`/`AtomicBool` theo ADR (closure-scoped lock + non-poisoning), tương tác `Send`/worker/WASI | Stress test đa worker, unlock khi closure trap, backpressure; 0 deadlock/race; docs 5 ngữ |
| C. Blocking pool & signal | Bounded blocking pool cho `fs`/DNS/`sqlite`/`proc`; signal hook `SIGINT`/`SIGTERM` cấp cancellation; `scope:` huỷ sạch | Test tràn hàng đợi/backpressure/timeout/cancel; `SIGTERM` dừng sạch; không block scheduler |
| D. Profile | `vis run --profile` đếm đủ worker + entry async `main` | Test `--workers >1` + async main; schema giữ ổn định |
| E. TLS client & SSRF | Hợp nhất TLS client dùng `rustls`/`ring` sẵn có; helper DNS pinning/chống SSRF (nối đúng `SocketAddr` đã duyệt, giữ SNI, chặn private/loopback/link-local/`::ffff:127.0.0.1` khi bật guard) | Test TLS local, DNS rebinding, redirect về IP nội bộ, IPv4-mapped IPv6; tài liệu 5 ngữ |

### 0.15-3 — HTTP sản xuất & P1 đã duyệt
| Việc | Nội dung | Tiêu chí xong |
|---|---|---|
| A. HTTP server/client | Server async/đa kết nối (tái dùng dependency feature ẩn sẵn có, không viết lại tokio/hyper), timeout tách header/body/read/write/idle, giới hạn body/header, keep-alive, graceful shutdown, SSE/streaming MVP; client proxy env, split timeout, redirect cap, multipart MVP (sau ADR) | 10k req keep-alive, slowloris bị cắt, >limit 413, SIGTERM drain không rớt, 0 rò fd; fuzz HTTP (CL/TE smuggling, header lớn, CRLF); 3-OS pass |
| B. Attribute & ngôn ngữ nhỏ | Thống nhất một cú pháp attribute (`@default` hay `#[default]` — chốt ADR), `@json(rename/skip/default/strict)`, `@cfg` tối giản (`os/arch/target/feature`), `labeled break/continue` + `break value` nếu duyệt | Test parser/HIR/tyck/fmt/LSP; chẩn đoán 5 ngữ; idempotent fmt; `vis-diff 100k lech=0` |
| C. Crypto/stdlib nhỏ | Keyed BLAKE3; bổ sung additive `base64`/`url`/`rand`/`log` theo kiểm kê (không tạo module trùng); `std/log` structured fields/text-JSON sink nếu còn thiếu | Test vector, fuzz; API-STD/reference 5 ngữ đồng bộ; không dep mới ngoài ADR |
| D. Wasm/cân nặng | Tách catalog/feature-gate để lấy lại dung lượng; cổng cảnh báo 1,80 MiB/fail 1,90 MiB; test dogfood web/server + theo dõi kích thước sau mỗi merge | **Đã làm `ST-1403`**: profile release z+LTO+1 CGU đưa gzip-9 từ 2.055.526 B → **1.335.798 B** (−35,0%); cổng 1,80/1,90 MiB trong `vis-web-build`; `web-build --apply` PASS, `vis-wasm-suite` 30/30 PASS; còn browser QA/dogfood khi phát hành |

### 0.15-4 — Hiệu năng đo được, DX & tài liệu
| Việc | Nội dung | Tiêu chí xong |
|---|---|---|
| A. Benchmark & hotspot | Bộ benchmark mở rộng (startup, VM/interp, alloc/drop, async/select/sync, HTTP, JSON/TOML/compress, Unicode ASCII fast-path, stream, ref/weak, compile/cache, LSP/REPL, binary/wasm size); chỉ tối ưu theo số đo | Không benchmark lõi tụt >5% (fail >10%); log ngoài repo, báo cáo trung thực |
| B. REPL/LSP | REPL sửa span `0:0`, history, multiline, `:type/:doc` kiểu thời gian mới; LSP inlay hints, rename xuyên file MVP, quickfix bổ sung, diagnostics 5 ngữ đầy đủ | Test PTY/LSP; `vis-vscode-check` + VSIX PASS; docs 5 ngữ |
| C. Tooling | `vis bench --compare <baseline>` có exit ngưỡng; `vis fmt` wrap line-length idempotent; `vis test` fixture setup/teardown MVP; schema JSON/SARIF/JUnit/profile kiểm được | Test tooling; tài liệu CI mẫu 5 ngữ; gate xanh |
| D. Tài liệu & web | Đồng bộ 5 ngữ toàn bộ tính năng/API mới, upgrade guide `0.14 → 0.15`, CHANGELOG/COMPATIBILITY/SPEC/README, reference/API-STD/web tĩnh, QA browser `agent-browser` | **`ST-1443`/`ST-1444`**: `docs/vi/nang-cap-0.14-len-0.15.md` + link `docs/README.md`, đồng bộ README/docs 5 ngữ/CHANGELOG/COMPATIBILITY/SPEC/static web/reference 594/35 + bump 0.15.0/cache label (chưa tag v0.15.0); còn soak/fuzz/3-OS/QA browser/tag/Release/deploy |

### 0.15-5 — Bằng chứng bền & đa nền tảng
- `VIS_DIFF_N=100000` (tối thiểu) mỗi sóng chạm lõi (`lech=0`).
- Soak 10 vòng tuần tự mỗi bản; mục tiêu soak 24h tuần tự (không chạy song song build/test) và fuzz dài (parser 8h, lex 2h, decoder JSON/TOML/TZif/compress/HTTP/quote-split) trước `1.0.0`, ghi rõ phần đã/chưa chạy.
- 3-OS native full (`ps`/`mps`/`psvn`), `bin/vis-targets --wasm` trên Linux + Windows, clippy workspace `-D warnings`, dogfood 4 app.
- Teardown test kiểm `live_tasks == 0`, `live_refs == 0` (sau `collect_cycles()` nếu có), `open_handles == 0`.

### 0.15-6 — Đóng gói & phát hành
- Bump `0.15.0` đồng bộ workspace/wasm/VS Code/web/cache key; không tag `1.0.0`; không retag `v0.1.0..v0.14.0`.
- Pre-Freeze (cây sạch, HEAD khớp stamp, state/docs/web/report/decisions checks) → build 4 host + VSIX + `visup` net-sig nhúng khoá `6b8cd006…` → ký Ed25519 14 asset → verify (`sha256sum -c`, verify chữ ký, test `visup` mirror cục bộ, smoke CLI/HTTP/plugin/LSP/REPL/WASI) → tag annotated `v0.15.0`, push thường `main`+tag, GitHub Release `Latest`, deploy web + live check 5 ngữ/reference/wasm/healthz.

---

## 3. Ưu tiên P0 / P1 / P2

### P0 — bắt buộc cho `v0.15.0`
1. Iterative `Drop` + hết flake song song + `defer` trap/panic theo ADR + xử lý chu kỳ `ref/weak`.
2. Stream seam: `zip` không kéo thừa, `try_*`/`stream[Result[T,E]]`, `Read`/`Write`/`BufRead` sync.
3. `Error.kind`/`code`/`context`/`source` + audit `Result`.
4. `select { ... }`, `std/sync` MVP, bounded blocking pool, signal hook, profile worker/async main.
5. `cap[Net]` fail-closed toàn bộ; TLS client hợp nhất + SSRF/DNS pinning.
6. Plugin ABI v3 runtime `fuel` + `memory_max` fail-closed.
7. HTTP server/client sản xuất + graceful shutdown/SSE MVP.
8. Wasm ≤ 1,90 MiB gzip-9 + cổng cảnh báo 1,80 MiB.
9. 3-OS full, WASI, clippy, soak 10 vòng, tài liệu 5 ngữ/upgrade guide, phát hành `v0.15.0` đúng cổng.

### P1 — giá trị cao nếu không trễ Freeze
- Seam async I/O/`Seek`; attribute (`@json`/`@cfg`/`@default`), labeled `break/continue`/`break value`; keyed BLAKE3; additive `base64`/`url`/`rand`/`log`; REPL/LSP nâng cao; `vis bench --compare` (đã bổ sung `--threshold` ở `ST-1400`); `vis fmt` wrap; `vis test` fixture; HTTP multipart MVP; plugin bytes streaming.

### P2 — hoãn rõ sang `v0.16.0`/`1.0.0`
- Redesign `Future[T]` lười (giữ `Task[T]` eager + `scope:` + `select`); full trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`; HTTP/2 server, TLS server; `Decimal`; named/default args toàn bộ `std/*`; DAP debugger/coverage lcov/property test/doctest; LSP type hierarchy/coverage overlay; ViShell job control; đóng kín coherence/orphan/object-safety/`never`/họ `checked/wrapping/saturating`/`float` trong `Eq/Ord/Hash`; BLAKE3 SIMD/XOF; POSIX TZ footer đầy đủ; soak 24h + fuzz 8h.

---

## 4. Tiêu chí mở `1.0.0`

Chỉ xét `1.0.0` sau: `v0.15.0` (và tối thiểu một chu kỳ dùng thử thực tế nữa của `0.14.0`/`0.15.0`) ổn định; các mục P0/P1 đã chốt hoặc ghi non-goal có lý do; đủ soak 24h + fuzz 8h + 3-OS/WASI trên đúng commit phát hành; không còn breaking đã biết chưa ADR; tài liệu 5 ngữ và API/ABI freeze được chốt bằng `VD` của chủ dự án.

---

## 5. Lộ trình tiếp theo `v0.16.0` → `1.0.0` (khung đề xuất)

> Chi tiết ở [`KE-HOACH-0.16.0-va-1.0.0.md`](KE-HOACH-0.16.0-va-1.0.0.md) (bản thảo đề xuất, chưa chốt).

- **`v0.16.0` — API/Language Freeze chuẩn bị `1.0.0`**: hoàn tất các mục P2 cần cho bề mặt ổn định (`Future[T]` lười/`Task[T]` redesign nếu chốt, trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, named/default args cho std theo ADR, coherence/orphan/object-safety, `never`/checked-wrapping-saturating/`Decimal` theo phạm vi chốt, POSIX TZ footer đầy đủ, BLAKE3 SIMD/XOF, ViShell job control); đóng băng `API-STD`/`API-CODES`/`VBC1`/plugin ABI/lock; upgrade guide 5 ngữ; chưa tag `1.0.0` cho tới khi đủ bằng chứng dài.
- **Bằng chứng dài trước `1.0.0`**: soak 24h tuần tự (0 crash/hang, RSS/fd/task ổn định), fuzz dài (parser 8h, lex 2h, VBC1 loader/verifier 2h, decoder JSON/TOML/TZif/compress/HTTP/quote-split theo rủi ro), 3-OS native full + WASI trên đúng commit phát hành, dogfood 4 app (SSR web, REST/JSON+SQLite+graceful, CLI gzip/TOML/JSON + lint/test, plugin WASI bị cưỡng chế fuel/memory/timeout).
- **`1.0.0`**: chỉ khi chủ dự án/Agent 0 chốt bằng `VD` sau chu kỳ dùng thử `0.14.0`/`0.15.0`/`0.16.0`; giữ SemVer `1.0.0` tương thích ngược với đường ổn định, không `vis migrate`; tag annotated `v1.0.0`, Release `Latest` 14 asset ký Ed25519, E2E live, deploy web + live check; các mục còn lại ghi non-goal rõ, không tuyên bố khống.
- **Nguyên tắc giữa các bản**: mỗi bản một chủ đề rõ, additive-first; mọi breaking kèm `VD`/ADR/upgrade guide; `API-STD`/`API-CODES`/reference 5 ngữ đồng bộ; soak 10 vòng + 3-OS + `vis-diff 100k` mỗi bản; log ngoài repo; không retag tag đã phát hành.
