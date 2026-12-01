<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết — Vá Kiểm toán `ST-397b` (`ST-397d`) & E2E Tích hợp `v1.2.0` (`ST-398a`) trên `track/v1.2` (`VD-460`, 2026-12-01)

> **Bối cảnh**: A0 đã kiểm toán từng dòng Sóng 86 (`e29c3013..e7c83162`) trên `origin/track/v1.2`:
> - **`ST-397a` (`556b5a7b`+`aa8bf75a`) = `DONE`**: `Content-Encoding: gzip` + trần chống zip-bomb trên cả 3 đường sync H1 / async H1 / H2 xanh cả `ps` + `psvn`.
> - **`ST-397c` (`41084b8c`) = `DONE`**: `worker/pool.rs` giảm xuống **687 dòng** (`≤ 700`), `vis-runtime` 300/300 PASS, dọn 2 nit Sóng 85 sạch.
> - **`ST-397b` (`41b2bcf7`+`e7c83162`)**: kiểm toán phát hiện **4 lỗi thật nghiêm trọng (L1..L4)** làm async keep-alive **chưa hề tái dùng kết nối** và bị test `http_v12.rs` che khuất! Cần vá dứt điểm tại **`ST-397d`** trước khi chốt `ST-397b = DONE`, sau đó chạy **`ST-398a`** (E2E tích hợp liên chuỗi toàn bộ tính năng `v1.2.0` + `vis-targets --wasm` + `csv-join-smoke`).
> **BẤT BIẾN NHÁNH**: **`origin/main` giữ ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba`** (`H_code 1.1.0 = f42c6c08`). Mọi việc làm và đẩy **CHỈ thực hiện trên `origin/track/v1.2`**.

---

## 0. Luật Cứng Bắt buộc

1. **NHÁNH DUY NHẤT: `track/v1.2`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.2 origin/track/v1.2
   git rev-parse --short HEAD
   ```
   **CẤM TUYỆT ĐỐI** commit/push lên `main`, **CẤM** merge `track/v1.2` vào `main`. Mọi lần đẩy chỉ dùng `git push -u origin track/v1.2`.
2. **2 task = 2 commit RIÊNG BIỆT** (`[ST-397d]`, `[ST-398a]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
3. **Luật R8 = 39/40 — CẤM TẠO TỆP `.rs` CẤP 1 MỚI TRONG `tests/`**:
   - `ST-398a` E2E test đặt tại `crates/vis-cli/tests/cli_it/v12_e2e.rs` và khai `#[path = "cli_it/v12_e2e.rs"] mod v12_e2e;` trong `crates/vis-cli/tests/cli_it.rs`.
4. **0 `unsafe`**, **0 phụ thuộc Cargo mới**, **KHÔNG sửa** `docs/SPEC.md` (luật `AGENTS.md` §1: chỉ A0 sửa `SPEC`), **KHÔNG sửa** `agent/QUEUE.md` / `agent/SO-NO.md` / `CHANGELOG.md`.

---

## 1. Commit 1 — `ST-397d`: Vá dứt điểm 4 lỗi kiểm toán của `ST-397b` (`VD-460`)

### Phân tích chính xác 4 lỗi A0 bắt được trong `e7c83162`
- **L1 (Nghiêm trọng — keep-alive bị tắt hoàn toàn)**: `async_http.rs:245` (`dat_lai_sau_chuyen_huong`) gán `self.pool_key = None;`, trong khi cả hai nhánh lấy pool (`dòng 298–299`) và mở mới (`dòng 324–326`) đều gán `st.pool_key = Some(...)` **NGAY TRƯỚC** khi gọi `st.dat_lai_sau_chuyen_huong()` ⇒ `st.pool_key` LUÔN bị xoá thành `None` ⇒ `HttpAsync::dong()` **KHÔNG BAO GIỜ gọi `http1_pool_tra()`**!
- **L2 (Nghiêm trọng — test `http_v12.rs` che khuất L1)**: `server_keepalive` (`http_v12.rs:220`) chỉ `l.accept()` **1 lần duy nhất**; request 2 mở TCP thứ 2 bị từ chối trả `"loi-http: ..."`, nhưng `http_v12.rs:277` chỉ kiểm `stdout.contains("ok")` thay vì `assert_eq!(stdout, "r1\nr2\n")`! Hai ca còn lại cũng chỉ kiểm `stdout.contains("ok")`!
- **L3 (Nghiêm trọng — rò socket & treo khi retry stale idle)**:
  - Trên nhánh pool hit (`async_http.rs:295`), thiếu `host.note_handle(&h);` (nếu task bị huỷ giữa chừng, `cancel_task_handles` không biết đóng `h`).
  - Trên cả 3 nhánh retry stale (`dòng 364`, `393`, `410`), chỉ gọi `host.cancel_handle(&h)` mà **KHÔNG gọi `b.borrow_mut().close(&h)`** ⇒ rò socket chết trong `AsyncNet.streams`/`tls`.
  - Riêng nhánh EOF retry (`dòng 393`), **quên gọi `st.dat_lai_sau_chuyen_huong()`** ⇒ `st.da_gui` vẫn là `true` sau khi mở socket mới ⇒ bỏ qua bước gửi HTTP request và treo!
- **L4 (Nhỏ — `Head` keep-alive + bỏ phụ thuộc `python3` trong test `http_v12.rs`)**:
  - `kiem_tra` nhánh `PhuongThuc::Head` chưa bật `st.giu_ket_noi = d.giu_ket_noi && st.du.len() == st.than_bat_dau;`.
  - `http_v12.rs` đang gọi `Command::new("python3")` để tạo dữ liệu gzip; thay bằng helper thuần Rust `#[doc(hidden)] pub fn nen_gzip(raw: &[u8]) -> Vec<u8>` trong `crates/vis-http/src/header.rs` để test chạy độc lập 0 phụ thuộc `python3` trên mọi OS.

### Cách vá từng dòng (bắt buộc đúng chính xác)
1. **`crates/vis-http/src/header.rs`**: thêm helper công khai ẩn dùng cho test:
   ```rust
   /// **ST-397d** — nén gzip thuần Rust (dùng cho test tích hợp không phụ thuộc `python3`).
   #[doc(hidden)]
   pub fn nen_gzip(raw: &[u8]) -> Vec<u8> {
       use flate2::write::GzEncoder;
       use flate2::Compression;
       use std::io::Write;
       let mut enc = GzEncoder::new(Vec::new(), Compression::default());
       let _ = enc.write_all(raw);
       enc.finish().unwrap_or_default()
   }
   ```
2. **`crates/vis-http/src/async_http.rs`**:
   - Trong `dat_lai_sau_chuyen_huong(&mut self)` (dòng 240–247): **XOÁ** dòng `self.pool_key = None;` (chỉ giữ `da_gui = false`, `du.clear()`, `dau = None`, `than_bat_dau = 0`, `h2_id = None`, `giu_ket_noi = false` — vì `dong()` đã dùng `self.pool_key.take()` khi đóng/trả pool!).
   - Trong `HttpAsync::dong(&mut self, host)` (dòng 263–275): đổi `self.pool_key.clone()` thành `self.pool_key.take()` (nhất quán giải phóng khoá khi đóng/trả pool).
   - Trong `drive()` nhánh **pool hit** (`dòng 294–302`):
     ```rust
     if let Some(h) = host.http1_pool_lay(tls, &u.dia_chi()) {
         st.dat_lai_sau_chuyen_huong();
         st.handle = Some(h.clone());
         st.tai_su_dung = true;
         st.giu_ket_noi = false;
         st.pool_key = Some((tls, u.dia_chi()));
         host.note_handle(&h);
         continue 'ngoai;
     }
     ```
   - Trong `drive()` nhánh **mở kết nối mới** (`dòng 320–327`):
     ```rust
     st.dat_lai_sau_chuyen_huong();
     st.dang_noi = None;
     st.handle = Some(h.to_string());
     host.note_handle(h);
     let tls = u.giao_thuc == GiaoThuc::Https;
     st.tai_su_dung = false;
     st.pool_key = Some((tls, u.dia_chi()));
     st.giu_ket_noi = false;
     ```
   - **Thống nhất cả 3 nhánh retry stale idle** (`dòng 364` write lỗi, `dòng 393` read EOF rỗng, `dòng 410` read lỗi — chỉ khi `st.tai_su_dung && !st.da_thu_lai && st.du.is_empty()`):
     ```rust
     st.giu_ket_noi = false;
     st.dong(host);
     st.da_thu_lai = true;
     st.tai_su_dung = false;
     st.dat_lai_sau_chuyen_huong();
     continue 'ngoai;
     ```
     *(Nhờ gọi `st.dong(host)`: huỷ cả `h` lẫn `W:h`, gọi `b.borrow_mut().close(&h)` chống rò socket, giải phóng `pool_key`, rồi `dat_lai_sau_chuyen_huong()` đặt lại `da_gui = false` nên vòng lặp kế mở kết nối mới và gửi request sạch!)*
   - Trong `kiem_tra()` nhánh **`PhuongThuc::Head`**:
     ```rust
     if st.phuong_thuc == PhuongThuc::Head {
         if d.giu_ket_noi && st.du.len() == st.than_bat_dau {
             st.giu_ket_noi = true;
         }
         return Ok(Buoc::Xong(ket_qua_head(d)));
     }
     ```
3. **`crates/vis-cli/tests/net_pkg_it/http_v12.rs`** (siết chặt test — **KHÔNG được để test giả lọt!**):
   - Thay `Command::new("python3")` trong `server_gzip` và `http_gzip_zip_bomb_tra_err_sach` bằng `vis_http::header::nen_gzip(...)` (thuần Rust, không cần `python3`, không cần ghi tệp tạm `.gz`).
   - **`async_http1_keep_alive_tai_su_dung_ket_noi`**:
     - Server chạy vòng lặp accept tối đa 2 kết nối (dùng `l.set_nonblocking(false)` hoặc spawn thread xử lý từng kết nối) và trên **cùng 1 kết nối TCP** trả phản hồi 1 = `"r1"` (`Content-Length: 2`, `Connection: keep-alive`), đọc tiếp request 2 trên cùng socket trả `"r2"` (`Content-Length: 2`, `Connection: keep-alive`). Nếu có kết nối TCP thứ 2 tới thì vẫn tăng `accept_count` lên `2` và trả `"second-conn"` để **PHÁT HIỆN NGAY** nếu keep-alive không hoạt động!
     - Khẳng định CHÍNH XÁC:
       - `assert_eq!(stdout, "r1\nr2\n", ...)` (tuyệt đối KHÔNG dùng `stdout.contains("ok")`!)
       - `assert_eq!(count.load(Ordering::SeqCst), 1, ...)`!
   - **`async_http1_connection_close_mo_ket_noi_moi`**:
     - Kết nối 1 trả `"c1"`, kết nối 2 trả `"c2"` (đều `Connection: close`).
     - Khẳng định CHÍNH XÁC: `assert_eq!(stdout, "c1\nc2\n")` VÀ `accept_count == 2`!
   - **`async_http1_stale_idle_tu_thu_lai_mot_lan`**:
     - Kết nối 1 trả `"s1"` (`Connection: keep-alive`) rồi đóng socket ngay (`drop(s)` / `shutdown`); kết nối 2 trả `"s2"` (`Connection: keep-alive`).
     - Khẳng định CHÍNH XÁC: `assert_eq!(stdout, "s1\ns2\n")` VÀ `accept_count == 2`! (Đồng thời test cả trường hợp script ngủ nhẹ hoặc 2 `await spawn` tuần tự — đảm bảo kết nối 1 thực sự vào pool rồi bị đóng từ phía server và request 2 tự retry thành công lấy `"s2"`!)
   - *(Gợi ý thêm 1 ca thứ 7: `async_http1_head_keep_alive_tai_su_dung_ket_noi` gọi 2 `http.head` tuần tự trên cùng kết nối ⇒ `accept_count == 1`!)*

**Commit 1**: `[ST-397d] vá lỗi xoá pool_key, rò socket/treo khi retry stale idle và siết test http_v12 thật (ADR-004 #83)`

---

## 2. Commit 2 — `ST-398a`: E2E Tích hợp Liên chuỗi Toàn bộ `v1.2.0` (`cli_it/v12_e2e.rs`)

### Tệp sửa
1. `crates/vis-cli/tests/cli_it.rs` (thêm `#[path = "cli_it/v12_e2e.rs"] mod v12_e2e;`)
2. Tệp con mới `crates/vis-cli/tests/cli_it/v12_e2e.rs`

### Thiết kế ≥ 3 ca E2E liên chuỗi chạy xanh cả Linux (`ps`) lẫn Windows (`psvn`)
1. **`v12_e2e_pkg_yanked_tree_verify_va_run_vm_cache`**:
   - Dựng bản sao registry cục bộ từ `test/pkg/registry`, đánh dấu `http@1.10.0` là `"yanked": true`.
   - Chạy tuần tự trên cùng thư mục dự án tạm với `VIS_CACHE_DIR` riêng:
     1. `vis pkg add http --registry ...` ⇒ exit `0`, lock chọn `1.9.0` (bỏ qua `1.10.0` yanked).
     2. `vis pkg tree` ⇒ exit `0`, stdout chứa `http 1.9.0` và `util`.
     3. `vis pkg tree --json` ⇒ exit `0`, stdout chứa `"roots":["http"]` và `"packages"`.
     4. `vis pkg verify` ⇒ exit `0`, stdout chứa `vis pkg verify: OK`.
     5. Chạy 1 script dùng gói (`use pkg.http`) dưới `vis run --vm --no-strict-caps` (và kiểm `--sandbox-check --strict-caps` in `cưỡng chế runtime: bật` + `strict-caps: bật`).
     6. Sửa 1 byte tệp đã cài trong `.vis/pkg/...` ⇒ `vis pkg verify` trả exit `2`.
2. **`v12_e2e_audit_caps_va_cache_source_hash_parity`**:
   - Với `VIS_CACHE_DIR` riêng, chạy script đọc tệp không khai `cap[Dir]` bằng cả `vis run --audit-caps` lẫn `vis run --vm --audit-caps` ⇒ cả hai exit `0`, stdout khớp nhau, stderr chứa đúng 1 dòng `[audit-caps] thiếu cap[Dir]` và 0 dòng `[audit-caps] thiếu cap[Proc]`.
   - Tráo tệp `.vbc` trong `VIS_CACHE_DIR` bằng `.vbc` của script khác ⇒ chạy lại `vis run --vm --audit-caps` vẫn in đúng kết quả nguồn gốc và vẫn ghi đúng 1 dòng `[audit-caps]`.
3. **`v12_e2e_sandbox_check_strict_va_dry_tuyet_doi`**:
   - Kiểm tổ hợp `--sandbox-check --strict-caps` (trên Linux có Landlock: exit `0`, stdout chứa `ABI=V` và `strict-caps: bật`; trên Windows/macOS: exit `3`, stdout chứa `strict-caps: bật`) và `--dry --strict-caps` vs `--dry` mặc định (byte-identical).

**Commit 2**: `[ST-398a] bổ sung bộ kiểm thử E2E liên chuỗi toàn bộ tính năng Track v1.2.0 (cli_it/v12_e2e)`

---

## 3. Cổng Kiểm chứng Đầy đủ (`ps` Linux + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất cả 2 commit trên **`track/v1.2`**:
1. `cargo build -p vis-cli --bins`
2. `./vis-dev gate --fast`
3. `cargo test -p vis-http -- --nocapture`
4. `cargo test -p vis-cli --test net_pkg_it http_v12 -- --nocapture` (kiểm TẤT CẢ ca `http_v12` PASS với `r1\nr2\n`, `c1\nc2\n`, `s1\ns2\n`!)
5. `cargo test -p vis-cli --test cli_it v12_e2e -- --nocapture`
6. `./bin/vis-targets --wasm` (WASI `sem 390/390`, `suite 28/28`, conformance `400×2`, 0 hồi quy)
7. `./test/csv-join-smoke.sh` (`22/22 PASS`)
8. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
9. `cargo clippy --workspace --all-targets -- -D warnings`
10. `./bin/vis-dag-check && ./vis-dev rules` (R8 = 39/40, 0 `unsafe` trong mã ViScript)
11. Đẩy **CHỈ lên `origin/track/v1.2`** (`git push -u origin track/v1.2`), xác nhận `git rev-parse --short origin/main` VẪN LÀ `176926ba`.
12. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.2`, chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st398-psvn-gate.log -- ./vis-dev gate --fast`.
    - Đọc riêng `.exit` trên `psvn` (`0`), xác nhận `http_v12` (cả 6–7 ca thật) & `v12_e2e` (3/3) đều PASS trên Windows, 0 flake `10053`.
    - **Restore `psvn` về đúng HEAD ban đầu (`0dc9207a`, `DIRTY=0`)**.
