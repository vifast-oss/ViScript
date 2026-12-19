<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# KẾ HOẠCH `v0.13.0` — BẢN ĐẦY ĐỦ TÍNH NĂNG HƯỚNG `1.0.0` (phá vỡ tương thích có kiểm soát, chỉ tag `0.13.0`)

> **Trạng thái**: phân tích lại ngày 2026-12-19 (`VD-1006`). Kế hoạch này **thay thế phạm vi** của [`VD-1001`](DECISIONS.md) (kế hoạch cũ chỉ tập trung `ref[T]`/`weak[T]` và loại trừ quá nhiều thành phần thực tế). `v0.12.0` đã phát hành (tag `v0.12.0`, Release `Latest` 14 asset, web `build-20261219110823`); **`v0.13.0` chưa bump, chưa tag, chưa phát hành**.
> **Mục tiêu**: đưa ViScript tới **đủ tính năng thực tế như một bản `1.0.0`**, đủ công thái học, kiến trúc rõ ràng, thư viện chuẩn và công cụ hoàn chỉnh; vì chưa có chu kỳ ổn định thực tế nên chỉ đánh tag **`v0.13.0`**, không tuyên bố `1.0.0`.
> **Quyền chủ động phá vỡ tương thích**: theo chỉ thị chủ dự án ngày 2026-12-19, `0.13.0` **không cần tương thích mã nguồn, API, ABI hay định dạng của các bản cũ**. Được phép đổi ngữ nghĩa, xoá API trùng/legacy, đổi `Value`/opcode/ABI/lock/schema, gộp mô hình, làm lại docs nếu bản mới rõ và tốt hơn. **Không có `vis migrate`**; không giữ shim tương thích.
> **Giới hạn bất biến vẫn giữ**: 0 `unsafe` trong mã sản phẩm; không dependency Cargo ngoài chưa qua ADR; an toàn bộ nhớ/kiểu, tất định và parity interp↔VM↔WASI; fail-closed cho bảo mật/chữ ký/quyền; không hồi quy hiệu năng ngoài nhiễu; tài liệu 5 ngữ (`vi` gốc + `en/ja/zh/ko`); không retag `v0.1.0..v0.12.0`; không tuyên bố `1.0.0`.

---

## 1. Phân tích lại: vì sao phải mở rộng kế hoạch cũ

Kế hoạch cũ (`VD-1001`) chỉ có 4 sóng `0.13-0..0.13-3`, lấy `ref[T]`/`weak[T]` làm trọng tâm và **chủ động loại trừ** `datetime`/`instant`, `Future[T]`/`Iterator[T]`, cú pháp `select`, các module `std/*` mới, đồng thời vẫn giữ bất biến đóng băng `Value 32B`, `API-STD 461/29`, `VBC1 VERSION = 2`, `vis.lock` v4, `plugin ABI V2` và cấm `defer`/dependency mới. Cách đó phù hợp với bản vá `0.x` nhỏ, nhưng **không đủ cho mục tiêu "đủ tính năng như 1.0.0"**: nó để lại nhiều khoảng trống thực tế mà người dùng gặp ngay (tham chiếu/memory, async/iteration, thời gian/múi giờ, Unicode/text, collection/sync/testing, shell, async I/O, mạng, công cụ lint/debug/coverage, chẩn đoán 5 ngữ chưa kín, REPL còn lỗi trạng thái, API trùng lặp do ràng buộc đóng băng cũ).

Kế hoạch mới giữ **tinh thần "ADR trước, code sau"** và kỷ luật cổng máy của repo, nhưng đổi phạm vi thành **bản feature-complete cho `1.0` mang nhãn `0.13.0`**, được phép breaking có kiểm soát. Mọi hạng mục thiết kế đã được ghi trong [`docs/SPEC.md`](../docs/SPEC.md) §12 và [`docs/ViScript-thiet-ke.md`](../docs/ViScript-thiet-ke.md) (kiểu `path`, `ref/weak`, `Future/Iterator`, `datetime/instant`, `select`, `defer`, module `std/*`, ViShell, plugin ABI, gói, công cụ) đều được đưa vào kế hoạch hoặc phân loại rõ là non-goal có lý do, **không bỏ sót im lặng**.

### 1.1. Hiện trạng `v0.12.0` (điểm xuất phát)

- **Đã mạnh**: 24 crate / 5 tầng DAG, 0 `unsafe`; parser CST lossless + formatter; type system kiểm tĩnh có generic/trait/`dyn Trait`/enum/pattern exhaustive/`Option`/`Result`/`?`/`??`/`?.`/`let ... else`; `path`/`PathLike`; module v2.1 `/` + `pub`/`pub(pkg)` + facade; `vis.toml`/`vis.lock` v4 + MVS + 4 nguồn gói + chữ ký Ed25519; VM + interpreter parity; async `Task[T]` + `scope:` có cấu trúc + `chan[T]` rendezvous/đệm + `select_recv*/select_send*` dạng hàm; `cap[...]` + `--strict-caps` + Landlock Linux; stdlib **461 hàm / 29 module** (fs, path, str, list, map, json, time UTC, crypto, net TCP, http, sqlite, regex, csv, toml subset, ini, log, args, proc, term, ...); LSP/REPL/CLI khá rộng; package/release pipeline 3-OS + WASI + VSIX + web 5 ngữ.
- **Còn thiếu/half-baked thực tế** (kiểm chứng bằng `SPEC.md` §12, `docs/vi/han-che-ngon-ngu.md`, mã nguồn `crates/vis-types`, `vis-runtime`, `vis-cli`):

| Nhóm | Khoảng trống thực tế ở `v0.12.0` | Ảnh hưởng |
|---|---|---|
| Bộ nhớ/tham chiếu | `ref(expr)` bị hạ thành identity; `ref[T]`/`weak[T]` báo `VS0303`; chưa có ô nhớ chia sẻ/chu trình có chủ đích/weak | Closure không chia sẻ trạng thái, mô hình bộ nhớ chưa đủ cho đồ thị, cache, GUI/âm thanh, cấu trúc dữ liệu liên kết |
| Lập trình bất đồng bộ | Chỉ có `Task[T]`; chưa có `Future[T]` lười/`Iterator[T]` tổng quát/`for await`; `select` chỉ là 4 hàm cho kênh đồng kiểu; `proc`/`io` nhiều hàm trả `Err` trong frame async; chưa có `std/sync` (Mutex/RwLock/Once/WaitGroup) | Khó viết ứng dụng async nhiều nguồn (mạng+file+proc+timer), pipeline dữ liệu lười, huỷ/timeout nhất quán |
| Thời gian & dữ liệu | Không có kiểu `datetime`/`instant`/múi giờ; `std/time` chỉ epoch `int` ms UTC + helper UTC; `std/toml` từ chối date/time; chưa có timezone/DST | Ứng dụng thực tế cần lịch, log, nhắc hẹn, phân tích dữ liệu TOML/ISO-8601 |
| Văn bản & bộ sưu tập | `str` chỉ scalar Unicode (không grapheme/NFKC/casefold/collation); chưa có `std/text`; `std/coll` chưa có deque/heap/ordered/bitset; `std/stream` chưa có; `stream[T]` không có kênh lỗi rõ | Xử lý tiếng Việt/Unicode, báo cáo, thuật toán, pipeline dữ liệu còn phải tự viết |
| Mạng & I/O sản xuất | `std/net` chỉ TCP (không UDP/DNS); `http.serve` chạy tuần tự, không TLS server/graceful shutdown/giới hạn chuẩn; async chưa phủ `fs`/`proc`/`io`/`sqlite`; `cap[Env]` chưa được cưỡng chế; Windows `FsGuard` chỉ theo đường dẫn | Chưa đủ cho ứng dụng mạng/dịch vụ thực tế; mô hình quyền chưa kín |
| Ngôn ngữ & công thái học | Chưa có `defer`/labeled `break` có giá trị; `std.*` không nhận tham số có tên; `derives` chỉ `Eq/Show/Json` (thiếu `Ord`/`Hash`/`Default`); HOF trong thân generic còn carve-out; enum/record/`Error` còn vài điểm khó dùng | Mã thực tế phải viết dài, khó dọn tài nguyên, vướng giới hạn generic/derive |
| Thư viện chuẩn & shell | Thiếu `std/text`, `std/coll`, `std/stream`, `std/sync`, `std/testing`, `std/shell`, nén (gzip/zip), BLAKE3; ViShell còn `$x`/`$env.NAME`/`^cmd`/`&` báo `VS0604/VS0605/VS0606`, job control mới là thiết kế | Chưa đủ "pin tròn" cho ứng dụng thực tế; shell chưa dùng được hằng ngày |
| Công cụ & chẩn đoán | Chưa có linter (`vis lint`), coverage/property/snapshot test, debugger/profiler; log/chẩn đoán từ vựng còn fallback, trap/off-catalog chưa 5 ngữ; REPL còn lỗi trạng thái khi đột biến trong `if`/`for`/biểu thức; formatter mới ở mức chuẩn hoá whitespace | Trải nghiệm dev chưa đủ cho 1.0; lỗi khó hiểu ở non-Vi; khó debug/tối ưu |
| Gói/ABI/ổn định | Plugin ABI V2 tĩnh; `vis.lock`/VBC1/`Value`/API bị đóng băng trong khi nhiều cấu trúc cần đổi cho `ref`/async/time; chưa có bộ kiểm tải dài 24h/8h trên commit phát hành | Kiến trúc bị khoá bởi tương thích cũ; chưa có bằng chứng ổn định dài hạn |

### 1.2. Kết luận phân tích

`v0.13.0` không nên là “bản thêm `ref/weak` + vài tool”. Nó nên là **bản hoàn thiện nền tảng ngôn ngữ** theo 8 trục: (1) ngữ nghĩa/bộ nhớ, (2) kiểu/lỗi/công thái học, (3) async/đồng thời/iteration, (4) thời gian–dữ liệu–văn bản, (5) thư viện chuẩn thực dụng, (6) nền tảng/mạng/bảo mật, (7) công cụ phát triển, (8) hiệu năng/ổn định/phát hành. Các trục này liên kết chặt: `ref/weak` mở đường cho `std/sync`/collection; `Future/Iterator/stream` mở đường cho async I/O; `datetime` mở đường cho TOML/time/log; linter/LSP/coverage dựa trên AST/HIR mới. Vì vậy thứ tự thực hiện phải qua cổng ADR và không nhảy cóc.

---

## 2. Nguyên tắc & chính sách phá vỡ tương thích

1. **Feature-complete theo nghĩa 1.0, nhãn 0.13.0**: mọi thành phần được xem là “phải có” ở §3 phải có mã + test + tài liệu 5 ngữ + LSP/REPL/CLI tương ứng. Sau khi hoàn tất, `SPEC.md` §12 chỉ còn **non-goal tường minh**, không còn hàng “chưa triển khai” cho tính năng đã hứa.
2. **Phá vỡ có kiểm soát**: không giữ shim/compat cũ, không `vis migrate`. Mọi breaking change ghi một mục trong `CHANGELOG.md` + `docs/vi/nang-cap-0.12-len-0.13.md` + bảng ở §8; test/golden/docs/web/reference/API-STD được sinh lại từ nguồn mới, không giữ test cũ để “cho xanh” hình thức.
3. **Bất biến kỹ thuật mới (thay bất biến đóng băng cũ)**:
   - 0 `unsafe` trong mã sản phẩm; mọi dependency Cargo phải qua ADR: ưu tiên crate đã có trong workspace (`sha2`, `unicode-normalization`, `rustls`, `ring`, `flate2`, `rusqlite`, `rustix`, `mio`, `h2`, `webpki-roots`), thuần Rust, license MIT/Apache, build được WASI nếu dùng trong lõi, không kéo `unsafe` vào crate cấm.
   - **Không đóng băng** `API-STD = 461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4 nếu ADR chứng minh cần đổi; nhưng phải chốt giá trị mới một lần trước khi vào `0.13-7`, cập nhật toàn bộ máy kiểm/reference/plugin/visup/serializer, và ghi số đo (`size_of`, hệ số bộ nhớ) trung thực.
   - Giữ nguyên các luật chất lượng: R1 ≤1500 dòng/tệp (0 tệp `src/` >1.000 trừ khi ADR cho phép và vẫn ≤1.500), R8 ≤40 tệp test cấp 1 (điều chỉnh có lý do nếu cần), commit tiếng Việt có dấu tách `[ST-###]`/`[ST-00]`, không sửa `agent/archive/**`, không retag `v0.1.0..v0.12.0`.
   - Mọi tính năng ngôn ngữ phải **parity interp↔VM** (và WASI khi áp dụng), tất định trong lập lịch/khởi tạo/ánh xạ, không panic Rust ở đầu vào người dùng, chẩn đoán 5 ngữ.
4. **API/stdlib sạch, không trùng**: mỗi nhu cầu có một API chuẩn; xoá/đổi tên API trùng hoặc khó dùng (ví dụ `fs.read_bytes`/`read_raw`, `proc.run` map/`ProcOut`, các biến thể HTTP lệch kiểu trả về) theo ADR-038; `std.*` thống nhất quy ước tham số có tên/mặc định và trả `Result` cho lỗi dự kiến, trap chỉ cho bất biến.
5. **ADR trước, mã sau**: mỗi nhóm thay đổi lớn có ADR được `ACCEPTED` + cập nhật `SPEC`/`SPEC-lex`/`COMPATIBILITY`/`docs/vi/han-che-ngon-ngu.md` trước khi sửa mã sản phẩm. Trong lúc chờ, chỉ được viết spike thử trong nhánh riêng, không merge vào `main`.
6. **Một nguồn sự thật cho máy kiểm**: `agent/API-STD.txt`, `agent/API-CODES.txt`, `agent/API-VBC1.txt`, `docs/SPEC.md`, test conformance/fixture, tài liệu 5 ngữ, `R203+`/journal đều đối chiếu được bằng lệnh trong §10.

---

## 3. Bản đồ năng lực đích của `0.13.0` (kiểm kê “đủ như 1.0.0”)

> Bảng dưới chia **12 nhóm A–L** theo **8 trục** ở §1.2; mỗi nhóm có ít nhất một sóng và tiêu chí xong.

| Trục | Hiện có (`v0.12.0`) | Bổ sung/hoàn thiện bắt buộc trong `0.13.0` | Sóng |
|---|---|---|---|
| **A. Ngôn ngữ lõi** | Thụt lề, NFC, kiểu tĩnh, generic/ràng buộc, trait/`dyn`, enum/pattern exhaustive, closure, `Option`/`Result`/`?`/`??`/`?.`/`let...else`, `for/while/loop/if/match/scope`, `async`/`await`/`spawn`, `cmd`/shell | `defer` dọn tài nguyên LIFO; labeled `break`/`continue` + `break value` (nếu ADR); `for await` + iterator protocol; tham số có tên/mặc định thống nhất cho `std.*` và method; cải thiện suy kiểu generic/HOF, bỏ carve-out treo; `derives Ord/Hash/Default` (và trait chuẩn cần thiết); kiểm tra tràn/units/range nhất quán; xoá cú pháp/API legacy gây khó hiểu | 0.13-1/2/3 |
| **B. Bộ nhớ & giá trị** | RC + CoW, `Value` 32B, `CycleTracker` forge, closure capture chỉ đọc, `SendValue`/`SharedChan`, worker riêng heap | `ref[T]`/`weak[T]` thật (ô nhớ heap + borrow động có chẩn đoán), chu trình qua `ref`/phá `weak`, `ref(x)` thay identity, thao tác `get/set/upgrade` ergonomic, `Show`/`eq`/`clone`/`match`, quy tắc `Send`/worker/WASM, dọn chu trình/rò rỉ có test dài; `defer` phối hợp cleanup | 0.13-1 |
| **C. Hệ kiểu & lỗi** | `int/float/bool/char/str/bytes/path/size/duration/percent/Span`, `list/set/map/stream`, `Option/Result/Error`, generic/trait/`dyn`, `derives Eq/Show/Json` | Kiểu `instant`/`datetime`/`timezone` (tích hợp §D); trait/derive mở rộng (`Ord`, `Hash`, `Default`, có thể `Display`/`Serialize` nếu ADR); thống nhất `Error`/`AnyError` + lỗi có ngữ cảnh/kind rõ; error propagation `?` với chuyển đổi; hoàn thiện generic inference/associated types nếu cần cho Iterator; chẩn đoán kiểu/borrow/time/async đầy đủ 5 ngữ | 0.13-1/2/4 |
| **D. Thời gian & dữ liệu** | `std/time` UTC epoch ms; JSON/CSV/TOML subset/INI/base64/hex/bit/bytes; regex-lite | `instant` (đơn điệu), `datetime` (ngày-giờ + offset/múi giờ), `duration` nhất quán; `std/time` đầy đủ (now, format/parse RFC3339/ISO-8601, arithmetic, timezone IANA/DST, week/start-of, sleep async-aware); `std/toml` date/time đầy đủ; format JSON/TOML ổn định; nén gzip/zlib/zip; `std/crypto` bổ sung BLAKE3/hash cần thiết; Unicode/text §E; không thêm module trùng `std/fmt` (giữ module chuyên biệt + helper) | 0.13-4 |
| **E. Văn bản & collection** | `std/str` 61 hàm scalar; list 55, map 14, set 13 nội tại; stream 8 phương thức; math 44; regex-lite | `std/text`: grapheme/casefold/NFKC/NFD/collation/word-break/tokenize (dùng crate đã có `unicode-normalization` + thêm crate qua ADR); `std/regex` nâng Unicode/đầy đủ hơn (hoặc nêu giới hạn chính thức); `std/coll`: deque/priority queue/ordered map/ordered set/bit set (hoặc mở rộng có kiểu); Iterator/Stream adapters đầy đủ + lazy pipeline; `std/testing` có snapshot/property/helper | 0.13-2/4/5 |
| **F. Bất đồng bộ & đồng thời** | `Task[T]`, `scope:`, `spawn`, `chan[T](0/n)`, timeout/select dạng hàm, `Task.cancel/await_timeout`, `task_all/race`, worker M:N, WASI đơn luồng | `Future[T]` lười + `Task[T]` đã spawn (hoặc hợp nhất có ADR); `Iterator[T]`/`Iterable` + `for await`; `select { ... }` nhiều kênh/future/timer khác kiểu, guard/else/timeout; huỷ lan truyền scope/task/stream; `std/sync` (Mutex/RwLock/Once/WaitGroup/Semaphore/Atomic nếu ADR); async hoá `fs`/`proc`/`io`/`sqlite`/`net`/`http`; đảm bảo `--workers >1`/WASM semantics rõ | 0.13-3 |
| **G. Thư viện chuẩn thực dụng** | 29 module, 461 hàm; thiếu module thiết kế; `net` TCP; `http` client/server; `sqlite`; `proc`; `fs`; `io`; `env`; `term`; `log` | Thêm `std/text`, `std/coll`, `std/sync`, `std/testing`, `std/shell`, `std/compress` (tên theo ADR-039); hoàn thiện `std/net` UDP/DNS/TLS client-server? (TLS server/HTTP server async+cấu hình), `std/http` server sản xuất (async/concurrency, graceful shutdown, TLS nếu ADR), `std/fs` quyền/metadata/watch/atomic, `std/proc` async/PTY nếu ADR, `std/io` async stdin/line, `std/sqlite` async/thread-safe, `std/env` cap[Env], `std/log` timestamp/rotate? (tối thiểu đủ) | 0.13-5 |
| **H. Hệ thống, quyền & bảo mật** | cap[Dir/File/Net/Proc/Env/Term]; strict-caps mặc định; Landlock Linux; Windows path guard; sandbox; plugin ABI V2; visup signed | Cưỡng chế đầy đủ `cap[Env]`/`cap[Term]` (hiện hở), mở rộng cap cho UDP/DNS/TLS/HTTP server, kiểm tra quyền trong LSP/plugin/host; hardened Windows path identity/xử lý symlink; WASI parity/ghi rõ giới hạn; plugin ABI v3 ổn định + tài liệu + test tương thích trong dòng mới; secret/redaction/log; audit dependency/supply-chain; kiểm chứng sandbox 3-OS/Linux | 0.13-5/7 |
| **I. Công cụ & DX** | `vis run/check/fmt/test/bench/doc/explain/lsp/repl/watch/bundle/doctor/cache/plugin/new/init/sync/add/remove/update/completion/fix`; LSP nhiều method; REPL `:doc`; VS Code | `vis lint` (static analysis, rule config, quickfix); `vis fmt` canonical/ổn định hơn (wrap, normalize-use mặc định hoặc tuỳ chọn rõ); LSP đầy đủ: diagnostics 5 ngữ (gồm lexical + trap), rename xuyên file, code actions, semantic tokens full, call/type hierarchy nếu ADR, format/inlay/signature/symbol/doc link; REPL sửa lỗi trạng thái đột biến trong `if`/`for`/biểu thức + `:load`/lịch sử/multiline/`debug`; test runner snapshot/property/coverage/tags/shard/parallel; `vis bench` baseline/compare; `vis debug`/profiler hoặc DAP VS Code (ADR); `vis doc` song ngữ/5 ngữ + cross-ref; package manager gọn/shape mới, lock/ABI mới, trải nghiệm lỗi 5 ngữ; VS Code syntax+grammar+LSP/debug | 0.13-6 |
| **J. ViShell / chế độ lệnh** | Parser `CmdCST`; `cmd` có `--help`; nhiều phần VS1 (`$x`, `$env`, `^cmd`, `&`, job control, lịch sử) chưa xong (`VS0604/5/6`) | Hoàn thiện chế độ lệnh cho mục tiêu thực tế: biến phiên `$x`, `$env.NAME`, `^cmd`/allowlist, chạy nền `&` + job control (`jobs/fg/bg/kill`) trên POSIX/Windows theo host, pipeline lỗi/exit code, heredoc/redirection? (theo ADR), `cmd` libs `std/shell`, REPL/shell dùng chung state; hoàn thiện hoặc cắt bỏ tính năng nếu ADR quyết non-goal | 0.13-5/6 |
| **K. Đa nền tảng & ổn định** | Linux x86_64 Tier 1, Windows x86_64 Tier 1, macOS arm64 Tier 1, WASI `wasm32-wasip1` (390/390, 30/30, 404×2), wasm32-unknown-unknown cargo check; soak 10 vòng + fuzz ngắn | Giữ 3-OS + WASI; bổ sung test mới cho mọi feature trên interp/VM/WASI; benchmark trước/sau với guard ≤2% (trừ thay đổi có ADR + đo); leak/cycle/concurrency stress; fuzz parser/lex/bytecode/cache/HTTP/TOML/JSON/ref; **soak 24h + fuzz 8h dài** làm bằng chứng ổn định (hoặc ghi rõ phần chưa chạy nếu chủ dự án rút thời gian; mục tiêu mặc định là chạy đủ) | 0.13-7 |
| **L. Tài liệu & phát hành** | docs 5 ngữ, web động, upgrade guide, 14 asset Ed25519, release Latest, deploy web | Viết lại tài liệu đúng 0.13.0 (5 ngữ, mọi module/kiểu/công cụ), `nang-cap-0.12-len-0.13.md`, CHANGELOG/COMPATIBILITY/SPEC/README/web, API-STD/API-CODES/VBC1/plugin ABI/lock tái sinh, VSIX, 14 asset ký, tag annotated `v0.13.0`, push, Release Latest, E2E live, deploy web; **không tag 1.0.0** | 0.13-8 |

> Ghi chú: bảng trên là **hợp đồng phạm vi**; nếu một mục bị ADR loại khỏi 0.13.0 vì lý do kỹ thuật rõ ràng, phải ghi `VD` mới + non-goal trong `SPEC.md` §12 và cập nhật bảng này; không được âm thầm bỏ.

---

## 4. ADR bắt buộc trước khi code (`0.13-0`)

> **Sửa lỗi số hiệu**: `docs/adr/` đã có `ADR-034-http-keep-alive-chunked.md`; kế hoạch cũ ghi `ADR-034-ref-weak` là trùng số. Các ADR mới bắt đầu từ **ADR-035**.

| ADR | Chủ đề | Nội dung phải chốt | Khuyến nghị nghiên cứu |
|---|---|---|---|
| **ADR-035** | Mô hình bộ nhớ & `ref[T]`/`weak[T]` | Chọn A (ô nhớ heap + borrow động) / B (kiểm soát tĩnh) / C (identity); cú pháp tạo/đọc/ghi/nâng cấp (`r.get()/set()` hay property/auto-deref), `weak[T]` -> `Option[ref[T]]`; bố cục `Value` (có thể bỏ 32B nếu hợp lý, ghi số đo/size_of); chu trình + thu hồi (`CycleTracker`/weak); `Show`/`eq`/`clone`/pattern/`match`; `Send`/worker/WASM; lỗi borrow (Result/trap/chẩn đoán); `ref(x)` thay identity; `defer` tương tác cleanup | **A** (ô nhớ heap `RefCell`-style + handle, giữ `Value` 32B nếu nhét vừa hoặc tăng có đo); ưu tiên phương thức rõ ràng `get/set/upgrade` thay toán tử ma thuật nếu không chứng minh được ergonomics tốt; bỏ hẳn identity cũ |
| **ADR-036** | Async, `Future`/`Task`, `Iterator`/`Stream`, `select`, huỷ | Phân biệt `Future[T]` lười vs `Task[T]` đã spawn (hoặc chọn hợp nhất có lý do); `async fn` trả gì; `await`/`for await`; trait `Iterator[T]` (`next() -> T?`) và `Iterable`; quan hệ `stream[T]`/`Iterator`; kênh lỗi của stream/pipeline (`stream[Result[T, Error]]` hay `Result[Stream, Error]`); `select {}` nhiều kiểu + guard/else/timeout; lan truyền huỷ/timeout/scope/worker/WASM; lỗi task (`VS0506`) | `Future` lười + `Task` spawn; `Iterator[T]` trait lõi; `for await`; stream fallible rõ bằng `Result`; `select` khối có `else`/timeout, tất định theo seed/thứ tự |
| **ADR-037** | Thời gian, múi giờ & định dạng | Kiểu `instant` (đơn điệu) / `datetime` (civil + offset/zone) / `timezone`; `duration` sẵn có; chính sách tzdb (bundled dữ liệu IANA nhỏ hay host/system; phiên bản tzdb; WASI không có tzdb); mơ hồ DST (fold/gap); parse/format RFC3339/ISO-8601; tương tác TOML datetime & JSON/log; clock wall/monotonic; `sleep` async-aware | `instant`+`datetime` là kiểu built-in hoặc nominal std; timezone offset UTC+fixed + IANA tzdb đóng gói compact (hoặc feature ADR) để hành vi tất định; TOML datetime dùng đúng kiểu; `time.now` wall luôn qua host |
| **ADR-038** | Hệ kiểu, lỗi & công thái học | `defer` (phạm vi, thứ tự LIFO, tương tác `return`/`break`/trap/`Result`), labeled `break/continue` + `break value`; tham số có tên/mặc định cho `std.*`/method; `derives Ord/Hash/Default` (và trait chuẩn cần thiết); cải thiện generic/HOF-in-generic (bỏ carve-out hoặc đặc tả rõ kiểm tại instantiate); thống nhất `Error`/`AnyError` (record vs trait), `?` chuyển lỗi; quy ước API trả `Result`/`Option`/trap; xoá API trùng (fs/proc/http/stream) | `defer` LIFO trong scope, chạy khi thoát bình thường/return/break/continue/Err; label + `break value`; named args cho stdlib (hoặc lý do không); `Ord/Hash/Default` derive; giữ `Result` là chuẩn, không thêm exception; API `fs.read_bytes -> bytes`/`write_bytes(bytes)`, `proc` trả `ProcOut` rõ, HTTP thống nhất `HttpResp`/`Result` |
| **ADR-039** | Thư viện chuẩn, mạng, capability & dependency | Danh sách module mới (`std/text`, `std/coll`, `std/sync`, `std/testing`, `std/shell`, `std/compress`…), API chuẩn, không trùng; `std/net` UDP/DNS/TLS client/server, `std/http` server async/concurrent/graceful/TLS, async I/O cho fs/proc/io/sqlite; `cap[Env]`/`cap[Term]` cưỡng chế; Windows handle/path security; WASI fallback; chính sách dependency mới (thuần Rust, license, WASI, audit) | Ưu tiên dùng crate đã có trong workspace; thêm tối thiểu crate đã audit cho Unicode grapheme/IDNA/tzdb/regex/nén nếu cần; giữ `std.*` một quy ước; `http` server TLS dùng rustls đã có; mọi I/O blocking có đường async hoặc trả `Err` rõ, không block scheduler |
| **ADR-040** | Công cụ, REPL, LSP, ABI & đóng gói | Phạm vi `vis lint` + rule config, `vis fmt` canonical, LSP full methods (diagnostics 5 ngữ, rename, code actions, semantic tokens, call/type hierarchy…), sửa REPL state semantics, test runner snapshot/property/coverage, debugger/profiler/DAP (chọn mức), ViShell hoàn thiện hay cắt phần VS1, plugin ABI v3, lock/schema mới, quy trình phát hành `0.13.0` | Làm `vis lint` + REPL fix + LSP diagnostics/actions + coverage trước; debugger DAP/profiler theo sau trong cùng 0.13-6 nếu đủ thời gian, nếu không ghi rõ non-goal ở §11; ABI v3 + lock v5 (nếu đổi schema) chốt cùng release |
| **ADR-041** *(khi cần)* | ViShell & chế độ lệnh | Phạm vi VS1: `$x`/`$env.NAME`, `^cmd`, `&` + job control, redirection/heredoc, tương tác POSIX/Windows/WASI, `std/shell`; cắt bỏ phần không đạt chuẩn để không treo `VS0604/5/6` | Hoàn thiện phần cốt lõi dùng được hằng ngày (biến, env, pipeline, exit code, `^`, nền/job cơ bản trên POSIX; Windows theo process group; WASI rõ giới hạn); API shell trong `std/shell` |

**Cổng `0.13-0`**: các ADR trên được `ACCEPTED` (ghi `VD`), cập nhật `docs/SPEC.md`/`docs/SPEC-lex.md`/`docs/COMPATIBILITY.md`/`docs/vi/han-che-ngon-ngu.md` + bản dịch lõi 5 ngữ, tạo danh sách breaking changes, tạo “feature-complete checklist” ở §3 thành danh sách công việc máy kiểm được; chưa đổi code sản phẩm.

---

## 5. Các sóng triển khai `0.13.0`

> Mỗi sóng phải giữ `main` xanh bằng `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/loader/run-path, cộng clippy workspace `-D warnings`; thay đổi kiểu/ngữ nghĩa phải cập nhật `docs/SPEC.md`, test conformance, LSP/REPL/fmt docs 5 ngữ và `API-STD`/`API-CODES` khi đổi bề mặt. Không mở code tính năng trước khi ADR liên quan được chấp nhận.

### Sóng `0.13-0` — ADR, đặc tả & chốt phạm vi (P0, chặn mọi sóng sau)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-0a` | Viết & chốt `ADR-035` (memory/ref/weak), `ADR-036` (async/Iterator/select), `ADR-037` (time), `ADR-038` (type/error/ergonomics), `ADR-039` (stdlib/host/deps), `ADR-040` (tooling/ABI/release), `ADR-041` (ViShell nếu tách) | Từng ADR `ACCEPTED`, có phương án bị loại, rủi ro, rollback, chi phí; Agent 0/chủ dự án chốt các mục Q ở §9 |
| `0.13-0b` | Cập nhật SPEC/SPEC-lex/COMPATIBILITY/han-che-ngon-ngu + tài liệu 5 ngữ: kiểu mới, cú pháp mới, mã chẩn đoán mới, chính sách breaking/no-migrate, đánh số VBC1/ABI/lock mới; lập bảng “feature-complete checklist” | `vis-docs-check`/`state-check`/`web-sync-check` PASS; SPEC §12 chỉ còn non-goal; không đổi code sản phẩm |
| `0.13-0c` | Thiết kế dữ liệu kiểm chứng: ma trận test cho 3 trục (interp/VM/WASI, 3-OS), kế hoạch fuzz/soak 24h/8h, tiêu chí benchmark, quy trình cập nhật API/reference/docs 5 ngữ | Kế hoạch kiểm chứng được duyệt trong `JOURNAL` hoặc `KE-HOACH`; 0 code sản phẩm |

### Sóng `0.13-1` — Bộ nhớ, `ref[T]`/`weak[T]`, `defer` & ổn định giá trị

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-1a` | Lõi runtime/kiểu `ref[T]`/`weak[T]`: `Value`/ô nhớ heap, cấp phát/giải phóng, `Ty::Ref`/`Ty::Weak`, lower/tyck (`ref(x)`, `ref[T]`, `weak[T]`), thay `VS0303` bằng chẩn đoán thật, bỏ identity cũ | Test unit + red-before; `vis check`/`run` parity interp/VM; `Value` layout/size đo & ghi tài liệu; 0 `unsafe`; clippy sạch |
| `0.13-1b` | Thao tác & ergonomics `ref`/`weak`: `get`/`set`/`replace`/`upgrade` (hoặc cú pháp ADR chốt), `Show`/`eq`/`clone`/pattern/`match`; lỗi borrow rõ ràng; `weak` hết sống trả `None`; chu trình `ref` + phá `weak`; test rò rỉ/chu trình dài | Test `lang_it`/`sem` mới PASS interp+VM; `weak` phá vòng PASS; 0 rò rỉ trong test lặp; chẩn đoán 5 ngữ; `vis-diff 100k lech=0` |
| `0.13-1c` | `defer` + labeled `break/continue`/`break value` (theo ADR-038): lower/HIR/interp/VM/fmt/LSP; kiểm phạm vi/LIFO/tương tác `return`/`Err`/trap/`scope`/`ref` cleanup | Test mọi nhánh thoát PASS interp≡VM; fmt idempotent; LSP hiểu từ khoá mới; docs 5 ngữ |
| `0.13-1d` | `Send`/worker/`spawn`/`scope`/`chan`/WASM cho `ref/weak`: quy tắc `Send`, cấm chia sẻ ngầm, `SharedValue`/shared cell nếu ADR chốt; test `--workers >1`, WASI (không thread) và đa nền tảng | Test worker/WASM/3-OS PASS; WASI sem/suite/conformance không hồi quy; ghi rõ giới hạn |

### Sóng `0.13-2` — Hệ kiểu, công thái học ngôn ngữ & xử lý lỗi

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-2a` | Tham số có tên/mặc định thống nhất cho `std.*`/method (nếu ADR chốt), kiểm tĩnh và LSP/signatureHelp; `derives Ord/Hash/Default` (và trait chuẩn theo ADR) cho type/enum/generic, kiểm `float`/`fn` không so được | Test type/gen/lang; LSP hover/signature; docs 5 ngữ; parity interp/VM |
| `0.13-2b` | Hoàn thiện generic/HOF: bỏ carve-out “HOF trong thân generic không kiểm lại”, chọn một quy tắc kiểm tại instantiation/định nghĩa rõ ràng; sửa lỗi suy luận kiểu container/closure/Option/Result; test âm/dương; cập nhật `docs/vi/han-che-ngon-ngu.md` §2 | Không còn test nào phải nới kiểu hình thức; `vis check` báo lỗi rõ; các ca generic cũ chuyển sang kỳ vọng mới; docs 5 ngữ |
| `0.13-2c` | Thống nhất mô hình lỗi: `Error`/`AnyError`/trait `Error`, `?` chuyển đổi, error context/kind rõ, trap vs `Result`; thêm helper std cần thiết; rà toàn bộ API trả lỗi theo nguyên tắc mới | Audit toàn bộ API-STD mới: mọi lỗi dự kiến là `Result`/`Option`; trap chỉ bất biến; docs/explain 5 ngữ; test chuyển đổi lỗi |
| `0.13-2d` | Dọn API trùng/khó dùng theo ADR-038: `fs` bytes/raw, `proc` return, `http` response, `path`/`PathLike`, alias legacy; tạo bảng migration breaking trong `CHANGELOG`/upgrade guide (không `vis migrate`) | API-STD mới được sinh lại, reference 5 ngữ khớp; test cũ được viết lại hoặc xoá có chủ đích; gate/diff xanh |

### Sóng `0.13-3` — Async, `Future`/`Task`, `Iterator`/stream, `select`, đồng thời

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-3a` | `Future[T]` lười + `Task[T]` (theo ADR-036), `async fn`/`impl`/`trait`/`cmd`, `await`, `for await`; transition semantics; huỷ/timeout/`scope` lan truyền; `task_all/race` cập nhật theo mô hình mới | Test async hiện có được port; test huỷ/timeout/join; interp≡VM≡WASI; `--workers >1`; docs 5 ngữ |
| `0.13-3b` | `Iterator[T]`/`Iterable` trait lõi + cài đặt cho list/set/map/bytes/str/stream/range; `.lazy()`, adapter (`map/filter/filter_map/flat_map/take/skip/take_while/drop_while/enumerate/zip/chain/chunk/windows/group_by/sort_by/uniq/collect/reduce/sum/min/max` — thống nhất bộ hiện có); `stream[T]` lỗi rõ qua `Result` (ADR-036); `for` dùng iterator protocol; `for await` trên async iterator/stream | Test iterator/stream/lazy; không rò rỉ nguồn; parity interp/VM; hiệu năng pipeline không hồi quy >2%; docs 5 ngữ |
| `0.13-3c` | Cú pháp `select { ... }` (nhiều `Chan[T]` khác kiểu, `Future/Task`, timer/timeout, `else`, guard, huỷ); giữ/thay 4 hàm `select_recv*/select_send*` theo ADR (xoá trùng nếu có cú pháp mới) | Test tất định nhiều kịch bản (W=1/4, đóng kênh, timeout, rỗng, deadlock `VS0505`); fmt/LSP/hover/docs 5 ngữ; parity interp/VM/WASI |
| `0.13-3d` | `std/sync`: Mutex/RwLock/Once/WaitGroup/Semaphore/Atomic (mức theo ADR), tích hợp `ref`/worker/WASM; test đua/không deadlock; hoàn thiện `scope`/`chan`/scheduler fairness; benchmark async | Test stress/đa worker PASS; 0 deadlock/race trong test; WASI rõ giới hạn; tài liệu 5 ngữ |

### Sóng `0.13-4` — Thời gian, dữ liệu, văn bản, nén

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-4a` | `instant`/`datetime`/`timezone`/`duration` (ADR-037): types/lower/tyck/runtime/VM/interp/WASM; `std/time` mới (now, monotonic, format/parse RFC3339/ISO-8601, add/sub/compare, weekday/week, start-of, timezone conversion, DST fold/gap, sleep async); host clock/wall timezone tzdb | Test lịch, leap day, DST, timezone, parse/format, WASI/host thiếu; parity interp/VM; docs 5 ngữ; TOML/JSON dùng đúng kiểu |
| `0.13-4b` | Nâng `std/toml` hỗ trợ offset date-time/local date-time/local date/local time đúng RFC/TOML; encode/decode round-trip với `datetime`; bổ sung format/parse JSON an toàn (số lớn, depth, key order) nếu cần; `std/compress` gzip/zlib/zip (read/write, trần chống zip-bomb, streaming); `std/crypto` BLAKE3 (nếu ADR chấp thuận) | Test round-trip/Toml/TZ/zip bomb; fuzz TOML/JSON; docs 5 ngữ; không thêm dependency chưa duyệt |
| `0.13-4c` | `std/text`: grapheme, casefold, NFC/NFD/NFKC/NFKD, normalization, word/normalization helpers, collation/locale cơ bản, tokenize?; nâng `std/regex` Unicode/khả năng thực dụng (hoặc giới hạn tài liệu hoá); kiểm tra chuỗi tiếng Việt + emoji + combining | Test Unicode/tiếng Việt/emoji; fuzz text; hiệu năng không hồi quy; docs 5 ngữ; WASI parity |
| `0.13-4d` | `std/coll`: deque, priority queue/heap, ordered map/set, bit set (chọn built-in hay generic type theo ADR); bảo đảm thứ tự/độ phức tạp/`Hash`/`Ord`; bench/soak; tài liệu + LSP/method sugar nếu có | Test thuộc tính/độ bền; bench guard ≤2%; docs 5 ngữ; parity interp/VM/WASI |

### Sóng `0.13-5` — Thư viện chuẩn thực dụng, mạng, I/O async, host/capability, shell

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-5a` | Async I/O cho `std/fs`/`std/proc`/`std/io`/`std/sqlite`: đường async không block scheduler, API rõ (hoặc `async` method/function theo ADR-039); `fs` bổ sung metadata/permission/atomic/write/watch (mức ADR); `proc.spawn` async/stream/PTY nếu ADR; `io` stdin/line async | Test frame async không block scheduler; timeout/cancel; 3-OS/WASI (phần hỗ trợ); docs 5 ngữ |
| `0.13-5b` | Mạng & HTTP sản xuất: `std/net` UDP + DNS + TLS (client đã có, bổ sung API hợp nhất), `std/http` server async/đa kết nối/graceful shutdown/TLS cấu hình/giới hạn chuẩn; `cap[Net]` mở rộng UDP/DNS/TLS/HTTP; test loopback/TLS/keep-alive/pipelining/timeout; không mở mạng ngoài cap | Test mạng local/TLS; fuzz HTTP; 3-OS pass; docs 5 ngữ; an toàn SSRF/timeout/limits |
| `0.13-5c` | `std/testing`: assert giàu thông tin (đã có), snapshot, property test/generator, fixture/temp env, mock host tối thiểu; `std/shell` + ViShell VS1: `$x`/`$env`, `^cmd`, `&` + job control POSIX/Windows, pipeline exit code, redirection/heredoc nếu ADR, `cmd` stdlib dùng được | Test test-framework/shell/PTY nếu có; `$x`/`$env`/`^`/`&` không còn `VS0604/5/6` cho phần đã chốt; docs 5 ngữ |
| `0.13-5d` | Quyền & bảo mật: cưỡng chế `cap[Env]`/`cap[Term]` (hiện hở), rà mọi host call đều qua cap; cải thiện Windows path/symlink identity nếu khả thi; plugin ABI v3 + tài liệu/host tests; secret/log hygiene; audit dependency & supply chain; WASI capability rõ ràng | Test cap âm/dương toàn bộ module; sandbox/Landlock/Windows tests; docs bảo mật 5 ngữ; không hồi quy |

### Sóng `0.13-6` — Công cụ, trải nghiệm nhà phát triển & hệ sinh thái

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-6a` | `vis lint` (static analysis + rule config + exit code + JSON + quickfix/LSP), bổ sung rule thực tế (unused, must_use, unreachable, pattern, style, security); `vis fmt` canonical/ổn định (wrap/line-length option, normalize-use rõ ràng, idempotent, comment-preserving); cập nhật `vis check --fix`/docs | Test linter/fmt; cấu hình `vis.toml`; LSP codeAction; docs 5 ngữ; `gate --fast` xanh |
| `0.13-6b` | LSP hoàn chỉnh: diagnostics 100% 5 ngữ (gồm lexical + trap catalog), semanticTokens full, inlay, signature, rename xuyên file, code actions, call/type hierarchy (theo ADR), go-to package/std, document symbol, workspace symbol; test LSP toàn diện; VS Code extension update | Test LSP mới PASS; `docs/vi/lsp-jsonrpc.md` 5 ngữ/đối chiếu; `vis-vscode-check`/VSIX; không phá protocol chuẩn |
| `0.13-6c` | REPL sửa lỗi trạng thái đột biến trong `if`/`for`/biểu thức; `:load`, history, multiline, completion, `:type/:doc` cho mọi kiểu/module mới; test PTY; `vis doc` hỗ trợ 5 ngữ/cross-ref/JSON schema; `vis watch` cải thiện | Test PTY/REPL/doc; trải nghiệm shell/REPL ổn định; docs 5 ngữ |
| `0.13-6d` | Test runner & chất lượng: snapshot test, property test, `--coverage`/báo cáo vùng phủ (interp/VM), tags/sharding/jobs/timeout, `vis bench --compare` baseline CI, `vis debug`/profiler hoặc DAP VS Code (theo ADR-040; nếu cắt ghi non-goal rõ) | Test runner/coverage/profiler tối thiểu; tài liệu CI mẫu; docs 5 ngữ |
| `0.13-6e` | Gói/ABI/phiên bản: `vis.lock` schema mới (nếu ADR), plugin ABI v3 + WASM plugin docs/tests, `visup`/installer/release assets thích ứng VBC1 v3/ABI mới; cập nhật `vis new` template, docs website, sitemap/search | Test pkg/up/plugin/release staging; docs 5 ngữ; web-build + browser QA PASS |

### Sóng `0.13-7` — Hiệu năng, đa nền tảng, bão hoà & ổn định

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-7a` | Benchmark trước/sau cho VM/interp: 12 bài hiện có + bài mới (ref/weak, iterator/stream, datetime, Unicode, TOML/zip, async I/O); tối ưu các điểm hồi quy; `docs/BENCHMARKS.md` trung thực | Không hồi quy >2% ngoài nhiễu hoặc có ADR chấp nhận; số liệu + log lưu ngoài repo; báo cáo trung thực |
| `0.13-7b` | Kiểm bền: memory/leak/cycle stress, concurrency race/deadlock test (`--workers 1/2/4`, `chan0`, `select`, cancel), fuzz parser/lex/bytecode verifier/cache/TOML/JSON/HTTP/ref; sửa mọi lỗi P0/P1 tìm thấy | Test stress PASS; fuzz không panic/vượt trần; bug sửa kèm test đỏ-trước |
| `0.13-7c` | Đa nền tảng: 3-OS full (`ps`/`mps`/`psvn`), Windows path/Unicode/timezone/PTY, macOS, WASI sem/suite/conformance cập nhật, `--sandbox`/Landlock, clippy workspace; dọn nợ `VS0303`/`VS0604/5/6` không còn cho tính năng đã chốt | 3-OS full PASS trên cùng commit; WASI PASS; clippy/targets PASS; báo cáo không còn khoảng trống tính năng |
| `0.13-7d` | Chạy bằng chứng dài: `bin/vis-soak` **24h** và fuzz parser/lex **8h** (hoặc khung do chủ dự án chốt, ghi trung thực thời lượng) trên commit feature-freeze; kiểm tải/memory | Log ngoài repo + sha256; 0 lỗi; nếu chưa chạy đủ thì ghi rõ và không tuyên bố “ổn định đầy đủ” |

### Sóng `0.13-8` — Feature-freeze, Pre-Freeze & phát hành `v0.13.0` (không phải `1.0.0`)

| Task | Nội dung | Tiêu chí xong |
|---|---|---|
| `0.13-8a` | Feature-freeze: rà checklist §3, SPEC §12 chỉ còn non-goal; sinh lại `API-STD`/`API-CODES`/`API-VBC1`, reference/docs/web 5 ngữ, `docs/vi/nang-cap-0.12-len-0.13.md`, CHANGELOG/COMPATIBILITY/README/website/VSIX manifest | `vis-docs-check`/`state-check`/`report-check`/`web-sync`/`doc-examples` PASS; không còn `VS0303` cho tính năng đã hứa |
| `0.13-8b` | Bump `0.12.0 → 0.13.0` workspace/wasm/VS Code/web; `PHIEN_BAN` cache key + ghim; `VBC1`/plugin ABI/lock/schema mới theo ADR; test version/cache; `vis-vscode-check` | Test version/cache PASS; ghim khoá cache mới; build 4 host + VSIX PASS |
| `0.13-8c` | Pre-Freeze đầy đủ: `gate --fast`, `vis-diff 100k lech=0`, clippy workspace `-D warnings`, `vis-targets`/`--wasm`, 3-OS native full, web-build/docs/state/report/web-sync, browser QA, soak/fuzz (24h/8h hoặc ghi rõ), asset staging/sign self-test, E2E local | Tất cả PASS trên commit chốt; log + sha256 đầy đủ; nếu fail P0/P1 dừng phát hành |
| `0.13-8d` | Phát hành: build 4 host + `visup` net-sig nhúng khoá `6b8cd006…` + VSIX; `vis-release-assets --sign --require-sign` 14 asset; tag annotated `v0.13.0`; push thường `main`+tag; GitHub Release `Latest`; tải lại verify `SHA256SUMS`; E2E cài live; deploy web + live check 5 ngữ/wasm/healthz | 14 asset ký/verify PASS; E2E/live PASS; tag đúng commit đã qua cổng; **không tag `1.0.0`**, không retag `v0.1.0..v0.12.0`; ghi `VD`/journal/R-báo cáo/ACTIVE/STATE/ROADMAP/BOI |

---

## 6. Thứ tự ưu tiên & quan hệ phụ thuộc

1. **Chuỗi bắt buộc**: `0.13-0` (ADR/spec) → `0.13-1` (memory/ref/defer) → song song `0.13-2` (kiểu/lỗi/API) + `0.13-3` (async/iterator/select, dùng `ref` cho `std/sync`) + `0.13-4` (time/text/coll/compress; dùng trait/derive mới) → `0.13-5` (stdlib/host/async I/O/shell/caps, dùng Iterator/Future/ref/sync/time/text) → `0.13-6` (tooling/LSP/REPL/lint/test/coverage, dùng toàn bộ ngôn ngữ mới) → `0.13-7` (hiệu năng/ổn định) → `0.13-8` (release).
2. **Có thể làm song song theo nhóm không chạm file nóng** sau khi ADR-035..040 accepted: `0.13-4` (time/text/coll) độc lập tương đối với `0.13-3` (async); `0.13-6a` lint/fmt có thể bắt đầu sau khi AST/HIR ổn định từ `0.13-1/2`; nhưng phải merge tuần tự qua `gate --fast` + `vis-diff 100k`.
3. **Cổng chặn mỗi sóng**: không bắt đầu code sóng sau nếu ADR của nó chưa `ACCEPTED`; không merge tính năng mới nếu phá parity interp↔VM hoặc làm `vis check`/docs/reference lệch; không để test cũ bị xoá im lặng (mỗi lần đổi kỳ vọng ghi lý do trong commit/`VD`).
4. **Chống phình phạm vi**: mỗi task phải có `Tiêu chí xong` đo được; nếu một mục không đạt trong sóng, chuyển rõ sang `0.13.x` sau hoặc non-goal có `VD`, không để “chưa hỗ trợ” lẫn trong bản phát hành.

---

## 7. Chính sách tài liệu, chẩn đoán & 5 ngữ

- Mỗi tính năng mới phải có: mục `SPEC.md` (và `SPEC-lex` nếu đổi token), test conformance/fixture, ví dụ chạy được (`doc-examples`), mô tả LSP/repl/fmt, tài liệu người dùng 5 ngữ (tiếng Việt gốc + `en/ja/zh/ko`), `vis explain` cho mã mới, `API-STD`/reference 5 ngữ nếu thêm hàm std.
- **Chẩn đoán 5 ngữ kín**: hoàn tất catalog `MsgId` cho toàn bộ lỗi từ vựng (`VS01xx`), cú pháp, kiểu, runtime/trap (`VS05xx`), loader/pkg, kể cả tham số động; mọi thông điệp mới/đổi phải có mẫu 5 ngữ + test Việt byte-identical mặc định; không fallback câu Việt ở ngôn ngữ khác trừ trường hợp tài liệu hoá rõ.
- **Tài liệu phá vỡ**: `docs/vi/nang-cap-0.12-len-0.13.md` là bảng chuyển đổi từng thay đổi phá vỡ kèm ví dụ trước/sau; nói rõ **không có `vis migrate`**, người dùng cập nhật thủ công; README/website 5 ngữ chỉ nói `v0.13.0` (feature-complete 1.0-scope), không nói đã 1.0.0 ổn định.
- **Website/search**: build lại `search-index.json`, trang reference 5 ngữ khớp API-STD mới, link docs 0.13.0, trang chủ ghi đúng `v0.13.0`.

---

## 8. Breaking changes dự kiến (chốt lại sau ADR-035..041)

| Khu vực | Thay đổi phá vỡ dự kiến | Ghi chú |
|---|---|---|
| `ref`/`weak` | `ref(expr)` không còn là identity; `ref[T]`/`weak[T]` thật; `Value`/opcode có thể đổi; cú pháp/thao tác theo ADR-035 | Không shim; test/cũ viết lại |
| Async/iterator | `Future[T]` lười/Task/`await`/`for await`/`Iterator`/`stream` lỗi/`select` mới; hành vi gọi `async fn`/`await` có thể đổi so với 0.12 | Port toàn bộ test async, tài liệu 5 ngữ |
| Thời gian | `datetime`/`instant`/`timezone` mới; `std/time` API đổi; TOML date-time; JSON/log format policy | Không giữ API `std/time` cũ nếu trùng |
| API stdlib | Xoá/gộp API trùng (`fs.read_raw`/`read_bytes`, `proc` map/`ProcOut`, HTTP variants...), thống nhất `Result`/`Option`/named args; thêm module mới | API-STD mới được sinh & khoá sau 0.13 |
| Công cụ | `vis lint`/coverage/snapshot/property/debug; `vis fmt` canonical; REPL sửa hành vi; plugin ABI v3; lock/VBC1/cache version mới nếu ADR chốt | `visup`/installer/release assets cập nhật theo |
| ViShell | Hoàn thiện `$x`/`$env`/`^`/`&`/job control; phần không làm ghi non-goal | Không còn mã “chưa hỗ trợ” treo cho phần đã nhận |
| Tương thích | **Không** đọc/ghi format cũ, không migrate; `v0.13.0` là điểm khởi đầu mới cho 1.0-scope | Giữ `v0.1.0..v0.12.0` nguyên vẹn |

---

## 9. Rủi ro & quyết định cần Agent 0/chủ dự án chốt

Chủ dự án đã chốt **tầm nhìn** (feature-complete 1.0-scope, phá vỡ tương thích được phép, chỉ tag 0.13.0). Các lựa chọn kỹ thuật chi tiết dưới đây trình Agent 0 quyết trong `0.13-0`, kèm khuyến nghị:

1. **Q1 — Mô hình bộ nhớ (`ADR-035`)**: chọn A (ô nhớ heap + borrow động), B (kiểm soát tĩnh), hay C? **Khuyến nghị A**; bỏ identity `ref(x)` cũ; quyết cú pháp `get/set/upgrade` vs auto-deref, `Value` 32B hay mở rộng, chu trình/weak, `Send`/WASM.
2. **Q2 — Công thái học lõi (`ADR-038`)**: `defer` LIFO (chạy khi `return`/`break`/`continue`/`Err`/bình thường hay cả trap?); labeled `break/continue` + `break value`; tham số có tên/mặc định cho `std.*`; `derives Ord/Hash/Default`; hợp nhất `Error`/`AnyError` theo hướng nào? **Khuyến nghị** `defer` LIFO cho luồng bình thường/`return`/`Err` (trap dừng tiến trình có thể không unwind), named args từng bước, giữ `Result` là chuẩn, không thêm exception.
3. **Q3 — Async/iterator (`ADR-036`)**: `Future[T]` lười + `Task[T]` hay hợp nhất? `Iterator[T]` trait + `for await`; `stream` lỗi biểu diễn thế nào? Cú pháp `select { ... }` (kênh/future/timer khác kiểu, guard/else/timeout) ra sao? **Khuyến nghị** Future lười + Task, Iterator trait lõi, stream fallible bằng `Result`, `select` khối.
4. **Q4 — Thời gian & phụ thuộc (`ADR-037`/`ADR-039`)**: `instant`/`datetime` built-in hay std nominal; timezone dùng tzdb đóng gói hay hệ thống; cho phép crate mới cho Unicode grapheme/collation/tzdb/regex/nén không? **Khuyến nghị** timezone offset + IANA tzdb đóng gói compact (WASI tất định), dùng crate thuần Rust đã audit, tận dụng crate workspace hiện có.
5. **Q5 — Thư viện/mạng/shell (`ADR-039`/`ADR-041`)**: danh sách module mới (`std/text`, `std/coll`, `std/sync`, `std/testing`, `std/shell`, `std/compress`…); `std/http` server async/TLS/graceful; `std/net` UDP/DNS/TLS; ViShell hoàn thiện phần nào. **Khuyến nghị** làm đủ các module thực dụng ở §3; server TLS dùng `rustls` hiện có; ViShell hoàn thiện `$x`/`$env`/`^`/`&`/job cơ bản, phần chưa chín ghi non-goal rõ.
6. **Q6 — Tooling (`ADR-040`)**: `vis lint`, coverage, snapshot/property, debugger/DAP/profiler, LSP full; mức bắt buộc nào trong 0.13.0? **Khuyến nghị** bắt buộc `vis lint`, REPL fix, LSP diagnostics 5 ngữ/rename/code actions/semantic tokens, test snapshot/property/coverage, `vis doc` 5 ngữ; debugger/DAP/profiler nếu không kịp thì ghi non-goal tại §11 (không được để “chưa hỗ trợ” ngầm).
7. **Q7 — Breaking policy/ABI (`ADR-040`)**: xác nhận xoá shim/API trùng, `vis.lock`/VBC1/plugin ABI/cache version mới, **không `vis migrate`**; chốt “feature-complete 1.0-scope mang nhãn 0.13.0”, không tag 1.0.0 cho tới chu kỳ dùng thử + ổn định dài.
8. **Q8 — Bằng chứng ổn định**: chấp nhận chạy soak 24h + fuzz 8h (và 3-OS + WASI) làm điều kiện Pre-Freeze 0.13.0 hay khung thời gian khác? **Khuyến nghị** chạy đủ trước khi tag vì đây là bản feature-complete hướng 1.0; nếu rút ngắn phải ghi rõ và không tuyên bố ổn định đầy đủ.

### Rủi ro chính & giảm thiểu

- **Rủi ro bộ nhớ/ref/weak**: dùng ADR-035 + prototype đo `size_of`, test chu trình/rò rỉ, `CycleTracker`, fallback giữ 32B nếu khả thi; nếu mở rộng `Value` phải cập nhật VBC1/ABI/cache/WASM trong cùng sóng.
- **Rủi ro phình phạm vi**: chia task nhỏ theo sóng, mỗi task có DoD máy kiểm; feature-freeze ở `0.13-8a`; mục nào không đạt chuyển non-goal có `VD` (không âm thầm bỏ).
- **Rủi ro async/WASM/worker**: `parity` interp/VM/WASI trong mọi task async; giới hạn WASI đơn luồng tài liệu hoá; test đua/deadlock/timeout.
- **Rủi ro phá vỡ sinh thái/tài liệu**: upgrade guide trước/sau, regenerated API/reference/web 5 ngữ, test E2E cài đặt; không giữ nửa cũ nửa mới.
- **Rủi ro hiệu năng**: benchmark + guard ≤2% mỗi sóng, đặc biệt memory/ref/async; ghi nhận trung thực nếu ADR chấp nhận đánh đổi.
- **Rủi ro thời gian**: ưu tiên P0/P1 (ADR, ref/weak, async/iterator, time/data, stdlib cốt lõi, lint/LSP/REPL/test, 3-OS) trước P2 (debugger/profiler, một số tính năng shell/nâng cao); nếu cần cắt, ghi non-goal rõ trong §11 và giữ 0.13.0 không giả vờ đủ.

---

## 10. Cổng kiểm chứng & Definition of Done

### Theo từng sóng
- `./vis-dev gate --fast` PASS; `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0` (chạm compiler/runtime/VM/loader/run-path); `cargo clippy --workspace --all-targets -- -D warnings` PASS; `cargo fmt --all --check` PASS.
- Với tính năng ngôn ngữ/runtime: test unit + `lang_it`/`sem`/conformance parity interp↔VM; test mới cho AST/type/runtime; `vis test`/`vis bench` tests; fuzz ngắn parser/lex/bytecode/cache nếu chạm.
- Với stdlib/host: test host/native/WASI; test sandbox/cap âm-dương; docs module 5 ngữ + reference/API-STD sinh lại; `vis doc --std` test; `web-sync-check`.
- Với tooling: test CLI/LSP/REPL/PTY/VS Code (`vis-vscode-check`, `vis-vscode-pack --verify`), doc/examples/README examples.
- Sổ/agent: tách commit `[ST-###]`/`[ST-00]`, `VD`/`QUEUE`/`DECISIONS-INDEX`/báo cáo `R`/journal cập nhật; `check_report`, `vis-docs-check`, `vis-state-check`, `vis-dag-check`.

### Cổng chốt `v0.13.0` (feature-complete 1.0-scope)
1. **Không còn khoảng trống tính năng**: checklist §3 hoàn tất; `SPEC.md` §12 chỉ còn non-goal tường minh; grep `VS0303`/`chưa triển khai`/`VS0604|0605|0606` không còn cho tính năng đã cam kết.
2. **Bề mặt mới ổn định trong dòng 0.13**: `API-STD`, `API-CODES`, `API-VBC1`, `VIS_PLUGIN_ABI`, `vis.lock`/schema, cache key chốt một lần; reference/docs 5 ngữ/website khớp 100%; `vis-docs-check`/`state-check`/`report-check`/`web-sync`/`doc-examples` PASS.
3. **Chất lượng máy**: `gate --fast`, `vis-diff 100k lech=0`, clippy workspace, `vis-targets`/`--wasm` (sem/suite/conformance mới), 3-OS native full (`ps`/`mps`/`psvn`), browser QA, `vis-vscode-check`/VSIX, release asset staging/self-test, fuzz parser/lex/bytecode/cache/TOML/JSON/HTTP, `vis-soak` **24h** + fuzz **8h** (hoặc ghi trung thực khung đã chạy nếu chủ dự án rút), benchmark guard ≤2% (hoặc ADR miễn có đo).
4. **Phát hành**: tag annotated `v0.13.0` trên đúng commit đã qua cổng, push thường `main`+tag, GitHub Release `Latest` 14 asset ký Ed25519, tải lại verify + E2E cài live, deploy web + live check 5 ngữ/wasm/healthz. **Không tạo tag `1.0.0`**; không retag `v0.1.0..v0.12.0`; nếu blocker không vượt qua: giữ `v0.12.0` công khai, ghi lý do, không phát hành nửa vời.

---

## 11. Non-goal tường minh của `0.13.0`

- Không tag/nhãn `1.0.0`; ổn định 1.0 cần chu kỳ dùng thử thực tế sau `0.13.0`.
- Không `vis migrate`, không tương thích mã nguồn/API/ABI/format với bản cũ; không giữ shim.
- Không JIT, không GC dừng toàn cục (stop-the-world), không `eval` chuỗi, không FFI C/`unsafe` thô; plugin qua ABI Rust/WASI đã kiểm.
- Không nhắm mobile/embedded, không runtime phân tán, không sao chép cú pháp Python/JS.
- Không tự xây registry trung tâm/sumdb bắt buộc nếu chữ ký sparse index + lock hiện có đã đủ; có thể bổ sung sau `1.0`.
- Không nạp lại lịch sử/tách sổ `ST-1288` trong `0.13.0` nếu chưa có VD riêng (không phải tính năng ngôn ngữ, không chặn mục tiêu feature-complete).
- Không tuyên bố hỗ trợ nền không có trong ma trận Tier 1 (Linux x86_64, Windows x86_64, macOS arm64, WASI; wasm32-unknown-unknown chỉ build-check) hoặc tính năng host không khả dụng trên WASI; ghi rõ giới hạn từng nền.
- Mục nào ở §3 không đạt được đúng hạn trước `0.13-8a` phải được chủ dự án/Agent 0 chốt cắt thành non-goal có `VD`, cập nhật `SPEC.md` §12; không giữ “chưa hỗ trợ” mơ hồ.

---

## 12. Việc làm ngay sau kế hoạch này

1. **Chờ Agent 0 chốt Q1–Q8** (hoặc chủ dự án uỷ quyền chốt theo khuyến nghị) và ghi `VD` cho từng ADR `ADR-035..ADR-041`; **chưa code sản phẩm trước ADR**.
2. Song song phần tài liệu không phụ thuộc quyết định: lập danh sách task/QUEUE chi tiết cho `0.13-0` và khung `0.13-1..0.13-8`; chuẩn bị cập nhật `SPEC.md` §12, `docs/vi/han-che-ngon-ngu.md` §8/§12 và liên kết từ `COMPATIBILITY.md`/`ROADMAP.md`/`ACTIVE.md`/`BOI-CANH-NHANH.md` sang kế hoạch này.
3. Khi ADR đầu tiên `ACCEPTED`: mở nhánh `plan/013-1-memory-ref-weak` (hoặc theo ADR), làm `0.13-1a` red-before + prototype đo `Value`/hiệu năng, rồi triển khai tuần tự qua cổng từng sóng; cập nhật tiến độ vào `ACTIVE.md`/`STATE.md`/journal và báo cáo `R` định kỳ.
