<!-- conversation_id: 2e06da37-c525-4c48-86fe-c09794e0284e | duration: 205.16905124s | usage: {"input_tokens": 28837, "output_tokens": 27141, "thinking_tokens": 13252, "cache_read_tokens": 0, "total_tokens": 55978} -->

# Kế hoạch Thực thi ViScript `v0.8.0` (Hậu `R185`, mốc `HEAD d73a6afa`)

---

## 1. Tóm tắt chiến lược

1. **Nguyên tắc dẫn đường (`VD-927` + `VD-928`)**: `v0.8.0` là bản **sạch nợ kiến trúc + chín công thái học trước 1.0**, ưu tiên một nguồn sự thật, xoá legacy/shim thay vì giữ tương thích `0.7`, **không làm `vis migrate`**.
2. **Đảo thứ tự có chủ đích trong Sóng `0.8-A`**: gom helper `fsio` + bảng trần tài nguyên tập trung vào `vis-core`, xoá shim `vis pkg ...` ngay sớm (tránh di trú rồi lại xoá), hợp nhất parser/validator một nguồn, rồi **chia nhỏ trước đúng các tệp 980–995 dòng mà `0.8-B`/`0.8-C` buộc phải sửa** (`async_http.rs`, `store.rs`, `net.rs`, `ngoai.rs`, `msg.rs`, `explain.rs`, `check.rs`, `repl.rs`) để không vấp trần R1 giữa đường.
3. **Bất biến cứng xuyên suốt**: `0 unsafe` (R2), `0` dep Cargo ngoài mới (chỉ giữ `regex-lite`), giữ nguyên `size_of::<Value>() == 32`, `VBC1 VERSION = 2`, `FastOp ≤ 32`, `BLOCK_COUNT = 31`, R8 trần `≤ 40` tệp `.rs` cấp 1 toàn kho (hiện `37/40`) và `≤ 15` ở `vis-cli/tests` (hiện `8/15`) — **mọi test tích hợp mới bắt buộc nằm trong `tests/<domain>/` nối qua `#[path]`**.
4. **Nhịp thi công (`VD-288` + `VD-289`)**: mỗi đợt = 1 nhánh `plan/*` nhỏ, merge `--ff-only` rồi dọn trong 24h; trong pha phát triển chỉ chạy `gate --fast` + `vis-diff 100k lech=0` (khi chạm compiler/runtime/VM/loader) và clippy 3-OS + WASI cuối mỗi sóng; soak/fuzz dài chỉ mở ở `0.8-E`.
5. **Đường găng 4 tuần đầu**: `W0` (chốt khung + kiểm chứng giả định) → `W1` (`fsio` CLI/LSP/edit + xoá shim `vis pkg`) → `W2` (`fsio` loader/pkg/up/host-native + store lock) → `W3` (parser/validator một nguồn) → `W4` (chia tệp sát 1000 dòng) → mở `0.8-B` (`ST-950b`, `ST-972`).

---

## 2. Thứ tự thực thi ngay (Sóng `0.8-A`: `W0` → `W4`)

### `W0` — Khảo sát, chốt hợp đồng `vis-core` và mở Sóng `0.8-A` (1–2 ngày, chỉ sổ + thiết kế)
- **Mục tiêu**: Xác minh hiện trạng thực tế để tránh sửa mù; chốt hợp đồng API `vis-core` và danh sách `ST` của Sóng `0.8-A`.
- **Hạng mục kiểm chứng bắt buộc (trước khi viết mã)**:
  1. Kiểm tra phiên bản Rust trong `rust-toolchain` xem `std::fs::File::lock()` (ổn định từ Rust `1.89`) đã có sẵn chưa; nếu chưa phải báo A0 ngay trước `W2`.
  2. Grep toàn bộ call-site của `O_NONBLOCK`, `create_new`, `File::lock`, kiểm tra CTL header, percent-decode, URL authority, TOML scalar, HTTP date, cookie.
  3. Đo lại `wc -l` nhóm `goi.rs` (`crates/vis-pkg/src/goi.rs` so với `crates/vis-runtime/src/builtin/goi.rs`, `crates/vis-types/src/{tyck,lower}/expr/goi.rs`) để chốt chính xác danh sách tách tệp cho `W4`.
  4. Xác nhận `crates/vis-http/src/tests.rs` (993 dòng) có phải module `#[cfg(test)]` nằm trong `src/` hay không.
- **Thiết kế đích tại `vis-core` (tôn trọng DAG tầng 1, không kéo phụ thuộc ngược)**:
  - **Module `crates/vis-core/src/gioi_han.rs` (bảng trần tập trung — phục vụ cả `0.8-A` và `0.8-B`)**: gom toàn bộ hằng số trần vào một chỗ (`TRAN_TEP_NGUON`, `TRAN_HISTORY_BYTES = 16 MiB`, `TRAN_PROC_IO_BYTES = 8 MiB`, `TRAN_HTTP_HEADER_BYTES`, `TRAN_HTTP_SO_HEADER`, `TRAN_HTTP_BODY_BYTES`, `TRAN_HTTP_TRAILER_BYTES`, `TRAN_HTTP_REQ_MOI_KET_NOI`, `TRAN_HTTP_IDLE_MS = 20_000`, `TRAN_CACHE_ENTRY_BYTES`, `TRAN_VISB_BYTES`).
  - **Mở rộng `crates/vis-core/src/host/fsio.rs` (đã tồn tại sẵn)**:
    - `ChinhSachMo`: cấu hình bit/struct rõ ràng (`chi_tep_thuong: bool`, `cam_symlink: bool`, `nonblock_khi_mo: bool`).
    - `LoiFsAnToan`: enum có cấu trúc (`KhongPhaiTepThuong`, `LaSymlink`, `LaThuMuc`, `VuotTran { tran: u64 }`, `KhongPhaiUtf8`, `Io(io::Error)`) — để mỗi crate phía trên giữ nguyên thông điệp/exit code/MsgId đặc thù của mình mà không phá golden test.
    - `mo_doc_an_toan(path, chinh_sach) -> Result<File, LoiFsAnToan>`:
      - Unix: mở với `O_NONBLOCK` (+ `O_NOFOLLOW` khi `cam_symlink`) để `open()` **không bao giờ treo trên FIFO**; sau đó gọi `file.metadata()` (`fstat` trên fd đã mở, triệt tiêu TOCTOU) kiểm `is_file()`; từ chối ngay FIFO/socket/char-dev/dir.
      - Windows: kiểm `symlink_metadata` (chặn reparse-point khi `cam_symlink`) + `file.metadata().is_file()`.
    - `doc_bytes_co_tran(path, tran, chinh_sach)` & `doc_chuoi_co_tran(path, tran, chinh_sach)`: dùng `Read::take(tran + 1)` để phát hiện vượt trần chính xác mà không cấp phát bộ nhớ vượt `tran + 1`; xử lý `ErrorKind::Interrupted`.
    - `ghi_tep_atomic(path, bytes, CheDoGhi)`:
      - `TaoMoi { che_do_unix }`: dùng `OpenOptions::create_new(true)` (chống ghi đè symlink/file sẵn có).
      - `ThayTheAtomic { dong_bo }`: tạo file tạm `create_new(true)` trong **cùng thư mục đích**, ghi hết, tuỳ chọn `sync_all`, rồi `rename` đè đích; dọn file tạm nếu lỗi.
    - `KhoaTep`: RAII wrapper quanh `std::fs::File::lock()` / `try_lock()` (release trong `Drop`).
    - `cong_bo_thu_muc_atomic(thu_muc_tam, thu_muc_dich)`: `rename` thư mục tạm cùng filesystem sang thư mục gói bất biến; xử lý trường hợp đua song song (nếu đích đã xuất hiện hợp lệ bởi tiến trình khác thì dọn `thu_muc_tam` và trả `Ok`).
- **Tệp chạm**: chỉ `agent/DECISIONS.md` (mở sóng `VD-929`), `agent/QUEUE.md`, `agent/ACTIVE.md`.
- **Cổng**: `./bin/vis-state-check`, `./bin/vis-docs-check`.
- **Xong khi**: commit `[ST-00]` chốt bảng call-site + API `fsio`/`gioi_han` + danh sách ST `W1..W4`.

---

### `W1` — Di trú `fsio` Cụm 1 (CLI + `vish-edit` + `vis-lsp`) & Dọn shim `vis pkg ...` (3–4 ngày)
Chia thành 2 lát nối tiếp (2 nhánh nhỏ hoặc 2 commit `[ST-###]` độc lập trên cùng đợt):

#### Lát `W1a`: Cài `vis-core::{gioi_han, host::fsio}` + Di trú CLI / `vish-edit` / `vis-lsp`
- **Phụ thuộc**: `W0`.
- **Crate / Tệp**:
  - `crates/vis-core/src/gioi_han.rs`, `crates/vis-core/src/host/fsio.rs`, `crates/vis-core/src/lib.rs` (cài API + unit test trong `vis-core`).
  - `crates/vis-cli/src/cli/{bundle.rs, bundle_goi.rs, run.rs, fmt/ho_tro.rs}`, `crates/vis-cli/src/repl.rs`.
  - `crates/vish-edit/src/history.rs` (dùng `TRAN_HISTORY_BYTES = 16 MiB` từ `vis-core::gioi_han`).
  - `crates/vis-lsp/src/{workspace.rs, cay.rs}` (và các chỗ mở file còn lại nếu grep ở `W0` phát hiện).
  - Test tích hợp: `crates/vis-cli/tests/<domain>/fs_an_toan.rs` nối `#[path]` vào 1 aggregator cấp 1 đã có trong `crates/vis-cli/tests/`.
- **Không được đổi**: định dạng bundle, ngữ nghĩa `run`/`repl`/`fmt`, thông điệp lỗi công khai đang có golden (trừ chỗ cần chuẩn hoá có chủ đích và cập nhật test kèm lý do).
- **Biên cần kiểm thử**:
  - FIFO (Unix `mkfifo`): mở không treo, trả lỗi sạch.
  - Symlink trỏ ra ngoài / symlink tới đích khi `cam_symlink = true`: bị từ chối.
  - Đường dẫn là thư mục: bị từ chối.
  - Tệp đúng bằng trần `tran` → PASS; tệp `tran + 1` → trả `VuotTran` (không OOM).
  - `ghi_tep_atomic(..., TaoMoi)` trên symlink sẵn có → fail-closed, không ghi qua symlink.
- **Cổng**: `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (vì chạm `vis-cli/src/cli/run.rs` đường đọc nguồn thực thi).
- **Xong khi**: grep không còn `O_NONBLOCK` tự viết tay trong `vis-cli`, `vish-edit`, `vis-lsp`; R8 không tăng (`37/40`, `8/15`); `gate --fast` PASS + `diff lech=0`.

#### Lát `W1b`: Xoá shim `vis pkg ...`, alias cũ và loader/format legacy (`VD-927` + `VD-928`)
- **Lý do làm ngay ở `W1` thay vì chờ `0.8-D`**: tránh mang nợ shim qua `W2` (`vis-pkg`) và `W9` (chuẩn hoá CLI/help/completion).
- **Crate / Tệp**:
  - Xoá `crates/vis-cli/src/cli/pkg.rs` và nhánh dispatch `vis pkg ...` trong CLI parser/help.
  - Gỡ alias/format loader cũ đã đánh dấu legacy trong `vis-cli` / `vis-loader` (xác định từ grep `W0`).
  - Cập nhật test CLI liên quan (chuyển các test còn gọi `vis pkg ...` sang lệnh top-level `vis add/remove/sync/update`, thêm test xác nhận `vis pkg` báo lỗi lệnh không hợp lệ rõ ràng).
  - Ghi nhận mục phá vỡ vào bản nháp `docs/nang-cap-0.7-len-0.8.md` §1.
- **Cổng**: `./vis-dev gate --fast` + `./bin/vis-docs-check`.
- **Xong khi**: không còn tham chiếu `vis pkg` shim trong `crates/`; mọi test CLI xanh.

---

### `W2` — Di trú `fsio` Cụm 2 (`vis-loader`, `vis-pkg`, `vis-up`, `vis-host-native`) & Hợp nhất Store Lock (4–5 ngày)
- **Phụ thuộc**: `W1a` (API `fsio` đã kiểm chứng thực chiến).
- **Mục tiêu**: Gom toàn bộ thao tác mở file an toàn ở tầng gói/loader/updater/host về `vis-core::host::fsio`; hợp nhất cơ chế khóa store bằng **một lock duy nhất** (`KhoaTep` quanh `std::fs::File::lock()`) cho `install`, `GC`, `publish` + ghi thư mục gói bất biến atomic.
- **Crate / Tệp**:
  - `crates/vis-loader/src/{lock_meta.rs, audit_span.rs, home.rs}`, `crates/vis-loader/src/modules/{state.rs, duong_dan.rs}`.
  - `crates/vis-pkg/src/pkg/{store_lock.rs, store.rs}`, `crates/vis-pkg/src/{goi.rs, sua_toml.rs}`.
  - `crates/vis-up/src/{net.rs, cli.rs}` và các tệp cài đặt/settings/sha.
  - `crates/vis-host-native/src/{ngoai.rs, ngoai_stream.rs, net.rs}` (chỉ thay primitive mở/kiểm tra file thô; **không thay đổi bất kỳ ngữ nghĩa capability/sandbox nào**).
- **Thiết kế chống deadlock cho Store Lock**:
  - Mọi đường ghi/xoá trong `$VIS_HOME/store` (`install`, `GC`, `publish`, `verify --repair`) đều phải giữ **duy nhất một exclusive lock** trên `$VIS_HOME/.store.lock` qua `vis_core::host::fsio::KhoaTep`.
  - Cấm mở khóa lồng nhau giữa `vis-loader` và `vis-pkg`: hàm nội bộ giả định caller đã giữ `&KhoaTep` (truyền token/reference `&KhoaTep` vào chữ ký hàm nội bộ để trình biên dịch ép đúng bất biến!).
  - Thư mục gói đích đặt tên bất biến theo nội dung/phiên bản; giải nén hoàn chỉnh vào thư mục tạm cùng filesystem rồi gọi `cong_bo_thu_muc_atomic`.
- **Biên cần kiểm thử** (đặt trong `tests/<domain>/` qua `#[path]`):
  - 2 tiến trình/luồng chạy `install` + `GC` song song trên cùng `$VIS_HOME` tạm → không mất gói đang cài, không hỏng metadata, không deadlock.
  - Mô phỏng crash giữa chừng khi đang ghi thư mục tạm → lần chạy sau `GC`/install tự bỏ qua thư mục tạm mồ côi, không để thư mục gói nửa vời.
  - Giữ nguyên toàn bộ test lock v4, capability/sandbox của `vis-host-native`, và các biên R185 (FIFO/symlink/trần) ở `vis-loader`/`vis-pkg`/`vis-up`.
- **Cổng**: `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0` — bắt buộc vì chạm `vis-loader` và `vis-host-native`).
- **Xong khi**: grep `O_NONBLOCK` chỉ còn trong `vis-core/src/host/fsio.rs` (và các điểm socket/stream thực thụ có chú thích rõ); chỉ còn 1 cài đặt store lock duy nhất; `gate --fast` + `vis-diff 100k` PASS.

---

### `W3` — Một nguồn sự thật cho Parser & Validator (`vis-core::parse`) (4–5 ngày)
- **Phụ thuộc**: `W0` (có thể làm nối tiếp ngay sau `W2` để tránh xung đột tệp với `vis-loader`/`vis-up`).
- **Quyết định kiến trúc DAG**: Đặt trong `crates/vis-core/src/parse/` (module con gọn, **không thêm crate mới** — giữ nguyên 24 crate / 5 tầng DAG). Mọi crate (`vis-http`, `vis-up`, `vis-loader`, `vis-pkg`, `vis-lsp`, `vis-runtime`) đều đã phụ thuộc `vis-core`.
- **Thiết kế 2 lát P1 → P2**:
  - **Lát `W3a` (Nhóm P1 — Validator thuần ASCII/byte)**:
    - `crates/vis-core/src/parse/http_header.rs`: kiểm giá trị header (từ chối CTL `0x00..=0x1F`, `0x7F`, giữ `HTAB 0x09`; kiểm tên header token RFC 9110); di trú `vis-http` (H1/H2 client+server), `vis-up/src/net.rs`, `vis-runtime`.
    - `crates/vis-core/src/parse/percent.rs`: percent-decode hex ASCII chặt (từ chối `%` cụt hoặc ký tự ngoài `[0-9a-fA-F]`); di trú `vis-lsp`, `vis-up`, `vis-http`, `vis-runtime`.
    - `crates/vis-core/src/parse/so.rs`: `parse_u64_thap_phan_chat` / `parse_u16_port_chat` / `parse_i64_thap_phan_chat` (chỉ chữ số ASCII, không `+`, không khoảng trắng); di trú `lock_meta`, PAX length, semver numeric, cookie `Max-Age`, HTTP `Content-Length`/port.
    - `crates/vis-core/src/parse/toml_scalar.rs`: nguyên thủy parse int/float/string TOML đã siết ở R185 (cấm `.5`, `1.`, `01.*`, cấm `+` sau `0x`/`0o`/`0b`, cấm control thô/CR đơn, `\u`/`\U` hex chặt); dùng chung giữa `vis-loader`, `vis-pkg`, `vis-runtime`.
  - **Lát `W3b` (Nhóm P2 — URL Authority, Cookie, HTTP Date)**:
    - `crates/vis-core/src/parse/url.rs`: tách authority/host/port/path/query, bắt buộc IPv6 bọc `[...]`, từ chối nhiều `:` trần, từ chối `[` thiếu `]` hoặc `]` lạc, bỏ fragment khỏi request-target, query-only giữ path `/`, port chỉ chữ số thập phân; di trú `vis-http`, `vis-up`, `vis-runtime`.
    - `crates/vis-core/src/parse/ngay_http.rs` & cookie: gom parse HTTP-date (`IMF-fixdate` và các biến thể RFC 9110 hợp lệ) vào `vis-core` để cả `vis-core` cookie (`Expires`) lẫn `vis-http` cùng dùng một hàm (không ngược DAG). Xoá mọi bản parse cookie/date trùng ở crate trên.
- **Rủi ro lớn nhất & cách chặn**: các crate có thể có khác biệt tinh vi về chính sách (ví dụ cho phép port `0` hay không, hoặc cho phép khoảng trắng quanh giá trị header). **Giải pháp**: tách rõ hàm lõi kiểm cú pháp thuần (fail-closed chặt như R185) và cờ policy tối thiểu nếu thực sự cần; giữ nguyên 100% test biên R185 (`ST-1062..1166`) + thêm bộ vector test tập trung trong `vis-core` unit tests (0 tốn slot R8).
- **Cổng**: `./vis-dev gate --fast` + `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`, vì chạm `vis-runtime`/`vis-loader`).
- **Xong khi**: mỗi miền validator/parser trên chỉ tồn tại đúng 1 bản cài đặt ở `vis-core::parse`; toàn bộ test biên R185 + bảng vector mới PASS.

---

### `W4` — Chia nhỏ tệp sát 1.000 dòng (0 đổi ngữ nghĩa) & Đóng Sóng `0.8-A` (4–5 ngày)
- **Phụ thuộc**: `W1`..`W3` (tránh merge conflict khi di trú helper).
- **Nguyên tắc chia tệp**: thuần cơ cấu (`foo.rs` → `foo/mod.rs` + submodule theo trách nhiệm), **không đổi logic**, mục tiêu kéo các tệp nóng xuống `< 700` dòng để có biên độ an toàn cho `0.8-B`/`0.8-C`; **không tạo tệp test cấp 1 mới (giữ R8)**.
- **Chia theo 3 lát ưu tiên (mỗi lát có thể tách thành từng commit nhỏ 1–2 tệp)**:
  1. **Lát `W4a` — Mở đường trực tiếp cho `0.8-B`**:
     - `crates/vis-http/src/async_http.rs` (990) → `async_http/{mod, client, server, framing}.rs`.
     - `crates/vis-http/src/tests.rs` (993) → `crates/vis-http/src/tests/{mod, h1, h2, url, header}.rs` (giữ là `#[cfg(test)] mod tests;` nội bộ crate, không tăng R8).
     - `crates/vis-pkg/src/pkg/store.rs` (984) → `store/{mod, install, gc, atomic}.rs`.
     - `crates/vis-up/src/net.rs` (993) & `cli.rs` (984) → `net/{mod, http, verify}.rs`, `cli/{mod, install, update}.rs`.
     - `crates/vis-host-native/src/ngoai.rs` (987) → tách `ngoai/{mod, proc, fs, io}.rs`.
  2. **Lát `W4b` — Mở đường trực tiếp cho `0.8-C` / `0.8-D`**:
     - `crates/vis-diag/src/msg.rs` (992) & `explain.rs` (990) → tách bảng thông điệp & giải thích theo nhóm mã `VS01..VS08` (`msg/{mod, vs01, ..., vs08}.rs`) để `W8` điền đủ 5 ngôn ngữ mà không bao giờ đụng R1.
     - `crates/vis-cli/src/cli/check.rs` (990), `repl.rs` (900), `bundle.rs` (782) → `check/{mod, runner, json}.rs`, `repl/{mod, input, commands, complete}.rs`, `bundle/{mod, pack, manifest}.rs`.
     - `crates/vis-runtime/src/rt/chan.rs` (995) & `crates/vis-runtime/src/builtin/goi.rs` (980) (cùng `vis-pkg/src/goi.rs` nếu `W0` đo thấy >800 dòng).
  3. **Lát `W4c` — Lõi Compiler / VM / Interp (nhạy cảm hiệu năng)**:
     - `crates/vis-vm/src/vm.rs` (994), `vm/fast_ops.rs` (994), `vm/fast_exec.rs` (991): chỉ tách helper lạnh/nhóm opcode rõ ràng; **giữ nguyên vòng dispatch nóng và `#[inline(always)]`**, đo A/B benchmark xác nhận không hồi quy `> 2%`.
     - `crates/vis-interp/src/frame/expr.rs` (995), `crates/vis-types/src/{tyck,lower}/expr/goi.rs` (995/981), `crates/vis-syntax/src/{cst, parse/expr}.rs` (976/973).
- **Cổng chốt Sóng `0.8-A`**:
  - `./vis-dev gate --fast`
  - `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
  - `cargo clippy --workspace --all-targets -- -D warnings` (3 OS)
  - `./bin/vis-targets` + WASI smoke (`390/390`)
  - Báo cáo `agent/reports/R186-viscript.{md,json}` + kiểm `python3 test/report/check_report.py --all`.
- **Xong khi**: 0 tệp `src/` > 850 dòng trong nhóm nóng đã chạm; R8 vẫn `≤ 37/40`; toàn bộ cổng chốt sóng PASS.

---

## 3. Kế hoạch Sóng `0.8-B` → `0.8-E`

### Sóng `0.8-B`: Lõi Runtime & Giao thức (`W5` → `W7`)

#### `W5` — `ST-950b` `proc.spawn` đầy đủ trên 3 OS
- **Phụ thuộc**: `W4a` (`ngoai.rs`, `chan.rs` đã tách) + quyết định A0 (mục 4, Q2).
- **Hợp nhất phạm vi**: Triển khai trực tiếp thiết kế đầy đủ của `VD-927` ngay trong `ST-950b` (không làm 2 đời API vì `VD-928` bỏ tương thích `0.7`), cập nhật `ADR-031 §2` trong commit `[ST-00]` đi kèm.
- **Thiết kế kỹ thuật**:
  - **Cấu hình `proc.spawn(cmd, args, opts)`**:
    - `timeout_ms`: giới hạn tổng thời gian sống của tiến trình (deadline tuyệt đối tính từ lúc spawn).
    - `idle_timeout_ms`: giới hạn thời gian im lặng giữa hai lần có dữ liệu/dòng mới trên luồng đọc (mặc định ăn theo `VIS_CMD_TIMEOUT_MS` khi bật chế độ tương ứng; thông điệp nêu rõ `quá thời gian chờ dòng stdout`).
    - `stderr`: 3 chế độ tường minh `"inherit" | "pipe" | "discard"`. Khi `"pipe"`, **bắt buộc dùng reader thread hút song song vào bộ đệm có trần `TRAN_PROC_IO_BYTES = 8 MiB`** (tương tự `ST-950` Phần A) để triệt tiêu deadlock khi tiến trình con ghi >64 KiB ra stderr trong lúc caller chỉ đọc stdout.
    - `max_output_bytes`: mặc định `8 MiB` từ `vis_core::gioi_han`.
  - **Kill nhóm tiến trình & Reap dưới ràng buộc `0 unsafe` + `0 dep mới`**:
    - Unix: dùng `std::os::unix::process::CommandExt::process_group(0)` (**API safe của Rust std**) để tách tiến trình con thành trưởng nhóm `pgid = child.id()`. Khi timeout / `Drop` (như `take(n)`): gửi tín hiệu kết thúc tới cả nhóm `-pgid` (qua đường dẫn hệ thống cố định `/bin/kill -TERM -- -<pgid>` → grace ngắn ~100–200ms → `/bin/kill -KILL -- -<pgid>`, fallback `child.kill()`), sau đó **bắt buộc `child.wait()` (reap)** trước khi trả lỗi/thoát `Drop`.
    - Windows: dùng `taskkill /PID <pid> /T /F` (diệt cả cây tiến trình con) kết hợp fallback `child.kill()` rồi `child.wait()`.
    - Đóng toàn bộ pipe fd ở tiến trình cha trước khi chờ reap để tránh treo do fd mở ngược.
  - **Mã lỗi ổn định** (trả `Result`, **không trap VM** theo `VD-927` mục 5): định nghĩa mã ổn định (`PROC_SPAWN_FAILED`, `PROC_TIMEOUT`, `PROC_IDLE_TIMEOUT`, `PROC_OUTPUT_LIMIT`, `PROC_INVALID_OPT`, `PROC_IO_ERROR`), chuẩn bị sẵn `MsgId` để `W8` nối vào pipeline 5 ngôn ngữ.
- **Crate / Tệp**: `crates/vis-host-native/src/ngoai/proc.rs`, `crates/vis-runtime/src/builtin/proc*.rs`, `crates/vis-core/src/gioi_han.rs`, test tại `crates/vis-cli/tests/<domain>/proc_spawn.rs` (`#[path]`).
- **Ca test biên bắt buộc**:
  1. 3 chế độ `stderr` (`inherit`, `pipe`, `discard`); child xả >256 KiB stderr trong khi caller chỉ đọc stdout → không deadlock.
  2. `timeout_ms` tổng: child sinh tiến trình cháu (subshell giữ stdout mở) → cả con lẫn cháu bị giết, `reap` hoàn tất, trả `PROC_TIMEOUT`.
  3. `idle_timeout_ms`: child in 1 dòng rồi ngủ → ngắt đúng hạn, thông điệp chứa `quá thời gian chờ dòng stdout`, trả `PROC_IDLE_TIMEOUT`.
  4. `take(n)` / Drop sớm stream vô hạn → không còn tiến trình zombie, không leak fd.
  5. Output vượt trần `8 MiB` → trả `PROC_OUTPUT_LIMIT` (không báo timeout oan).
  6. Lệnh không tồn tại / option `stderr` sai → trả `Err` mã ổn định, không panic.
- **Cổng**: `gate --fast` + `vis-diff 100k lech=0` + test 3 OS (đặc biệt xác minh kill cây tiến trình trên Windows & Unix).

#### `W6` — `ST-972` HTTP/1.1 Server đủ (H3 nối runtime)
- **Phụ thuộc**: `W3` (`vis-core::parse` CTL/URL/so) + `W4a` (`async_http/` & `tests/` đã tách).
- **Thiết kế kỹ thuật (nối từ nền `ST-953` H0/H1/H2/H4)**:
  - **Bộ đệm kết nối bền bỉ (`BufKetNoi`)**: giữ chính xác byte dư sau mỗi request để phục vụ **pipelining tuần tự có trần** mà không làm mất/đọc lố vào request sau.
  - **`DocThanChunked` nối runtime**:
    - Đọc chunk-size hex ASCII chặt (chống overflow, giới hạn chiều dài dòng kích thước).
    - Chunk-extension (`;...`): có trần độ dài, từ chối mọi CTL.
    - Bắt buộc kết thúc mỗi chunk bằng `\r\n` chính xác (không chấp nhận `\n` trần hoặc byte rác).
    - Cộng dồn tổng byte body; vượt `TRAN_HTTP_BODY_BYTES` → trả `413 Payload Too Large` + `Connection: close` + đóng socket ngay.
    - Trailer sau `0\r\n`: kiểm tra CTL qua `vis_core::parse::http_header`, áp trần số dòng & tổng byte trailer, kết thúc bằng `\r\n`.
  - **Chống Request Smuggling & Fail-closed**:
    - Có đồng thời `Content-Length` và `Transfer-Encoding` → `400 Bad Request` + đóng kết nối.
    - `Transfer-Encoding` rỗng, trùng `chunked`, hoặc cuối chuỗi không phải `chunked` → `400`/`501` + đóng kết nối.
    - Nhiều `Content-Length` lệch nhau hoặc không phải chữ số ASCII thuần → `400` + đóng kết nối.
    - HTTP/1.1 thiếu/rỗng/trùng `Host` → `400` + đóng kết nối.
    - Request-target chứa khoảng trắng/CTL/CRLF → `400` + đóng kết nối.
  - **Keep-Alive, Pipelining tuần tự, `HEAD`/`204`/`304`, Timeout**:
    - `goi_handler` truyền cờ `giu_ket_noi` và `la_head` thật.
    - `HEAD`: không ghi body ra wire, giữ `Content-Length` chuẩn; `1xx`/`204`/`304`: không ghi body, không `Transfer-Encoding`, không gửi CL trái chuẩn.
    - `serve_once`: luôn ép `Connection: close` và đóng sau đúng 1 request.
    - `serve`: giữ kết nối theo HTTP/1.1 keep-alive tới trần `TRAN_HTTP_REQ_MOI_KET_NOI`; áp riêng 3 timeout (`HAN_IDLE = 20s`, `HAN_DOC_HEADER`, `HAN_DOC_BODY`). Nếu handler bỏ dở chưa đọc hết body hoặc phát sinh lỗi framing → **ép đóng kết nối** (tuyệt đối không tái dùng socket lệch ranh giới).
  - Non-goal giữ cứng: không TLS native.
- **Crate / Tệp**: `crates/vis-http/src/async_http/*`, `crates/vis-http/src/server*`, `crates/vis-runtime/src/builtin/http*`, test tại `crates/vis-http/src/tests/*`.
- **Ca test biên bắt buộc**:
  - Chunked hợp lệ phân mảnh 1 byte/lần; chunk ext hợp lệ & chứa CTL; trailer hợp lệ & vượt trần; thiếu `\r\n` kết chunk.
  - Smuggling: CL+TE conflict, TE rỗng, 2 CL khác nhau, thiếu Host HTTP/1.1, CRLF trong header/target.
  - Keep-alive đa request trộn `POST` chunked + `GET` + `HEAD` + `204` + `304`.
  - Pipelining: gửi 3 request trong 1 `write_all` → trả đúng 3 response theo thứ tự; vượt trần request/kết nối → `Connection: close` ở response cuối.
  - Body vượt trần → `413` + đóng; slowloris header / slow body / idle timeout → đóng sạch không treo luồng/task; `serve_once` ép đóng ngay cả khi client gửi `Connection: keep-alive`.
- **Cổng**: `gate --fast` + `vis-diff 100k lech=0`.

#### `W7` — Cache v3 + Plugin ABI/VISB + Chữ ký Ed25519 bắt buộc & Đóng Sóng `0.8-B`
Chia 2 lát:
- **Lát `W7a` — Cache v3 + Chốt Plugin ABI/VISB + Corpus Fuzz**:
  - **Cache v3**: bỏ hoàn toàn MAC class-2; dùng khóa hậu tố `cache-v3` (tự bỏ qua cache 0.7 không cần migration).
  - **Hash input chuẩn (SHA-256)**: `cache_schema=3 || VBC1_VERSION || PHIEN_BAN || target_triple || compile_flags || source_bytes || dep_hashes`.
  - **Mô hình untrusted cache**: đọc bằng `vis_core::host::fsio::doc_bytes_co_tran` (`TRAN_CACHE_ENTRY_BYTES`, `cam_symlink=true`, `chi_tep_thuong=true`); kiểm magic/version/biên mọi section trước khi decode; sai/hỏng ⇒ im lặng rebuild + ghi `ThayTheAtomic`; thư mục cache tạo với quyền người dùng (`0o700` trên Unix).
  - **Plugin ABI / VISB**: rà `vis-plugin-abi`, `vis-plugin-host`, `vis-plugin-macros` — đọc tệp VISB qua `fsio` có trần `TRAN_VISB_BYTES`, chốt kiểm phiên bản ABI và biên bảng symbol, không panic với VISB hỏng.
  - **Regression corpus fuzz**: thêm test byte hỏng cho bộ giải mã HTTP chunked, URL, TOML, cache v3, VISB.
- **Lát `W7b` — Chữ ký Ed25519 bắt buộc (`vis-up` + `vis-pkg`)**:
  - Tận dụng hạ tầng `ring`/`net-sig` có sẵn (0 dep mới).
  - Bắt buộc xác minh chữ ký Ed25519 mặc định tại: tải release/sidecar (`vis-up`), sparse index metadata và gói tải về (`vis-pkg`).
  - Xoá mọi đường tắt bỏ qua xác minh mặc định; fail-closed khi thiếu `.sig`, chữ ký không khớp, hoặc `key_id` không tin cậy.
  - Hỗ trợ tập khóa xoay vòng (`active_keys` + `next_key` gắn `key_id`) + viết tài liệu vận hành `docs/xoay-khoa-chu-ky.md`.
  - Test: chữ ký hợp lệ PASS, sửa 1 bit payload/sidecar/metadata FAIL, thiếu `.sig` FAIL, `key_id` lạ FAIL, xoay sang `next_key` PASS.
- **Cổng chốt Sóng `0.8-B`**: `gate --fast` + `vis-diff 100k lech=0` + clippy 3 OS + `bin/vis-targets` + WASI smoke + báo cáo `R187`.

---

### Sóng `0.8-C` & `0.8-D`: DX, Chẩn đoán 100%, Ngôn ngữ & Stdlib (`W8` → `W10`)

**Quan hệ song song / tuần tự với `0.8-B`**:
- *Có thể khởi chạy ngay sau `W4` (song song với `0.8-B`)*: kiểm toán `MsgId` cho `VS01..VS08` biên dịch (`W8` phần đầu), nâng cấp REPL (`multiline`, `completion`, `Ctrl-R`, `:type`, `:doc`), `vis test` reporter/filter, `vis bench --compare`, LSP inlay/rename.
- *Phải chờ `0.8-B` hoàn tất*: đóng danh sách mã lỗi runtime `VS05xx` (gồm mã ổn định của `proc.spawn`, HTTP server, cache/store, chữ ký), chốt `vis check --json` schema v2 và `vis explain` phủ 100%, hoàn thiện `vis add/remove/update --dry-run/verify`.

#### `W8` — Sóng `0.8-C1`: Chẩn đoán `MsgId` 100% & Pipeline một nguồn
- **Phụ thuộc**: `W4b` (`msg.rs`/`explain.rs` đã chia theo miền); chốt cuối sau `W7`.
- **Thiết kế 4 bước**:
  1. **Audit tự động**: thêm kiểm tra trong `vis-diag` + `bin/vis-docs-check` quét mọi chỗ phát mã `VS01..VS08` và trap runtime `VS05xx` không đi qua `MsgId`.
  2. **Phủ 100% 5 ngôn ngữ (`vi/en/ja/zh/ko`)**: điền toàn bộ mục thiếu trong `crates/vis-diag/src/msg/vs*.rs` và `explain/vs*.rs`; đồng bộ `API-CODES`.
  3. **Một pipeline duy nhất (`ChanDoanChuan`)**: định nghĩa cấu trúc chẩn đoán chuẩn (`code`, `msg_id`, `severity`, `span`, `labels`, `notes`, `help`, `quickfix_edits`) tại `vis-diag`; 4 đầu ra — CLI terminal, `vis check --json` schema v2, `vis-lsp` Diagnostic/CodeAction, generator trang web/docs — đều render từ cùng một pipeline này.
  4. **Xoá fallback chuỗi rời**: chỉ thực hiện ở commit cuối của `W8` sau khi kiểm tra phủ 100% pass, biến thiếu bản dịch/thiếu `explain` thành lỗi biên dịch (`exhaustive match`) hoặc lỗi test tự động.
- **Cổng**: `gate --fast` + `vis-diff 100k lech=0` (chạm trap `VS05xx` trong VM/runtime) + `bin/vis-docs-check`.

#### `W9` — Sóng `0.8-C2`: Công thái học DX (CLI, REPL, LSP, Test, Bench)
- **Phụ thuộc**: `W1b` (đã xoá shim `vis pkg`), `W4b`, `W8` (cho `check --json`, `explain`, `fix`, LSP quickfix).
- **Lát `W9a` — CLI & Schema**:
  - Chuẩn hoá global flags (`--lang`, `--json`, `--color`, `--quiet`, `--verbose`), bảng exit code thống nhất, `--help` thống nhất.
  - `vis completion <bash|zsh|fish|powershell>` sinh từ một định nghĩa lệnh duy nhất.
  - `vis check --json` schema v2 (`"schema": 2`, trường ổn định cho CI/IDE).
  - `vis explain <CODE>` phủ 100% mã kèm ví dụ tối thiểu & hướng sửa.
  - `vis fix`: áp dụng các `quickfix_edits` an toàn từ chẩn đoán hiện tại (chỉ sửa lint/chẩn đoán ngôn ngữ, **không làm `vis migrate`**).
- **Lát `W9b` — REPL, LSP, Test, Bench**:
  - **REPL (`crates/vis-cli/src/repl/`)**: nhập nhiều dòng (tự phát hiện ngoặc/khối mở), completion tên biến/module/`std/*`, history search (`Ctrl-R`), lệnh `:type <expr>`, `:doc <symbol>`.
  - **LSP (`crates/vis-lsp/`)**: quickfix lấy trực tiếp từ `ChanDoanChuan.quickfix_edits`, rename symbol theo scope chính xác, inlay hints khớp `vis-types`.
  - **`vis test`**: lọc theo tên/mẫu (`--filter`), reporter `pretty` / `json` / `tap`.
  - **`vis bench --compare <file.json>`**: đối chiếu median/p95 và báo hồi quy vượt ngưỡng.
- **Cổng**: `gate --fast` + test tích hợp CLI/LSP/REPL qua aggregator `#[path]` (không tăng R8).

#### `W10` — Sóng `0.8-D`: Đóng băng Module v2.1, Chuẩn hoá Stdlib & Docs một nguồn
- **Phụ thuộc**: `W7`, `W8`.
- **Hạng mục**:
  1. **Đóng băng Module v2.1**: kiểm tra toàn diện biên cycle, re-export (`pub use`/`pub from`), tầm nhìn `pub(pkg)`, xung đột đường dẫn `/` trong `vis-loader` + `vis-types`; chốt đặc tả.
  2. **Chuẩn hoá Error Model & Stdlib (`VD-927` mục 5)**:
     - Rà soát `API-STD` (461 hàm / 29 module): mọi lỗi dữ liệu đầu vào/parse/I/O/vượt trần đều trả `Result`/`Option`; trap chỉ giữ cho bất biến ngôn ngữ.
     - Xoá API trùng/alias cũ (không giữ shim 0.7 theo `VD-928`), giữ đồng nhất quy ước `std/*` sau `ST-1231`.
     - Bổ sung có chọn lọc tập nhỏ API ergonomic đã được A0 chốt danh sách trước (mục 4, Q6).
     - Cập nhật `docs/API-STD` trong commit `[ST-00]`.
  3. **Docs & Web 5 ngôn ngữ từ một nguồn**: sinh tài liệu stdlib, mã lỗi, hướng dẫn CLI cho 5 ngôn ngữ từ metadata duy nhất trong `vis-diag`/`vis-runtime`/`vis-cli`, kiểm khớp tự động qua `bin/vis-docs-check`.
- **Cổng chốt Sóng `0.8-C/D`**: `gate --fast` + `vis-diff 100k lech=0` + clippy 3 OS + `bin/vis-targets` + WASI smoke + báo cáo `R188`/`R189`.

---

### Sóng `0.8-E`: Hoàn thiện Quản lý gói & Phát hành `v0.8.0` (`W11`)
- **Phụ thuộc**: toàn bộ `0.8-A`..`0.8-D` đã merge sạch trên `main`.
- **Hạng mục kỹ thuật cuối trước đóng băng**:
  1. `vis add / remove / update --dry-run` (mô phỏng kế hoạch thay đổi lock/store không ghi đĩa) và `vis verify` (kiểm toàn vẹn lock v4 + hash store + chữ ký Ed25519).
  2. Hoàn thiện `docs/nang-cap-0.7-len-0.8.md` §1 (hướng dẫn sửa tay `vis.toml`, đổi lệnh thay `vis pkg`, các thay đổi `proc.spawn` / HTTP server / error model stdlib / chữ ký bắt buộc / cache v3; không nhắc `vis migrate`).
- **Quy trình `Pre-Freeze 3-OS` & Phát hành (`VD-288`)**:
  1. Đóng băng mốc mã `H_code` (tách riêng mọi commit `[ST-00]` docs-only sau `H_code`).
  2. Chạy đầy đủ cổng 3 máy (`ps` Linux, `mps` macOS, `psvn` Windows): `cargo clippy --workspace --all-targets -- -D warnings`, toàn bộ test workspace, `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`).
  3. Mở chế độ phát hành chạy **soak 3-OS + fuzz parser/HTTP/cache-v3/VISB** (chạy nền 0-LLM vào khung cao điểm DeepSeek theo `VD-287`, ghi log + `sha256sum` vào `/home/ps/vislogs/`).
  4. Xác minh **WASI** (`bin/vis-targets`, WASI sem `390/390+`), **VSIX** (extension LSP), **Web** (docs 5 ngôn ngữ + chẩn đoán).
  5. Tạo release assets kèm chữ ký **Ed25519** + sidecar; chạy smoke `vis-up` cài đặt & xác minh chữ ký trên cả 3 OS.
  6. Tạo tag annotated `v0.8.0` và phát hành GitHub Release (giữ nguyên lịch sử `v0.1.0..v0.7.0`, không retag).
- **Tiêu chí đóng băng tiến tới `1.0` sau `v0.8.0`**: chốt bất biến cho `API-STD`, `API-CODES`, `check --json` schema v2, Module v2.1, `vis.toml`/lock v4, `VBC1`/`cache-v3`, Plugin ABI/VISB — mọi thay đổi sau `0.8.0` chỉ được sửa lỗi, tối ưu nội bộ và mở rộng tương thích ngược.

---

## 4. Bảng Rủi ro & Quyết định cần Agent 0 chốt

### A. Các rủi ro kỹ thuật trọng yếu & biện pháp phòng ngừa

| Rủi ro | Sóng | Tác động | Biện pháp chặn |
|---|---|---|---|
| **Hồi quy các biên hardening R185** khi gom `fsio`/parser về `vis-core` | `0.8-A` (`W1`–`W3`) | Mở lại lỗ hổng FIFO/symlink/URL/TOML/CTL | Giữ 100% test hồi quy R185; viết bảng test vector hợp nhất trong `vis-core`; kiểm tra diff hành vi lỗi từng crate trước khi merge. |
| **Vượt trần R8** (hiện `37/40`, chỉ còn 3 slot) | Xuyên suốt | Cổng R8 FAIL, phình thời gian link test | Cấm tạo tệp `.rs` cấp 1 trong `crates/*/tests/`; mọi test tích hợp mới bắt buộc nằm trong `tests/<domain>/` + `#[path]` ở aggregator sẵn có; test đơn vị đặt trong `src/` hoặc `#[cfg(test)] mod tests/`. |
| **Vòng phụ thuộc DAG** khi đưa URL/date/fs vào `vis-core` | `0.8-A` (`W1`–`W3`) | Phá kiến trúc 5 tầng DAG | `vis-core` chỉ chứa primitive thuần std; tuyệt đối không kéo kiểu/logic từ `vis-http`/`vis-loader`/`vis-cli`; kiểm DAG bằng `./vis-dev check`. |
| **Hồi quy hiệu năng VM** khi tách `vm.rs`/`fast_ops.rs`/`fast_exec.rs` | `0.8-A` (`W4c`) | Giảm tốc độ thực thi >2% | Tách riêng commit, giữ nguyên `#[inline(always)]` và thân vòng lặp nóng, chỉ tách helper lạnh; đo A/B benchmark + `vis-diff 100k lech=0`. |
| **Kill nhóm tiến trình 3 OS dưới luật `0 unsafe` + `0 dep mới`** | `0.8-B` (`W5`) | Rò tiến trình cháu / zombie khi timeout hoặc `take(n)` | Dùng safe std `CommandExt::process_group(0)` trên Unix + `/bin/kill -TERM/-KILL -- -<pgid>` (Unix) và `taskkill /PID /T /F` (Windows) + fallback `child.kill()` + bắt buộc `child.wait()`; test grandchild thực trên cả 3 OS. |
| **Request smuggling / slowloris / lệch framing HTTP/1.1** | `0.8-B` (`W6`) | Treo server hoặc lộ lỗ hổng bảo mật | Fail-closed CL+TE / TE rỗng / CL lệch / thiếu Host; tách 3 timeout (`idle`/`header`/`body`); ép đóng socket khi có lỗi framing hoặc handler chưa đọc hết body. |
| **Deadlock Store Lock** giữa `vis-loader` và `vis-pkg` | `0.8-A` (`W2`) | Treo `install`/`GC` đồng thời | Chỉ 1 tệp lock `$VIS_HOME/.store.lock`; ép bằng kiểu Rust (`&KhoaTep`) không cho gọi lồng nhau; test song song 2 process. |
| **Xoá fallback chẩn đoán quá sớm** làm lộ mã thiếu `MsgId` | `0.8-C` (`W8`) | Panic hoặc hiển thị mã rỗng ở CLI/LSP | Chạy audit 100% + ép exhaustive `match` + test 5 ngôn ngữ pass trước khi xoá fallback ở commit cuối cùng của `W8`. |

### B. Danh sách câu hỏi cần Agent 0 chốt (đánh dấu điểm mở khoá)

| ID | Điểm cần chốt | Lựa chọn & Khuyến nghị | Thời điểm cần chốt |
|---|---|---|---|
| **Q1** | **`std::fs::File::lock()` & phiên bản Rust toolchain** | Kiểm tra `rust-toolchain` ở `W0`. Nếu `>= 1.89`: dùng thẳng `std::fs::File::lock()` (khuyến nghị). Nếu `< 1.89`: A0 chốt nâng pin `rust-toolchain` lên `>= 1.89` (0 dep, 0 `unsafe`). | Trước `W2` |
| **Q2** | **Phạm vi `ST-950b` + mặc định `stderr` + cơ chế kill nhóm `0 unsafe`** | **Khuyến nghị**: (1) Gộp toàn bộ yêu cầu `VD-927` (`timeout` + `idle_timeout` + `stderr` 3 chế độ + kill nhóm + mã lỗi ổn định) vào `ST-950b` (không tách `ST-950c` để tránh 2 đời API); (2) Mặc định `stderr = "pipe"` (có reader thread trần 8 MiB chống deadlock) hoặc `"inherit"` (chốt 1 giá trị); (3) Xác nhận dùng `process_group(0)` + `/bin/kill` / `taskkill` để bảo toàn tuyệt đối R2 (`0 unsafe`, `0 dep`). | Trước `W5` |
| **Q3** | **Định nghĩa khóa & input hash `cache-v3`** | **Khuyến nghị**: hậu tố khóa `cache-v3` (tự bỏ qua cache 0.7), hash SHA-256 trên `(schema=3, VBC1_VERSION, PHIEN_BAN, target_triple, compile_flags, source_bytes, dep_hashes)`, có trần dung lượng mỗi mục trong `vis_core::gioi_han`. | Trước `W7a` |
| **Q4** | **Chính sách chữ ký Ed25519 cho dev/test/offline cục bộ** | Mặc định luôn fail-closed. **Khuyến nghị**: chỉ cho phép nạp tập khóa test tường minh qua biến môi trường dành riêng cho test/CI (vd `VIS_TRUSTED_KEYS_FILE` cho test harness) — **không** có cờ `--no-verify` / `--insecure` để tránh thành đường tắt sản phẩm. | Trước `W7b` |
| **Q5** | **Vị trí module parser & thời điểm xoá `vis pkg` shim** | **Khuyến nghị**: (1) Đặt `vis-core::parse` (không tạo crate thứ 25); (2) Xoá hẳn `vis pkg ...` shim ngay ở `W1b` theo `VD-927` + `VD-928` (không giữ bản cảnh báo 1 vòng). | Trước `W1b` / `W3` |
| **Q6** | **Danh sách API ergonomic bổ sung ở `0.8-D`** | Chốt danh sách ngắn gọn (giới hạn số lượng, tránh phình `API-STD`) trước khi mở `W10`. | Trước `W10` |

---

## 5. Checklist Cổng, Bằng chứng & Quản trị Sổ mỗi đợt

### A. Cổng bắt buộc theo loại thay đổi (`VD-289` + `VD-288`)
1. **Mọi đợt chạm mã (`W1`..`W11`)**:
   - `./vis-dev gate --fast` PASS (bao gồm `fmt`, `clippy`, R1..R4, R8, self-test, build, doc-examples).
   - Xác nhận R8 không tăng: tổng `crates/*/tests/*.rs` cấp 1 `≤ 40` (mục tiêu giữ `37/40`), `crates/vis-cli/tests ≤ 15` (giữ `8/15`).
   - Không thêm `unsafe`, không thêm dep ngoài vào `Cargo.toml`, không thêm `unwrap/expect` trên đường runtime sản phẩm.
2. **Bắt buộc thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)** cho mọi đợt chạm: `vis-syntax`, `vis-types`, `vis-hir`, `vis-bytecode`, `vis-vm`, `vis-interp`, `vis-runtime`, `vis-loader`, `vis-host-native`, `vis-cli/src/cli/run.rs` (cụ thể: `W1a`, `W2`, `W3`, `W4b`, `W4c`, `W5`, `W6`, `W7a`, `W8`, `W10`, `W11`).
3. **Bắt buộc thêm đo A/B benchmark** (không hồi quy `> 2%`): `W4c` (tách `vm.rs`/`fast_ops.rs`/`fast_exec.rs`).
4. **Cổng cuối mỗi Sóng (`W4`, `W7`, `W10`)**:
   - `cargo clippy --workspace --all-targets -- -D warnings` trên 3 OS (Linux/macOS/Windows).
   - `./bin/vis-targets` + WASI smoke (`390/390`).
   - Báo cáo tổng hợp sóng `agent/reports/R<n>-viscript.{md,json}` + `python3 test/report/check_report.py --all`.
5. **Cổng sổ & tài liệu**:
   - `./bin/vis-state-check` và `./bin/vis-docs-check` PASS sau mỗi commit `[ST-00]`.
6. **Vòng đời nhánh & commit (`VD-279` + `VD-288`)**:
   - Tách tuyệt đối commit `[ST-00]` (sổ `QUEUE`/`DECISIONS`/`ACTIVE`/`API-*`/`R<n>`) khỏi commit `[ST-###]` (mã + test).
   - Mọi thông điệp commit viết **tiếng Việt có dấu UTF-8 đầy đủ**.
   - Merge `--ff-only` vào `main`, xoá nhánh `plan/*` (local + `origin`) và dọn worktree trong vòng 24h (trần `≤ 8` worktree).
   - Log chạy nặng (soak/fuzz ở `W11` hoặc clippy 3-OS) lưu ngoài repo tại `/home/ps/vislogs/` kèm `sha256sum`.

---

## 6. Đề xuất đặt tên `ST` / Nhánh / Commit cho 3 đợt đầu (`W0` → `W3`)

*(Dựa trên `HEAD d73a6afa`, cuối `QUEUE.md` là `ST-1231` DONE, `VD` cuối là `VD-928`)*

| Đợt | ST ID | Nhánh `plan/*` | Thông điệp commit đề xuất (UTF-8 tiếng Việt có dấu) |
|---|---|---|---|
| **`W0`** | `ST-00` | *(trực tiếp `main` hoặc `plan/st00-mo-song-08a`)* | `[ST-00] Mở Sóng 0.8-A (VD-929): chốt khung vis-core fsio/giới hạn và xếp hàng ST-1232..ST-1237` |
| **`W1a`** | `ST-1232` | `plan/st1232-fsio-cum1` | `[ST-1232] Hợp nhất fsio an toàn và bảng giới hạn vào vis-core; di trú CLI, vish-edit và vis-lsp` |
| **`W1b`** | `ST-1233` | `plan/st1233-don-shim-pkg` | `[ST-1233] Xoá shim vis pkg và các alias/định dạng legacy theo VD-927/VD-928` |
| **`W2`** | `ST-1234` | `plan/st1234-fsio-cum2-store-lock` | `[ST-1234] Di trú fsio cho loader/pkg/up/host-native và hợp nhất khóa store atomic bằng File::lock` |
| **`W3a`** | `ST-1235` | `plan/st1235-parse-p1-vis-core` | `[ST-1235] Gom một nguồn sự thật cho validator header HTTP, percent-decode, số thập phân và TOML scalar vào vis-core` |
| **`W3b`** | `ST-1236` | `plan/st1236-parse-p2-url-cookie-date` | `[ST-1236] Gom parse URL authority, cookie và ngày HTTP về vis-core và đồng bộ vis-http/vis-up/vis-runtime` |

*(Tiếp nối sau đó là `ST-1237`..`ST-1239` cho 3 lát chia tệp `W4a`/`W4b`/`W4c`, rồi mở `0.8-B` với 2 ID đã READY sẵn trong `QUEUE.md` là `ST-950b` và `ST-972`.)*
