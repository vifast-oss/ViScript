<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Hành lang Liên hoàn `ST-411e` + Sóng 103 (`ST-412a..d`) trên `track/v2.0` — Chốt P0 Cuối `#12` & Hoàn thiện Pha 3 `ADR-013`/`ADR-014` (Tiền `v2.0.0-beta.1`)

> **Quyết định chủ quản**: [`VD-481`](../DECISIONS.md) (A0 theo uỷ quyền toàn phần của chủ dự án, 2026-12-07).
> **Bản thiết kế chuẩn**: [`docs/adr/ADR-012-vs4-concurrency-gc-chan0.md`](../../docs/adr/ADR-012-vs4-concurrency-gc-chan0.md), [`docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md`](../../docs/adr/ADR-013-vs4-vis-toml-mvs-lock-v3.md) (§2.4 Pha 3), [`docs/adr/ADR-014-vs4-language-security-migrate.md`](../../docs/adr/ADR-014-vs4-language-security-migrate.md) (§2.3 Pha 3).
> **Đích đến**: Hoàn tất 100% **toàn bộ 3 Major ADR VS4** (`ADR-012` + `ADR-013` + `ADR-014`, **9/9 nợ `chuyển VS3` đóng sạch**), sẵn sàng cho Sóng cắt **`v2.0.0-beta.1`** ngay sau kiểm toán A0!

---

## 0. Ràng buộc Cứng (KHÔNG NGOẠI LỆ)

1. **Cách ly nhánh tuyệt đối**: Làm việc và push **CHỈ** lên **`origin/track/v2.0`** (bắt đầu từ `402af71c`). **CẤM** chạm, merge, hay push `origin/main` (`1.4.x` ổn định, bất biến). **CẤM** đụng tag `v1.0.0`–`v1.4.1`, **CẤM** xoá `origin/plan/st309-qa@623f3ba5`.
2. **Bất biến kiến trúc**:
   - **0 `unsafe`** (`#![forbid(unsafe_code)]`, R2).
   - **0 phụ thuộc Cargo bên thứ ba mới** (tái dùng `sha2`/`ring`/`rustls`/`vis-http` đã có).
   - **Giữ cứng DAG 24 crate / 5 tầng** (`./bin/vis-dag-check` OK).
   - **Giữ cứng `size_of::<Value>() == 32`** (mọi biến thể `Value` mới phải bọc `Rc<...>` 8 byte!).
   - **Giữ trần R1 (≤ 1.000 dòng/tệp)** — tách module gọn (`sumdb.rs`, `stream.rs`, `dyn_val.rs`, `migrate.rs`).
   - **Giữ trần R8 = `40/40`** — **CẤM tạo tệp `.rs` cấp 1 mới** trong `tests/`; mọi test mới đặt vào unit test crate hoặc module con trong aggregator hiện có (`net_pkg_it/`, `lang_it/`, `cli_it/`, `vm_it/`).
   - **Giữ cứng `BLOCK_COUNT = 31`** — trong **`docs/MIGRATION-v1-to-v2.md`** (nằm dưới `docs/`!), **TUYỆT ĐỐI KHÔNG** dùng khối mã fenced `vis` hay `vish` (chỉ dùng `text`, `bash`, `toml`, `json`, hoặc bảng Markdown) để `./vis-dev rules` giữ nguyên `BLOCK_COUNT = 31` và `./vis-dev doc-examples` xanh 100%!
   - **Commit message tiếng Việt có dấu UTF-8 đầy đủ** (`VD-453`), 5 commit tuyến tính: `[ST-411e]`, `[ST-412a]`, `[ST-412b]`, `[ST-412c]`, `[ST-412d]`.

---

## 1. Commit 1 — `[ST-411e]`: Chốt Điểm Soundness Cuối của `CycleTracker` (`gc.rs`) → Khép Trọn 100% `#12` (`9/9` `chuyển VS3`)

Kiểm toán A0 trên `402af71c` phát hiện 1 khe hở P0 còn sót trong `crates/vis-core/src/value/gc.rs`:
- Ở Pha 1A (`dem_container`, `:147-151`), `Value::Fn(c)` đã được đếm vào `container_refs`, nhưng ở Pha 1B (`visit_edges`, `:216-228`) lại **quên kiểm `container_refs` & `visited_containers`** cho `Value::Fn(c)`.
- Test `soundness_closure_chia_se_khong_bi_xoa_nham` (`:612-642`) đang xanh giả vì quên `drop(env_cl);` trước `collect();` (tương tự `:666` quên `drop(c);`). Khi closure thoát khỏi hàm tạo nó (`drop(env_cl)`), `strong_count(env_cl) == 1` và `gc.rs:216` sẽ trừ `ext_rc[env_cl]` xuống `0` và xoá sạch `cl.env` đang sống!
- `Value::Enum(Rc<VisEnum>)` (`:189`, `:345`) cũng là `Rc` nhưng chưa kiểm `container_refs`.

**Yêu cầu sửa chính xác (chỉ ~30 dòng):**
1. Trong `crates/vis-core/src/value/gc.rs`:
   - Nhánh `Value::Fn(c)` ở `visit_edges` (`:216-228`): kiểm `container_refs[Rc::as_ptr(c)]` (`internal = seen_n == strong_n`, `first = visited_containers.insert(cp)`, `child_sub = may_subtract && internal && first`); chỉ trừ `ext_rc[dst]` khi `child_sub == true`!
   - Nhánh `Value::Enum(e)` ở `dem_container` (`:189`) và `visit_edges` (`:345`): đếm `Rc::as_ptr(e)` và kiểm `internal && first` giống `Value::Record`.
   - Trong `soundness_closure_chia_se_khong_bi_xoa_nham`: **bắt buộc gọi `drop(env_cl);` TRƯỚC `collect();`** rồi đọc qua `cl` xác nhận `c.env` vẫn giữ nguyên `Value::Int(42)`!
   - Trong `soundness_list_chan_chia_se_khong_bi_xoa_nham`: **bắt buộc gọi `drop(c);` TRƯỚC `collect();`** rồi đọc qua `list` xác nhận `buf` vẫn còn `Value::Int(123)`!
   - Thêm test thứ 3 `soundness_enum_chan_chia_se_khong_bi_xoa_nham`: `Value::some(Value::Chan(c))` sống bên ngoài + `drop(c);` trước `collect();` ⇒ `buf` còn nguyên!
2. Gắn `let _ = vis_core::value::gc::collect();` ở cuối các điểm vào công khai `crates/vis-vm/src/lib.rs` (tương tự `vis-interp/src/lib.rs`).
3. Kiểm `cargo test -p vis-core` xanh 100% rồi commit:
   `[ST-411e] vá soundness Value::Fn và Value::Enum trong CycleTracker, siết test drop cục bộ và gắn collect cuối vis-vm trên track/v2.0 (VD-481)`

---

## 2. Commit 2 — `[ST-412a]`: `ADR-013` Pha 3 — Chuỗi Tin cậy Mạng Ed25519 Bắt buộc & Checksum DB (`#118`)

### 2.1 Fail-closed Ed25519 & Chống Hạ cấp `https → http` (`crates/vis-pkg/src/pkg/`)
- Trong `crates/vis-pkg/src/pkg/vis_toml.rs`: hỗ trợ bảng tuỳ chọn `[trust]` với `keys = ["<64-hex>", ...]` (mảng chuỗi đã có parser sẵn!).
- Trong `crates/vis-pkg/src/pkg/lenh.rs` & `registry_http.rs`:
  - Gộp tập khoá công khai tin cậy từ 4 nguồn: `--registry-key <hex>` + `VIS_REGISTRY_KEY` + `VIS_PKG_KEYS` + `[trust].keys` trong `vis.toml`.
  - Hỗ trợ thêm cờ tường minh `--require-sig`, `--allow-unsigned-local`, `--offline`.
  - **Luật fail-closed cho nguồn `https://`**:
    1. Nếu URL registry bắt đầu bằng `https://` (hoặc truyền `--require-sig`) và KHÔNG có `--allow-unsigned-local`:
       - Phải có ít nhất 1 khoá công khai tin cậy; nếu rỗng ⇒ từ chối ngay bằng **`VS0708`** (hướng dẫn cấu hình `--registry-key` / `VIS_PKG_KEYS` / `[trust].keys`).
       - Mọi phiên bản được chọn **bắt buộc** có `signature_ed25519` khớp 1 khoá trong tập (`pkg_sig::xac_minh_nhieu`), kiểm **trước khi tải tarball**; thiếu/sai ⇒ từ chối bằng **`VS0708`**.
    2. **Chống hạ cấp giao thức**: nếu `base` bắt đầu bằng `https://`, mọi URL tải tarball tuyệt đối hoặc sau chuẩn hoá nếu bắt đầu bằng `http://` ⇒ từ chối ngay bằng **`VS0708`**!
  - Giữ tương thích 100% cho registry thư mục cục bộ & các test loopback `http://127.0.0.1` hiện có (khi không truyền `--require-sig` và không có khoá cấu hình).

### 2.2 Giao thức Checksum DB (`crates/vis-pkg/src/pkg/sumdb.rs`, 0 dep mới, 0 `unsafe`)
- Tạo `crates/vis-pkg/src/pkg/sumdb.rs`:
  - Đọc cấu hình từ `VIS_SUMDB_URL` (và cờ `--offline` hoặc `VIS_SUMDB=off` ⇒ chế độ ngoại tuyến `"offline"`).
  - Nếu `VIS_SUMDB_URL` không rỗng và không phải `"off"`/`"offline"` (và không bật `--offline`):
    - Gọi `GET <base>/lookup/<name>/<version>` qua `vis_http::http_get(net, &url, TIMEOUT_MS)`.
    - Parse JSON phản hồi: `{"name":"...","version":"...","tarball_sha256":"<64 hex>","sig":"<optional 128 hex>"}`.
    - Kiểm `name`/`version` khớp và `tarball_sha256` khớp **từng byte** với `tar_sha` của gói (nếu đặt `VIS_SUMDB_KEY` thì kiểm thêm chữ ký Ed25519 trên `"vispkg-sumdb1:<name>@<version>:<tarball_sha256>"`!).
    - Mọi sai lệch / HTTP lỗi / JSON hỏng ⇒ từ chối bằng **`VS0708`** **trước khi giải nén vào `.vis/pkg`**!
  - Lưu `checksum_db = Some(url_hoac_offline)` vào `Khoa` (`vis.lock` v3 đã có sẵn field `checksum_db` tại `khoa.rs:71`!) và bổ sung field tuỳ chọn `sig: Option<String>` vào `GoiKhoa` (ẩn khi `None` để không làm đổi byte lock cũ).

### 2.3 Kiểm thử bắt buộc (trong `crates/vis-cli/tests/net_pkg_it/pkg_v20_migrate.rs`, 0 binary R8 mới)
1. Nguồn `--require-sig` / `https://` không khoá hoặc thiếu/sai chữ ký ⇒ từ chối **`VS0708`**, không tạo `.vis/pkg`.
2. Ký Ed25519 thật (tái dùng `ring::signature::Ed25519KeyPair` như test `vs3_registry.rs` đã có!) với khoá nạp từ `VIS_PKG_KEYS` / `[trust].keys` + mock SumDB (`VIS_SUMDB_URL`) khớp `tarball_sha256` ⇒ cài thành công, `vis.lock` v3 ghi `checksum_db` & `sig`.
3. Mock SumDB trả `tarball_sha256` lệch ⇒ từ chối **`VS0708`**, không giải nén.
4. `--offline` / `VIS_SUMDB=off` ⇒ bỏ qua SumDB, `vis.lock` v3 ghi `"checksum_db":"offline"`.
5. Commit: `[ST-412a] triển khai ADR-013 Pha 3 trên track/v2.0: Ed25519 fail-closed cho HTTPS, chống hạ cấp và giao thức Checksum DB (#118) (VD-481)`

---

## 3. Commit 3 — `[ST-412b]`: `ADR-014` Pha 3A — `VIS_PLUGIN_ABI_V2 = 2` & `stream[T]` Lười (Giữ `Value` 32B)

### 3.1 `VIS_PLUGIN_ABI_V2 = 2` (`crates/vis-plugin-abi` + `crates/vis-plugin-host`)
- `crates/vis-plugin-abi/src/lib.rs`:
  - Giữ `pub const VIS_PLUGIN_ABI_V1: u32 = 1;`, thêm **`pub const VIS_PLUGIN_ABI_V2: u32 = 2;`**.
  - Thêm `#[derive(Debug, Clone, PartialEq, Eq)] pub struct PluginSpan { pub file: String, pub line: u32, pub col: u32, pub end_line: u32, pub end_col: u32 }`.
  - Thêm `pub span: Option<PluginSpan>` vào `pub struct Error` (khởi tạo `None` trong `Error::new`, thêm builder `pub fn with_span(mut self, span: PluginSpan) -> Self`).
  - Thêm biến thể **`PluginValue::Set(Vec<PluginValue>)`**!
- `crates/vis-plugin-host/src/convert.rs`:
  - Chuyển đổi 1–1 **`Value::Set(xs) ↔ PluginValue::Set(...)`** (không phẳng hoá về `List` nữa!).
  - Bảo toàn `PluginSpan` khi dựng `Value::ban_ghi_error` nếu `e.span.is_some()`.
- `crates/vis-plugin-host/src/wasi/{protocol,mod}.rs`:
  - Thêm `ABI_HANDSHAKE_V2 = "VIS_PLUGIN_ABI_V2="`, hỗ trợ codec văn bản cho `PluginValue::Set` (tag `set`) và `Error.span`.
  - `kiem_wasm_abi` & handshake chấp nhận **`VIS_PLUGIN_ABI_V2` (`2`)** làm chuẩn mới, đồng thời cung cấp lớp tương thích cho **`VIS_PLUGIN_ABI_V1` (`1`)** (và chế độ kiểm chặt `strict_v2` / từ chối ABI lạ với thông điệp nâng cấp rõ ràng nêu `VIS_PLUGIN_ABI_V2` để không làm vỡ bộ test WASI plugin hiện có!).
  - Thêm unit test round-trip `PluginValue::Set`, `Error::with_span`, kiểm `VIS_PLUGIN_ABI_V2 == 2`, kiểm `kiem_wasm_abi` nhận v2, tương thích v1 và từ chối v3/v99 bằng `VS0501`.

### 3.2 `stream[T]` Lười (`Type::Stream(Box<Type>)` + `Value::Stream(Rc<RefCell<VisStream>>)`, Giữ `Value` 32B)
- `crates/vis-hir/src/ty.rs`: thêm `Type::Stream(Box<Type>)` (`name()` → `"stream[T]"`).
- `crates/vis-core/src/value/stream.rs` (tạo tệp riêng giữ `mod.rs` gọn R1):
  - Định nghĩa `pub struct VisStream { pub src: StreamSrc, pub ops: Vec<StreamOp>, pub done: bool }`:
    - `StreamSrc`: `Range { cur: i64, end: i64, inclusive: bool }`, `List { items: Rc<Vec<Value>>, idx: usize }`, `Set { items: Rc<Vec<Value>>, idx: usize }`.
    - `StreamOp`: `Map(Value)`, `Filter(Value)`, `Take { left: usize }`, `Skip { left: usize }`.
  - Thêm `Value::Stream(Rc<RefCell<VisStream>>)` vào `Value` (`Show` → `"<stream>"`, `eq_value` → `false`, **giữ `assert!(size_of::<Value>() == 32)`**!).
  - **Quan trọng**: cập nhật `gc.rs` (`dem_container` & `visit_edges`) + `ToSend::to_send()` (`VS0508`) + `vis-plugin-host/convert.rs` (`VS0501`) cho `Value::Stream`!
- Hệ kiểu (`crates/vis-types/src/**`):
  - Lower/resolve kiểu `stream[T]` tương tự `set[T]` (phủ đủ `hop.rs` `hop_nhat`/`same`/`coerce_cond`, `tyck/mod.rs` `erase_gen`/`thay_gen`, `lower/generic.rs`, `trait_impl/{json,sinh}.rs`, `codegen/than.rs` `so_loi`/`elem_of_iter_ty`!).
  - Hàm dựng sẵn `stream(x)`: nhận `list[T]` → `stream[T]`, `set[T]` → `stream[T]`, `Range` (`a..b`/`a..=b`) → `stream[int]`.
  - Phương thức `.stream()` trên `list[T]` và `set[T]` → `stream[T]`.
  - Phương thức trên `stream[T]`:
    - `.map(f: fn(T) -> U) -> stream[U]`
    - `.filter(p: fn(T) -> bool) -> stream[T]`
    - `.take(n: int) -> stream[T]`
    - `.skip(n: int) -> stream[T]`
    - `.collect() -> list[T]`
    - `.count() -> int`
    - `.first() -> T?`
  - Hỗ trợ `for x in st:` trên cả interp & VM!
- Runtime dùng chung interp ≡ VM (`crates/vis-runtime/src/builtin/`):
  - Khởi tạo & biến đổi (`.map`/`.filter`/`.take`/`.skip`) hoàn toàn **lười O(1)** (chỉ gắn `StreamOp` vào `VisStream` mới hoặc sao chép nhẹ, KHÔNG chạy vòng lặp!).
  - Tiêu thụ (`.collect()` / `.count()` / `.first()` / `for x in st:`) kéo từng phần tử `next_item(host, &stream)` gọi closure qua `Host::goi_ham` / callback host dùng chung interp + VM, dừng ngay khi đủ `.take(n)` hoặc `first()`!
  - **Không tăng `VBC1 format::VERSION`** (giữ `VERSION = 2` tránh đụng `INSTRUMENTED_VERSION = 3`; re-pin `cache::PHIEN_BAN` thêm hậu tố `+v200-alpha1-s103` nếu cần).
- **Kiểm thử bắt buộc** (trong `crates/vis-cli/tests/lang_it/set_v20.rs` hoặc module con mới `crates/vis-cli/tests/lang_it/stream_dyn_v20.rs` khai `#[path]` trong `lang_it.rs` — **0 binary R8 mới!**):
  1. `stream(0..1000000000).map((x) => x * 2).filter((x) => x % 4 == 0).skip(1).take(4).collect()` chạy tức thì (< 100ms, 0 OOM) trả `[4, 8, 12, 16]` trên **cả interp & VM**!
  2. `[1, 2, 3, 4].stream().filter((x) => x > 1).count()`, `.first()`, `set{3, 1, 2}.stream().collect()`, và `for x in stream(1..=3): print(x)` parity interp ≡ VM!
  3. Pipeline `[1, 2, 3, 4] |> stream() |> ...` parity interp ≡ VM!
- Commit: `[ST-412b] triển khai ADR-014 Pha 3A trên track/v2.0: VIS_PLUGIN_ABI_V2 và kiểu stream[T] kéo lười giữ Value 32B (VD-481)`

---

## 4. Commit 4 — `[ST-412c]`: `ADR-014` Pha 3B — `dyn Trait` Đa hình Động An toàn 0 `unsafe` (Giữ `Value` 32B)

### 4.1 Cú pháp & Hệ kiểu (`vis-syntax`, `vis-hir`, `vis-types`)
- **Cú pháp soft-keyword `dyn`** (`crates/vis-syntax/src/parse/`):
  - Chỉ trong `parse_type` (vị trí kiểu): nếu gặp `Ident("dyn")` đứng trước một tên kiểu `<TraitName>`, parse thành kiểu `dyn <TraitName>` (KHÔNG biến `dyn` thành từ khoá cứng để không phá biến/hàm tên `dyn` nếu có!).
- `crates/vis-hir/src/ty.rs`: thêm `Type::DynTrait(String)` (`name()` → `"dyn <Trait>"`).
- `crates/vis-types`:
  - Lower kiểu `dyn <Trait>` → `Type::DynTrait(name)`.
  - Trong `tyck`:
    - Kiểm tra `<Trait>` phải là trait đã khai báo (`Show`, `Error`, hoặc `trait ...:` của người dùng); nếu không tồn tại ⇒ lỗi `VS0301`/`VS0401`.
    - **Ép kiểu/tương thích `T → dyn Tr`**: khi truyền đối số, gán biến `let x: dyn Tr = v`, phần tử `list[dyn Tr]`, hoặc trả về `-> dyn Tr`:
      - Nếu `Tr == "Show"`: mọi kiểu dữ liệu chuẩn có `show()` hoặc `impl Show for T` đều hợp lệ!
      - Nếu `Tr` là trait người dùng: kiểm tra `T` đã có `impl Tr for T` (trong bảng `impls` của `tyck`) ⇒ nếu chưa cài đặt ⇒ báo lỗi tĩnh **`VS0412`** rõ ràng (`kiểu T không cài đặt trait Tr`)!
    - **Gọi phương thức `x.m(args...)` trên `Type::DynTrait(tr)`**: tra `TraitSig` của `tr` lấy chữ ký `m`, kiểm tra số lượng & kiểu đối số, trả về đúng kiểu trả về của `m`!
    - Cập nhật `hop.rs` (`hop_nhat`, `same`), `tyck/mod.rs` (`erase_gen`, `thay_gen`), `lower/generic.rs`, `codegen/than.rs` (`so_loi`, `elem_of_iter_ty`).

### 4.2 Runtime Đa hình (0 `unsafe`, Giữ `Value` 32B, Parity Interp ≡ VM)
- `crates/vis-core/src/value/mod.rs` (hoặc tách `dyn_val.rs`):
  - Định nghĩa `pub struct VisDyn { pub trait_name: Name, pub inner: Value }` (hoặc dùng chính giá trị thật kèm tên kiểu của `Record`/`Enum` + `Value::Dyn(Rc<VisDyn>)` chỉ 8 byte ⇒ giữ cứng **`size_of::<Value>() == 32`**!).
  - Cập nhật `gc.rs`, `ToSend` (`VS0508`), `convert.rs` (`VS0501`), `show_eq.rs` (`Value::Dyn(d) => show(&d.inner)`).
- **Dispatch phương thức trên interp & VM**:
  - Khi gọi phương thức `m` trên một `Value::Record`/`Value::Enum`/`Value::Dyn` (kể cả khi `x` nằm trong `list[dyn Trait]` mà không biết kiểu tĩnh ở compile-time!):
    - Với `Show::show`: nếu có `impl Show` cho bản ghi/enum đó thì gọi method `show`, ngược lại dùng `Value::show(&inner)`!
    - Với trait người dùng (ví dụ `trait Area: fn area(self) -> int` cài trên `Rect` và `Square`):
      - Ở **interp**: tra `self.methods` theo `(ten_kieu_thuc_cua_value, method_name)` (interp đã có sẵn tên kiểu trong `Value::Record(r).name` và `Value::Enum(e).enum_name`!) rồi gọi thân hàm tương ứng!
      - Ở **VM**: bảng module bytecode đã biên dịch các hàm method `TypeName::method` (hoặc tên mang kiểu `Rect.area` / `Square.area` trong `Module.funcs`) — kiểm tra cách `vis-bytecode` đặt tên method `impl` hiện tại để `CallMethod` trên `Value::Record`/`Value::Enum`/`Value::Dyn` tra đúng `func_idx` theo `(type_name, method_name)` tại runtime khi receiver có kiểu tĩnh `Type::DynTrait`!
- **Kiểm thử bắt buộc** (trong `crates/vis-cli/tests/lang_it/stream_dyn_v20.rs` — **0 binary R8 mới!**):
  1. `let xs: list[dyn Show] = [1, "hi", true]` + `for x in xs: print(x.show())` ⇒ `1\nhi\ntrue\n` trên **cả interp & VM**!
  2. Trait người dùng `trait Area: fn area(self) -> int` với `type Rect` + `type Square` (`impl Area for Rect`, `impl Area for Square`), hàm `fn tong(ds: list[dyn Area]) -> int`, chạy trên **cả interp & VM** ra cùng kết quả!
  3. Truyền kiểu KHÔNG cài `Area` (ví dụ `int` hoặc `type Other`) vào `dyn Area` ⇒ lỗi tĩnh **`VS0412`** (exit 2)!
- Commit: `[ST-412c] triển khai ADR-014 Pha 3B trên track/v2.0: đa hình động dyn Trait (vtable 0 unsafe, giữ Value 32B) nhất quán interp và VM (VD-481)`

---

## 5. Commit 5 — `[ST-412d]`: `ADR-014` Pha 3C — Lệnh `vis migrate`, Tài liệu `docs/MIGRATION-v1-to-v2.md` & Trọn 7/7 Cổng Sóng 103

### 5.1 Lệnh `vis migrate [--dry-run] [--write] [--json] <path>` (`crates/vis-cli/src/cli/migrate.rs`)
- Tạo `crates/vis-cli/src/cli/migrate.rs`, nối vào `crates/vis-cli/src/cli/mod.rs` và `crates/vis-cli/src/main.rs` (`Some("migrate") => ...`, cập nhật `usage()`).
- Dùng token stream có `Span` từ `vis_syntax::lex` (mở rộng `v2_compat.rs`, **không dùng regex thô** để không sửa nhầm trong comment/chuỗi):
  1. Nhận `<path>` là một tệp `.vis`/`.vish` HOẶC một thư mục (duyệt đệ quy các tệp `.vis`/`.vish`, bỏ qua `.git`/`target`/`.vis`).
  2. Với mỗi tệp nguồn:
     - **`V2-ERRSPAN`**: phát hiện `.span` (khi phía sau KHÔNG phải `?.to_str`, `.to_str`, `.file`, `.line`, `.col`, `.end_line`, `.end_col`, `?`, `:`, `=`) ⇒ đề xuất / tự sửa thành `.span?.to_str()` (idempotent khi chạy lại!).
     - **`V2-CAPS`**: khi tệp dùng `std.fs`/`std.net`/`std.http`/`std.sqlite`/`extern cmd` mà thiếu `cap[...]` ⇒ đề xuất khai báo quyền tương ứng (`cap[Dir]`/`cap[Net]`/`cap[Proc]`); ở `--write` chèn 1 dòng chú thích `# TODO(vis-migrate): thêm cap[...] cho main (v2.0 bật --strict-caps mặc định)` ngay trên dòng `fn main` nếu chưa có chú thích này (idempotent!).
     - **`V2-SET` & `V2-CHAN0`**: báo chính xác `file:line:col` kèm hướng dẫn `.to_list()` / rendezvous `chan(0)`.
  3. **Tích hợp `vis.lock` v2 → `vis.toml` + `vis.lock` v3**: nếu thư mục chứa `vis.lock` có `"lock":2`, `--dry-run` báo mục `V2-LOCK` cần di trú; `--write` tự động gọi `vis_pkg::pkg::lenh::chay(&["migrate"], ...)` (hoặc helper tương đương) tạo `vis.toml` + nâng `vis.lock` v3!
  4. Chế độ mặc định là `--dry-run` (không sửa tệp trên đĩa); `--json` xuất báo cáo JSON có cấu trúc; `--write` áp dụng sửa đổi và chạy lại lần 2 trả `0` thay đổi (idempotent).

### 5.2 Tài liệu `docs/MIGRATION-v1-to-v2.md`
- Tạo [`docs/MIGRATION-v1-to-v2.md`](../../docs/MIGRATION-v1-to-v2.md) đầy đủ, rõ ràng, dễ làm theo cho người dùng nâng cấp từ `v1.4.x` → `v2.0.0`:
  - Danh mục toàn bộ thay đổi phá vỡ có chủ đích + tính năng mới của `v2.0.0`.
  - Hướng dẫn từng bước: `vis check --v2-compat` → `vis migrate --dry-run` → `vis migrate --write` → `vis pkg lock` → `vis test`.
  - **CẢNH BÁO CỨNG**: KHÔNG dùng khối mã fenced `vis` hoặc `vish` trong `docs/MIGRATION-v1-to-v2.md` (chỉ dùng `text`, `bash`, `toml`, `json`) để giữ nguyên **`BLOCK_COUNT = 31`**!

### 5.3 Kiểm thử bắt buộc (trong `crates/vis-cli/tests/cli_it/`, 0 binary R8 mới)
- Thêm module con `crates/vis-cli/tests/cli_it/migrate_v20.rs` (khai `#[path]` trong `cli_it.rs`):
  1. `vis migrate --dry-run` (cả text & `--json`) không sửa tệp, phát hiện đủ `V2-ERRSPAN`, `V2-CAPS`, `V2-SET`, `V2-CHAN0`, `V2-LOCK`.
  2. `vis migrate --write` biến đổi `.span` → `.span?.to_str()` (bỏ qua `.span` nằm trong chuỗi/comment!), chèn `# TODO(vis-migrate)` đúng 1 lần, di trú `vis.lock` v2 → `vis.toml` + `vis.lock` v3.
  3. Idempotency: chạy `vis migrate --write` lần 2 trên cùng thư mục ⇒ nội dung giữ nguyên từng byte!
- Commit: `[ST-412d] triển khai ADR-014 Pha 3C trên track/v2.0: lệnh vis migrate và tài liệu docs/MIGRATION-v1-to-v2.md (VD-481)`

---

## 6. Cổng Bắt buộc Cuối Sóng 103 (Đủ 7/7 Cổng trước khi Dừng Cứng)

Sau khi đẩy đủ 5 commit (`ST-411e`, `ST-412a..d`) **CHỈ lên `origin/track/v2.0`** (CẤM chạm `origin/main`):

| # | Cổng | Tiêu chí PASS |
|---|---|---|
| 1 | `./vis-dev gate --fast` (`ps`) | Exit 0 (gồm `doc-examples: OK` 31 khối + 12 fixture QD, L0 test 100%) |
| 2 | `cargo clippy --workspace --all-targets -- -D warnings` (`ps`) | Exit 0, 0 warning |
| 3 | `./bin/vis-dag-check` + `./vis-dev rules` | `24 crate / 5 tầng, 0 cạnh cấm`; `rules: OK` (`0 unsafe`, `R8 = 40/40`, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, 0 dep Cargo mới) |
| 4 | `./bin/vis-targets --wasm` (`ps`) | Cross-check `FAIL=0`; WASI `sem 390/390`, `suite 28/28`, `conformance 400×2` `0 hỏng` |
| 5 | `VIS_DIFF_N=100000 ./bin/vis-diff` (`ps`) | `lech=0` |
| 6 | `cargo test --release -p vis-conformance --test worker_leak_it` (`ps`) | PASS (50k task, 0 rò thread/FD/RSS) |
| 7 | `psvn` Windows (`track/v2.0`) | Sync `origin/track/v2.0` → `./vis-dev gate --fast` EXIT 0 → dọn `target` + restore `main` sạch (`DIRTY=0`, `C:` ≥ 20G) |

**DỪNG CỨNG tại đây** (KHÔNG tự cắt tag `v2.0.0-beta.1` và KHÔNG chạm `main`) và báo cáo đủ **5 SHA + bảng kết quả 7/7 cổng** cho A0 kiểm toán & mở Sóng phát hành **`v2.0.0-beta.1`**!
