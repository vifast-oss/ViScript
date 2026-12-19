# Bối cảnh & Mục tiêu
- Dự án / Ngôn ngữ / Toolchain: **ViScript** (`vifast-oss/ViScript`) — ngôn ngữ/script runtime viết bằng Rust (workspace nhiều crate), có compiler, VM, interpreter, stdlib, CLI (`vis`), LSP, WASM host, package manager (`vis-pkg`/`visup`), web server dogfood, bộ công cụ dev (`bin/vis-*`). Toolchain Rust ghim theo repo (`rust-toolchain`/CI trong repo), chạy trên Linux/macOS/Windows (3-OS gates khi cần).
- Trạng thái hiện hành (đọc từ `agent/ACTIVE.md`, `agent/STATE.md`, `agent/ROADMAP.md`, `agent/QUEUE.md` tail, `agent/DECISIONS.md` VD-925..928, `agent/KE-HOACH-PHAT-HANH-VA-TOI-UU.md` @ HEAD `d73a6afa`, 2026-12-17):
  - **`v0.7.0` ĐÃ PHÁT HÀNH Latest** (2026-12-15, `ST-882`/`VD-912`, tag annotated `v0.7.0` tại `568efd4b`, 13 asset, smoke 3 máy PASS, web deploy build 20261215185757). `v0.6.0` giữ lịch sử, không retag.
  - Pha 4A/4B/Pha 5 (ST-868..882) DONE. Sóng cứng hoá hậu `v0.7.0` **ST-993..1166 DONE** (`R185`/`VD-926..927`): 172 ID / 185 commit ST vá đúng đắn/bảo mật/HTTP/TOML/LSP/fs/gói/chẩn đoán/history/archive/CTL; rà soát cặp Muse+Iceman PASS; cổng chốt `gate --fast` PASS, `vis-diff 100k lech=0`.
  - **`ST-1231` DONE** (15a4c525): đổi tên builtin nội bộ `std.*` sang `std/*` đồng bộ hiển thị `std/list` (chẩn đoán/tyck/loader/LSP/doc/explain, VM fast-code), bump `PHIEN_BAN -stdslash` + ghim lại khoá cache.
  - Sổ hàng việc: `1630` QUEUE (cuối `ST-1231` DONE). `SO-NO = 0/246/0/5/1 = 252` (0 mở). Không có mục BLOCKED đang mở trong `agent/BLOCKED.md`.
  - Chỉ số kho: 24 workspace crate, 5 tầng DAG, 0 `unsafe` (R2), 0 dep Cargo ngoài mới (ngoại lệ duy nhất `regex-lite` — ADR VD-521), `size_of::<Value>() == 32`, `VBC1 VERSION = 2`, `BLOCK_COUNT = 31`, `API-STD = 461/29`, `API-CODES = 59`, WASI sem 390/390.
  - R8 (số tệp `.rs` cấp 1 trong `crates/*/tests/`) = 37/40 (trần 40); `crates/vis-cli/tests` = 8/15 (trần 15). R1-mềm allowlist 0 mục; max `src/` ~995 dòng (`crates/vis-runtime/src/rt/chan.rs`); các tệp lớn cần chú ý: `crates/vis-vm/src/vm.rs` 994, `crates/vis-cli/src/repl.rs` 900, `crates/vis-cli/src/cli/bundle.rs` 782 (các số đo tại thời điểm ACTIVE; còn các tệp khác có thể sát 1000).
  - Git: working tree sạch tại HEAD `d73a6afa` (branch `main`).
- **Mục tiêu cần đạt được (câu hỏi của user)**: “Lên kế hoạch tiếp theo cho ViScript” sau v0.7.0 + sóng cứng hoá R185, bám quyết định A0 đã chốt (`VD-927`, `VD-928`). Cần một kế hoạch thực thi cụ thể, có thứ tự ưu tiên, phạm vi từng sóng/đợt, rủi ro và tiêu chí nghiệm thu, để Agent 2 có thể chạy tự chủ theo luật repo.

# Tri thức & Kiến trúc liên quan

## 1) Quyết định định hướng đã chốt (phải tuân thủ)
- **VD-927 (2026-12-16) — Định hướng v0.8.0: bản sạch nợ và chín công thái học trước 1.0**:
  - `v0.8.0` ưu tiên **nhất quán hơn số lượng tính năng, xoá legacy hơn giữ shim, một nguồn sự thật hơn nhiều parser trùng**; phá vỡ tương thích `0.7` **được phép** (chỉ có thể có `vis migrate --from 0.7` tạm thời, **xoá ở `0.9`** — nhưng xem VD-928).
  - **Quyết định mở khoá A0**:
    1. **ST-950b `proc.spawn`**: chốt `timeout` tổng + `idle_timeout`, `stderr` 3 chế độ `inherit|pipe|discard`, timeout ⇒ kill cả nhóm tiến trình rồi reap, lỗi có mã ổn định.
    2. **ST-972 HTTP/1.1 server**: làm đủ chunked request decode, keep-alive, pipelining tuần tự có trần, timeout/size cap, HEAD/204/304; **TLS native là non-goal** (đứng sau reverse proxy).
    3. **Cache v3**: bỏ nợ class-2 MAC; cache là dữ liệu không đáng tin, luôn kiểm biên + hash nguồn/phiên bản/tuỳ chọn, sai thì rebuild; bảo vệ bằng quyền thư mục người dùng.
    4. **Store/GC race**: một lock store bằng `std::fs::File::lock()` quanh install/GC/publish (không thêm dep) + thư mục gói bất biến ghi atomic.
    5. **Error model + trần tài nguyên**: lỗi dữ liệu/người dùng/giới hạn trong stdlib trả `Result`/`Option`, trap chỉ cho bất biến ngôn ngữ; bảng trần tập trung một chỗ ở `vis-core`.
    6. **Chẩn đoán**: `MsgId` phủ 100% mã VS01..VS08 + trap runtime VS05xx ở 5 ngôn ngữ, một pipeline sinh CLI/JSON/LSP/web, xoá fallback chuỗi rời.
    7. **Chữ ký chuỗi cung ứng**: xác minh Ed25519 mặc định cho release/sidecar/sparse metadata (tận dụng hạ tầng `ring`/`net-sig`), có tài liệu xoay khoá; bỏ đường tắt kiểm mặc định.
    8. **Dọn legacy**: xoá `vis pkg ...` shim, alias cũ, loader/format cũ; không giữ mã tương thích.
    9. **Non-goal tới 1.0**: TLS server native, tự host registry, sandbox OS-level, FFI/`unsafe`, mô phỏng cú pháp Python/JS.
  - **Năm sóng v0.8.0**:
    - **0.8-A Sạch nợ nền tảng**: gom helper fs vào `vis-core` (O_NONBLOCK/đọc có trần/create_new/atomic/lock store), gom parser số/TOML/URL/cookie/HTTP date, xoá code chết + shim, chia nhỏ file sát 1000 dòng (`repl.rs`, `async_http.rs`, `bundle.rs`, `goi.rs`, `fast_ops.rs`, `vm.rs`...), chỉnh luật R1/R8 theo kiến trúc module.
    - **0.8-B Lõi runtime & giao thức**: HTTP/1.1 server đủ (ST-972), `proc.spawn` (ST-950b), cache v3 + store lock, chốt plugin ABI/VISB, trần/cap tập trung, fuzz parser/protocol.
    - **0.8-C Công thái học DX**: chuẩn hoá global flags/exit code/help + shell completion; `vis check --json` schema v2; `vis explain` mọi mã; `vis fix`/migrate; REPL (multiline, completion, history search, `:type`, `:doc`); LSP quickfix/rename/inlay parity; `vis test` reporter/filter; `vis bench --compare`.
    - **0.8-D Ngôn ngữ & stdlib**: đóng băng Module v2.1, chuẩn hoá tên/kênh lỗi stdlib, xoá API trùng, bổ sung API ergonomic có chọn lọc; sinh docs/web/5 ngôn ngữ từ một nguồn.
    - **0.8-E Phát hành**: hoàn thiện `vis add/remove/update --dry-run/verify`, lock/store atomic, chữ ký bắt buộc, migration guide 0.7→0.8; 3-OS gate + soak/fuzz + `vis-diff 100k lech=0` + WASI + VSIX/web rồi mới tag/Release `v0.8.0`; sau `0.8` đóng băng API/format/diagnostics tiến tới `1.0`.
- **VD-928 (2026-12-16) — A0 chốt**: **KHÔNG làm `vis migrate`** và **bỏ qua tương thích 0.7** (chưa có người dùng 0.7 cần chuyển đổi tự động). Hướng dẫn sửa tay `vis.toml` trong `docs/nang-cap-0.7-len-0.8.md` §1 là đủ. Tiếp tục ưu tiên dọn nợ/kiến trúc/công thái học v0.8.0 theo VD-927; mọi quyết định phá vỡ 0.7 không cần shim.

## 2) Ràng buộc bất biến / luật repo (AGENTS.md + ACTIVE)
- **Chế độ phát triển hiện hành (`VD-289`)**: ưu tiên tối ưu kiến trúc, **không** chạy soak 4h/24h, **không** chạy fuzz 8h, **không** lặp 3× full gate. Cổng bắt buộc mỗi lát là `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0` nếu chạm compiler/runtime/VM); cuối mỗi Sóng chạy 1× `cargo clippy --workspace --all-targets -- -D warnings` (3 OS) + `bin/vis-targets` + WASI smoke.
- **Bất biến mã**: 0 `unsafe` (R2), 0 dep Cargo ngoài mới (ngoại lệ duy nhất `regex-lite`), `Value` 32B, `VBC1 VERSION = 2`, `FastOp ≤ 32`, `BLOCK_COUNT = 31`. Không đổi `size_of::<Value>()` / `VBC1 VERSION` / `FastOp` layout.
- **R1 cứng**: tệp `src/` ≤ 1.500 dòng. R1-mềm hiện 0 mục >1000 đang theo dõi (nhưng VD-927 yêu cầu chia nhỏ file sát 1000 dòng trong 0.8-A).
- **R8**: `crates/vis-cli/tests ≤ 15` và tổng `.rs` cấp 1 trong toàn workspace `crates/*/tests/ ≤ 40`. **Test tích hợp mới bắt buộc đặt vào `tests/<domain>/` + khai `#[path]` trong aggregator cấp 1 đã có**; không tạo tệp `.rs` cấp 1 mới trừ ngoại lệ đo tài nguyên được A0 duyệt.
- **Git/nhánh**: tách commit `[ST-00]` (sổ/ADR/API-STD/API-CODES/R<n>) khỏi `[ST-###]` (mã+test). Mọi commit tiếng Việt có dấu UTF-8. Nhánh `plan/*` dọn trong 24h sau merge; tối đa ≤8 worktree; không để nhánh đã merge đọng >24h. Không tạo/push nhánh dài ngày chỉ cho 1 journal.
- **Phát hành**: KHÔNG rewrite/xoá tag/Release `v0.1.0..v0.7.0`. `v0.7.0` Latest giữ nguyên. Không nhảy v1.0.0 khi chưa duyệt.
- **Subagent/chi phí (fleet policy trong ACTIVE)**: khi dùng fleet, chỉ model free `opencode-go/*` (Muse Ember 1.1 bắt buộc 1 bản/task + SubQ/Iceman đối chiếu), chỉ đọc; phiên chính implement/merge. Task cơ học nhỏ miễn subagent (ghi rõ). *Lưu ý: ACTIVE có ghi chú tạm dừng/mở lại fleet theo thời điểm; thực tế hiện tại nên ưu tiên phiên chính tự làm có kiểm chứng khi không có cặp model ổn định.*
- **Điều độ DeepSeek (VD-287)**: ưu tiên low-peak cho refactor lớn bằng LLM; cao điểm chỉ chạy nặng 0-LLM. (Nhưng AGENTS §7 cập nhật 2026-12-09: subagent free không cần điều độ theo cao/thấp điểm; phiên chính ưu tiên low-peak cho refactor lớn.)

## 3) Kiến trúc mã (điểm tựa để kế hoạch 0.8-A/B)
- **Workspace crates (24, 5 tầng DAG)**: `vis-core`, `vis-diag`, `vis-syntax`, `vis-types`, `vis-hir`, `vis-bytecode`, `vis-vm`, `vis-interp`, `vis-runtime`, `vis-loader`, `vis-pkg`, `vis-plugin-abi`, `vis-plugin-host`, `vis-plugin-macros`, `vis-http`, `vis-host-native`, `vis-host-linux`, `vis-fmt`, `vis-lsp`, `vis-cli`, `vis-up`, `vish-edit`, `vish-term`, `vis-conformance` (tên theo `ls crates`).
- **Dòng chảy chính**: nguồn `.vis` → `vis-syntax` (lexer/parser/CST) → `vis-hir`/`vis-types` (lower/tyck) → `vis-bytecode`/`vis-vm` (+ `vis-interp` đường tham chiếu) → `vis-runtime` (stdlib, host traits) → `vis-cli` (run/check/test/bench/doc/fmt/repl/bundle/cache...). `vis-loader` xử lý module/package/lock. `vis-pkg`/`vis-up` quản lý gói/toolchain. `vis-http` HTTP client/server. `vis-lsp` ngôn ngữ server.
- **Các điểm nợ kiến trúc mà VD-927 nhắm tới (điển hình, cần xác minh bằng grep khi làm)**:
  - Helper fs/IO an toàn bị lặp: mở `O_NONBLOCK`, kiểm tệp thường/cỡ, đọc có trần (`take`), `create_new` atomic, lock file, lọc symlink/FIFO — đã xuất hiện rải rác ở `vis-cli`, `vis-loader`, `vis-lsp`, `vis-pkg`, `vis-up`, `vis-runtime`, `vish-edit` qua các ST 1052..1165. 0.8-A yêu cầu gom vào `vis-core`.
  - Parser/chuẩn hoá trùng: số/TOML/URL/cookie/HTTP date/header/percent-decode/JSON escape rải ở `vis-core`, `vis-loader`, `vis-http`, `vis-runtime`, `vis-up` (các ST 1062/1069/1093/1097/1103/1115/1116/1134/1135/1136/1138/1147/1153/1154/1156/1157/1159/1160/1161/1163/1164/1166...). 0.8-A yêu cầu "một nguồn sự thật".
  - File sát ngưỡng 1000 dòng: `crates/vis-runtime/src/rt/chan.rs` 995, `crates/vis-vm/src/vm.rs` 994, `crates/vis-cli/src/repl.rs` 900, `crates/vis-cli/src/cli/bundle.rs` 782; VD-927 còn điểm tên `async_http.rs`, `goi.rs`, `fast_ops.rs` (cần kiểm tra kích thước thực tế khi lập task).
  - Shim/legacy cần dọn (VD-927/928): `vis pkg ...` shim (đã có chuyển tiếp mỏng), alias cũ, loader/format cũ; nhưng **không** làm `vis migrate` (VD-928) và không giữ mã tương thích 0.7.
  - Hai hàng mở khoá A0: **ST-950b** (`proc.spawn`) và **ST-972** (HTTP/1.1 server đủ) — READY để thiết kế/thi công theo khung VD-927.

## 4) Bề mặt API/CLI hiện có (để 0.8-C/D/E bám)
- CLI có: `run/check/test/bench/doc/fmt/repl/bundle/cache/explain/init/new/add/remove/sync/update/pkg .../lsp/doctor/version/watch/plugin` (theo help/ROADMAP; cần xác nhận thực tế khi làm).
- `proc.run*`/`proc.spawn` hiện có (spawn streaming stdout theo dòng, ST-877; ST-950b mở khoá nâng cấp timeout/idle/stderr/kill nhóm). `http.serve/serve_once` có (VD-766) nhưng ST-972 yêu cầu nâng lên HTTP/1.1 đủ (chunked req decode, keep-alive, pipelining tuần tự có trần...).
- Module v2.1 đã chốt (`/` path, `pub use`/`pub from`, `pub(pkg)`). `pub(pkg)` thay `pub(test)` (ST-880d). `vis.toml` + lock v4 + `$VIS_HOME` store atomic (ST-880..880c).
- Chẩn đoán: `API-CODES = 59`, `MsgId` đã phủ rộng 5 ngữ nhưng VD-927 yêu cầu "phủ 100% mã VS01..VS08 + trap runtime VS05xx ở 5 ngôn ngữ, một pipeline sinh CLI/JSON/LSP/web, xoá fallback chuỗi rời" — cần audit khoảng trống thực.

## 5) Rủi ro / điểm dễ vỡ khi làm v0.8.0
- **Rủi ro phá vỡ ngầm**: gom helper/parser "một nguồn sự thật" dễ đổi hành vi biên (ví dụ URL/cookie/TOML/HTTP header) — R185 vừa siết hàng loạt biên; phải giữ test hiện có và thêm test biên khi hợp nhất.
- **Rủi ro vòng phụ thuộc crate**: đưa helper fs/parser vào `vis-core` phải tôn trọng DAG 5 tầng; không được kéo `vis-http`/`vis-cli` logic ngược tầng.
- **Rủi ro hiệu năng/hồi quy**: chia file/di chuyển code không được đổi ngữ nghĩa VM/runtime; chạm VM/runtime phải có `vis-diff 100k lech=0` và benchmark hồi quy >2% khi liên quan.
- **R1/R8**: tách file phải giảm áp lực dòng nhưng không làm tăng số tệp test cấp 1 (R8). Ưu tiên module nội bộ (`mod foo;` thư mục) hoặc gom test bằng `#[path]`.
- **HTTP server (ST-972)**: chunked decode + keep-alive + pipelining + timeout/cap dễ tạo lỗ hổng slowloris/request smuggling/treo; phải tái dùng hardening R185 (đọc có trần, CTL guard, O_NONBLOCK, fail-closed).
- **proc.spawn (ST-950b)**: kill nhóm tiến trình + reap trên 3 OS có khác biệt (Unix process group vs Windows Job/Terminate); cần thiết kế API/semantics rõ và test khả chuyển.
- **Cache v3/store lock**: bỏ MAC class-2 nhưng phải giữ mô hình "cache không đáng tin"; lock `std::fs::File::lock()` cross-platform OK nhưng cần tránh deadlock với GC/install đồng thời; atomic dir publish phải an toàn crash.
- **Chữ ký Ed25519 bắt buộc (VD-927 mục 7)**: đổi hành vi xác minh mặc định có thể phá luồng cài đặt/offline hiện có; cần quyết định điểm bật (release asset / sparse metadata / sidecar) và đường chuyển đổi — nhưng VD-928 nói "bỏ qua tương thích 0.7" nên không cần shim 0.7, vẫn cần UX rõ cho người dùng mới.
- **"Xoá fallback chuỗi rời" chẩn đoán**: có thể làm lộ mã chưa có MsgId; phải audit trước khi xoá.

# Mã nguồn & Định nghĩa mấu chốt (điểm neo để khảo sát khi thực thi)

```text
agent/ACTIVE.md                # bảng điều khiển hiện hành (nguồn khởi động)
agent/KE-HOACH-PHAT-HANH-VA-TOI-UU.md  # lộ trình (đã cập nhật đến VD-927/928)
agent/DECISIONS.md             # VD-927/928 (định hướng 0.8.0 + bỏ migrate/compat 0.7)
agent/QUEUE.md                 # cuối file: ST-1231 DONE; các ST-950b/972/??? cần grep
agent/STATE.md                 # chỉ mục
agent/ROADMAP.md               # trạng thái hiện hành
AGENTS.md                      # luật repo, R1/R8, VD-289/288/279/511

Cargo.toml                     # workspace members, version, deps (kiểm tra regex-lite là dep duy nhất ngoài std)
crates/vis-core/               # nơi VD-927 yêu cầu gom helper fs/parser/trần tài nguyên
crates/vis-runtime/src/       # stdlib/runtime; rt/chan.rs 995 dòng (sát R1-mềm)
crates/vis-vm/src/vm.rs       # 994 dòng; fast_ops.rs (điểm tên VD-927)
crates/vis-cli/src/repl.rs    # 900 dòng
crates/vis-cli/src/cli/bundle.rs # 782 dòng
crates/vis-cli/src/cli/pkg.rs # shim `vis pkg ...` (ứng viên dọn legacy 0.8-A)
crates/vis-loader/src/         # loader v2, lock/resolve/graph; mục tiêu strict isolation + cache/store
crates/vis-pkg/src/goi.rs     # package manager core (điểm tên VD-927)
crates/vis-http/src/          # HTTP client/server; ST-972 nâng cấp server 1.1
crates/vis-up/src/            # updater/channel/install; chữ ký/sha/net-sig
crates/vis-lsp/src/           # LSP; MsgId/diagnostic pipeline
crates/vis-diag/src/          # diagnostic codes/messages (API-CODES/MsgId)
crates/vis-compiler/src/tyck/ # typecheck (điểm nhạy khi đổi ngữ nghĩa)
docs/API-STD.txt? docs/      # cần xác định file API-STD chuẩn (ACTIVE nói 461/29)
docs/nang-cap-0.7-len-0.8.md  # VD-928 nói hướng dẫn sửa tay §1 là đủ (cần kiểm tra tồn tại/nội dung)
bin/vis-dev                    # gate/check
bin/vis-state-check            # kiểm đồng bộ sổ
bin/vis-docs-check
bin/vis-targets                # wasm/WASI smoke
```

Định nghĩa/neo cần giữ đúng khi lập kế hoạch:
- `Value` 32B, `VBC1 VERSION = 2`, `FastOp <= 32` (ACTIVE).
- `API-STD = 461/29`, `API-CODES = 59`.
- R8: `crates/*/tests/*.rs` cấp 1 tổng <= 40, `vis-cli/tests` <= 15.
- Cổng phát triển: `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0` khi chạm compiler/runtime/VM). Clippy 3 OS + `bin/vis-targets` + WASI smoke cuối mỗi Sóng.

# Lỗi gặp phải / Các hướng đã thử (nếu có)
- Không có lỗi mã đang mở. Rủi ro thực tế là **nợ kiến trúc/nhất quán** sau nhiều đợt hardening khẩn:
  - Helper đọc file an toàn/O_NONBLOCK/trần/atomic đã được vá rải rác theo từng ST-10xx (R185) nên có nguy cơ drift/khác biệt hành vi biên giữa crate.
  - Parser/validator (URL/cookie/TOML/JSON number/HTTP header/percent-decode) cũng rải rác và đã được siết từng điểm.
  - Hai tính năng đã mở khoá nhưng chưa thi công: `ST-950b` (`proc.spawn` nâng cấp) và `ST-972` (HTTP/1.1 server đủ).
  - VD-927 yêu cầu "một pipeline sinh CLI/JSON/LSP/web" cho chẩn đoán + MsgId phủ 100% VS01..VS08 + trap runtime VS05xx ở 5 ngôn ngữ; trạng thái thực tế cần audit.
  - VD-928 loại bỏ `vis migrate` và tương thích 0.7, nên mọi kế hoạch 0.8-E/0.8-C không được phụ thuộc migration tooling.
- Hướng đã thử trước đó (lịch sử): hardening theo từng ST nhỏ, mỗi ST có test/cổng; hiệu quả cho vá lỗ hổng nhưng tạo nợ nhân bản helper. Sóng 0.8-A chính là hướng hợp nhất đã được A0 chốt.

# Câu hỏi cụ thể cần lập kế hoạch
1. **Lập kế hoạch thực thi v0.8.0 (sau R185, HEAD d73a6afa) theo VD-927 + VD-928** thành các đợt công việc có thể giao cho Agent 2 chạy tuần tự (mỗi đợt = 1 nhánh `plan/*` nhỏ, gọn, merge sớm). Hãy chia rõ Sóng 0.8-A → 0.8-E nhưng **ưu tiên thứ tự bắt tay vào việc ngay** (2-4 tuần công việc đầu tiên) và nêu phụ thuộc.
2. **Sóng 0.8-A (ưu tiên số 1)**: đề xuất thiết kế gom helper fs/atomic/O_NONBLOCK/đọc-có-trần/lock vào `vis-core` (hoặc module phù hợp nhưng tôn trọng DAG) mà không tạo vòng phụ thuộc; liệt kê nhóm call site cần di trú trước (vis-cli/loader/lsp/pkg/up/runtime/vish-edit/vis-http nếu có), chiến lược "một nguồn sự thật" cho parser số/TOML/URL/cookie/HTTP date, và cách chia file sát 1000 dòng (`chan.rs`, `vm.rs`, `repl.rs`, `bundle.rs`, `goi.rs`, `fast_ops.rs`, `async_http.rs`) an toàn (không đổi ngữ nghĩa, không tăng R8). Đưa checklist kiểm chứng cho mỗi lát.
3. **Sóng 0.8-B**: thiết kế khung cho **ST-972 HTTP/1.1 server đủ** (chunked request decode, keep-alive, pipelining tuần tự có trần, timeout/size cap, HEAD/204/304) và **ST-950b `proc.spawn`** (timeout tổng+idle, stderr inherit|pipe|discard, kill nhóm tiến trình rồi reap, mã lỗi ổn định, khác biệt Unix/Windows). Nêu các ca test/biên bắt buộc (slowloris, request smuggling, CRLF, CL/TE conflict, partial body, timeout, zombie/leak fd). Cũng nêu cache v3 + store lock (`File::lock()`) và chữ ký Ed25519 bắt buộc — nhưng phải tôn trọng VD-928 (không migration/compat 0.7) và giữ UX rõ.
4. **Sóng 0.8-C/D**: kế hoạch audit+đóng khoảng trống chẩn đoán (`MsgId` 100% VS01..VS08 + runtime VS05xx, 5 ngôn ngữ, một pipeline sinh CLI/JSON/LSP/web, xoá fallback chuỗi rời) và chuẩn hoá DX (global flags/exit code/help/completion, `check --json` schema v2, `explain` mọi mã, REPL/LSP/test/bench). Xác định việc nào có thể làm song song sau 0.8-A và việc nào phải chờ 0.8-B.
5. **Sóng 0.8-E**: kế hoạch phát hành `v0.8.0` (không `vis migrate`, không shim 0.7). Nêu điều kiện đóng băng, kiểm tra 3-OS, WASI, VSIX/web, chữ ký, docs "nâng cấp 0.7→0.8" (sửa tay), và tiêu chí "sau 0.8 đóng băng API/format/diagnostics tiến tới 1.0".
6. **Kế hoạch quản trị rủi ro & bằng chứng**: với mỗi sóng, nêu gate bắt buộc (`gate --fast`, `vis-diff 100k lech=0` khi chạm compiler/runtime/VM, clippy 3 OS cuối sóng, WASI smoke), cách tránh hồi quy R185 hardening, cách quản lý R1/R8, và cách ghi nhận VD/QUEUE/R<n>/commit theo luật repo.

Đầu ra mong muốn: một lộ trình thực thi có thứ tự rõ (W0..Wn), mỗi mục ghi mục tiêu, tệp/crate chính, phụ thuộc, rủi ro, test/cổng, và "xong khi nào". Không cần viết code; chỉ cần kế hoạch kỹ thuật đủ cụ thể để Agent 2 bắt tay làm ngay sau khi chủ dự án duyệt.

## 6) Bản đồ tệp lớn / điểm nóng (đo tại HEAD d73a6afa, wc -l)

Các tệp `src/` sát ngưỡng 1000 dòng (ứng viên 0.8-A chia nhỏ, nhưng phải giữ ngữ nghĩa):
- 995 `crates/vis-runtime/src/rt/chan.rs`
- 995 `crates/vis-interp/src/frame/expr.rs`
- 995 `crates/vis-types/src/tyck/expr/goi.rs`
- 994 `crates/vis-vm/src/vm.rs`
- 994 `crates/vis-vm/src/vm/fast_ops.rs`
- 993 `crates/vis-http/src/tests.rs` (test file trong src? cần xác nhận khi chạm; nếu là test thì R1 src vẫn tính theo src/)
- 993 `crates/vis-up/src/net.rs`
- 992 `crates/vis-diag/src/msg.rs`
- 991 `crates/vis-vm/src/vm/fast_exec.rs`
- 990 `crates/vis-http/src/async_http.rs`
- 990 `crates/vis-diag/src/explain.rs`
- 990 `crates/vis-cli/src/cli/check.rs`
- 987 `crates/vis-host-native/src/ngoai.rs`
- 984 `crates/vis-up/src/cli.rs`
- 984 `crates/vis-pkg/src/pkg/store.rs`
- 981 `crates/vis-types/src/lower/expr/goi.rs`
- 980 `crates/vis-runtime/src/builtin/goi.rs`
- 976 `crates/vis-syntax/src/cst.rs`
- 973 `crates/vis-syntax/src/parse/expr.rs`
- 900 `crates/vis-cli/src/repl.rs`
- 782 `crates/vis-cli/src/cli/bundle.rs`

Lưu ý: `vis-vm/src/vm/fast_exec.rs` và `vis-vm/src/vm/fast_ops.rs` là module con đã tách (lịch sử ST-861); `vm.rs` còn 994. `chan.rs` 995 nằm trong runtime rt. `vis-http/src/tests.rs` nằm dưới `src/` (đáng rà soát vị trí theo quy ước crate). Các tệp `goi.rs` xuất hiện nhiều nơi (tyck/lower/runtime builtin) — tên trùng nhưng vai khác; VD-927 gọi "goi.rs" có thể ám chỉ `vis-pkg/src/goi.rs` hoặc nhóm pkg; cần xác nhận ý đồ chính xác khi lập task.

## 7) Dấu vết nhân bản helper cần gom (bằng chứng grep nhanh)

`O_NONBLOCK` xuất hiện ở: `vis-cli/src/cli/bundle.rs`, `vis-cli/src/cli/fmt/ho_tro.rs`, `vis-cli/src/cli/bundle_goi.rs`, `vis-cli/src/cli/run.rs`, `vis-cli/src/repl.rs`, `vis-core/src/host/mod.rs`, `vis-core/src/host/fsio.rs`, `vish-edit/src/history.rs`, `vis-host-native/src/ngoai_stream.rs`, `vis-host-native/src/net.rs`, `vis-host-native/src/ngoai.rs`, `vis-loader/src/lock_meta.rs`, `vis-loader/src/modules/state.rs`, `vis-loader/src/modules/duong_dan.rs`, `vis-loader/src/audit_span.rs` (và có thể còn).
=> Đã có một phần ở `vis-core/src/host/fsio.rs` và `vis-host-native`; nhưng các CLI/loader/vish-edit vẫn tự mở. 0.8-A nên chọn API chuẩn ở `vis-core` (hoặc `vis-core::fs_safe`) rồi di trú call site theo cụm.

Lock file/store: `crates/vis-pkg/src/pkg/store_lock.rs`, `crates/vis-loader/src/home.rs` có `lock()`; VD-927 yêu cầu "một lock store bằng `std::fs::File::lock()` quanh install/GC/publish".

## 8) Trạng thái ST-950b / ST-972 (từ QUEUE tail)

- `ST-950` (DONE, Phần A `4c82e3df`): `proc.run` đọc stdout/stderr song song bằng reader threads, trần 8 MiB mỗi chiều (vượt ⇒ `Err` trần thay vì timeout oan), `han_chet` không panic. **Phần B bị tách thành ST-950b**.
- `ST-950b` (**READY**, chờ thi công; VD-927 đã mở khoá về mặt định hướng): `proc.spawn` idle timeout theo `VIS_CMD_TIMEOUT_MS`: giết tiến trình khi không có dòng mới quá ngưỡng, thông điệp nêu bản chất idle (`quá thời gian chờ dòng stdout`), `take(n)` không để tiến trình con; sửa câu ADR-031 §2 ở đợt sổ mở khoá. Kế hoạch chốt: `/tmp/opencode/st950-proccode-muse.md` §0/§2/§4 (ngoài repo). VD-927 bổ sung yêu cầu: timeout tổng + idle_timeout, `stderr` 3 chế độ `inherit|pipe|discard`, timeout ⇒ kill cả nhóm tiến trình rồi reap, lỗi có mã ổn định.
  => Cần hòa hợp phạm vi: ST-950b cũ (idle timeout cho spawn streaming) vs VD-927 (thiết kế đầy đủ hơn). Kế hoạch phải quyết định làm 1 nhát mở rộng hay chia nhỏ tương thích.
- `ST-953` (DONE): H0 harness spawn(vm) truyền engine thật; H1 đếm header theo dòng, CL rỗng 400, lưu `http11`/`giu_ket_noi`, khung HEAD/204/304 (runtime vẫn đóng); H2 `DocChunked` thuần byte chưa nối runtime; H4 client sync+async không-thân cho 1xx/204/304; giữ fail-closed TE rỗng.
- `ST-972` (**READY**, VD-927 mở khoá): H3 nối runtime cho chunked + keep-alive + giữ byte dư pipelining: `DocThanChunked`, `goi_handler` truyền `giu`/`la_head` thật, `HAN_IDLE` 20s, trần request/kết nối; `serve_once` ép đóng. Kế hoạch chốt: `/tmp/opencode/st972-http-h3-{muse,iceman}.md` (ngoài repo). VD-927 bổ sung: chunked request decode, keep-alive, pipelining tuần tự có trần, timeout/size cap, HEAD/204/304; TLS native non-goal.

## 9) Các bất biến/ngữ nghĩa không được phá (rút từ R185/VD-926)

- HTTP: HEAD sync không chờ thân; HTTP/1.1 thiếu/rỗng Host trả 400; absolute-form chuẩn hoá scheme/host; CL 0 cho HEAD/no-body; 1xx/204/304 không thân; TE rỗng fail-closed; CTL trong giá trị header bị từ chối (giữ HTAB) cả H1/H2/client/server/visup; request builder lọc trùng Authorization/Cookie.
- URL: từ chối authority nhiều `:` không bọc `[]`, IPv6 trần nhiều `:` không bọc, `[` thiếu `]`, ngoặc vuông lạc, fragment bị bỏ khỏi request-target; chỉ chữ số thập phân cho port; query-only giữ path `/`.
- TOML/JSON/parser: float/int TOML chặt (không `.5`, `1.`, `01.*`, không `+` trong 0x/0o/0b), từ chối control thô/CR đơn trong chuỗi; JSON số RFC 8259, `\u` chỉ hex, không control thô; semver/PAX/lock_meta chỉ chữ số thập phân.
- FS an toàn: FIFO/symlink/thư mục phải fail-closed ở đường đọc/ghi nhạy cảm; O_NONBLOCK trên Unix khi mở có thể bị treo; đọc có trần + take(max+1); atomic create_new cho init/ghi nhạy cảm.
- stdlib: `str.upper/lower/title/escape_html` kiểm trần MAX_STR_BYTES sau case-fold/mở rộng; `bytes.write_u64_*` từ chối số âm; `csv.parse_with` chặn vượt MAX_LIST_ELEMS; `time.parse_duration` checked_mul.
- Process: `proc.run` đọc stdout/stderr song song, trần 8 MiB mỗi chiều, không panic trên `han_chet`.

## 10) Đề xuất cấu trúc sóng để planner cụ thể hoá (tham khảo, planner có thể chỉnh)

- **W0 — Chuẩn bị 0.8-A (1 đợt nhỏ, không đổi ngữ nghĩa)**: audit + thiết kế API gom helper.
  - Khảo sát tất cả helper đọc/ghi/lock/open O_NONBLOCK hiện có (`vis-core::host::fsio`, `vis-host-native::ngoai*`, `vis-cli` `doc_tep_chuoi/mo_*`, `vis-loader` `doc_*`, `vis-lsp workspace::mo_doc`, `vish-edit history`, `vis-pkg` lock/store).
  - Chốt module đích trong `vis-core` (ví dụ `vis_core::fs` / `vis_core::io_safe`) với API tối thiểu: `mo_doc_tap_thuong`, `doc_bytes_co_tran`, `doc_chuoi_co_tran`, `ghi_atomic_create_new`, `khoa_file_tap_tin` (tên minh hoạ — cần tên tiếng Việt nhất quán repo).
  - Xuất bảng call-site di trú theo cụm (CLI / loader / lsp / pkg / up / runtime / vish-edit). Không di trú hết một lần.
  - Cổng: `gate --fast` + `vis-diff 100k` (chỉ nếu chạm runtime/compiler; W0 có thể chỉ docs/thiết kế).

- **W1 — Di trú fs-safe cụm 1 (CLI + vish-edit + lsp)**: thay helper trùng bằng API `vis-core`, giữ thông điệp lỗi tương thích ở mức cần thiết; thêm test FIFO/symlink/trần theo R8 (dùng aggregator `#[path]`).
- **W2 — Di trú fs-safe cụm 2 (loader + pkg + up + host-native/runtime liên quan)**: gom lock store (`File::lock()`) quanh install/GC/publish; chốt atomic dir publish.
- **W3 — Một nguồn sự thật cho parser/validator**: gom percent-decode/URL authority parse/HTTP header CTL check/cookie date-number parse/TOML number-string primitives vào `vis-core` (hoặc crate nhỏ tầng thấp phù hợp DAG), rồi cho `vis-http`/`vis-up`/`vis-loader`/`vis-runtime` dùng chung. Cẩn thận không tạo vòng phụ thuộc.
- **W4 — Chia file sát 1000 dòng (không đổi ngữ nghĩa)**: tách `chan.rs`/`vm.rs`/`repl.rs`/`bundle.rs`/`fast_ops.rs`/`async_http.rs`/`goi.rs` (xác nhận file thật) thành module con; mỗi lát 1 file + gate + diff.
- **W5 — ST-950b `proc.spawn` đầy đủ**: thiết kế API/semantics 3 OS, implement timeout tổng+idle, stderr 3 chế độ, kill nhóm tiến trình rồi reap, mã lỗi ổn định; cập nhật ADR-031/QUEUE/VD.
- **W6 — ST-972 HTTP/1.1 server đủ**: chunked req decode, keep-alive, pipelining tuần tự có trần, timeout/size cap, HEAD/204/304; harness/test slowloris/smuggling/CL-TE/partial.
- **W7 — Cache v3 + chữ ký Ed25519 bắt buộc**: bỏ MAC class-2; hash nguồn/phiên bản/tuỳ chọn; quyền thư mục; Ed25519 verify mặc định cho release/sidecar/sparse metadata; tài liệu xoay khoá; UX lỗi rõ (không shim 0.7).
- **W8 — Chẩn đoán MsgId 100% + pipeline một nguồn**: audit VS01..VS08 + VS05xx trap runtime; điền 5 ngôn ngữ; một pipeline sinh CLI/JSON/LSP/web; xoá fallback chuỗi rời sau khi phủ đủ.
- **W9 — DX/CLI polish**: global flags/exit code/help/completion; `check --json` schema v2; `explain` mọi mã; REPL/LSP/test/bench cải tiến nhỏ nhưng nhất quán.
- **W10 — Dọn legacy + 0.8-D**: xoá `vis pkg ...` shim/alias/loader-format cũ (theo VD-928 không giữ compat 0.7), đóng băng Module v2.1, chuẩn hoá tên/kênh lỗi stdlib, xoá API trùng, bổ sung ergonomic có chọn lọc; sinh docs/web/5 ngôn ngữ từ một nguồn.
- **W11 — Đóng 0.8.0**: `vis add/remove/update --dry-run/verify`, lock/store atomic, chữ ký bắt buộc, migration guide 0.7→0.8 (sửa tay, không tool migrate), 3-OS gate + soak/fuzz + `vis-diff 100k lech=0` + WASI + VSIX/web rồi mới tag/Release `v0.8.0`.

## 11) Tiêu chí "xong" cho kế hoạch (để planner bám)

Một kế hoạch tốt phải:
- Chọn **thứ tự bắt tay ngay** (W0/W1 cụ thể trong 1-2 đợt đầu), không chỉ liệt kê 5 sóng lớn.
- Nêu rõ mỗi đợt sửa crate/tệp nào, không đổi hành vi gì, thêm test gì, chạy cổng nào.
- Tôn trọng R1/R8/DAG/0-unsafe/0-dep-mới/VD-928.
- Có chiến lược rollback/nhánh nhỏ (`plan/*`) và tiêu chí merge.
- Nêu rõ việc nào **cần Agent 0 quyết** tiếp (nếu có điểm mơ hồ: ví dụ phạm vi ST-950b so với VD-927, API `proc.spawn` stderr/timeout, định dạng cache v3 hash input, phạm vi "chữ ký bắt buộc" cho sparse metadata/offline).
- Không đề xuất `vis migrate` và không đề xuất lớp tương thích 0.7.

## 12) Dữ liệu vận hành / ngữ cảnh môi trường

- Repo: `/home/ps/ViScript`, branch `main`, HEAD `d73a6afa`.
- Working tree sạch.
- Log/cổng nên để ngoài repo (theo AGENTS): `/home/ps/vislogs/` khi chạy nặng.
- Cổng chuẩn phát triển: `./vis-dev gate --fast` và `VIS_DIFF_N=100000 ./bin/vis-diff` khi chạm compiler/runtime/VM.
- Kiểm sổ: `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all`.
- Không đọc toàn file `agent/QUEUE.md`/`agent/DECISIONS.md` (lớn); chỉ đọc đuôi/phần liên quan.

## 13) Gợi ý các câu hỏi A0 có thể cần chốt (planner nên đánh dấu rõ)

- **ST-950b vs VD-927**: VD-927 mở khoá `proc.spawn` với timeout tổng + idle_timeout + stderr 3 chế độ + kill nhóm + mã lỗi ổn định; ST-950b cũ chỉ nói idle timeout + không rò con khi `take(n)` + sửa ADR-031. Có gộp thành một ST-950b mở rộng hay tách `ST-950c`? (ảnh hưởng phạm vi ADR/QUEUE).
- **Cache v3 "bỏ nợ class-2 MAC"**: input hash chuẩn gồm những gì (source bytes, VBC1 version, PHIEN_BAN, target triple, flags, stdlib version...)? có cần versioned cache key (`cache-v3`) để tự bỏ cache cũ?
- **"Chữ ký Ed25519 bắt buộc cho release/sidecar/sparse metadata"**: bắt buộc ở điểm nào (visup install/update, vis pkg fetch sparse, cả offline file)? khi thiếu chữ ký thì fail cứng hay có cờ opt-in tạm cho dev local? (VD-928 cấm shim 0.7 nhưng không nói rõ chính sách chữ ký cho dev).
- **Gom parser vào vis-core**: `vis-core` hiện đã có `host`/một số util; thêm URL/TOML primitives/HTTP header validator có làm phình `vis-core` quá mức không? có nên tách `vis-core::parse`/`vis-netutil` tầng thấp (nhưng không thêm crate mới tùy tiện theo luật dep/crate)?
- **Dọn `vis pkg ...` shim**: VD-927 nói "xoá `vis pkg ...` shim" nhưng VD-928 nói "không giữ mã tương thích 0.7" (mục tiêu tương thích user), còn CLI shim là bề mặt lệnh; có thể xoá hẳn hay cần cảnh báo 1 bản? (mặc định theo VD-927: xoá).

Kết thúc bối cảnh. Hãy lập kế hoạch kỹ thuật chi tiết, thực dụng, có thứ tự thực thi ngay.

## 14) Phụ lục: nhóm di trú fs-safe đề xuất (để planner ra lệnh cụ thể)

Nhóm A (CLI, rủi ro thấp, không chạm VM):
- `crates/vis-cli/src/cli/bundle.rs` (O_NONBLOCK)
- `crates/vis-cli/src/cli/bundle_goi.rs`
- `crates/vis-cli/src/cli/run.rs`
- `crates/vis-cli/src/cli/fmt/ho_tro.rs`
- `crates/vis-cli/src/repl.rs`
- Kỳ vọng: dùng chung helper đọc tệp nguồn/script có trần; giữ thông điệp lỗi người dùng; test FIFO/thư mục/symlink nơi đã có pattern.

Nhóm B (LSP + editor, rủi ro thấp):
- `crates/vis-lsp/src/workspace.rs` / `cay.rs` / `jsonrpc` đã có vá O_NONBLOCK+trần; rà soát còn điểm tự mở không.
- `crates/vish-edit/src/history.rs` (O_NONBLOCK + trần 16MiB đã vá) — chỉ gom nếu API chung phù hợp, tránh overfit.

Nhóm C (loader/pkg/up, rủi ro trung bình vì ảnh hưởng resolve/install):
- `crates/vis-loader/src/lock_meta.rs`, `modules/state.rs`, `modules/duong_dan.rs`, `audit_span.rs`
- `crates/vis-pkg/src/pkg/store_lock.rs`, `pkg/store.rs`, `goi.rs`, `sua_toml.rs`, `publish path`
- `crates/vis-up/src/net.rs`, `cli.rs`, `store/install/settings/sha`
- Kỳ vọng: lock store dùng `File::lock()` một chỗ; atomic dir publish; không đổi format lock v4.

Nhóm D (host-native/runtime, rủi ro cao hơn vì chạm host capability):
- `crates/vis-host-native/src/ngoai.rs`, `ngoai_stream.rs`, `net.rs`
- `crates/vis-runtime/src/rt/*` (chỉ nơi thực sự mở file thô)
- Kỳ vọng: không đổi semantics capability/sandbox; mọi thay đổi chạm runtime phải vis-diff 100k.

## 15) Phụ lục: nhóm hợp nhất parser/validator đề xuất

Nhóm P1 (chuỗi/byte validator thuần, dễ vào vis-core):
- kiểm tra CTL header (đã có pattern trong vis-http/vis-up net theo R185; cần một nguồn thật)
- percent-decode hex cứng (vis-lsp/vis-up/url)
- parse số thập phân chặt "chỉ chữ số ASCII" (cookie max-age, lock_meta version, PAX length, port...)
- TOML scalar primitives đã siết (dấu, `_`, base prefix, escape `\u/\U`, control char)

Nhóm P2 (URL/cookie/HTTP date — cẩn thận DAG):
- URL authority parse/split host-port/IPv6 bracket validation: đang lặp giữa `vis-http` và `vis-up` và `vis-runtime url` (theo lịch sử ST-1070/1103/1111/1153/1154...).
- cookie Expires/Max-Age parse: `vis-core cookie` đã vá; kiểm xem ai khác tự parse.
- HTTP date/target absolute-form: `vis-http`.

Ràng buộc DAG: `vis-core` không được phụ thuộc `vis-http`/`vis-up`/`vis-cli`. Hướng an toàn: đặt primitive validator ở `vis-core` (module mới nhỏ, ví dụ `vis_core::parse` hoặc `vis_core::text`), các crate trên phụ thuộc `vis-core` đã có sẵn.

## 16) Phụ lục: kiểm chứng tối thiểu mỗi đợt

Với mọi đợt chạm mã:
- `./vis-dev gate --fast` PASS.
- Nếu chạm compiler/runtime/VM/loader resolve ảnh hưởng thực thi: `VIS_DIFF_N=100000 ./bin/vis-diff` => `lech=0`.
- Nếu kết thúc sóng: `cargo clippy --workspace --all-targets -- -D warnings` (3 OS khi có điều kiện) + `bin/vis-targets` + WASI smoke.
- Test mới đặt trong `tests/<domain>/` và nối qua aggregator `#[path]`; không tăng R8 cấp 1.
- Không dùng `unwrap/expect` mới trong đường runtime sản phẩm (theo thói quen repo; panic chỉ test).
- Commit tiếng Việt có dấu UTF-8; tách `[ST-00]` / `[ST-###]`.

Với đợt 0.8-A gom helper:
- Giữ nguyên thông điệp lỗi công khai quan trọng (hoặc cập nhật test/golden có chủ đích trong cùng ST).
- Test bắt buộc: FIFO không treo (O_NONBLOCK), symlink bị từ chối nơi contract yêu cầu, thư mục bị từ chối, trần size + take(max+1), atomic create_new không ghi đè symlink, lock file độc quyền.
- Không đổi semantics capability/sandbox của `vis-host-native`/`vis-runtime`.

Với đợt 0.8-B HTTP server:
- Unit/integration: chunked hợp lệ, chunk ext bị từ chối/đúng policy, trailer giới hạn, CL+TE conflict, TE rỗng, thiếu Host 400, HEAD/204/304 không thân, keep-alive nhiều request, pipelining tuần tự, body quá trần 413/đóng, idle timeout, slow header/body.
- `serve_once` vẫn đóng; `serve` giữ kết nối theo policy rõ.

Với đợt 0.8-B proc.spawn:
- stdout/stderr pipe/inherit/discard.
- timeout tổng, idle_timeout (không có dòng mới), `take(n)` không rò zombie.
- kill nhóm tiến trình rồi reap (Unix process group; Windows job/tree tương đương).
- mã lỗi ổn định/MsgId/diagnostic rõ (không panic).

Với đợt 0.8-C chẩn đoán:
- Audit script/grep cho mã VS01..VS08 và runtime VS05xx không có MsgId.
- Golden/message tests theo 5 ngôn ngữ (`vi/en/ja/zh/ko`).
- Một nguồn sinh CLI/JSON/LSP/web (không bảng chuỗi rời).

## 17) Phạm vi tuyệt đối không làm trong kế hoạch này

- Không làm `vis migrate` (VD-928).
- Không thêm lớp tương thích 0.7 / shim giữ hành vi cũ (VD-928).
- Không bật TLS server native.
- Không tự host registry / sandbox OS-level / FFI / `unsafe`.
- Không thêm dep Cargo mới.
- Không đổi VBC1 VERSION, Value layout, FastOp layout.
- Không rewrite tag/release cũ.
- Không chạy soak/fuzz dài trong chế độ phát triển VD-289; chỉ đưa vào điều kiện phát hành 0.8-E.

## 18) Mẫu tiêu chí nghiệm thu cho một đợt 0.8-A (ví dụ)

Đợt "W1 — gom helper đọc file an toàn cho CLI":
- Mục tiêu: `vis-cli` không còn tự mở file theo pattern rải rác cho các đường đã chọn; dùng `vis-core` helper.
- Tệp: `crates/vis-core/src/host/fsio.rs` (hoặc module mới), `crates/vis-cli/src/cli/{bundle,bundle_goi,run,fmt/ho_tro}.rs`, `crates/vis-cli/src/repl.rs`, aggregator test `crates/vis-cli/tests/*.rs` + `tests/<domain>/w1_fs_safe.rs`.
- Không đổi: định dạng bundle, ngữ nghĩa run/repl/fmt, thông điệp lỗi trừ khi chuẩn hoá có chủ đích.
- Test: FIFO bị từ chối/timed out đúng như trước; file thường đọc OK; quá trần bị từ chối; symlink policy giữ nguyên.
- Cổng: `./vis-dev gate --fast`; `VIS_DIFF_N=100000 ./bin/vis-diff` nếu có chạm đường thực thi (thường CLI đọc nguồn -> nên chạy diff khi đổi loader/run path).
- Xong khi: grep không còn `O_NONBLOCK` tự lặp ở nhóm file đã di trú (trừ lý do được ghi chú), gate PASS, diff lech=0 (nếu chạy), commit `[ST-xxx]` tiếng Việt có dấu.

## 19) Ghi chú về tên file "goi.rs" / "async_http.rs" trong VD-927

VD-927 liệt kê `repl.rs`, `async_http.rs`, `bundle.rs`, `goi.rs`, `fast_ops.rs`, `vm.rs`... Cần ánh xạ thực tế:
- `repl.rs` -> `crates/vis-cli/src/repl.rs` (900 dòng) rõ.
- `bundle.rs` -> `crates/vis-cli/src/cli/bundle.rs` (782) rõ; cũng có `bundle_goi.rs`.
- `async_http.rs` -> `crates/vis-http/src/async_http.rs` (990) rõ.
- `fast_ops.rs` -> `crates/vis-vm/src/vm/fast_ops.rs` (994) rõ.
- `vm.rs` -> `crates/vis-vm/src/vm.rs` (994) rõ.
- `goi.rs` -> ứng viên `crates/vis-pkg/src/goi.rs` (cần kiểm tra size) hoặc `crates/vis-runtime/src/builtin/goi.rs` (980) hoặc `crates/vis-types/src/*/goi.rs`. Planner nên chọn file thực sự gây áp lực R1 và có trách nhiệm lớn; xác nhận bằng `wc -l` trước khi mở ST.

## 20) Kỳ vọng đầu ra của planner

Hãy trả về kế hoạch theo cấu trúc:
1. Tóm tắt chiến lược (5-10 dòng).
2. Thứ tự thực thi ngay (W0-W3 chi tiết nhất).
3. Kế hoạch 0.8-B/C/D/E (mức thiết kế vừa đủ để không lệch hướng).
4. Bảng rủi ro & quyết định cần A0 chốt.
5. Checklist cổng/bằng chứng cho mỗi đợt.
6. Đề xuất đặt tên ST/nhánh/commit cho 3 đợt đầu.
