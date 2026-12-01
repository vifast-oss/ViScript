<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết Sóng 86 — Hoàn tất Khối Mạng `ADR-004` (`#83`) & Tách `pool.rs` (`ADR-002`) trên `track/v1.2` (`ST-397a..c`, `VD-459`, 2026-12-01)

> **Bối cảnh**: A0 đã kiểm toán từng dòng và nghiệm thu **`DONE`**:
> - **Sóng 84 (`ST-395a..d` — 4/4 `DONE`)**: `34eff0e9`, `0fa6fd32`, `503725cf`, `9f711512` (`ADR-005` trọn bộ + `ADR-004 #127` Landlock `ABI::V5`).
> - **Sóng 85 (`ST-396a..c` — 3/3 `DONE`)**: `922b66c4`, `546894ad`, `a9efb139` (`ADR-006` `#114` cache `source_hash` + `#118` pha 1 `yanked`/`vis pkg tree`/`vis pkg verify`).
> **BẤT BIẾN NHÁNH**: **`origin/main` giữ ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba`** (`H_code 1.1.0 = f42c6c08`). Mọi việc làm và đẩy **CHỈ thực hiện trên `origin/track/v1.2`**.

---

## 0. Luật Cứng Bắt buộc

1. **NHÁNH DUY NHẤT: `track/v1.2`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.2 origin/track/v1.2
   git rev-parse --short HEAD
   ```
   **CẤM TUYỆT ĐỐI** commit/push lên `main` hoặc merge `track/v1.2` vào `main`. Mọi lần đẩy chỉ dùng `git push -u origin track/v1.2`.
2. **3 task = 3 commit RIÊNG BIỆT** (`[ST-397a]`, `[ST-397b]`, `[ST-397c]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
3. **Luật R8 = 39/40 — CẤM TẠO TỆP `.rs` CẤP 1 MỚI TRONG `tests/`**:
   - Mọi E2E test mới của `ST-397a` & `ST-397b` đặt trong tệp con mới `crates/vis-cli/tests/net_pkg_it/http_v12.rs` và khai `#[path = "net_pkg_it/http_v12.rs"] mod http_v12;` trong `crates/vis-cli/tests/net_pkg_it.rs`.
4. **0 `unsafe`** trong mã ViScript; **0 đổi `API-STD` (167) / `API-CODES` (56) / `VBC1` / `LOCK_PHIEN_BAN` (2)**; **KHÔNG sửa** `agent/QUEUE.md` / `agent/SO-NO.md` / `CHANGELOG.md` / `vis-host-wasm/Cargo.lock` (`vis-host-wasm` không phụ thuộc `vis-http`).
5. **Chỉ `ST-397a` được thêm đúng 1 phụ thuộc đã duyệt ở `ADR-004` §2.1**:
   - `flate2 = { version = "1", default-features = false, features = ["rust_backend"] }` trong `crates/vis-http/Cargo.toml` (thuần Rust `miniz_oxide`, giấy phép `MIT OR Apache-2.0`, 0 toolchain C, cập nhật `Cargo.lock` gốc). `ST-397b` và `ST-397c` dùng **0 phụ thuộc mới**.

---

## 1. Task 1 — `ST-397a`: `ADR-004` `#83` phần 1 (`Content-Encoding: gzip` có trần chống zip-bomb)

### Tệp sửa
1. `crates/vis-http/Cargo.toml` + `Cargo.lock`
2. `crates/vis-http/src/header.rs`
3. `crates/vis-http/src/request.rs`
4. `crates/vis-http/src/client.rs`
5. `crates/vis-http/src/async_http.rs`
6. `crates/vis-http/src/tests.rs`
7. `crates/vis-cli/tests/net_pkg_it.rs` + tệp con mới `crates/vis-cli/tests/net_pkg_it/http_v12.rs`

### Thiết kế chi tiết từng điểm
- **`crates/vis-http/Cargo.toml`**: thêm vào `[dependencies]`:
  ```toml
  flate2 = { version = "1", default-features = false, features = ["rust_backend"] }
  ```
- **`crates/vis-http/src/header.rs`**:
  - Thêm trường `pub content_encoding: Option<String>,` vào `struct DauHttp`.
  - Trong `doc_header_day_du`: khi `k.eq_ignore_ascii_case("content-encoding")`, lưu `out.content_encoding = Some(v.trim().to_ascii_lowercase());`.
  - Thêm helper công khai nội bộ `#[doc(hidden)] pub fn giai_nen_than(raw: &[u8], content_encoding: Option<&str>) -> Result<Vec<u8>, String>`:
    - Nếu `content_encoding` là `None`, `Some("")`, hoặc `Some("identity")` ⇒ trả `Ok(raw.to_vec())`.
    - Nếu `content_encoding` là `Some("gzip")` hoặc `Some("x-gzip")`:
      ```rust
      use std::io::Read;
      let mut dec = flate2::read::GzDecoder::new(raw).take((MAX_HTTP as u64) + 1);
      let mut out = Vec::new();
      dec.read_to_end(&mut out)
          .map_err(|e| format!("lỗi giải nén gzip HTTP: {e}"))?;
      if out.len() > MAX_HTTP {
          return Err(format!(
              "phản hồi gzip sau giải nén vượt giới hạn {MAX_HTTP} byte (8 MiB)"
          ));
      }
      Ok(out)
      ```
    - Mọi mã nén khác (vd `br`, `zstd`) ⇒ giữ nguyên `Ok(raw.to_vec())` (tương thích `1.x`).
- **Gửi header `Accept-Encoding: gzip` chỉ cho `GET` (không phá `HEAD` hay server cũ)**:
  - `crates/vis-http/src/request.rs::yeu_cau_http`: khi `method == "GET"`, nối `Accept-Encoding: gzip\r\n` ngay sau `Connection: keep-alive\r\n`. (Các test cũ dùng `.starts_with("GET / HTTP/1.1\r\n")` & `.contains("Connection: keep-alive\r\n")` đều giữ xanh.)
  - `crates/vis-http/src/async_http.rs::yeu_cau`: khi `phuong_thuc == PhuongThuc::Get`, nối `Accept-Encoding: gzip\r\n`.
  - `crates/vis-http/src/request.rs::header_h2`: nếu muốn bật cho H2 GET có thể truyền thêm cờ `accept_gzip: bool` hoặc thêm `("accept-encoding", "gzip")` ở đường GET (không phá `HEAD`).
- **Nối `giai_nen_than` trên cả 3 đường phản hồi `2xx` (`sync H1`, `async H1`, `H2`)**:
  - `crates/vis-http/src/client.rs::doc_http_mot`: ở cả 3 điểm trả body (chunked, `Content-Length`, và EOF), khi `(200..300).contains(&d.status)`, gọi `giai_nen_than(raw, d.content_encoding.as_deref()).map_err(LoiHttp::khong_thu_lai)?` trước `String::from_utf8_lossy(...)`! *(Chú ý: KHÔNG retry lỗi gzip/zip-bomb; không giải nén body 3xx redirect.)*
  - `crates/vis-http/src/client.rs::xu_ly_h2`: trước khi trả body `2xx`, kiểm `header_gia_tri(&kq.headers, "content-encoding")` và gọi `giai_nen_than(&kq.body, enc.as_deref())?`.
  - `crates/vis-http/src/async_http.rs`:
    - Trong `kiem_tra` (nhánh `chunked` & `Content-Length`): gọi `giai_nen_than(raw, d.content_encoding.as_deref())?` trước `ok_body(...)`.
    - Trong `ket_thuc_eof`: khi `(200..300).contains(&d.status)`, gọi `giai_nen_than(...)` (lỗi ⇒ `loi_http(e)`).
    - Trong `drive_h2`: trước `ok_body(&resp.body)`, kiểm `tim_header_gia_tri(&resp.headers, "content-encoding")` và gọi `giai_nen_than(&resp.body, enc.as_deref())` (lỗi ⇒ `Ok(H2Buoc::Xong(loi_http(e)))`).
- **Test bắt buộc**:
  - Unit tests trong `crates/vis-http/src/tests.rs` (≥ 4 ca):
    1. `gzip_giai_nen_hop_le`: nén `"xin chào ViScript"` bằng `flate2::write::GzEncoder`, kiểm `giai_nen_than` trả đúng byte gốc.
    2. `gzip_du_lieu_hong_tra_loi`: truyền byte rác `b"khong-phai-gzip"` với `Some("gzip")` ⇒ `Err` chứa `"gzip"`.
    3. `gzip_zip_bomb_bi_chan_tai_tran_max_http`: nén `MAX_HTTP + 64 * 1024` byte `0u8` (nén xuống ~9 KiB) ⇒ `giai_nen_than` trả `Err` chứa `"vượt giới hạn"`, KHÔNG cấp phát vượt `MAX_HTTP + 1`.
    4. `gzip_none_hoac_identity_giu_nguyen_byte`: `None` và `Some("identity")` giữ nguyên byte đầu vào.
  - Loopback E2E tests trong `crates/vis-cli/tests/net_pkg_it/http_v12.rs` (đăng ký trong `net_pkg_it.rs`, ≥ 3 ca):
    1. `http_gzip_sync_va_async_giai_nen_dung`: server loopback gửi body gzip thật kèm `Content-Encoding: gzip`; chạy script sync + async `http.get` ⇒ cả 2 in đúng plaintext, exit `0`.
    2. `http_gzip_zip_bomb_tra_err_sach`: server gửi gzip bom > 8 MiB ⇒ `http.get` trả `Result.Err(Error)` chứa `"vượt giới hạn"` (exit `0` khi script match `Err`), không crash/OOM.
    3. `http_khong_nen_giu_nguyen_hanh_vi`: server trả body không có `Content-Encoding` ⇒ byte-identical.

**Commit 1**: `[ST-397a] hỗ trợ giải nén HTTP Content-Encoding gzip có trần chống zip-bomb (ADR-004 #83)`

---

## 2. Task 2 — `ST-397b`: `ADR-004` `#83` phần 2 (Async HTTP/1.1 Keep-Alive Pool theo phiên)

### Tệp sửa
1. `crates/vis-core/src/reactor/mod.rs`
2. `crates/vis-host-native/src/async_net/mod.rs` + `crates/vis-host-native/src/async_net/conn.rs`
3. `crates/vis-http/src/async_http.rs`
4. `crates/vis-cli/tests/net_pkg_it/http_v12.rs` (bổ sung test async keep-alive)

### Thiết kế chi tiết từng điểm
- **`crates/vis-core/src/reactor/mod.rs`** (`trait FrameReactorBackend` — phương thức mặc định additive để không phá bất kỳ mock/scripted backend nào):
  ```rust
  /// **ST-397b (ADR-004 #83)**: backend hỗ trợ pool kết nối HTTP/1.1 keep-alive theo phiên?
  fn http1_pool_ho_tro(&self) -> bool {
      false
  }
  /// **ST-397b (ADR-004 #83)**: lấy kết nối HTTP/1.1 idle cho `(tls, dia_chi)` nếu còn hạn.
  fn http1_pool_lay(&mut self, _tls: bool, _dia_chi: &str) -> Option<String> {
      None
  }
  /// **ST-397b (ADR-004 #83)**: trả kết nối HTTP/1.1 sạch về pool idle; `false` ⇒ caller tự `close`.
  fn http1_pool_tra(&mut self, _tls: bool, _dia_chi: &str, _handle: &str) -> bool {
      false
  }
  ```
- **`crates/vis-host-native/src/async_net/{mod.rs,conn.rs}`**:
  - Thêm trường `http1_idle: HashMap<(bool, String), Vec<(Instant, String)>>,` vào `struct AsyncNet` (khởi tạo `HashMap::new()` trong `AsyncNet::new`).
  - Hằng số giống `HostNet`: `HTTP1_IDLE_TTL = Duration::from_secs(15)`, `HTTP1_IDLE_MAX_PER_KEY = 4`.
  - Helper `don_http1_idle(&mut self)`: loại các mục quá 15 s và gọi `<Self as FrameReactorBackend>::close(self, &h)` cho từng handle hết hạn (từ ngoài vào trong, tránh lỗi Windows `10053`).
  - Cài 3 phương thức trên `impl FrameReactorBackend for AsyncNet`:
    - `http1_pool_ho_tro(&self) -> bool { true }`
    - `http1_pool_lay(&mut self, tls: bool, dia_chi: &str) -> Option<String>`:
      1. Gọi `self.don_http1_idle()`.
      2. Tìm bucket `(tls, dia_chi.to_string())`, `pop()` cho tới khi gặp `h` còn tồn tại trong `self.streams` (nếu `!tls`) hoặc `self.tls` (nếu `tls`, dưới `#[cfg(feature = "tls")]`), trả `Some(h)`.
    - `http1_pool_tra(&mut self, tls: bool, dia_chi: &str, handle: &str) -> bool`:
      1. Kiểm `handle.starts_with('C')` và `handle` đang tồn tại trong `self.streams` (nếu `!tls`) hoặc `self.tls` (nếu `tls`). Nếu không ⇒ `return false`.
      2. **BẮT BUỘC AN TOÀN WINDOWS (`10053`)**: gọi `self.xoa_so_tay(handle)`, deregister toàn bộ `mio::Poll` token gắn với `handle` (cùng vòng lặp như trong `close()` dòng 576–584!), xoá `self.writes` của `handle`, gọi `self.bo_sach_nguon(handle)`. *(KHÔNG xoá `handle` khỏi `self.streams` / `self.tls`!)*
      3. Gọi `self.don_http1_idle()`. Nếu bucket đã có `>= 4` mục, `remove(0)` và đóng handle cũ nhất.
      4. Đẩy `(Instant::now(), handle.to_string())` vào bucket `(tls, dia_chi.to_string())` và trả `true`.
- **`crates/vis-http/src/async_http.rs`**:
  - Thêm vào `struct HttpAsync`:
    - `tai_su_dung: bool`
    - `da_thu_lai: bool`
    - `giu_ket_noi: bool`
    - `pool_key: Option<(bool, String)>`
  - Trong `yeu_cau(...)`: thêm tham số `giu_ket_noi: bool` (`true` ⇒ `Connection: keep-alive\r\n`, `false` ⇒ `Connection: close\r\n`); truyền `host.frame_backend().is_some_and(|b| b.borrow().http1_pool_ho_tro())`.
  - Trong `drive()`:
    - Khi `st.handle.is_none()`: trước khi mở TCP/TLS mới, nếu `!st.da_thu_lai`, thử lấy từ `host.frame_backend().and_then(|b| b.borrow_mut().http1_pool_lay(la_https, &u.dia_chi()))`.
      - Nếu có `Some(h)`: gán `st.handle = Some(h.clone()); st.tai_su_dung = true; st.pool_key = Some((la_https, u.dia_chi())); st.giu_ket_noi = false; host.note_handle(&h); st.dat_lai_sau_chuyen_huong();`.
      - Nếu không có: mở kết nối mới như cũ, gán `st.tai_su_dung = false; st.pool_key = Some((la_https, u.dia_chi())); st.giu_ket_noi = false;`.
    - Khi gửi request hoặc đọc byte đầu tiên (`st.du.is_empty()`) trên kết nối tái sử dụng (`st.tai_su_dung && !st.da_thu_lai`) mà lỗi kết nối/EOF rỗng (không phải timeout): đóng sạch kết nối hỏng (`st.giu_ket_noi = false; st.dong(host);`), đặt `st.da_thu_lai = true; st.tai_su_dung = false; st.dat_lai_sau_chuyen_huong();`, `continue 'ngoai;` (thử lại đúng **1 lần** trên kết nối mới, giống `client.rs:190`!).
  - Trong `kiem_tra()`: đặt `st.giu_ket_noi = true` **CHỈ KHI** `d.giu_ket_noi` là `true` VÀ khung kết thúc sạch với **0 byte dư**:
    - `Head`: `d.giu_ket_noi && st.du.len() == st.than_bat_dau`
    - `Chunked`: `d.giu_ket_noi && h + dung == st.du.len()`
    - `Content-Length`: `d.giu_ket_noi && h + n == st.du.len()`
    *(Tuyệt đối KHÔNG đặt `giu_ket_noi = true` ở `ket_thuc_eof`, redirect còn body chưa đọc, lỗi gzip/HTTP, hay status lỗi có body chưa đọc hết.)*
  - Trong `HttpAsync::dong(host)`:
    - Sau khi `host.cancel_handle(&h)` và `host.cancel_handle(&wk)`: nếu `self.giu_ket_noi` và `let Some((tls, addr)) = self.pool_key.take()` (với `!h.starts_with('H')`): gọi `if !b.borrow_mut().http1_pool_tra(tls, &addr, &h) { let _ = b.borrow_mut().close(&h); }`. Ngược lại gọi `let _ = b.borrow_mut().close(&h);` như cũ.
- **Test E2E bổ sung vào `crates/vis-cli/tests/net_pkg_it/http_v12.rs` (≥ 3 ca — phải xanh cả Linux lẫn Windows `psvn`, 0 flake `10053`)**:
  1. `async_http1_keep_alive_tai_su_dung_ket_noi`: server loopback phục vụ nhiều request trên 1 kết nối TCP (`Connection: keep-alive`), đếm `accept_count`; script async chạy 2 `await http.get(...)` tuần tự cùng host ⇒ cả 2 trả `Ok`, `accept_count == 1`!
  2. `async_http1_connection_close_mo_ket_noi_moi`: server trả `Connection: close` ⇒ 2 `await http.get(...)` ⇒ `accept_count == 2`.
  3. `async_http1_stale_idle_tu_thu_lai_mot_lan`: server trả response 1 với `Connection: keep-alive` rồi đóng socket ngay sau đó; request 2 tự retry 1 lần trên kết nối mới và vẫn trả `Ok` (`accept_count == 2`).

**Commit 2**: `[ST-397b] hỗ trợ HTTP/1.1 keep-alive pool theo phiên cho đường async (ADR-004 #83)`

---

## 3. Task 3 — `ST-397c`: Tách `worker/pool.rs` ≤ 700 dòng (`ADR-002`) + Dọn 2 nit nhỏ Sóng 85

### Tệp sửa
1. `crates/vis-runtime/src/worker/pool.rs` (1056 dòng → **≤ 700 dòng**)
2. `crates/vis-runtime/src/worker/fast.rs`
3. Tệp con mới `crates/vis-runtime/src/worker/pool_tests.rs` (dùng `#[cfg(test)] mod pool_tests;` trong `pool.rs` hoặc `worker/mod.rs` — đây là unit test module trong `src/`, KHÔNG thuộc `tests/` nên **R8 giữ nguyên 39/40**!)
4. `crates/vis-pkg/src/pkg/lenh.rs` (nit nhỏ Sóng 85)
5. `crates/vis-loader/src/cache.rs` (nit nhỏ Sóng 85)

### Thiết kế chi tiết
- **Tách `crates/vis-runtime/src/worker/pool.rs` xuống ≤ 700 dòng (0 đổi hành vi, 0 đổi API công khai)**:
  1. Di chuyển toàn bộ `#[cfg(test)] mod tests` (dòng 927–1056, ~130 dòng) sang `crates/vis-runtime/src/worker/pool_tests.rs` (khai `#[cfg(test)] #[path = "pool_tests.rs"] mod tests;` ở cuối `pool.rs`).
  2. Di chuyển phần thực thi lô `spawn_cpu_batch` (dòng 494–603, ~110 dòng) và `spawn_shared_batch` (dòng 410–492, ~83 dòng) cùng helper thực thi `FastBatch` tuần tự (trong `join()`) sang `impl WorkerPool` trong `crates/vis-runtime/src/worker/fast.rs` (đổi visibility các trường nội bộ của `WorkerPool` từ private sang `pub(super)` để `fast.rs` truy cập sạch).
  3. Xác nhận `wc -l crates/vis-runtime/src/worker/pool.rs` **≤ 700 dòng** và mọi test `cargo test -p vis-runtime` PASS 100%.
- **Dọn 2 nit nhỏ kiểm toán Sóng 85**:
  1. `crates/vis-pkg/src/pkg/lenh.rs`: xoá biến thừa `da_tham_global` + `let _ = da_tham_global;` và tham số không dùng `_is_last: bool` trong `in_deps` của `lenh_tree`.
  2. `crates/vis-loader/src/cache.rs`:
     - Ở `thu_muc()` dòng 68: bỏ qua biến rỗng `if let Some(d) = std::env::var_os("VIS_CACHE_DIR").filter(|s| !s.is_empty())`.
     - Đổi `nap_tu_bytes_kiem(bytes: &[u8], nguon_hash: Option<&[u8; 32]>)` dùng `Option` sạch thay vì giá trị đặc biệt `[0u8; 32]`.

**Commit 3**: `[ST-397c] tách worker/pool.rs dưới 700 dòng sang fast.rs và pool_tests.rs, dọn 2 nit Sóng 85 (ADR-002)`

---

## 4. Cổng Kiểm chứng Bắt buộc (`ps` Linux + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất cả 3 commit trên **`track/v1.2`**:
1. `cargo build -p vis-cli --bins`
2. `./vis-dev gate --fast`
3. `cargo test -p vis-http -- --nocapture`
4. `cargo test -p vis-cli --test net_pkg_it http_v12 -- --nocapture`
5. `cargo test -p vis-host-native --test tls_it -- --nocapture`
6. `cargo test -p vis-host-native --test http2_it -- --nocapture`
7. `cargo test -p vis-runtime -- --nocapture` + kiểm `wc -l crates/vis-runtime/src/worker/pool.rs` (`≤ 700`)
8. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
9. `cargo clippy --workspace --all-targets -- -D warnings`
10. `./bin/vis-dag-check && ./vis-dev rules` (kiểm R8 = 39/40, 0 `unsafe` trong mã ViScript)
11. Đẩy **CHỈ lên `origin/track/v1.2`** (`git push -u origin track/v1.2`), kiểm `git rev-parse --short origin/main` VẪN LÀ `176926ba`.
12. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` sang HEAD mới của `origin/track/v1.2`, chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st397-psvn-gate.log -- ./vis-dev gate --fast`.
    - Đọc riêng tệp `.exit` trên `psvn` (bắt buộc `0`), xác nhận `vis-http`, `http_v12` (gzip + async keep-alive, **0 flake `10053`**), `vis-runtime` đều PASS trên Windows.
    - **Restore `psvn` về đúng HEAD ban đầu (`0dc9207a`, `DIRTY=0`)**.
