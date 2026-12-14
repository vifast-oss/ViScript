<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Kế hoạch Hoàn thiện & Phát hành ViScript (`v0.6.0 DONE → Pha 4A DONE (R175) → Pha 4B/5 Hoàn thiện ST-873..882 ĐÃ DUYỆT · Tạm hoãn Hiệu năng`)

> **Vai trò tệp**: Bản điều phối tổng thể cho **Agent 2** sau phát hành **`v0.6.0` Latest** (`VD-887`, 2026-12-14) và Pha 7 bổ sung (`ST-863..867`, `R173`/`R174`, `VD-888..891`).
> **Ưu tiên hiện hành (`VD-892..895`, Agent 0 phê duyệt tổng thể 2026-12-15)**:
> 1. **ĐÃ XONG (`v0.6.0` + bổ sung)** — **Pha 3 Async v2 (`ST-842..845b`, `R167..R170`)**, **Pha 7 Hiệu năng (`ST-857..867`, `R171..R174`, 9/12 bài thắng Python runtime, R1-mềm 0 mục)** và **Pha 4A Ngôn ngữ & DX (`ST-868..872`, `R175`/`VD-895`)**.
> 2. **TẠM HOÃN HIỆU NĂNG THÊM** — không mở chiến dịch tối ưu vi mô mới cho đến khi hoàn thiện toàn bộ các phần còn thiếu về ngôn ngữ, DX, đa ngữ, thư viện chuẩn và công cụ (chỉ giữ chốt không hồi quy >2% khi sửa VM/runtime).
> 3. **MỞ TIẾP & TỰ CHỦ NỐI TIẾP (`ST-873..880`)** — Agent 2 tiếp tục **Pha 4B (`ST-873..877`) → Pha 5 (`ST-878..880`)** trên nhánh mới `plan/pha4b-stdlib-san-xuat`, đánh số báo cáo `R176+` và `--ff-only` vào `main` sau mỗi sóng mà không cần xin duyệt lại từng sóng.
> 4. **CHỜ CHỐT CUỐI (`ST-881..882`)** — Pre-Freeze 3-OS (`soak 24h` + `fuzz 8h`, `VD-288`) và tạo tag/Release công khai kế tiếp vẫn chờ xác nhận cuối của chủ dự án.

---

## 0. Mốc đã hoàn thành (`R159..R175` + `v0.6.0`, `1417` hàng `QUEUE`, cuối `DONE` `ST-872`)

- **Pha 1 Core Soundness (`ST-806..ST-813`)**: `SO-NO = 0 mở / 246 đóng`, `self` thật mọi `impl`, đóng `#235`/`#249`, `list[float]` rỗng `.sum()` = `0.0`, K3 `push`, `const` nâng `Option`.
- **Pha 2 Cú pháp & Công thái học — Sóng E (`ST-814..ST-826`)**: 20 method `Option`/`Result` + vá soundness HOF, sugar `bytes`, pipe `|>` đa đối số + `_`, `with` lồng chấm, format spec mở rộng, nối dòng `.method()`, `in`/`not in`, cắt lát `xs[a..b]`, `Config()` mặc định + unit variant theo `expect`, REPL v2, chẩn đoán đa ngữ `MsgId`, LSP inlay + goto xuyên gói + VSIX closure.
- **Phát hành `v0.5.0` & Sóng W/W2 (`ST-827..ST-841d`, `VD-850..874`)**: `v0.5.0` + `v0.5.1` Latest; WASI **390/390**; 5 ngôn ngữ (`vi`/`en`/`ja`/`zh`/`ko`) cho web/docs/chẩn đoán; máy chủ dogfood [`web/server/main.vis`](../web/server/main.vis) + URL sạch + markdown runtime.
- **Pha 4A Ngôn ngữ & DX (`ST-868..872`, `VD-892..895`, `R175`) — DONE**:
  - Module v2 lõi + di chuyển sạch: cô lập `mod_id`, namespace mặc định, `as`, `from ... use`, `../`, 0 `{}`/`*`; đồng bộ `vis fmt`/`doc`/`LSP`/`check`/`new`, migrate `web/server/**`, `test/**`, `docs/SPEC.md`, examples; vá `da_tep` WASI (`73201ec9`).
  - `vis test` giữ ngữ cảnh module gốc + `pub(test)`; Warning `VS0417`/`VS0418`, `MsgId` 100% 5 ngôn ngữ, `long_help` `zh`/`ko`, `API-CODES 57→59`.
  - Generic: derives `Eq/Show/Json` theo instantiation, `Node[T]?` đệ quy, `from_json[T]`, audit HOF `#237`; upcast cụ thể/bound `T → dyn Trait` qua container/hàm generic; `pub`/`pub(test)` cho `const`/alias/newtype/enum xuyên module.
- **Async v2 + Pha 7 + `v0.6.0` (`ST-842..867`, `VD-875..891`, `R167..R174`)**:
  - Async v2: `http.resp_bytes` (`API-STD 420/27`), HTTP server đa kết nối event loop, 7 HTTP client method async (kể cả h2 body), timer hợp tác `time.sleep_ms`, `scope:` có cấu trúc (W=1/2/4), `spawn` closure + capture tĩnh `VS0413`, `async fn` trong `trait` + `spawn d.m()`.
  - **`v0.6.0` Latest** (`2026-12-14`, `6bd68c8e`): 13 asset, smoke 3 máy PASS, web `build-20261215022302`.
  - Pha 7 (`ST-857..867`): **9/12 bài benchmark thắng Python runtime** (`str_transform` 0,48×, `fib_rec` 0,90×, `stream_pipeline` 0,97×, `sort_records` 0,96×); R1-mềm allowlist **0 mục** (`max src/` 995 `goi.rs`, `fast_exec.rs` 991, `fast_ops.rs` 994, `FastOp ≤ 32 B`).

---

## 1. Ưu tiên 1 — Pha 4A: Hoàn thiện Ngôn ngữ, Module DX, Generic & Đa ngữ (`ST-868..872`, **`DONE`** — `R175`/`VD-895`)

*Đánh số lại sạch `ST-868..` (thay dải dự kiến `ST-846..856` cũ vì `ST-857..867` đã cấp cho Pha 7). Thi công trên nhánh `plan/pha4a-ngon-ngu-dx`; `ADR-024` (thiết kế lại Module v2 không giữ di sản ở `VD-894`) & `ADR-025` đã **ACCEPTED** bởi `VD-892`/`VD-894`.*

| Task | Mục tiêu & Chỗ sửa chính xác | Tiêu chí xong & Cổng bắt buộc |
|---|---|---|
| **ST-868** | **(Hệ thống Module v2 lõi · `ADR-024` §2 / `VD-894`)** (a) **Cô lập `mod_id`**: `Lowerer::declare` lọc trùng `VS0302` theo `mod_id`; VM `codegen` + `vis-interp` điều phối hàm & `impl`/`dyn` theo `sym`/`RecId`/`EnumId` (chỉ `mod_id == 0` đăng ký `main`). (b) **Namespace-by-Default** cho mọi `use` (`std`/`./`/`../`/`pkg`): gọi qua `ns.fn`/`ns.Type`/`dyn ns.Trait`/`ns.Enum.Var`, mở rộng `VS0211` chống che tên namespace. (c) **Nhóm & `as` & `from ... use` & `../`**: `use` 3 dạng (`,`, `:`, `INDENT`, 0 `{}`/`*`, cấm `pub use`) + `as` theo ngữ cảnh; `from <mod> use <items>` (1 dòng & `INDENT` + `as`, lookahead `use`); `../` qua `Punct("..")` + chặn thoát gốc dự án `VS0701` + sửa `duong_dan.rs` (`rel_cua`/`ung_vien`); hỗ trợ `.vish`. | Test đỏ-trước: 2 module trùng `fn helper()`/`type Config`+`impl Show` parity interp≡VM; `use ./math` ⇒ `math.abc()` OK, gọi trần ⇒ `VS0301`; `use` `,`/`:`/`INDENT` + `as` + `from ... use` + `../` ở `.vis`/`.vish`; âm tính `std.*`/`{}`/`*`/`VS0703`/`VS0302`/`VS0211`/`VS0701`; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-868b** | **(Công cụ & Di chuyển sạch Module v2 · `ADR-024` §3 / `VD-894`)** Đồng bộ công cụ đọc từ CST: `vis fmt` (idempotent 3 dạng `use` + `from ... use` + `as` + chú thích), `vis doc` (`trich_uses`), `vis lsp` (`analysis/module.rs` + `code_action`), `vis new`. Chuyển sạch 0 legacy toàn bộ `web/server/**/*.vis`, `test/**`, `crates/vis-cli/tests/cli_it/modules.rs`, `bundle.rs`, `examples/`, `docs/SPEC.md` §3.1/§8.1 và `doc-examples`. | `vis fmt` idempotent; `vis doc --format json`; `vis new` xanh `check`/`run`/`test`; toàn bộ `web/server/**`, `test/**`, `./vis-dev check` (`doc-examples`, `examples-smoke`), `gate --fast` và `vis-diff 100k lech=0` XANH 100%. |
| **ST-869** | **(Vá `vis test` + `pub(test)` · `ADR-024` §4)** (a) Sửa `vistest/ca.rs`: chạy `test fn` trong ngữ cảnh **đường dẫn tệp gốc** (không ghi sang `/tmp/t.vis` làm gãy `use ./`/`../` và `vis.lock`) + bỏ qua `fn main` sẵn có để không trùng `VS0302`. (b) Thêm modifier `pub(test)` (`fn`/`cmd`/`type`/`enum`/`trait`/`const`): ngoài test & mọi `use pkg.*`/`from pkg.* use` là **private** (`VS0301` nêu rõ `pub(test)`); mở cho `test fn` cục bộ (kể cả `vis check`, cả `ns.item` lẫn `from ... use`) và `vis test` cục bộ; `vis doc --public-only` & LSP sản phẩm ẩn `pub(test)`. | Test đỏ-trước: `test fn` trong module có `use ./`/`../` & tệp có `fn main()` chạy xanh `--vm`/`--interp`; `tests/x_test.vis` (`use ../lib`, `from ../lib use`) gọi `pub(test) fn/type/enum/const/trait` xanh, `main.vis` gọi ⇒ `VS0301`, `use pkg.*` chứa `pub(test)` ⇒ `VS0301`; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-870** | **(Warning `VS0417`/`VS0418` + Đa ngữ 5 ngữ 100% · `ADR-025`)** Thêm Warning `VS0417` (`must_use` bỏ qua kết quả thuần/Result/Option ở statement, tắt bằng `let _ = …`) & `VS0418` (`if let`/`while let` irrefutable); mở rộng `MsgId` phủ 100% `VS01xx..VS07xx` (gồm trap `VS05xx`); dịch riêng `long_help` cho `zh`/`ko`. Tách `[ST-00]` chạy `VIS_FREEZE_REGEN=1` (`API-CODES 57→59`, uỷ quyền ở `VD-892`) + đồng bộ `SPEC.md §7.2` (R10) ↔ 5 ngôn ngữ. | Test đỏ-trước: `VS0417`/`VS0418` phát warning exit 0, 0 cảnh báo oan trên IO/ví dụ/test; `all_codes().count() == 59`; 5 ngôn ngữ `long_help` `zh`/`ko` tách biệt; `Lang::Vi` giữ byte cũ; `gate --fast` + `examples-smoke` + `vis-diff 100k lech=0`. |
| **ST-871** | **(Hoàn thiện Generic · `docs/xu-ly-generic.md`)** (a) Hỗ trợ `derives Eq, Show, Json` trên `type[T]`/`enum[T]` (tổng hợp & kiểm ràng buộc theo kiểu instantiate thật, thay `VS0403` cũ). (b) Hỗ trợ đệ quy kiểu generic `type Node[T]: val: T; next: Node[T]?` (chống mở rộng vô hạn). (c) Khép soundness HOF carve trong thân generic (`#237`) khi an toàn không hồi quy test cũ. | Test đỏ-trước: `Box[int]` / `Either[int, str]` với `derives Eq, Show, Json` parity interp≡VM + JSON roundtrip; `Node[int]?` cây/danh sách liên kết chạy cả VM/interp; cập nhật `docs/xu-ly-generic.md` & `SPEC.md §4.2`; `gate --fast` + `vis-diff 100k lech=0`. |
| **ST-872** | **(Hoàn thiện Nhất quán Ngôn ngữ · `docs/han-che-ngon-ngu.md`)** Hỗ trợ ép/gửi `T` (cụ thể hoặc `[T: Trait]`) → `dyn Trait` sạch qua container/hàm generic khi kiểu đã biết; rà soát kiểm `pub`/`pub(test)` cho `const`/alias/enum variant xuyên module; đồng bộ gỡ các mục đã đóng trong `docs/han-che-ngon-ngu.md` & `SPEC.md §12`. | Test đỏ-trước: `[T: Show]` chuyển `dyn Show`, `pub const` & `pub type` alias/variant xuyên `use ./` trên cả interp≡VM; `gate --fast` + `doc-examples` + `vis-targets --wasm` + `clippy --workspace --all-targets -D warnings`. |

**Chốt Pha 4A (`R175`/`VD-895`)**: đã ghép `--ff-only` về `main`, xoá nhánh `plan/pha4a-ngon-ngu-dx`; chuyển sang Pha 4B.

---

## 2. Ưu tiên 2 — Pha 4B: Thư viện chuẩn Sản xuất & Nền tảng (`ST-873..877`, **`READY`** — nhánh `plan/pha4b-stdlib-san-xuat`)

*Agent 2 soạn ADR ngắn cho từng sóng/lát thêm `API-STD` và tách `[ST-00]` regen `API-STD.txt` sau khi chốt code; đã được `VD-892` phê duyệt tổng thể.*

- **ST-873 — CSPRNG Windows + Chuẩn hoá API di sản**: bật CSPRNG trên Windows (`ring::rand::SystemRandom` đã có sẵn trong `Cargo.toml` dưới `cfg(windows)`, giữ 0 `unsafe` và 0 dependency Cargo mới), gỡ hạn chế `VS0604` của `crypto.random_bytes`/`random_token`/`uuid_v4` trên Windows (`ADR-015` PA-B gọn); chuẩn hoá `fs.read_raw`/`fs.write_raw` dùng `bytes` thật; bổ sung `ProcOut{code, stdout, stderr}` cho `std.proc`.
- **ST-874 — Streaming I/O O(1) RAM**: `fs.read_lines_stream(p) -> stream[str]`, `csv.stream`, `json.decode_lines_stream` cho tệp lớn không nạp toàn bộ vào bộ nhớ; giữ nguyên sandbox/capability và giới hạn symlink/`openat2`.
- **ST-875 — `std.bit` & nhị phân**: 7 phép bit từ `SPEC.md §12` (`band`, `bor`, `bxor`, `bnot`, `shl`, `shr`, `ushr`) + đọc/ghi `u16`/`u32`/`u64` LE/BE trên `std.bytes`.
- **ST-876 — `sqlite.transaction` & tiện ích DB**: `sqlite.transaction(h, fn(): ...)` tự `COMMIT`/`ROLLBACK` an toàn (kể cả khi callback trả `Err`/trap) + helper `as_bool`/decode record gọn.
- **ST-877 — CLI / DevOps**: `fs.temp_file`/`fs.temp_dir` (`0700` dùng `tao_thu_muc_tam_rieng`/entropy OS), `proc.spawn` streaming, `std.term` (bảng/màu tôn trọng `NO_COLOR`, tái dùng `vish-term`).

---

## 3. Ưu tiên 3 — Pha 5: Kiểm thử người dùng, Công cụ & Chuẩn bị Phát hành (`ST-878..882`)

- **ST-878 (`READY`) — Kiểm thử & Benchmark người dùng**: `assert_eq(a, b)`/`assert_ne`/`assert_err` in diff cấu trúc rõ nét khi thất bại; `bench fn` + `vis bench` đo micro-bench tất định cho người dùng ViScript.
- **ST-879 (`READY`) — Hoàn thiện Công cụ (`REPL`/`fmt`/`LSP`/`bin`)**:
  - `vis repl` hỗ trợ giữ trạng thái đột biến qua `if`/`for` (nợ §12 còn lại);
  - `vis fmt` chuẩn hoá/gom sạch danh sách `use` & hỗ trợ `pub(test)`;
  - `vis lsp` hoàn chỉnh completion/goto/references/highlight cho `use` nhóm và `pub(test)`;
  - `bin-hardening` đợt 3 (`-e` an toàn cho script cổng theo `ROADMAP` #88).
- **ST-880 (`READY`) — Hệ sinh thái & Dogfood Web**:
  - Registry mẫu `vis pkg`, rà lộ trình gỡ legacy `--vm` theo chính sách deprecate;
  - Tận dụng `use` nhóm & `pub(test)` viết bộ unit test đầy đủ cho `web/server/lib/*.vis` (`content.vis`, `ssr.vis`, `auth.vis`, `tracking.vis`, `db.vis`) bằng `vis test`.
- **ST-881 (`BLOCKED` — chờ xác nhận Pha Phát hành `VD-288`)**: cập nhật `COMPATIBILITY.md` + Pre-Freeze 3-OS (`ps`/`mps`/`psvn`) + soak 24h + fuzz 8h + WASI parity.
- **ST-882 (`BLOCKED` — chờ duyệt cuối trước tag/Release)**: đóng gói phát hành kế tiếp (`v0.7.0` hoặc `v1.0.0`): VSIX/installer, ghi chú phát hành, smoke 3 máy (**không tự tạo tag/Release công khai khi chưa có xác nhận cuối của chủ dự án**).

---

## 4. Pha 7+ Hiệu năng — **TẠM HOÃN** (`VD-892`)

- Đã đạt **9/12** bài benchmark thắng Python runtime (`R174`, `ST-867`).
- Giữ nguyên chuẩn bảo trì **không hồi quy > 2%** (`bench-compare` khi chạm VM/runtime), **chưa** mở tối ưu thêm cho `set_ops` / `json_roundtrip` / `map_build` cho đến khi hoàn thành Pha 4A, 4B và `ST-878..880`.

---

## 5. Nhắc việc vận hành cho Agent 2

- **Luôn truyền `</dev/null`** cho `./vis-dev check`, `./vis-dev gate --fast`, `test/examples-smoke.sh`.
- **Kiểm đồng bộ sổ bằng máy trước khi push `[ST-00]`**: `./bin/vis-state-check`, `./bin/vis-docs-check`, `python3 test/report/check_report.py --all` (hoặc `--file agent/reports/R<n>-viscript.md` trên shallow clone).
- **Tách bạch `[ST-00]` & `[ST-###]` (`VD-279`)**: commit `[ST-00]` chỉ chứa sổ/ADR/`API-STD`/`API-CODES`/`R<n>`; commit `[ST-###]` chỉ chứa mã nguồn & test. Mọi commit viết **tiếng Việt có dấu đầy đủ** (`VD-453`).
- **Tự chủ giữa các sóng (`VD-892`)**: Agent 2 **tự động chuyển tiếp** `4A (ST-868..872) → 4B (ST-873..877) → 5 (ST-878..880)` sau mỗi lần ghép `--ff-only` vào `main` và xoá nhánh `plan/*` theo `VD-288`; chỉ dừng tại `ST-881..882` chờ xác nhận phát hành.
- **Không tự tạo tag/Release mới** khi chưa có xác nhận cuối của chủ dự án; giữ R1-mềm **0 tệp > 1.000 dòng** và `R8 ≤ 40`.
