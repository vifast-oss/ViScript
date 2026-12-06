<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Sóng 100B — Hoàn thiện Trọn vẹn Pha 1 trên `track/v2.0` (`ST-409e`, `ST-409f`, `VD-476`)

> **Bối cảnh kiểm toán (`VD-476`, 2026-12-06)**:
> - **Sóng 99 (`main`) ĐÃ HOÀN TẤT 100%** (`ST-408a` `c5031424`, `ST-408b`, `ST-408c` `e75c840e`): GitHub Release **`v1.4.1`** đã sống và được A0 kiểm chứng tải thật (`channel-stable.json` + `SHA256SUMS`), đồng thời A0 đã cập nhật lệnh cài 1 dòng trên trang Release kèm `--version 1.4.1`.
> - **Sóng 100 trên `origin/track/v2.0` (`333e7cba`)**: `ST-409a` (`80bc7e1d`, `2.0.0-alpha.1` + cache re-pin `ca0787af...`) và `ST-409c` (`68cacb03`, `#115` SemVer chặt + `vis_toml.rs` + `LOCK_PHIEN_BAN = 3` + `migrate`) **ĐẠT**; `ST-409b` (`827957b9`) đã đóng `#109a`/`#116`, `#113` và `BUILTIN_VALUE_NAMES = 14` (A0 chính thức phê duyệt ở `VD-476`).
> - **3 điểm tắc đã được A0 chẩn đoán tận dòng mã nguồn thật** để khép dứt điểm trong **2 commit sạch trên `origin/track/v2.0`** (`ST-409e` + `ST-409f`), đạt **cổng xanh 100%** trước khi mở Sóng 101.

---

## 0. Chẩn đoán Tận gốc 3 Điểm tắc & Quyết định Kiến trúc (`VD-476`)

1. **Nguyên nhân 9 lỗi `cli_it` (`vd270_*timeout/jobs*`, `vis_test` báo `VS0604 cap[Proc]`)**:
   - `ST-409b` (`827957b9`) đã lật `crates/vis-cli/src/vistest/run.rs:27` (`let mut strict = true;`) và `cli/run.rs:159`, sau đó `ST-409d` (`333e7cba`) hoàn nguyên `run_cmd.rs` nhưng bỏ quên `vistest/run.rs:27` ⇒ `vis test` vẫn chạy tiến trình con với `--strict-caps` trong khi 9 test timeout chạy lệnh `sleep`/subprocess không khai `cap[Proc]`.
2. **Nguyên nhân `#143` (`NamePolicy::Strict` đồng nhất) gây `VS0301` oan cho `chan` / builtin gọi**:
   - `crates/vis-types/src/lower/expr.rs:286-295` gọi `self.lower_expr(c)` trên định danh `chan` **trước** khi kiểm tra soft keyword `chan[T](n)` trong `GenericCall` ⇒ dưới `Strict`, `lower_var_use("chan")` phát `VS0301` oan!
   - `lower_callee` (`expr.rs:579-592`) mới miễn `VS0301` cho `variant_index`, chưa miễn cho `self.newtypes`, `self.la_ten_kieu_dung_san`, và nhóm builtin chỉ gọi được ở vị trí callee (`assert`, `select_recv*`, `select_send*`, `ls`, `open`, `render`, `get`, `select`, `sort_by`, `where`, `each`, `first`, `count`, `collect`, `pass`).
   - `NodeKind::Field | OptField` (`expr.rs:251-262`) mới miễn `Json`/`SqlValue`/`Error`/`RowSet`, chưa miễn `"Option" | "Result" | "exec" | "std"` và tên `record`/`enum` người dùng (`self.rec_names`/`self.enum_names` cho `User.from_json(j)`, `Color.Red`).
3. **Nguyên nhân `#33` (`--strict-caps` mặc định trên `track/v2.0`) làm đỏ ~81 test `cli_it`**:
   - **`track/v2.0` LÀ dòng Major `v2.0` (`main` giữ nguyên `1.4.x` cho tương thích `v1.x`)**: việc `vis run` và `vis test` từ chối quyền ngầm theo mặc định **chính là hợp đồng mới của `v2.0`** (`ADR-014` #33)!
   - Vì vậy: **KHÔNG hoàn nguyên `#33`**, mà lật thẳng mặc định `strict-caps = true` cho cả `vis run` & `vis test`, giữ `--no-strict-caps` là cờ thoát hiểm alpha (CHỈ in cảnh báo stderr khi `co_pkg`, không làm bẩn stderr của script/test độc lập dùng `--no-strict-caps`), cập nhật test bảo mật (`strict_caps_v12.rs`, `siet_caps_pkg.rs`) theo hợp đồng mới `v2.0`, và bổ sung `--cap ...` hoặc `--no-strict-caps` vào các hàm trợ giúp `fn chay(...)` của test tính năng cũ (`host_it`, `net_pkg_it`, `vd270_vistest_*`, `cli_it`).
4. **Nguyên nhân `ST-409d` (`chan(0)` rendezvous) gặp exit 1 im lặng & vỡ `async_it`**:
   - `send_rendezvous` / `recv_rendezvous` (`crates/vis-runtime/src/rt/chan.rs:108,155`) trả `Err(Abort::Pending(Wait::Chan { .. }))`. Chỉ **frame driver** (`vis_interp::frame::run_frame_driver` và `vis_vm::vm_frame::run_frame_vm_driver`) mới biết bắt `Abort::Pending`, đỗ task vào wait-set, lập lịch task khác, và gọi `frame_stuck_trap()` ⇒ `VS0505` khi deadlock!
   - Non-frame `Interp::eval` / `Vm::run` không có vòng lặp frame ⇒ nếu bật `frame.enabled = true` trong `Scheduler::default()` mà không đi qua frame driver thì `Abort::Pending` văng thẳng ra ngoài thành **exit 1 im lặng**!
   - Mặt khác, `crates/vis-cli/src/cli/run_cmd/ho_tro.rs:137` (`hir_co_async`) hiện chỉ kiểm `f.is_async`, **bỏ sót** chương trình dùng `HExpr::ChanNew` / `HExpr::Spawn` / `HExpr::Await` không có `async fn` ⇒ các chương trình `chan(0)` bị đẩy nhầm vào đường non-frame!

---

## 1. Commit 1 — `ST-409e` (trên `track/v2.0`): Khép Dứt điểm `ADR-014` Pha 1 (`#143`, `#33`) + Tinh chỉnh `vis_toml.rs`

Làm việc **CHỈ trên nhánh `track/v2.0`** (kiểm tra `git branch --show-current == track/v2.0`; **CẤM đụng `main`**).

### 1.1 Khép `#143` (`NamePolicy::Strict` đồng nhất — 0 `VS0301` oan)
1. **`crates/vis-types/src/lower/expr.rs:286-320`** (`NodeKind::GenericCall`):
   - Kiểm tra soft keyword `"chan"` **trước** khi gọi `self.lower_expr(c)`:
     ```text
     let la_chan_soft = node.children().next().is_some_and(|c| {
         c.kind == NodeKind::Ident
             && self.text_of(c.span) == "chan"
             && self.resolve("chan").is_none()
     });
     ```
   - Nếu `la_chan_soft`: hạ thẳng thành `HExpr::ChanNew` mà **không** gọi `self.lower_expr(c)` (vẫn giữ nguyên quyền ưu tiên `fn chan` do người dùng khai báo qua `resolve("chan").is_some()`, và `let x = chan` trần vẫn bị bắt tĩnh `VS0301`).
2. **`crates/vis-types/src/lower/expr.rs:579-592`** (`lower_callee`):
   - Khi `node.kind == NodeKind::Ident` và `self.resolve(&ten).is_none()`, bật `suppress_name_diag = true` khi `ten` thuộc một trong các nhóm sau (chỉ ở vị trí callee ⇒ không bao giờ đụng `VS0302` nếu người dùng tự khai `fn first`/`fn select`):
     - `self.variant_index.iter().any(|(n, _, _)| n == &ten)` (đã có);
     - `self.newtypes.iter().any(|n| n == &ten)` (newtype constructor như `Email("a@b")`);
     - `self.la_ten_kieu_dung_san(&ten)` (như `Error(...)`);
     - Call-only builtins: `"assert" | "select_recv" | "select_recv_timeout" | "select_send" | "select_send_timeout" | "ls" | "open" | "render" | "get" | "select" | "sort_by" | "where" | "each" | "first" | "count" | "collect" | "pass"`.
3. **`crates/vis-types/src/lower/expr.rs:248-265`** (`NodeKind::Field | NodeKind::OptField`):
   - Khi `c.kind == NodeKind::Ident` và `self.resolve(&ten).is_none()`, không phát `VS0301` cho `base` nếu `ten` là:
     - `self.la_ten_kieu_dung_san(&ten)` (đã có);
     - `matches!(ten.as_str(), "Option" | "Result" | "exec" | "std")`;
     - Tên `record`/`enum` đã khai trong đơn vị (`self.rec_names.iter().any(|(n, _)| n == &ten) || self.enum_names.iter().any(|(n, _)| n == &ten)` — bảo vệ `User.from_json(j)`, `Color.Red`).
   - Tại `crates/vis-types/src/lower/co_so.rs:738-750` (`lower_var_use`): nếu `self.opts.kiem_tra_use_std && !self.opts.che_do_lenh && vis_types_stdlib::module_ho_tro(name)`, phát thẳng thông điệp `"không thấy tên `{name}`: module `std.{name}` chưa được `use`"` và ở `expr.rs:398` thêm `&& self.opts.names != NamePolicy::Strict` để không báo trùng 2 lần cùng một `VS0301`.
4. **`crates/vis-loader/src/modules/nap.rs:330`**:
   - Bật đồng nhất: **`let names = NamePolicy::Strict;`** cho mọi tệp nguồn (cả tệp đơn lẫn module).
5. **Test `#143`**:
   - Giữ `BUILTIN_VALUE_NAMES` = 14 (`+ int, float`, A0 đã phê duyệt `VD-476`).
   - Cập nhật các ca test cũ cố ý kiểm `Permissive` (tên tự do không khai báo rơi xuống runtime `VS0501`) sang kiểm tĩnh `VS0301` exit 2, và thêm test khẳng định: `let y = bien_la` ở tệp đơn ⇒ `VS0301` exit 2; `chan[int](1)` + `assert(true)` + `User.from_json(...)` ở tệp đơn ⇒ PASS 0 `VS0301` oan.

### 1.2 Khép `#33` (`--strict-caps` mặc định toàn cục cho `vis run` & `vis test`)
1. **`crates/vis-cli/src/cli/run_cmd.rs:335-341`**:
   - Đổi thành:
     ```text
     let co_pkg = loaded.files.iter().any(|f| f.rel.starts_with("pkg/"));
     let siet = !no_strict_caps;
     if co_pkg && no_strict_caps && !strict_caps {
         eprintln!(
             "vis run: cảnh báo: chương trình dùng gói nhưng chạy với `--no-strict-caps` — KHÔNG siết quyền (VD-124)"
         );
     }
     ```
   - *(Chú ý quan trọng: KHÔNG in cảnh báo stderr khi script độc lập tự truyền `--no-strict-caps` để tránh làm bẩn stderr của công cụ/test khẳng định `stderr.is_empty()`; vẫn giữ nguyên cảnh báo `co_pkg` và ghi rõ trong `--help` rằng `--no-strict-caps` là cờ thoát hiểm tạm của bản alpha.)*
2. **`crates/vis-cli/src/cli/run.rs:159`**: giữ `in_sandbox_check` hiển thị `"cưỡng chế runtime: tắt"` chỉ khi `no_strict_caps && !strict_caps`, còn lại `"bật"`.
3. **`crates/vis-cli/src/vistest/run.rs:27` + `ca.rs` + `tien_trinh.rs`**:
   - Giữ mặc định `let mut strict = true;` cho `vis test`, hỗ trợ `--no-strict-caps` và hỗ trợ chuyển tiếp `--cap <spec>` (nếu chưa có) xuống tiến trình con `vis run`.
4. **Cập nhật bộ test tích hợp trên `track/v2.0`**:
   - Nhóm test bảo mật (`strict_caps_v12.rs`, `siet_caps_pkg.rs`, `sandbox*`): khẳng định rõ **mặc định `vis run` & `vis test` KHÔNG truyền `--cap` phải từ chối bằng `VS0604`**, truyền `--cap ...` hoặc `--no-strict-caps` mới chạy qua.
   - Nhóm test tính năng `v1.x` cũ trong `crates/vis-cli/tests/` (như 9 ca `vd270_*timeout/jobs*` / `vis_test` cần `cap[Proc]`, các helper `chay(...)` trong `host_it`, `net_pkg_it`, `cli_it`, `stdlib_it` khi gọi `vis run` / `vis test` chạm OS thật mà không test bảo mật): truyền `--no-strict-caps` (hoặc `--cap ...` tương ứng) ngay trong các hàm helper `fn chay(...)` của từng nhóm test. **TUYỆT ĐỐI giữ R8 = `40/40`** (0 tạo tệp `.rs` cấp 1 mới).

### 1.3 Tinh chỉnh nhỏ `vis_toml.rs` (`ADR-013` §2.1 & Windows `psvn`)
- Trong `crates/vis-pkg/src/pkg/vis_toml.rs`:
  1. `tim_vis_toml`: kiểm tra cả `HOME` và `USERPROFILE` để biên dừng hoạt động chuẩn trên cả Linux/macOS và Windows (`psvn`).
  2. Hỗ trợ đủ trường cơ bản của `ADR-013` §2.1: `[package]` nhận thêm `edition`, `vis`; `[dependencies]` nhận cả chuỗi `"^1.2.0"` lẫn inline table `{ version = "^1.2.0", source = "..." }`; nhận bảng tuỳ chọn `[caps]` (ví dụ `fs = [...]`, `net = [...]`). Thêm unit test kiểm tra các dạng mới này.

- **Commit 1**: `[ST-409e] hoàn thiện ADR-014 Pha 1 trên track/v2.0 (#143 NamePolicy::Strict, #33 --strict-caps mặc định) và tinh chỉnh vis_toml.rs (VD-476)`

---

## 2. Commit 2 — `ST-409f` (trên `track/v2.0`): Khép Dứt điểm `ADR-012` Pha 1 (`chan(0)` Rendezvous qua `hir_can_frame`) & Trọn Cổng Sóng 100

### 2.1 Định tuyến Frame Driver chuẩn xác (`0` đổi `Scheduler::default()`)
1. **Giữ nguyên** `Scheduler::default().frame.enabled = false` (đường non-frame đồng bộ giữ nguyên 100%, 0 ảnh hưởng tốc độ khởi động hay `vis-diff 100k`).
2. **`crates/vis-cli/src/cli/run_cmd/ho_tro.rs:137`** (và điểm gọi ở `run_cmd.rs:391`):
   - Mở rộng `hir_co_async(h: &vis_hir::Hir) -> bool` (hoặc đổi tên nội bộ thành `hir_can_frame(h: &vis_hir::Hir) -> bool`) để duyệt đệ quy `h.items` (`Fn`, `Impl`, `Trait`, `Const`) và `h.stmts`, trả `true` khi gặp **bất kỳ**:
     - `f.is_async` (hàm/method `async fn`);
     - `HExpr::ChanNew { .. }` (`chan[T](n)` — kể cả `chan[T](0)` trong `fn main()` không `async`!);
     - `HExpr::Spawn { .. }` hoặc `HExpr::Await { .. }`.
   - Khi `hir_can_frame(&h.hir) == true`, cả `vis run` (`vis_interp::run_async_with_hosts_caps_backend`) và `vis run --vm` (`vis_vm::run_async_with_full_hosts_caps_backend`) tự động chạy trên frame driver đã có sẵn `frame.enabled = true`, wait-set `chan(0)` rendezvous, wait-set drain, và `frame_stuck_trap()`!
3. **`crates/vis-runtime/src/rt/sched/frame_ket_thuc.rs:41`**:
   - Thêm nhánh thông điệp deadlock tường minh cho `chan(0)` (giữ nguyên mã `VS0505`, exit 101):
     ```text
     if send && ch.cap == 0 {
         Some("deadlock: `send` trên kênh rendezvous `chan(0)` và không còn tác vụ nào chạy được".to_string())
     }
     ```
4. **Kiểm tra khả năng `spawn` hàm thường vs `async fn` trong frame driver**:
   - Đảm bảo `spawn` hoạt động đồng nhất giữa interp (`vis-interp/src/frame/expr.rs:193-222`) và VM (`vis-vm/src/vm_frame.rs`) cho mọi ca trong `async_it` (`kenh.rs`, `kenh_cap0.rs`, `vs3_chan_cap.rs`, `async_10k.rs`, `async_vis.rs`, `vd259_semantics.rs`, `vd270_frame_nested.rs`, `vd270_recv_opt_infer.rs`).

### 2.2 Cập nhật & Bổ sung Kiểm thử `chan(0)` Rendezvous (Interp ≡ VM)
- Trên `track/v2.0`, cập nhật 4 ca "từ chối `chan(0)` lúc tạo" cũ của `v1.x` trong `crates/vis-cli/tests/async_it/kenh_cap0.rs` sang hợp đồng **`v2.0` (`ADR-012`)**:
  1. `let c = chan[int](0); c.send(1)` (không có receiver) ⇒ deadlock tất định **`VS0505`** (exit 101, `< 5 s`, interp ≡ VM).
  2. `let c = chan[str](0); c.close(); print(c.recv())` ⇒ thành công exit 0, in `None` (interp ≡ VM).
  3. `fn mo() -> int: let c = chan[int](0); 0` ⇒ tạo `chan(0)` thành công exit 0, in `0` (interp ≡ VM).
  4. **Thêm ≥ 4 ca E2E mới** trong `kenh_cap0.rs` (0 tệp `.rs` cấp 1 mới — **R8 giữ `40/40`**):
     - Ping-pong rendezvous `chan[int](0)` giữa `main` và `spawn` (sender gửi trước receiver, và receiver chờ trước sender);
     - Nhiều sender / nhiều receiver trên cùng `chan[int](0)` ghép đôi đủ và không mất giá trị;
     - `close()` khi receiver đang chờ ⇒ receiver nhận `None`; `close()` khi sender đang chờ ⇒ sender nhận `VS0504`;
     - Deadlock `chan[int](0)` hai chiều không có bên đối ứng ⇒ `VS0505` exit 101 `< 2 s`.

### 2.3 Chạy Trọn Cổng Sóng 100 trên `track/v2.0`
Bắt buộc xanh **100%** toàn bộ 7 cổng sau trước khi dừng:
1. `./vis-dev gate --fast` trên `ps` (0 fail ở mọi crate, kể cả `cli_it`, `async_it`, `host_it`, `net_pkg_it`, `stdlib_it`, `lang_it`, `vis-up`)
2. `cargo clippy --workspace --all-targets -- -D warnings` trên `ps` (0 cảnh báo)
3. `./bin/vis-dag-check` (`24 crate / 5 tầng, 0 cạnh cấm`) & `./vis-dev rules` (`0 unsafe`, `R8 = 40/40`, `BLOCK_COUNT = 31`)
4. `./bin/vis-targets --wasm` (`24×2` + WASI `390/390` + `400×2`)
5. `VIS_DIFF_N=100000 ./bin/vis-diff` (**`lech = 0`**)
6. Sync `track/v2.0` sang `psvn` Windows → `./bin/vis-remote psvn --require-clean ... -- ./vis-dev gate --fast` (**PASS exit 0**), sau đó dọn `target` trên `psvn` & restore `psvn` về `main` sạch (`DIRTY=0`, `C:` ≥ 20G trống).
7. Push **CHỈ `origin/track/v2.0`** (kiểm chứng `git log -n 1 origin/main` vẫn là `e75c840e` + `[ST-00]` của A0, tuyệt đối 0 commit `2.0` nào lọt vào `main`!).

- **Commit 2**: `[ST-409f] hoàn thiện ADR-012 Pha 1 trên track/v2.0: định tuyến hir_can_frame cho chan(0) rendezvous và wait-set drain trên interp và VM (VD-476)`

---

## 3. Điểm Dừng Cứng Trình Agent 0

Sau khi push `ST-409e` + `ST-409f` lên `origin/track/v2.0` và đủ 7 cổng xanh 100%, gửi báo cáo gồm:
- 2 SHA commit `[ST-409e]` và `[ST-409f]` trên `origin/track/v2.0`;
- Bảng bằng chứng đủ 7 cổng (`ps` `gate --fast`, `clippy`, `vis-dag-check`, `vis-dev rules`, `vis-targets --wasm`, `vis-diff 100k lech=0`, `psvn` Windows `gate --fast` exit 0 + log path + sha256);
- `df -h /` trên `ps` và `df -h /c` trên `psvn`, xác nhận `origin/main` nguyên vẹn.

**DỪNG CỨNG** — chờ Agent 0 kiểm toán Sóng 100B và mở **Sóng 101** (M:N Work-Stealing + `CycleTracker` + MVS Resolver + `Error.span: Span?` / `set[T]` / `#155` trên `track/v2.0`).
