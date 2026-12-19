<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# KẾ HOẠCH `v0.14.0` — ỔN ĐỊNH HOÁ & NĂNG LỰC VẬN HÀNH THỰC TẾ

> **Trạng thái**: **ĐÃ HOÀN TẤT PHẦN `v0.14.0` ĐÃ CHỐT** (2026-12-19, `VD-1010`/`VD-1011`/`VD-1012`): phát hành bộ kiểu thời gian hạng nhất + múi giờ IANA/DST + TOML local date-time (`ST-1393`, tag `v0.14.0`, Release `Latest` 14 asset, web `build-20261219183136`). Các hạng mục hardening/đồng thời/HTTP/plugin runtime rộng hơn trong kế hoạch này **chuyển sang `agent/KE-HOACH-0.15.0.md`** (vẫn dòng `0.x`, chưa tag `1.0.0`). Giữ nội dung gốc để truy nguyên; xem `docs/vi/nang-cap-0.13-len-0.14.md` và `docs/SPEC.md` §12 cho phạm vi/non-goal đã phát hành.
> **Nguồn tham vấn phụ**: `antigravity-planner` (`agy`) model **`gemini-helium-xhigh`**, chế độ plan-only, conversation `f7d4d1f4-ddc0-4716-b624-d1142e809f46` (bản gốc: `/tmp/opencode/plan-014.md`). `agy` **không phải Agent 0** (`VD-945`); các mục chưa được `VD` chốt vẫn là **đề xuất tham khảo**, không tự động thành quyết định; mọi thay đổi SPEC/ngữ nghĩa/API/`VBC1`/ADR phải được Agent 0/chủ dự án chốt bằng `VD` trước khi chạm mã.
> **Điều kiện tiên quyết**: đã hoàn tất phát hành `v0.13.0` (tag annotated `v0.13.0`, GitHub Release `Latest` 14 asset, deploy web `build-20261219165311` + live check).
> **Mục tiêu chủ dự án**: *“tiếp tục cải thiện tối ưu tất cả những phần cần thiết để có thể hoạt động thực tế một cách trơn tru”* — trọng tâm là độ ổn định, độ đúng mép runtime, năng lực vận hành mạng/đồng thời, hiệu năng/cân nặng, DX và quy trình phát hành, **không** chạy theo số lượng tính năng.

---

## 1. Định vị & chính sách tương thích

### 1.1. Vì sao là bản “Hardening & Production Readiness”

`v0.13.0` đã nạp nhiều năng lực lớn (`ST-1369..ST-1391`: `ref/weak`, `defer`, derives, stream adapter, stdlib text/compress/coll/testing/shell, time RFC3339+IANA, net UDP/DNS, blake3, lint/JUnit/SARIF/snapshot/profile, cap Env/Term, plugin ABI v3). Nút thắt thực tế hiện nay:

1. **Mép ngữ nghĩa/runtime chưa kín**: `stream.zip` có thể kéo thừa phần tử; `flat_map` chỉ nhận `list`; chưa có `try_*`/`stream[Result[T,E]]`; `defer` chưa chạy khi trap/pending; `ref/weak` chưa tích hợp thu hồi chu trình; plugin ABI v3 mới **parse/validate** `fuel`/`memory_max` chứ chưa cưỡng chế runtime; `vis run --profile` sót worker/async `main`; `cap[Net]` chưa rà hết UDP/DNS/TLS/HTTP.
2. **Đường mạng/đồng thời chưa chịu tải thật**: HTTP server chưa async/đa kết nối/graceful shutdown/TLS/SSE/timeout tách; chưa có `select { ... }`, `std/sync`, blocking pool, signal hook, TLS client hợp nhất, DNS pinning chống SSRF.
3. **Độ giòn vận hành & đa nền tảng**: lỗi chỉ lộ trên Windows/macOS lúc Pre-Freeze (`WSAEMSGSIZE` UDP, tràn stack drop 1 MiB trong test `std/testing`), test song song `ETXTBSY` khi exec script giả, `.wasm` playground chỉ còn **70 629 B** dư dưới trần gzip-9 2 MiB, quy trình phát hành còn nhiều bước tay dễ lệch (bundle sync, restore `node_modules`, rebuild asset khi commit đổi).
4. **Tài liệu/sổ còn lệch**: `AGENTS.md` §5 vẫn ghi `API-STD = 461/29`, `VIS_PLUGIN_ABI_V2 = 2`, `VBC1 55 thẻ` (thực tế `0.13.0`: `502/34`, `VIS_PLUGIN_ABI_V3 = 3`, `MsgId 631`, `R8 = 37/40`, 0 dep ngoài workspace mới).

### 1.2. Chính sách tương thích đề xuất

- **Additive-first**, tối đa **một đợt phá vỡ nhỏ có ADR** nếu thực sự cần chốt trước `1.0.0`; giữ `VBC1 VERSION = 2` nếu không bắt buộc nâng, giữ `vis.lock` v4, `size_of::<Value>() == 32`, **0 `unsafe`** workspace, **0 dependency Cargo ngoài mới** chưa ADR.
- **Không** đổi hàng loạt chữ ký `std/*` gây chấn động (đặc biệt 216 hàm `Result` hiện đã trả `Result[T, Error]` với bản ghi `Error { message, source, span }` — **không** phải `Result[T, str]`; cần kiểm kê để hỗ trợ thêm `kind`/`code`/`context` mà không phá vỡ ngoài ý muốn). Không ép named args vào toàn bộ 502 hàm `std/*` trong `0.14.0`.
- **Không vội `1.0.0`**: đề xuất giữ một bản `v0.15.0` (hoặc RC dài) cho các quyết định ngôn ngữ nặng (`Future[T]` lười, trait `Iterator[T]`/`Iterable`, `for await`, coherence/orphan/object-safety, named args diện rộng, `Decimal`) trước khi xét đóng băng `1.0.0`.
- Tiếp tục **không `vis migrate`**, không shim; mọi breaking change (nếu có) ghi `CHANGELOG`, upgrade guide 5 ngữ, `COMPATIBILITY`.

### 1.3. Tiêu chí “hoạt động thực tế trơn tru” (đo được)

| Nhóm | Chỉ số nghiệm thu đề xuất cho `v0.14.0` |
|---|---|
| Ổn định test đa nền | `cargo test --workspace` song song **10/10 vòng liên tiếp xanh**, 0 `ETXTBSY`/trùng cổng/tràn stack; test drop sâu chạy trên thread **stack 1 MiB ngay trên Linux**; `vis-targets --wasm` xanh trên Linux **và** Windows (đóng khoảng trống hiện tại). |
| Độ bền & rò rỉ | Soak tuần tự **24h** (hoặc tối thiểu 10 vòng + ghi rõ nếu chưa đủ): 0 crash/hang; RSS ổn định sau giờ thứ 2 (tăng <5% tới giờ 24); delta fd/handle ≤ ±2 sau warmup; 0 task/chu kỳ `ref` rò sau teardown. Fuzz parser 8h + lex 2h + loader/verifier VBC1 2h + decoder JSON/TOML/TZif/compress/HTTP/quote-split (mục tiêu 2h mỗi loại): 0 Rust panic, 0 abort, 0 OOM vượt trần. |
| Mạng & HTTP thực tế | HTTP server async chịu tải đồng thời (mục tiêu 10 000 req keep-alive, c=1..256), slowloris/idle timeout, body quá trần trả 413, graceful `SIGTERM` drain không rớt request đang bay, 0 rò fd; client timeout tách, `HTTP_PROXY`/`NO_PROXY`, TLS `rustls`, chống SSRF kể cả IPv4-mapped IPv6/DNS rebinding. |
| Dung lượng & hiệu năng | `.wasm` playground gzip-9 **≤ 1,90 MiB** (cảnh báo 1,80 MiB; trần cứng giữ 2 MiB), in delta top-10 so `0.13.0`; benchmark lõi không tụt >5% so baseline `0.13.0` (vượt >10% fail cổng). |
| Kỷ luật mã & DX | 0 tệp `crates/*/src` >1 000 dòng (cảnh báo mềm 900; tách `time_json.rs` 971 dòng đầu tiên); `R8 ≤ 37/40` không tăng ròng; REPL hết chẩn đoán kiểu `0:0`; `vis run --profile` đếm đủ worker + async `main`; mọi lỗi mới có mã `VSxxyy` + 5 ngữ + gợi ý khắc phục. |
| Dogfood thực tế | 4 kịch bản chạy bằng binary `0.14.0` trên 3-OS: (1) `web/server` SSR 5 ngữ dưới tải soak; (2) REST JSON + SQLite + graceful shutdown; (3) CLI pipeline gzip/TOML/JSON + `vis lint`/`vis test`; (4) plugin WASI ABI v3 bị cưỡng chế `fuel`/`memory_max`/`timeout_ms`. |

---

## 2. Lộ trình sóng & phân bổ subagent (≤ 8 song song)

Nguyên tắc chống xung đột: các **file nóng** (`vis_hir::stdlib::FUNCS`, bảng opcode `VBC1`, catalog `MsgId` 5 ngữ, aggregator test `crates/*/tests/*.rs`, `agent/API-STD.txt`, `agent/STATE.md`/`ACTIVE.md`) chỉ do **một Integrator (phiên chính)** cập nhật theo lô cuối sóng; subagent chỉ chạm crate/domain tách biệt trên worktree sạch, merge `--ff-only` tuần tự.

```text
v0.13.0 tagged ─► 0.14-0 Hygiene/kiểm kê/quick-wins (không đụng compiler/VM)
                    │
               [Freeze 1: ADR-042..051 — Agent 0 chốt]
                    ▼
                  0.14-1 Runtime correctness & bảo mật cơ bản
                    ▼
                  0.14-2 Đồng thời & mạng an toàn (select, std/sync, pool, signal, TLS/SSRF, profile)
                    ▼
                  0.14-3 HTTP sản xuất & hoàn thiện P1 đã duyệt (HTTP, time/TOML, attribute, crypto/encoding, wasm)
               [Freeze 2: API/Language/MsgId Freeze — gom một lượt đồng bộ 5 ngữ/API/LSP/web]
                    ▼
                  0.14-4 Tối ưu hotspot theo benchmark + REPL/LSP/fmt/bench + docs 5 ngữ
               [Freeze 3: Hard Feature Freeze]
                    ▼
                  0.14-5 Soạn bằng chứng dài (soak 24h, fuzz 8h+) + 3-OS full + WASI Windows + dogfood
                    ▼
                  0.14-6 Phát hành tự động (preflight → stage → sign → verify → tag/push → Release → web)
```

### Sóng `0.14-0` — Hygiene, kiểm kê, quick win (làm ngay sau khi `v0.13.0` phát hành xong)

| Việc | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.14-0a` | Đồng bộ `AGENTS.md` §5 và tài liệu liên quan: `API-STD = 502/34`, `API-CODES = 59`, `MsgId = 631`, `VBC1 = 2`, `VIS_PLUGIN_ABI_V3 = 3` (tương thích V2/V1), `R8 = 37/40`, max `src/` 971 dòng; mở rộng `bin/vis-state-check` kiểm chéo `AGENTS.md`/`BOI-CANH-NHANH`/`DECISIONS-INDEX`/`API-STD` | `vis-state-check` PASS; không còn số liệu stale trong nguồn sống |
| `0.14-0b` | Tách `crates/vis-runtime/src/stdlib/dispatch/time_json.rs` (971 dòng) thành 2–3 tệp <600 dòng, giữ nguyên export/hành vi | Test time/json xanh; 0 tệp `src/` >1 000; `gate --fast` xanh |
| `0.14-0c` | Hạ tầng chống flake: helper retry `ETXTBSY` dùng chung; test drop sâu chạy trên thread `stack_size(1 MiB)` ngay Linux; helper cổng ephemeral; chạy lại `cargo test --workspace` song song 10 vòng | 10/10 vòng xanh, 0 flake; ghi log ngoài repo |
| `0.14-0d` | Đo phân bổ `.wasm` playground theo crate/section; thiết kế tách catalog `MsgId` 5 ngữ/dữ liệu tĩnh khỏi wasm hoặc feature-gate module native; đặt cổng cảnh báo 1,80 MiB/fail 1,90 MiB (chờ ADR-050) | Báo cáo đo + kế hoạch lấy lại ≥150 KiB; `vis-web-build` vẫn PASS |
| `0.14-0e` | Kiểm kê đọc-only: 34 module/502 hàm (đặc biệt `base64`, `url`, `rand`, `log`, `hash`, `semver`, `csv`), mô hình `Error` hiện tại (`message/source/span`), `cap[Net]` ở UDP/DNS/TLS/HTTP, 37/40 tệp test cấp 1, cơ chế runtime plugin (`wasmtime`/Python/Node driver), `Result[T, Error]` trên 216 hàm | Báo cáo kiểm kê trong `JOURNAL` + bản thảo ADR; không sửa API |
| `0.14-0f` | Khung `bin/vis-release --dry-run/preflight` kiểm cây sạch/HEAD/`node_modules` cho VSIX/manifest SHA-256/verify Ed25519; script benchmark baseline `0.13.0` | Dry-run PASS trên repo thật; dùng làm nền tự động hoá phát hành |

### Sóng `0.14-1` — Độ đúng runtime & bảo mật cơ bản (sau Freeze 1)

| Luồng | Nội dung | Tiêu chí xong |
|---|---|---|
| A. Bộ nhớ & cleanup | **Iterative `Drop`** cho đồ thị `Value` đệ quy (`list`/`map`/`record`/`enum`/`ref`); `defer` chạy trên trap/`panic`/`pending` (và `defer { ... }` nếu ADR-045 duyệt); tích hợp `CycleTracker`/trial-deletion cho `ref/weak` (hoặc quyết định non-goal có lý do ở ADR-045) | 50 000 lồng drop xanh trên stack 1 MiB; `defer` đúng LIFO kể cả trap kép trong `defer`; chu kỳ 100k thu hồi/báo sạch, 0 rò; `Value` vẫn 32B |
| B. Stream & seam I/O | `stream.zip` không kéo thừa nhánh dài; `flat_map` linh hoạt hơn nếu ADR cho phép; `try_*`/`stream[Result[T,E]]` dừng sớm ở `Err`; seam `Read`/`Write`/`BufRead` sync (async để P2) ghép `fs`/`compress`/`net`/`http` body | Test `take(0)` trên stream vô hạn (0 kéo), zip đúng số lần kéo, try short-circuit; parity interp/VM/WASI; `vis-diff 100k lech=0` |
| C. `Error` máy đọc được | Thiết kế/bổ sung `Error.kind`/`code`/`context`/`source` ổn định (heap-backed giữ `Value == 32B`), helper `.context(...)`, audit 216 hàm `Result`; giữ tương thích tối đa với bản ghi `Error{message, source, span}` | Test match theo kind/context chain/5 ngữ; audit API-STD; docs 5 ngữ |
| D. `cap[Net]` fail-closed | Rà toàn bộ UDP/DNS/TLS/HTTP client-server qua `cap[Net]`, negative tests thiếu cap ⇒ `VS0604`, không lộ secret/chi tiết nội bộ | Test cap âm/dương toàn module; docs bảo mật 5 ngữ |
| E. Plugin ABI v3 runtime | Cưỡng chế **runtime** `fuel` và `memory_max` theo engine thực tế; fail-closed khi manifest yêu cầu mà engine không enforce được; `timeout_ms` giữ nguyên; bytes streaming chỉ làm sau khi fuel/memory ổn (P1) | 100 plugin ác ý (vòng vô hạn/xin RAM/treo) bị ngắt sạch trên 3-OS, host sống, 0 rò fd/RAM; test manifest ngưỡng sát biên |

### Sóng `0.14-2` — Đồng thời & mạng an toàn

| Luồng | Nội dung | Tiêu chí xong |
|---|---|---|
| A. `select` | Cú pháp `select { ... }` nhiều kênh khác kiểu + timer/timeout + `else`/guard theo ADR-043; fairness, kênh đóng, arm thua không mất message, WASI đơn luồng | Test tất định nhiều kịch bản (W=1/4, đóng kênh, timeout 0/âm, deadlock `VS0505`); fmt/LSP/docs 5 ngữ |
| B. `std/sync` MVP | `Mutex`/`RwLock`/`Once`/`WaitGroup`/`Semaphore`/`AtomicInt`/`AtomicBool` theo ADR-044 (closure-scoped lock + non-poisoning), tương tác `Send`/worker/WASI | Stress test đa worker, unlock khi closure trap, backpressure; 0 deadlock/race; docs 5 ngữ |
| C. Blocking pool & signal | Bounded blocking pool cho `fs`/DNS/`sqlite`/`proc`; signal hook `SIGINT`/`SIGTERM` cấp cancellation; `scope:` huỷ sạch | Test tràn hàng đợi/backpressure/timeout/cancel; `SIGTERM` dừng sạch; không block scheduler |
| D. Profile | `vis run --profile` đếm đủ worker + entry async `main` | Test `--workers >1` + async main; schema giữ ổn định |
| E. TLS client & SSRF | Hợp nhất TLS client dùng `rustls`/`ring` sẵn có; helper DNS pinning/chống SSRF (nối đúng `SocketAddr` đã duyệt, giữ SNI, chặn private/loopback/link-local/`::ffff:127.0.0.1` khi bật guard) | Test TLS local, DNS rebinding, redirect về IP nội bộ, IPv4-mapped IPv6; tài liệu 5 ngữ |

### Sóng `0.14-3` — HTTP sản xuất & hoàn thiện P1 đã duyệt

| Luồng | Nội dung | Tiêu chí xong |
|---|---|---|
| A. HTTP server/client | Server async/đa kết nối (tái dùng `mio`/`tokio` feature ẩn sẵn có, không viết lại tokio/hyper), timeout tách header/body/read/write/idle, giới hạn body/header, keep-alive, graceful shutdown, SSE/streaming MVP; client proxy env, split timeout, redirect cap, multipart MVP (sau ADR-047) | 10k req keep-alive, slowloris bị cắt, >limit 413, SIGTERM drain không rớt, 0 rò fd; fuzz HTTP (CL/TE smuggling, header lớn, CRLF); 3-OS pass |
| B. Time/TOML (P0) | Triển khai theo ADR-048: kiểu hạng nhất `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` + parse/format RFC3339/ISO-8601 có offset/tz, số học lịch/leap-year/DST, DST gap/fold tường minh, provider tzdb Linux/macOS + Windows/WASI (không phình wasm), TOML local date/time/local date-time, `sleep` async-aware; giữ tương thích hàm `time.*` hiện có hoặc ghi rõ breaking qua ADR | Test DST gap/fold nhảy/lặp, năm nhuận, offset lạ (30/45 phút, lịch sử), TZif v1–v4 hỏng/cụt/hết footer, round-trip RFC3339/TOML, Windows/macOS/Linux/WASI, fuzz TZif; docs 5 ngữ + upgrade guide |
| C. Attribute & ngôn ngữ nhỏ | Thống nhất **một** cú pháp attribute (`@default` hay `#[default]` — chốt ADR-051), `@json(rename/skip/default/strict)`, `@cfg` tối giản (`os/arch/target/feature`), `labeled break/continue` + `break value` nếu duyệt | Test parser/HIR/tyck/fmt/LSP; chẩn đoán 5 ngữ; idempotent fmt; `vis-diff 100k lech=0` |
| D. Crypto/stdlib nhỏ | Keyed BLAKE3 (bổ sung `std/crypto`), rà và bổ sung additive `base64`/`url`/`rand`/`log` theo kiểm kê (không tạo module trùng); `std/log` structured fields/text-JSON sink nếu còn thiếu | Test vector, fuzz; API-STD/reference 5 ngữ đồng bộ; không dep mới ngoài ADR |
| E. Wasm/cân nặng | Theo ADR-050: tách catalog/feature-gate để lấy lại ≥150 KiB; cổng cảnh báo 1,80 MiB/fail 1,90 MiB; test dogfood web/server + theo dõi kích thước sau mỗi merge | `.wasm` gzip-9 ≤ 1,90 MiB; `vis-web-build --apply` PASS; báo cáo delta top-10 |

### Sóng `0.14-4` — Hiệu năng đo được, DX & tài liệu (sau Freeze 2)

| Luồng | Nội dung | Tiêu chí xong |
|---|---|---|
| A. Benchmark & hotspot | Bộ benchmark mở rộng (startup, VM/interp, alloc/drop, async/select/sync, HTTP, JSON/TOML/compress, Unicode ASCII fast-path, stream, ref/weak, compile/cache, LSP/REPL, binary/wasm size); chỉ tối ưu theo số đo | Không benchmark lõi tụt >5% (fail >10%); log ngoài repo, báo cáo trung thực; cải thiện ASCII fast-path `std/text` và cache key `@cfg`/dep |
| B. REPL/LSP | REPL sửa span `0:0`, history, multiline, `:type/:doc` cho kiểu mới; LSP inlay hints, rename xuyên file MVP, quickfix bổ sung, diagnostics 5 ngữ đầy đủ | Test PTY/LSP; `vis-vscode-check` + VSIX PASS; docs 5 ngữ |
| C. Tooling | `vis bench --compare <baseline>` có exit code ngưỡng; `vis fmt` wrap line-length idempotent; `vis test` fixture setup/teardown MVP; schema JSON/SARIF/JUnit/profile kiểm được | Test tooling; tài liệu CI mẫu 5 ngữ; gate xanh |
| D. Tài liệu & web | Đồng bộ 5 ngữ toàn bộ tính năng/API mới, upgrade guide `0.13 → 0.14`, CHANGELOG/COMPATIBILITY/SPEC/README, reference/API-STD/web tĩnh, QA browser `agent-browser` | `vis-docs-check`/`state-check`/`report-check`/`web-sync-check`/browser QA PASS |

### Sóng `0.14-5` — Bằng chứng bền dài & đa nền tảng

- `VIS_DIFF_N=500000..1000000` `lech=0` (tối thiểu 100k mỗi sóng).
- Soak **24h** tuần tự (không chạy song song build/test), xoay vòng 15–30 phút: diff/VM/interp, tải HTTP `web/server` + API mock + abort/SIGTERM, bão async/chan/select/sync/blocking pool, chu kỳ ref/weak, plugin hit fuel/memory/timeout; ghi mẫu 60s (RSS, fd/handle, active task, cycle stats, req/s, p99, lỗi), watchdog phát hiện deadlock.
- Fuzz dài: parser 8h, lex 2h, VBC1 loader/verifier 2h, JSON/TOML/TZif/compress/HTTP/quote-split 2h mỗi loại (ưu tiên theo rủi ro); 0 panic/OOM.
- 3-OS native full (`ps`/`mps`/`psvn`), WASI `vis-targets --wasm` trên Linux **và** Windows, clippy workspace `-D warnings`, dogfood 4 app.
- Teardown test kiểm `live_tasks == 0`, `live_refs == 0` (sau `collect_cycles()` nếu có), `open_handles == 0`.

### Sóng `0.14-6` — Đóng gói & phát hành tự động

- `bin/vis-release`: `preflight` (cây sạch, HEAD khớp stamp gate, state/docs/web/report/decisions checks) → `stage` (build sạch/cô lập, VSIX + lockfile hash, `RELEASE-MANIFEST.json` SHA-256) → `sign` (fingerprint Ed25519 `6b8cd006…`, 14+ asset) → `verify` (thư mục tạm sạch, verify chữ ký bằng pubkey nhúng, test `visup` mirror cục bộ, smoke CLI/HTTP/plugin/LSP/REPL/WASI) → `publish` (tag annotated, push thường, GitHub Release `Latest`, deploy web, live check 5 ngữ/wasm/healthz, tải lại verify chữ ký 1 asset).
- Bump `0.13.0 → 0.14.0` đồng bộ workspace/wasm/VS Code/web/cache key; không tag `1.0.0`; không retag `v0.1.0..v0.13.0`.

---

## 3. Ưu tiên P0 / P1 / P2

### P0 — Bắt buộc cho `v0.14.0`
1. Iterative `Drop` toàn diện + test stack 1 MiB trên Linux + hết flake song song (`ETXTBSY`/cổng/tràn stack), `cargo test --workspace` 10/10 xanh.
2. Fix mép runtime: `stream.zip` không kéo thừa + `try_*`; `defer` trên trap/pending (theo ADR-045); `ref/weak` cycle/leak (theo ADR-045); `cap[Net]` fail-closed UDP/DNS/TLS/HTTP; `Error` có `kind`/`code`/`context`/`source` (theo ADR-046).
3. **Thời gian hạng nhất & múi giờ/DST đầy đủ (ưu tiên chủ dự án nhấn mạnh)**: bộ kiểu `Instant` (UTC/monotonic), `DateTime` (UTC), `TimeZone` (UTC/fixed offset/IANA tzid), `ZonedDateTime`, `PlainDate`/`PlainTime`/`PlainDateTime` (theo ADR-048); parse/format RFC3339/ISO-8601 bắt buộc offset hoặc kèm tz; số học lịch/leap-year/DST; chính sách DST gap/fold tường minh (`reject` mặc định hoặc `earlier/later/compatible` theo ADR); provider tzdb: Linux/macOS hệ thống, Windows/WASI có chiến lược rõ (bundled native hoặc `VIS_TZDIR`, không phình wasm), thiếu tzdb trả `Err` có gợi ý; TOML local date/time/local date-time round-trip; `time.now`/`sleep` async-aware; không ép người dùng tự trộn epoch `int` UTC với giờ địa phương nữa.
4. Plugin ABI v3 cưỡng chế runtime `fuel` + `memory_max` (fail-closed nếu engine không enforce), giữ `timeout_ms`.
5. `select { ... }`, `std/sync` MVP, bounded blocking pool, signal hook, `--profile` đầy đủ worker/async main.
6. HTTP server/client sản xuất + TLS client hợp nhất + chống SSRF/DNS pinning.
7. Kiểm soát `.wasm` ≤1,90 MiB + tách dữ liệu/feature-gate (ADR-050); tự động hoá release + `vis-state-check` khóa `AGENTS.md`.
8. Soak 24h/fuzz dài/3-OS full/WASI Windows (hoặc ghi trung thực phần chưa đủ nếu chủ dự án cắt thời gian; không tuyên bố khống).

### P1 — Giá trị cao, làm nếu không trễ Freeze 2 (cắt trước tiên nếu trượt)
- Seam `Read`/`Write`/`BufRead` sync; async `Seek`/I/O để P2.
- Hoàn thiện thêm sau P0 time: POSIX TZ footer đầy đủ, mở rộng lịch sử tzdb/zone hiếm, cache/streaming tzif nâng cao, helper chuyển đổi tiện dụng (chỉ phần chưa nằm trong P0).
- Thống nhất attribute + `@cfg` tối giản + `@json` tùy biến + `@default`; labeled `break/continue` + `break value`.
- Keyed BLAKE3; bổ sung additive `base64`/`url`/`rand`/`log` theo kiểm kê (không tạo module trùng).
- REPL hết `0:0` + history/multiline; LSP inlay hints/rename xuyên file MVP/quickfix; `vis bench --compare`; `vis fmt` wrap; `vis test` fixture MVP; HTTP multipart MVP; plugin ABI v3 bytes streaming (sau fuel/memory).

### P2 — Hoãn rõ sang `v0.15.0`/`1.0.0` (không lén đưa vào `0.14.0`)
- Redesign `Future[T]` lười (giữ `Task[T]` eager + `scope:` + `select` trong `0.14`); full trait `Iterator[T]`/`Iterable`/`.lazy()`/`for await`.
- HTTP/2 server, TLS server (khuyến nghị reverse proxy TLS trước; TLS client làm P0/P1).
- `Decimal`, full Temporal (`PlainDate`/`PlainTime`/`ZonedDateTime`).
- Named/default args cho toàn bộ 502 hàm `std/*`.
- DAP debugger, coverage lcov, property test/mocking/doctest, LSP type hierarchy/coverage overlay.
- ViShell mở rộng đầy đủ (`$x`, `$env.NAME`, `^cmd`, job control `&`/`jobs`/`fg`/`bg`/`kill`, redirection/heredoc) — `0.14` chỉ cải thiện gợi ý lỗi `VS0604/5/6` nếu cần.
- Đóng kín carve-out generic/HOF, coherence/orphan/object-safety, `never`, họ `checked/wrapping/saturating`, đại tu `float` trong Eq/Ord/Hash (kiểm kê + ghi luật; mở bản ngôn ngữ riêng trước 1.0).
- BLAKE3 SIMD/XOF; overhaul offline/frozen package manager nếu `vis.lock` v4 đủ dùng.

---

## 4. ADR đề xuất trước khi code (tiếp sau `ADR-041`)

| ADR | Chặn sóng | Quyết định cốt lõi | Khuyến nghị |
|---|---|---|---|
| **ADR-042** | Tất cả | Chính sách tương thích `0.14.x`, lộ trình `0.14 → 0.15 → 1.0`, có nâng `VBC1` không | Additive-first, giữ `VBC1 = 2` nếu có thể, để `0.15` cho quyết định ngôn ngữ nặng |
| **ADR-043** | `0.14-2` | Mô hình `Future[T]`/`Task[T]` & ngữ nghĩa `select {}` | Giữ `Task[T]` eager + `select` hạ xuống scheduler sẵn có; chốt fairness/đóng kênh/arm thua không mất message/guard 1 lần/WASI |
| **ADR-044** | `0.14-2` | `std/sync`, blocking pool & tương tác `Send` (`VS0508`) | Non-poisoning + closure-scoped lock; giới hạn hàng đợi/thread pool + mã backpressure; hành vi WASI |
| **ADR-045** | `0.14-1` | `CycleTracker` cho `ref/weak` & `defer` trap/pending | Chọn trial-deletion 0 `unsafe` + trần pause + `collect_cycles()` hay giữ RC + công cụ phát hiện leak; chốt trap kép trong `defer`, `defer { ... }` |
| **ADR-046** | `0.14-1` | Cấu trúc `Error` (`kind`/`code`/`context`/`source`) trên nền `Error{message,source,span}` sẵn có | Giữ payload heap-backed (Value 32B); ưu tiên additive/helper, tránh breaking 216 hàm `Result` ngoài ý muốn; chốt có mở rộng trường bản ghi hay không |
| **ADR-047** | `0.14-2/3` | HTTP server sản xuất, TLS client, SSRF/DNS pinning & dependency | Tái dùng `mio`/`tokio` ẩn/`rustls`/`ring`; cô lập driver async khỏi VM qua channel; chốt giới hạn mặc định header/body/conn/timeout & chính sách SSRF (deny private mặc định hay opt-in) |
| **ADR-048** | `0.14-1/3` (P0) | Mô hình kiểu thời gian hạng nhất + múi giờ/DST + TOML local date/time + tzdb Windows/WASI | Chốt bộ kiểu tối thiểu `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime` (hoặc phạm vi nhỏ hơn có lý do), chính sách DST gap/fold, không nhầm UTC với giờ địa phương; provider Linux/macOS hệ thống; Windows/WASI ưu tiên `VIS_TZDIR` + dữ liệu nhúng có kiểm soát theo target (không đưa vào wasm/playground) hoặc `Err` rõ nếu thiếu; TOML local date/time round-trip |
| **ADR-046b/052** *(nếu cần)* | `0.14-1/3` | Thứ tự và biểu diễn kiểu thời gian trên `Value` 32B (`Value::Instant`/`DateTime`/...) | Payload heap-backed giữ `Value` 32B, `Show`/`Eq`/`Ord`/`Hash`/`Json` rõ ràng, parity interp/VM/WASI, không phá `duration` hiện có |
| **ADR-049** | `0.14-1` | Plugin ABI v3 cưỡng chế `fuel`/`memory_max` (+ streaming) | Chọn cơ chế metering theo engine thực tế (`wasmtime`/Python/Node) không thêm dep/`unsafe`; fail-closed nếu target chưa enforce được |
| **ADR-050** | Mọi API mới | Ngân sách `.wasm` playground & tách dữ liệu tĩnh | Tách catalog `MsgId` 5 ngữ/dữ liệu tĩnh ra `dist/i18n.json`/feature-gate module native khỏi wasm; khóa trần làm việc 1,90 MiB thay vì nâng trần che phình mã |
| **ADR-051** | `0.14-3` | Thống nhất cú pháp attribute, `@cfg`, named args, hoãn ViShell/DAP | Chọn một cú pháp (`@default` hay `#[default]`, đồng bộ `@derive/@json/@allow/@deny/@cfg`); chốt danh sách hoãn P2 |
| **ADR-052** *(nếu duyệt)* | `0.14-1` | Chữ ký seam `Read`/`Write`/`BufRead` sync/async | Chốt trait/kiểu trả về, lỗi `Error`, tương thích method sugar; không mở async I/O rộng trước blocking pool |

---

## 5. Benchmark & tối ưu (đo trước, sửa sau)

- **Nhóm đo**: startup (`vis -e`, `vis run`, `vis check`); VM/interp (vòng lặp, đệ quy, closure, match, alloc+drop 50k lồng stack 1 MiB); async/sync (10k task fan-in/out, chan ping-pong, select 8 nhánh, Mutex 1/4/8 thread, blocking pool); HTTP/net (keep-alive 10k req c=1/16/64/256, JSON 4KB, stream 1MB, SSE, slowloris, SIGTERM drain, UDP echo); JSON/TOML/compress (1KB/10MB, lồng sâu, gzip/zlib, từ chối >64 MiB); Unicode `std/text` (ASCII fast-path vs tiếng Việt/CJK/emoji ZWJ); `stream[T]` (1M phần tử, `take(0)` vô hạn); `ref/weak` (alloc/borrow/upgrade/drop, chu kỳ 100k); compile/cache cold vs warm trên `web/server`, invalidation `@cfg`/dep; LSP/REPL (index lần đầu, completion p95 tệp 1k dòng, REPL 500 dòng giữ trạng thái); binary/wasm size.
- **Ngưỡng**: không bài lõi nào tụt >5% so baseline `0.13.0` (vượt >10% fail cổng có ADR); `.wasm` gzip-9 ≤1,90 MiB (cảnh báo 1,80 MiB).
- **Hướng tối ưu ưu tiên**: tách dữ liệu/feature-gate khỏi wasm; fast-path ASCII cho `std/text`; hoãn format `MsgId` tới khi lỗi; tái dùng buffer JSON/TOML/HTTP header; giảm clone `Value` ở opcode nóng; cache key bytecode bao gồm `VBC1`, hash compiler, `@cfg`, `vis.lock`/dep hash.
- **Tránh tối ưu mù**: mỗi thay đổi phải có A/B hoặc số đo trước/sau + log ngoài repo (`/home/ps/vislogs/bench-0.14/…`), ghi trung thực nhiễu/tải nền.

---

## 6. Kiểm chứng, chống flake & phát hành

1. **Shift-left đa nền**: cuối mỗi sóng `0.14-1..3` chạy cross-OS smoke nhẹ cho `net`/`fs`/`shell`/`time`/`plugin`/deep drop; test mode thread stack 1 MiB ngay Linux; chạy `vis-targets --wasm` trên Windows.
2. **Cổng CI bổ sung**: `.wasm` cảnh báo 1,80/fail 1,90 MiB + top-10 delta; R1 cảnh báo mềm 900 dòng (chặn cứng 1500); R8 khóa 37/40 (tăng ròng 0); schema validate `vis check --format json|sarif`, `vis lint --format json|sarif`, `vis test --junit`, `vis run --profile`.
3. **Một `bin/vis-release` máy trạng thái**: `preflight → stage → sign → verify → publish` như §2 sóng `0.14-6`; verify trong thư mục tạm sạch (không repo cwd) bằng pubkey nhúng; `visup` mirror cục bộ; smoke CLI/HTTP/plugin/LSP/REPL/WASI; chỉ publish khi stamp verify khớp HEAD.
4. **Rà bảo mật trước Freeze 3**: HTTP smuggling CL/TE, path traversal fs/web/compress, SSRF (IPv4-mapped IPv6, IP thập phân/hex, redirect về private, DNS rebinding, https→http), thoát `cap[*]`, diff `Cargo.lock`, grep 0 `unsafe`.
5. **Đồng bộ tài liệu/sổ**: tự sinh diff API-STD/MsgId `0.13 → 0.14` để viết upgrade guide 5 ngữ; `vis-state-check` khóa thêm `AGENTS.md`; `vis-docs-check`/`report-check`/`web-sync-check`/`decisions-index --check` chạy cuối mỗi đợt.

---

## 7. Ma trận edge-case bắt buộc

| Khu vực | Ca phải phủ |
|---|---|
| Drop / ref / weak | 50k lồng trên stack 1 MiB; tự chu kỳ A↔B; `weak.upgrade()` sau thu hồi trả `None`; gửi `ref` sang worker bị chặn `VS0508`; `size_of::<Value>() == 32` |
| `defer` | Early return `?`, break/continue nhiều block, trap trong thân, trap kép trong `defer`, huỷ/pending trong scope, LIFO |
| `stream` | `zip` dừng sớm không kéo dư; `take(0)` vô hạn 0 kéo; `flat_map` rỗng/nhiều; `try_*` short-circuit `Err` đầu |
| `select` / `std/sync` | Mọi nhánh sẵn sàng (fairness); kênh đã đóng; timeout 0/âm; arm thua không mất message buffered; unlock khi closure trap; pool đầy backpressure; WaitGroup done âm/kép |
| HTTP / TLS / SSRF | Slowloris header; body >limit ⇒ 413; keep-alive; client ngắt giữa SSE; SIGTERM khi request chậm quá drain deadline (force close); `::ffff:127.0.0.1`, `169.254.169.254`, `0.0.0.0`, DNS rebinding (nối đúng IP đã duyệt + giữ SNI), redirect private, `HTTP_PROXY`/`NO_PROXY`, CRLF header |
| Plugin ABI v3 | Vòng vô hạn hit fuel; xin RAM lớn hit memory_max; treo hit timeout; sát ngưỡng vẫn pass; thiếu cap fail-closed; 100 plugin lỗi liên tiếp host không rò/crash |
| Time/TOML | DST nhảy/lặp, năm nhuận, TZif v1–v4 cụt/hỏng POSIX footer, Windows/WASI thiếu TZDIR trả `Err` gợi ý, TOML local date/time/date-time round-trip |
| Đa nền/DX | UDP >buffer (65 535B + cắt Winsock), `ETXTBSY` exec song song, CRLF, UTF-8 lỗi/ZWJ emoji, REPL multiline/Ctrl-C/span thật, `vis fmt` idempotent, `vis run --profile` async main |

---

## 8. Rủi ro, fallback & quick win

### Rủi ro chính
1. **Phình phạm vi**: dễ trượt thành viết lại `Future`, `Iterator`, HTTP/2, DAP, `Decimal`, ViShell → giữ cứng P0/P1/P2, cắt P1 chưa xong sang `0.15.0` tại Freeze 2/3.
2. **Vỡ trần `.wasm` 2 MiB** (chỉ dư 70 629 B): làm ADR-050 + tách dữ liệu/feature-gate ngay `0.14-0`; fallback tách asset lazy-load; nâng trần cứng chỉ qua ADR cuối cùng.
3. **Deadlock/soundness cầu nối VM ↔ tokio/mio ↔ `std/sync`**: cô lập driver I/O bằng message-passing, closure-scoped lock, watchdog + leak counter; fallback giữ HTTP async đa kết nối với thread-affinity đơn cho VM.
4. **Breaking `Error`/`Result` ngoài ý muốn**: kiểm kê `0.14-0` + diff API-STD; fallback additive metadata/helper, không đổi chữ ký diện rộng.
5. **Lỗi nền tảng/WASI lộ muộn**: stack 1 MiB test trên Linux từ `0.14-0`, cross-OS smoke mỗi sóng, WASI Windows; fallback tzdb thiếu trả `Err` rõ, engine không enforce fuel thì fail-closed.
6. **Trần R8 37/40 / R1 971 dòng / soak nhiễu**: test mới vào `tests/<domain>/` + `#[path]`, tách `time_json.rs` sớm, soak tuần tự log ngoài repo.
7. **Lệch tài liệu/sổ & release tay**: khóa `AGENTS.md` trong `vis-state-check`, `bin/vis-release` preflight/verify.

### 5 quick win (1–2 ngày đầu sau khi phát hành `0.13.0`)
1. Đồng bộ `AGENTS.md` + mở rộng `bin/vis-state-check` kiểm chéo số liệu (hết drift `461/29`, `ABI_V2`).
2. Đo phân bổ `.wasm` và lên phương án lấy lại ≥150 KiB (cổng cảnh báo 1,80/fail 1,90 MiB).
3. Tách `time_json.rs` (971 → <600 dòng/tệp), thuần refactor.
4. Gom helper chống flake (`ETXTBSY`, ephemeral port) + test stack 1 MiB trên Linux; chạy lại `cargo test --workspace` 10 vòng.
5. Khung `bin/vis-release --dry-run/preflight` kiểm cây sạch/HEAD/VSIX/manifest/chữ ký — dùng được ngay cho chốt `0.13.0` và suốt `0.14.0`.

---

## 9. Việc cần Agent 0/chủ dự án chốt sớm

1. `v0.14.0` có phải bản cuối trước `1.0.0` hay giữ **`v0.15.0`** cho các quyết định ngôn ngữ nặng? *(Khuyến nghị: giữ `0.15.0`.)*
2. `ADR-043`: giữ **`Task[T]` eager + `select`** hay rewrite `Future[T]` lười ngay `0.14`?
3. `ADR-046`: `Error{message,source,span}` hiện có nên mở rộng thêm `kind`/`code`/`context` kiểu nào (trường bản ghi hay handle/heap) và chấp nhận mức breaking nào trên 216 hàm `Result`? *(Khuyến nghị additive tối đa.)*
4. `ADR-050`: ưu tiên tách catalog `MsgId` 5 ngữ/feature-gate khỏi `.wasm` giữ trần 2 MiB, hay cho phép nâng trần cứng qua ADR?
5. `ADR-051`: chốt **một** cú pháp attribute duy nhất (`@default` hay `#[default]`), và xác nhận hoãn ViShell full / DAP / HTTP/2 server / TLS server / `Decimal` / `Iterator` trait / named args toàn std sang `0.15`/`1.0`?
6. Soak 24h + fuzz 8h: chạy trong `0.14.0` (đề xuất của tham vấn) hay tiếp tục để dành cho mốc `1.0.0` như `ROADMAP` hiện hành? Nếu chưa chạy đủ phải ghi trung thực, không tuyên bố khống.
7. Time (theo góp ý chủ dự án): xác nhận đưa **kiểu thời gian hạng nhất + múi giờ/DST** lên **P0** của `0.14.0`; chốt phạm vi tối thiểu (có bắt buộc `ZonedDateTime`/`PlainDate`/`PlainTime` ngay `0.14` hay làm `Instant`/`DateTime`/`TimeZone` trước) và chính sách DST gap/fold mặc định.
