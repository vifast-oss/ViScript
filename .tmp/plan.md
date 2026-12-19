<!-- conversation_id: e7775901-00dc-4f99-bd78-38474386375c | duration: 133.257464316s | usage: {"input_tokens": 20673, "output_tokens": 29498, "thinking_tokens": 20145, "cache_read_tokens": 0, "total_tokens": 50171} -->

> **Lưu ý vai trò**: Đây là ý kiến tham vấn kỹ thuật độc lập từ mô hình **Gemini Helium (XHigh)** (chế độ chỉ suy nghĩ, không gọi tool, không đọc thêm repo), **không phải quyết định của Agent 0** và không được ghi thành `VD-*` chốt. Các mục cần xác minh lại trong mã nguồn (danh sách 29 module hiện có, `Cargo.toml`/`Cargo.lock` của `h2`, cú pháp chính xác của named args trong `SPEC §8.3`) đều được đánh dấu rõ.

---

## Làm rõ nhanh: `std.*` là gì?

Đúng như bạn nhớ: trong **Module v2.1** của ViScript **không có cú pháp `std.fs` hay `std.*`**.
- Cú pháp chuẩn: `use std/<module>` (hoặc `use std/<module> as alias`, `from std/<module> use <fn>`), sau đó gọi **`<module>.<fn>(...)`** (ví dụ `use std/fs` rồi `fs.read(...)`).
- `std.*` trong bản nháp kế hoạch chỉ là **cách viết tắt gây hiểu nhầm** (ảnh hưởng từ ký hiệu nội bộ kiểu `API-STD`) để ám chỉ "mọi hàm trong thư viện chuẩn `std/<module>`".
- Cách viết chuẩn cần thay toàn bộ trong `agent/KE-HOACH-0.13.0.md`: dùng **`hàm trong std/<module>`** hoặc **`<module>.<fn>`**, và thêm một dòng ghi chú quy ước ngay đầu tài liệu. (Nên tách việc rà lại chữ `std.*` còn sót trong `AGENTS.md`/`SPEC` ở một lượt `[ST-00]` riêng.)

---

## 1. Rà soát toàn diện: Thành phần thực tế còn thiếu (P0 / P1 / P2)

Kế hoạch 9 sóng hiện phủ khá rộng, nhưng khi đặt dưới chuẩn **"đủ tính năng như `1.0.0` cho một ngôn ngữ thực tế"** thì vẫn còn nhiều lỗ hổng nền tảng — phần lớn là các "lỗ hổng ít hào nhoáng" nhưng gây vỡ thiết kế hoặc không thể chạy production nếu thiếu.

### P0 — Thiếu sót nền tảng, soundness & bảo mật (bắt buộc bổ sung)
| Thiếu sót | Vì sao quan trọng | Bổ sung vào sóng |
|---|---|---|
| **Quy tắc hệ kiểu lõi**: `never` type, **integer overflow semantics** (checked/wrapping/saturating), `float` trong `Eq`/`Ord`/`Hash` (`NaN`, `-0.0`), **trait coherence / orphan rule**, **object safety của `dyn Trait`** (nhất là với `async trait` và trait có associated type như `Iterator[T]`) | Đang thêm `derives Ord/Hash/Default`, bỏ carve-out HOF trong generic, thêm `Iterator` và `Future` — thiếu các luật này sẽ phát sinh mâu thuẫn soundness xuyên package và giữa interp↔VM↔WASI | `0.13-0` (ADR-038), cài ở `0.13-1`/`0.13-2` |
| **Closure capture & `Send` semantics** | Giao điểm giữa `ref[T]`/`weak[T]`, `Future[T]` lười, `spawn` trên `StealPool` và bỏ carve-out HOF; không chốt sẽ race, panic hoặc khóa chết UX | `0.13-0` (ADR-035/036/038), cài ở `0.13-1`/`0.13-3` |
| **Thứ tự cleanup (`defer` + `ref` + `scope:` + cancel + trap/panic)** & **bảo vệ tràn stack** (đệ quy sâu & iterative drop) | Phá vòng lặp/hủy danh sách `ref[Node]` dài hoặc task bị cancel giữa chừng rất dễ tràn stack hoặc rò rỉ tài nguyên | `0.13-0` (ADR-035/036), cài ở `0.13-1`/`0.13-3` |
| **I/O Traits chuẩn (`Read`/`Write`/`BufRead`/`Seek` bản sync & async)** | Không có abstraction streaming I/O chung thì `std/fs`, `std/net`, `std/http`, `std/compress` không ghép nối được, buộc nạp trọn `bytes` vào RAM | `0.13-0` (ADR-039/036), cài ở `0.13-3` trước `0.13-4`/`0.13-5` |
| **Cơ chế `Error` máy đọc được + context chain** | Thống nhất `Error`/`AnyError` mới là một nửa; thực tế cần `Error.kind`/code (phân biệt `NotFound`, `Timeout`, `Canceled`, `PermissionDenied`, `Io`, `Parse`, `Net`, `Tls`...) + `.context(...)` / chuỗi `source` để code `match` được thay vì parse chuỗi `message` | `0.13-0` (ADR-038), cài ở `0.13-2` |
| **Signal tiến trình (`SIGINT`/`SIGTERM`/`Ctrl-C`)** | `http.serve` graceful shutdown và CLI dừng sạch không làm được nếu thiếu hook signal chuẩn | `0.13-3` (hoặc đầu `0.13-5a`) |
| **Cưỡng chế `cap[...]` sâu + giới hạn DoS mặc định** | Vá `cap[Env]`/`cap[Term]` chưa đủ: cần SSRF / **DNS pinning** (resolve 1 lần, connect IP đã duyệt) cho `cap[Net]`, allowlist/chặn rò secret env cho `cap[Proc]`, handle/reparse-point guard Windows cho `cap[Dir]`, giới hạn mặc định cho zip-bomb, ReDoS, JSON/TOML nesting depth, HTTP body/header | `0.13-0` (ADR-039), cài ở `0.13-4`/`0.13-5` |
| **Chống command injection cho `std/shell` & ViShell** | Không được nội suy chuỗi `$x` vào dòng lệnh shell; mọi biến truyền theo `argv` riêng biệt và có escaping chuẩn cho `CreateProcess` trên Windows | `0.13-0` (ADR-041), cài ở `0.13-5b` |
| **Biên dịch có điều kiện (`@cfg`), workspace/offline/frozen** | Có 3-OS + WASI + Windows symlink nhưng kế hoạch chưa nhắc `cfg(os/arch/target)` hay `vis` offline/frozen build | `0.13-0` (ADR-040), cài ở `0.13-1` (grammar) & `0.13-6` |
| **Kiểm kê đủ 29 module / 461 hàm hiện có** | Ngữ cảnh chưa liệt kê hết; cần kiểm kê trước để tránh lập kế hoạch trùng hoặc bỏ sót `csv`/`encoding`/`url`/`rand`/`math` | `0.13-0` |

### P1 — Quan trọng thực tế để dùng sướng ở mức 1.0-scope
- **Ngữ pháp Attribute thống nhất** (`@derive`, `@json`, `@cfg`, `@allow`/`@deny`, `@deprecated`, `@test`) — tránh mỗi tính năng thêm một cú pháp rời rạc.
- **`std/crypto` cơ bản + tách `std/rand`** (PRNG tất định có seed cho test/simulation vs CSPRNG cho token/UUID v4/v7; HMAC, SHA-256/512, BLAKE3, constant-time compare).
- **`std/encoding`** (base64/base64url/hex/percent-encoding/UTF-8 strict+lossy), **`std/url`** (URI parser/builder phục vụ HTTP & SSRF), **`std/csv`** (nếu chưa có trong 29 module), **`std/log`** (level + structured fields + text/JSON sink).
- **Tùy biến `derives Json`** (`rename`, `skip`, `default`, `enum tag`, strict/ignore unknown fields, lỗi kèm JSON path).
- **String formatting specifiers** (padding, precision float, radix) và raw/multiline string (nếu chưa đủ tiện cho regex/SQL).
- **SQLite production ergonomics**: parameterized query, transaction/savepoint, **connection pool** (bắt buộc khi `http.serve` concurrent).
- **HTTP thực tế**: SSE/streaming response, redirect policy, proxy env (`HTTP_PROXY`/`NO_PROXY`), timeout tách biệt (connect/read/total), multipart; cân nhắc WebSocket cơ bản.
- **Doctest (`vis test --doc`)** và **output chuẩn CI** (`vis check --json/--format sarif`, `vis test --junit/--json`, `vis fmt --check`, `lcov` cho coverage).
- **Auto-import `use std/<module>` trong LSP** (rất quan trọng vì ViScript không có `std.*`) và **top-level `await` + history** trong REPL.
- **Cơ chế đóng gói tài nguyên tĩnh (asset embed)** hoặc xác nhận rõ `vis bundle` có làm hay không + exit code contract cho CLI `vis`.
- **Chiến lược `Decimal`** (dùng tài chính/tiền tệ): quyết định đưa vào stdlib hay ghi non-goal tường minh.

### P2 — Hữu ích nhưng nên thu gọn / để sau nếu phình phạm vi
- **Full DAP debugger & UI profiler** (nên chốt bản subset tối thiểu, xem mục 3 & 5).
- **Full Unicode collation UCA/CLDR theo locale** (bảng dữ liệu nặng, dễ phá phạm vi `0.13-4`).
- **Interactive POSIX job control (`fg`/`bg`/`SIGTSTP`) & job control Windows** (giới hạn Unix hoặc làm sau).
- **Branch/MC/DC coverage**, **property shrinking phức tạp**, **HTTP/2 server** (chỉ làm nếu `h2` tích hợp sạch không kéo `tokio` ẩn).
- **Config tham khảo cho editor ngoài VS Code** (Neovim/Helix/Zed — chỉ cần tài liệu, không tự duy trì plugin).

---

## 2. Phân tích kiến trúc, mâu thuẫn & bẫy thiết kế (ADR)

### 2.1. Bẫy `ref[T]` / `weak[T]` + `Value` + `StealPool` + WASM (`ADR-035`)
- **Bẫy 1 — Deadlock khi giữ borrow qua `await` hoặc gọi đệ quy**: nếu dùng `Arc<RwLock<T>>` và giữ Rust `RwLockGuard` xuyên qua bytecode/`await`, `StealPool` sẽ **deadlock toàn bộ worker OS thread** (và deadlock ngay trên WASI đơn luồng).
- **Bẫy 2 — Phân mảnh đơn luồng vs đa luồng**: `Rc<RefCell<T>>` nhanh nhưng không gửi qua `spawn`/`chan[T]` được; `Arc<...>` tốn atomic trên mọi clone/drop kể cả WASI (đe dọa ngưỡng benchmark ≤2%).
- **Bẫy 3 — Rò rỉ chu trình & tràn stack khi drop**: đếm tham chiếu không tự phá cycle nếu người dùng quên `weak[T]`; drop danh sách `ref[Node]` dài bằng `Drop` đệ quy của Rust sẽ stack overflow.
- **Bẫy 4 — `Eq`/`Ord`/`Hash`/`Json` trên `ref[T]`**: nếu hash theo giá trị bên trong thì mutate sẽ làm hỏng `map`/`set`; serialize `Json` gặp chu trình sẽ lặp vô hạn.

**Gợi ý thiết kế khuyến nghị cho `ADR-035`** (khớp `0 unsafe`, không GC stop-the-world, parity interp↔VM↔WASI):
1. **Một ngữ nghĩa thống nhất**: `ref[T]` là ô nhớ heap chia sẻ; `Send` theo luật `T: Send` (hoặc runtime arena `SlotId + generation` dưới `Arc` nếu muốn mở đường cycle-collector cục bộ về sau mà không đổi cú pháp).
2. **Không bao giờ giữ lock OS qua bytecode / `await`**:
   - Thiết kế API ô nhớ dạng **scope ngắn / fail-fast** (`r.get()`, `r.set(v)`, `r.update(|x| ...)` với closure đồng bộ — không `async`, dùng `try_lock` → trap `BorrowConflict` có kiểm soát thay vì deadlock!).
   - Nếu cho phép cú pháp deref/mutate trực tiếp, compiler phải **cấm tĩnh** giữ borrow qua `await` và qua lời gọi hàm có khả năng tái nhập không kiểm chứng.
3. **Chống tràn stack & chu trình**: viết **iterative drop queue**; bắt buộc cycle check (visited set) trong `derives Json` và `Show`; cung cấp **leak/cycle reporter** tự động trong `vis test` và khi bật cờ `VIS_LEAK_CHECK=1`.
4. **Hợp đồng kiểu**: `ref[T]` so sánh/hash theo **danh tính ô nhớ (identity)** (hoặc cấm derive `Ord`/`Hash` theo giá trị); `weak[T]` chỉ có `upgrade() -> ref[T]?` và không derive `Hash` theo giá trị.
5. **Layout `Value`**: vì được phép breaking, **đo lại** xem giữ `Value == 32B` hay rút xuống 16–24B có lợi cache hơn (miễn giữ parity 3 runtime); payload `ref`/`weak` chỉ cần 1 slot index/pointer handle 8B + tag.
6. **`defer`**: chốt dứt khoát chạy **LIFO ở cuối lexical block** (tránh bẫy Go khi đặt `defer` trong vòng lặp `for` gây rò FD!), luôn chạy khi `break`/`continue`/`return`/`?`/cancel/trap; cấm `return`/`break`/`continue` thoát khỏi thân `defer`.

### 2.2. Bẫy `Future[T]` lười vs `Task[T]`, `Iterator[T]`, `stream` & `select {}` (`ADR-036`)
- **Mâu thuẫn `Future` lười vs `spawn` háo hức**:
  - Gọi `async fn foo() -> T` trả **`Future[T]`** (lười, chưa chạy cho tới khi `await` hoặc `spawn`).
  - Gọi `spawn foo()` trả **`Task[T]`** (chạy ngay trong `scope:` hiện tại; phân biệt lỗi nghiệp vụ `T` vs task bị `cancel`/panic).
  - **Bẫy lớn**: đổi từ eager sang lazy gây lỗi âm thầm (gọi hàm async quên `await` không làm gì) → **bắt buộc must-use check mức lỗi/cảnh báo nặng** ngay từ compiler/lint.
- **Bẫy `async trait` + `dyn Trait`**: nếu `async fn` trả `Future[T]`, cần type erasure `BoxFuture` thống nhất ở interp/VM/WASI kèm luật `Send`.
- **Tránh trùng vai giữa `Iterator[T]` và `stream[T]`**:
  - **`Iterator[T]`** = pull đồng bộ (`next() -> T?`). **`list.map/filter`** nên **giữ eager** trả `list[U]` cho công thái học scripting, còn **`list.iter()` / `.lazy()`** mới trả `Iterator[U]` (tránh bẫy side-effect không chạy!).
  - **Chọn MỘT tên cho luồng bất đồng bộ** (giữ `stream[T]` hoặc `AsyncIter[T]`, đừng giữ cả hai).
  - **Kênh lỗi của stream**: khuyến nghị **PA1 = `stream[Result[T, E]]`** thay vì thêm kênh lỗi ẩn song song với `Result` (giữ 1 cơ chế lỗi duy nhất, thêm helper `.try_collect()`/`.try_for_each()`).
  - **Đóng tài nguyên khi `break` sớm**: `Iterator`/`stream` đọc file/HTTP/DB phải hỗ trợ hook close gắn với `defer`/scope-drop.
- **Bẫy `select {}`**:
  - **Cancellation safety**: khi timer thắng race với `net.read_line()`, future thua bị hủy giữa chừng — nếu đã nuốt nửa buffer sẽ mất dữ liệu âm thầm. `ADR-036` **phải** ghi bảng cancellation-safety cho từng hàm I/O/kênh.
  - **Tính tất định khi nhiều nhánh sẵn sàng**: phải chọn qua chiến lược có seed (không phụ thuộc thứ tự ngẫu nhiên hệ thống) và tránh starvation.
  - Cần chốt nhánh `else:` (non-blocking poll) và có giữ hàm động `select_any(list[Future[T]])` cho số kênh biến đổi lúc chạy hay không.
- **`std/sync` trên `StealPool` và WASI**:
  - **Cấm block OS thread** (deadlock ngay trên WASI đơn luồng và làm đói `StealPool`).
  - `Mutex[T]`/`RwLock[T]`/`Semaphore` dùng bản **async-aware** (nhường task) và giữ giá trị bên trong `Mutex[T]` kiểu Rust (không tách lock rời kiểu Go) — nếu cần critical section đồng bộ thì chỉ cho closure đồng bộ ngắn không `await`.

### 2.3. Bẫy `datetime` / `instant` / `timezone` / DST / `tzdb` (`ADR-037`)
- **Phải tách rạch ròi 4 kiểu**: `Instant` (monotonic, chỉ đo elapsed, không serialize lịch), `Timestamp`/`UtcTime` (wall-clock UTC), `PlainDate`/`PlainTime`/`PlainDateTime` (lịch dân sự không TZ), `ZonedDateTime` (gắn IANA TZ + **quy tắc giải nhập nhằng DST `gap`/`fold` tường minh**: `reject`/`earlier`/`later`/`compatible`).
- **Bẫy `tzdb`**: nhúng full tzdb làm phình WASI và cũ dữ liệu; chỉ đọc OS tzdb thì vỡ trên WASI/Windows và mất tất định. → Core chỉ xử lý UTC + fixed offset + thuật toán lịch proleptic Gregorian (thuần Rust gọn, không cần dep); IANA tzdb dùng **provider rõ ràng** (native OS + tùy chọn embed snapshot ghim phiên bản cho build độc lập/WASI).

### 2.4. Bẫy Async I/O + `rusqlite` + `flate2` + `h2` + `blake3` (`ADR-039`)
- **Rủi ro lớn nhất của cả kế hoạch**: tự xây async reactor + timer wheel + TLS + HTTP/1.1 + HTTP/2 + DNS + graceful shutdown trên `mio` thuần với `0 unsafe` có khối lượng gần ngang tự viết một phần `tokio` + `hyper`.
- **Blocking pool tách riêng**: file I/O (`fs`), `proc`, DNS `getaddrinfo`, và `rusqlite` (C sync binding, không `Sync` mặc định) **không** non-blocking thật với `mio` → bắt buộc chạy trên **bounded blocking pool / DB worker riêng**, tách khỏi worker tính toán của `StealPool`.
- **Cần xác minh ngay trong `Cargo.toml`/`Cargo.lock` trước khi chốt `ADR-039`**:
  - `h2` có kéo theo `tokio`/`futures` ẩn hay feature nào đang bật?
  - `flate2` chỉ xử lý deflate/gzip/zlib — **không có container ZIP** (central directory, ZIP64, CRC32, chặn zip-slip `../`, zip-bomb). Hoặc viết ZIP container pure-Rust giới hạn store/deflate, hoặc xin ADR dep.
  - `blake3` **không có** trong danh sách crate workspace đã nêu (`sha2`, `ring`, ...); bản crate ngoài có thể chứa SIMD `unsafe`. Cần làm rõ phạm vi bất biến **`0 unsafe`** (chỉ mã crate ViScript hay cả cây dependency?), và cân nhắc cài BLAKE3 pure-Rust hoặc xin ADR dep `blake3` (tắt SIMD).

### 2.5. Thứ tự chốt ADR & nội dung tối thiểu mỗi ADR
Nên chốt theo 3 đợt phụ thuộc (đừng viết rời rạc song song):
1. **Đợt A (chặn mọi phần khác)**: **`ADR-038`** (phần lõi: kiểu/`never`/overflow/`Eq-Ord-Hash`/coherence/attribute/named args/error taxonomy) → **`ADR-035`** (memory/`ref`/`weak`/`Value`/`defer`/cancel-drop) → **`ADR-036`** (`Future`/`Task`/`Iterator`/`stream`/`select`/`std/sync`/reactor+blocking pool/WASI).
2. **Đợt B (stdlib & platform)**: **`ADR-037`** (`time`/DST/`tzdb`/`toml`), **`ADR-039`** (kiểm kê 29 module, I/O traits, net/TLS/HTTP, crypto/compress/text/coll, caps+DoS, deps), **`ADR-041`** (`std/shell`, ViShell VS1, Windows quoting, job control).
3. **Đợt C (tooling & ABI)**: **`ADR-040`** (`vis lint`/`fmt`/LSP/REPL/test+coverage/CI/debug+profiler subset/`cfg`/ABI v3/release/non-goals).

**Nội dung tối thiểu bắt buộc cho mỗi ADR**: mâu thuẫn với `0.12.0`; 1 phương án chọn + ≥2 phương án bác bỏ; tác động xuyên lớp (grammar, types, interp, VM/VBC, `Value`, WASI, `Send`, determinism); bảng breaking change; ca test bảo mật/DoS/edge-case; **điểm fallback nếu vượt ngân sách**.

---

## 3. Phạm vi, thứ tự sóng & tính khả thi

**Đánh giá thẳng**: 9 sóng / 7 ADR hiện tại **quá tham** nếu mọi mục đều làm ở độ sâu đầy đủ trong cùng một bản phát hành (`0.13-5` hiện đang gom 3 dự án lớn làm một).

### Điều chỉnh cấu trúc sóng & 3 mốc Freeze
1. **`0.13-0` — ADR & Kiểm kê**: chốt 7 ADR (theo 3 đợt trên) + kiểm kê đủ 29 module/461 hàm + xác minh `Cargo.toml` (`h2`, `blake3`, `flate2`). → **Mốc 1: Architecture-Freeze**.
2. **`0.13-1` — Bộ nhớ, Luồng điều khiển & Grammar nền**: `ref[T]`/`weak[T]`, `defer` (lexical + cancel/unwind), labeled `break/continue`/`break value`, `never` + overflow, iterative drop + leak check, grammar `@attribute` (`@cfg`, `@derive`, `@allow`, `@deprecated`, `@json`). Chạy `vis-diff` + micro-bench + leak test ngay cuối sóng.
3. **`0.13-2` — Hệ kiểu, Lỗi & API Core**: `derives Ord/Hash/Default` + `Json` attrs, coherence/object safety, bỏ carve-out HOF trong generic, `Error` taxonomy + `.context(...)`, quy tắc **named/default args** (hạ tầng compiler), string format specifiers, dọn API trùng + prelude. *(Lưu ý: áp default/named args hàng loạt vào các module stdlib **ngay khi từng module được finalize**, tránh gắn cho hàm sắp xóa/đổi tên!)*
4. **`0.13-3` — Async, Concurrency, Streaming & I/O Traits**: `Read`/`Write`/`BufRead`/`Seek` (sync + async), `Future[T]` lười (must-use) + `Task[T]`, `Iterator[T]` + `stream` (PA1 `Result`), `for await`, `select {}` + cancellation safety, `std/sync` async-aware, `signal` hook, reactor + blocking pool, parity WASI. Chạy `vis-diff` + stress + micro-bench ngay cuối sóng.
5. **`0.13-4` — Stdlib Cốt lõi & Dữ liệu**: `std/time` + `std/toml` datetime, `std/encoding` + `std/url` (+ `std/csv` nếu thiếu), `std/rand` (seedable vs CSPRNG) + `std/crypto` cơ bản, `std/log`, `std/compress` (kèm giới hạn zip-bomb), BLAKE3, `std/text` (phạm vi gọn), `std/coll`, nâng `std/regex` (kèm chống ReDoS), **bản nền `std/testing`** (đẩy lên sớm để tự phục vụ test cho `0.13-4/5`!). → **Mốc 2: Language & API Freeze**.
6. **`0.13-5a` — Async I/O, Mạng & HTTP**: async `fs`/`proc`/`io`/`sqlite` (qua blocking pool + SQLite pool), `std/net` UDP/DNS/TLS (kèm DNS pinning), `std/http` server async/concurrent/TLS/graceful/limits/SSE/redirect/proxy. Chạy micro-bench + leak test cuối sóng.
7. **`0.13-5b` — Bảo mật, Nền tảng, Shell & Plugin ABI v3**: `cap[Env|Term|Net|Proc|Dir]` + Windows handle/reparse-point guard & quoting, `std/shell` (argv an toàn) + ViShell VS1 cốt lõi, plugin ABI v3 (version/caps/fuel/bytes streaming) + conformance test native/WASI.
8. **`0.13-6` — Tooling, Packaging & Docs**: `vis lint` (+ quickfix + rule 0.13), `vis fmt` canonical (`--check`), LSP (auto-import, diagnostics 5 ngữ, rename xuyên file gồm named args, semantic tokens, code actions — **tách `goi_y.rs` đang 985 dòng!**), REPL fix + top-level `await`, `vis test` (snapshot/property/tags/lcov coverage/doctest/JUnit-JSON), `vis check --json/sarif`, `vis bench --compare`, `vis debug`/profiler (mức subset), `vis doc` 5 ngữ, `cfg`/workspace/offline. → **Mốc 3: Hard Feature-Freeze**.
9. **`0.13-7` — Kiểm chứng tổng lực**: benchmark đầy đủ, leak/cycle/concurrency stress, 3-OS native + WASI + sandbox, negative security tests, **soak 24h + fuzz 8h đa lớp**.
10. **`0.13-8` — Phát hành `v0.13.0`**: `SPEC §12` chỉ còn non-goal, docs 5 ngữ + upgrade guide `0.12 -> 0.13`, bump `0.13.0`, ký Ed25519, tag annotated `v0.13.0`, push/Release Latest/E2E live/deploy web (không tag `1.0.0`).

### Phân tầng Must-Have vs Có thể cắt thành Non-Goal có kiểm soát
- **Must-have (`1.0-scope`)**: toàn bộ `0.13-1`..`0.13-5a` cốt lõi, `cap` + Windows guard/quoting, `std/shell` + ViShell (`$x`/`$env`/`^cmd`/`&` cơ bản), plugin ABI v3, `vis lint`/`fmt`/LSP cốt lõi/REPL/snapshot+property+lcov coverage/CI outputs, 3-OS + WASI + soak 24h + fuzz 8h.
- **Fallback / Cắt có kiểm soát nếu bùng khối lượng**:
  - **Full DAP debugger & UI profiler** → rút về CLI/DAP subset tối thiểu (launch/BP/step/stack/locals) + JSON CPU trace & alloc counter.
  - **Full UCA/CLDR locale collation** → cắt về locale-free grapheme/casefold/normalization.
  - **HTTP/2 server** → hoãn nếu `h2` kéo `tokio` ẩn; ưu tiên HTTP/1.1 keep-alive/chunked/TLS/SSE vững.
  - **Interactive job control (`fg`/`bg`/`SIGTSTP`) & Windows job control** → giữ pipe/redirect/`&` task handle; tương tác terminal giới hạn Unix hoặc ghi non-goal tạm thời.
  - **Branch/MC/DC coverage**, **property shrinking phức tạp**, **embedded full IANA tzdb (tùy chọn build)**, **BLAKE3 SIMD**.

---

## 4. Công thái học & API

### Đánh giá named/default args cho hàm `std/<module>` và method
**Kết luận: Đáng làm — nhưng triển khai có chọn lọc và hạ ở compile-time.**
- **Vì sao nên làm**: loại bỏ bùng nổ biến thể hàm (`read`/`read_opt`/`get_timeout`/`select_recv_timeout`...) trong `fs`, `http`, `net`, `proc`, `regex`, `json`, `toml`, `time`, `testing`, `compress`, `sql`; giữ 1 mô hình thống nhất cho hàm người dùng, hàm `std/<module>`, và method.
- **Rủi ro cần khóa trong `ADR-038`**:
  - **Xác minh cú pháp chính xác**: ngữ cảnh nhắc `--name` theo `SPEC §8.3`. Bắt buộc thống nhất **một cú pháp duy nhất** giữa `fn`, `method`, `std/<module>` và `cmd` (không song song cả `--name val` lẫn `name: val`/`name=val`).
  - **Tên tham số trở thành hợp đồng API** (khóa trong `API-STD` và `vis doc`).
  - **Không nhét tên tham số vào function type** `fn(A, B) -> C` (named/default chỉ giải tĩnh tại call-site trực tiếp; dùng như first-class value thì nhận chữ ký positional).
  - **Zero runtime overhead**: desugar / chèn default value ngay ở bước **lowering** thành lời gọi positional đầy đủ → **không phình VBC/VM/plugin ABI, giữ 100% parity interp↔VM↔WASI**.
  - **Với `method` và `dyn Trait`**: `self` là vị trí 0 ngầm; named/default áp cho tham số từ vị trí 1; với `dyn Trait`, default chỉ khai báo ở **trait** (impl không được đổi tên/ghi đè default).
  - **LSP**: gợi ý tên tham số còn thiếu kèm kiểu/default, highlight signature help theo tên, rename tham số xuyên file tự cập nhật call-site named arg; inlay hint chỉ bật cho literal không hiển nhiên (`true`/`false`/`0`/`None`).

### Góp ý thêm về API & DX
- **Thân thiện với pipe `|>`**: kiểm tra toàn bộ stdlib để **đối tượng dữ liệu chính (subject) luôn nằm ở tham số đầu tiên**.
- **Đặt tên nhất quán**: quy ước rõ `get` (`Option`) vs `parse` (`Result`) vs `*_bytes`/`*_str` vs `to_*` (tạo mới)/`as_*` (view); bỏ các biến thể trùng (`fs.read_bytes`/`read_raw`, `proc.run` map/`ProcOut`, v.v.).
- **`Error` / `AnyError`**: giữ **một** kiểu `Error` chuẩn (`kind`, `message`, `source: Error?`, `span: Span?`) + `.context(...)` + xem xét trait `IntoError` để `?` tự chuyển đổi mượt.
- **`std/shell` vs ViShell**: tách rõ API thư viện lập trình (luôn truyền argv an toàn, chống injection) và chế độ tương tác CLI.
- **`derives Json`**: không nên đẩy vào `1.0-scope` mà thiếu `@json(rename/skip/default/tag)` — dùng thực tế với API REST/TOML sẽ rất vướng.

---

## 5. Công cụ, ổn định, phát hành & Definition of Done

### Đánh giá hạng mục công cụ & kiểm chứng
- **`vis lint`**: chia 3 cấp (`deny`/`warn`/`hint`), hỗ trợ `@allow(id)`, `--fix`, `--format json/sarif`. Ưu tiên rule bắt bug thật của `0.13`: unused `Future[T]`, borrow `ref` qua `await`, bỏ qua `Result`, cảnh báo `select` không cancel-safe, gợi ý chống shell/SQL injection.
- **LSP**: chú ý **`crates/vis-lsp/src/features/goi_y.rs` đang ở mức 985 dòng** (sát trần `1.000` thực tế / R1 `1.500`). **Bắt buộc tách mô-đun trước** khi thêm auto-import, named args completion và code actions; bổ sung golden test giao thức JSON-RPC và debounce/incremental.
- **REPL & test**: sửa đột biến trạng thái trong `if`/`for`/biểu thức; snapshot phải chuẩn hóa LF và không dính path/timestamp; coverage ưu tiên line + function xuất `lcov`.
- **Soak 24h & Fuzz 8h (rất hợp lý cho mốc ổn định `0.13.0`, nhưng phải cụ thể hóa)**:
  - *Soak 24h*: tải hỗn hợp thật (HTTP TLS concurrent + cancel/timeout + tạo/phá chu trình `ref`/`weak` + `select` + SQLite pool + `fs`/`compress`/`proc` + LSP/REPL); đo RSS/FD/task count đạt ngưỡng phẳng (plateau), 0 deadlock, 0 panic.
  - *Fuzz 8h*: không chỉ parser — chia cho (1) lexer/parser/formatter idempotence, (2) typechecker (0 ICE), (3) differential fuzz interp↔VM↔WASI trên tính năng mới, (4) decoders không tin cậy (`json`, `toml`, `url`, `regex`, `compress`, `http`, `VBC` loader). Lưu log ngoài repo (`/home/ps/vislogs/` theo **R7**).
- **Plugin ABI v3**: version negotiation, capability manifest (host chỉ cấp subset), error code có cấu trúc, limit fuel/bộ nhớ/timeout trên WASI, streaming `bytes` gọn, conformance test suite chạy cả native và WASI.

### Definition of Done (`v0.13.0`)
1. `ADR-035..041` được Agent 0 thật chốt `Accepted`; `SPEC.md`/`SPEC-lex.md` đồng bộ code; `SPEC §12` không còn tính năng cốt lõi ghi "chưa hỗ trợ".
2. `./vis-dev gate --fast` xanh, `clippy --workspace --all-targets -- -D warnings`, `0 unsafe` (theo phạm vi ADR chốt), R1..R11 xanh (kiểm soát R8 ≤ 40 và `goi_y.rs`), `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`), WASI smoke + 3-OS native xanh.
3. Soak 24h plateau, fuzz 8h đa lớp 0 crash/ICE/mismatch, toàn bộ negative security test (zip-bomb, ReDoS, JSON sâu, SSRF/DNS-pinning, Windows path/reparse/quoting, shell injection, `cap[*]`, plugin fuel/cap) xanh.
4. Benchmark 12 bài cũ + bài mới (`ref/weak`, `Iterator`, `async/select`, HTTP TLS concurrent, `compress`, `text`, `sqlite` pool) đạt ≤2% hồi quy hoặc có ADR giải trình.
5. Reference/docs 5 ngữ sinh lại, `vis-docs-check`/`vis-state-check`/`web-sync-check` xanh, có upgrade guide `0.12 -> 0.13`, asset ký Ed25519, tag annotated **`v0.13.0`** (không `v1.0.0`), Release Latest + E2E live + deploy web.

### Chứng minh "feature-complete `1.0`-scope nhưng chỉ tag `0.13.0`"
- Đưa vào tài liệu một **Ma trận 1.0-Scope** (cột: Năng lực | Trạng thái `0.13.0` | Test/Showcase | Mức ổn định) và **4–5 ứng dụng dogfood thực chiến** viết bằng chính ViScript `0.13.0`:
  1. Website ViScript chạy `http.serve` async TLS + graceful + `std/log` + `std/time` + `std/testing`.
  2. CLI thực dụng dùng `std/shell`, `std/compress`, `std/crypto`, `cap` tối thiểu, test snapshot + coverage.
  3. REST/SQLite service concurrent có timeout/`select`/cancel/`ref`/structured `Error`.
  4. Script ViShell + plugin WASI minh họa mở rộng an toàn.
- Nêu rõ trên Release Notes: *đủ phạm vi tính năng `1.0`, nhưng giữ tag `0.13.0` để tôi luyện ổn định và nhận phản hồi dogfood trước khi đóng băng SemVer `1.0`*.

### Danh sách Non-goal cần ghi tường minh
- Không `1.0.0`, không `vis migrate`, không shim tương thích ngược `0.12`.
- Không JIT/AOT machine code, không GC stop-the-world, không `eval`, không FFI C-unsafe.
- Không mobile/embedded/distributed runtime/GUI framework/ORM đầy đủ.
- Không full UCA/CLDR locale collation; không full suite crypto cấp cao (CA builder/PKCS/custom cipher).
- Không debugger remote attach/heap visualizer UI/branch-MC/DC coverage (ghi rõ mức subset đạt được).
- Không `ST-1288` (backlog nội bộ).

---

## 6. Sửa trực tiếp `agent/KE-HOACH-0.13.0.md` (theo mục)

1. **Đầu tệp**: thêm hộp quy ước `use std/<module>` + `<module>.<fn>`; tìm và thay toàn bộ `std.*` bằng `std/<module>` / `<module>.<fn>`. Ghi rõ dãy ADR mới là `ADR-035..041` (`ADR-034` đã là HTTP keep-alive/chunked).
2. **Mục bất biến**: làm rõ phạm vi `0 unsafe` (workspace vs dep ngoài như `blake3`) và thêm nhóm **bất biến bảo mật/DoS** (zip-bomb, ReDoS, depth limit, DNS-pinning, chống shell-injection).
3. **Mục sóng thực thi**:
   - Tách `0.13-5` thành `0.13-5a` (I/O, net, TLS, HTTP) và `0.13-5b` (`cap`, Windows, `std/shell`/ViShell, ABI v3).
   - Đặt 3 mốc freeze (**Architecture-Freeze** sau `0.13-0`, **Language & API Freeze** sau `0.13-4`, **Hard Feature-Freeze** sau `0.13-6`).
   - Thêm **kiểm kê 29 module/461 hàm** + **kiểm chứng `Cargo.toml` (`h2`, `flate2`, `blake3`)** vào `0.13-0`.
   - Chuyển `Read/Write/BufRead/Seek` (sync/async) + `signal` vào `0.13-3`; đưa nền `std/testing` lên `0.13-4`; áp named/default args theo từng module sau khi dọn trùng lặp.
   - Bổ sung cổng **micro-bench + leak check + `vis-diff`** vào cuối `0.13-1`, `0.13-3`, `0.13-5a` (không dồn hết sang `0.13-7`).
4. **Chi tiết từng ADR**: bổ sung các điểm bẫy ở mục 2 vào `ADR-035..041` (đặc biệt: xác minh cú pháp `--name` ở `ADR-038`, cấm giữ lock qua `await` ở `ADR-035`, must-use `Future` + PA1 stream + cancellation safety `select` ở `ADR-036`, 4 kiểu time + DST + `tzdb` ở `ADR-037`, blocking pool + SQLite pool + caps/DoS ở `ADR-039`, DAP/profiler subset + tách `goi_y.rs` + CI JSON/JUnit/SARIF + `cfg`/offline ở `ADR-040`, argv an toàn + Windows quoting ở `ADR-041`).
5. **Cuối tệp**: thêm bảng **Must-Have vs Fallback/Non-Goal**, **Ma trận 1.0-Scope + 4 app dogfood**, và ghi chú rõ `Q1–Q8` đang chờ **Agent 0 thật** duyệt (ý kiến tham vấn này không thay quyết định Agent 0).
6. **Kỷ luật commit**: khi áp dụng chỉnh sửa vào `agent/KE-HOACH-0.13.0.md`, tách riêng trong commit `[ST-00]`, không trộn code `[ST-###]`.

---

**Ưu tiên làm ngay sau lượt này**: chuẩn bị 1 gói bàn giao gọn theo `agent/MAU-BAN-GIAO-A0.md` (chỉ đưa **Đợt A**: `ADR-038` lõi, `ADR-035`, `ADR-036` kèm bảng kiểm kê 29 module và xác minh `Cargo.toml`/`SPEC §8.3`) để Agent 0 chốt dứt điểm kiến trúc nền trước khi mở bất kỳ nhánh code `0.13-1` nào.
