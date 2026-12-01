<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết — Vá Kiểm toán Sóng 84 (`ST-395d`) & Sóng 85 (`ST-396a..c`) trên `track/v1.2` (`VD-458`, 2026-12-01)

> **Bối cảnh**: A0 đã kiểm toán từng dòng 3 commit Sóng 84 trên `origin/track/v1.2` (`34eff0e9`, `0fa6fd32`, `503725cf`) và phát hiện **5 lỗi logic/test thật** cần vá gọn ở **`ST-395d`** trước khi chấm Sóng 84 `DONE`. Đồng thời A0 đã ký `ACCEPTED` [`ADR-006`](../../docs/adr/ADR-006-cache-pkg-integrity-v12.md) và mở **Sóng 85 (`ST-396a`, `ST-396b`, `ST-396c`)** — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **100% additive `1.x`**.
> **BẤT BIẾN NHÁNH**: **`origin/main` giữ ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba`** (`H_code 1.1.0 = f42c6c08`). Mọi việc làm và đẩy **CHỈ thực hiện trên `origin/track/v1.2`**.

---

## 0. Luật Cứng Bắt buộc

1. **NHÁNH DUY NHẤT: `track/v1.2`**:
   ```bash
   git fetch origin
   git checkout -B track/v1.2 origin/track/v1.2
   ```
   **CẤM TUYỆT ĐỐI** commit/push lên `main` hoặc merge `track/v1.2` vào `main`. Mọi lần đẩy chỉ dùng `git push -u origin track/v1.2`.
2. **4 task = 4 commit RIÊNG BIỆT** (`[ST-395d]`, `[ST-396a]`, `[ST-396b]`, `[ST-396c]`), thông điệp commit **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3).
3. **Luật R8 = 39/40 — CẤM TẠO TỆP `.rs` CẤP 1 MỚI TRONG `tests/`**:
   - Test `ST-396a`: unit tests trong `crates/vis-loader/src/cache.rs` + tệp con `crates/vis-cli/tests/cli_it/cache_integrity_v12.rs` (`#[path]` trong `cli_it.rs`).
   - Test `ST-396b` & `ST-396c`: tệp con `crates/vis-cli/tests/net_pkg_it/pkg_v12.rs` (`#[path]` trong `net_pkg_it.rs`).
4. **0 `unsafe`**, **0 sửa `Cargo.toml`/`Cargo.lock`**, **KHÔNG sửa** `agent/QUEUE.md`/`agent/SO-NO.md`/`CHANGELOG.md`.

---

## 1. Task 0 — `ST-395d`: Vá 5 Lỗi Kiểm toán A0 của Sóng 84 (`VD-458`)

### Lỗi 1 (Nghiêm trọng — `ST-395b` in nhầm `[audit-caps] thiếu cap[Proc]` ở MỌI script):
- **Nguyên nhân**: `crates/vis-cli/src/cli/run_cmd.rs:395` gọi `quyen.cho_phep_proc()` lúc khởi tạo `ngoai::Runner` **trước khi script chạy**, nên ngay cả script thuần `fn main(): print("ok")` chạy với `--audit-caps` cũng in cảnh báo giả `[audit-caps] thiếu cap[Proc]`.
- **Cách vá chính xác**:
  1. `crates/vis-host-native/src/quyen/mod.rs:525-531`: bỏ khối `eprintln!` ra khỏi `cho_phep_proc(&self)` (trả lại hàm thuần `!self.siet || self.moc.iter().any(|c| c.kind == "Proc")`), và thêm hàm thuần mới:
     ```rust
     /// **ST-395d (VD-458)**: `true` khi cần ghi nhận thiếu `cap[Proc]` tại thời điểm thực sự gọi lệnh ngoài.
     pub fn audit_proc(&self) -> bool {
         !self.siet && self.audit && !self.moc.iter().any(|c| c.kind == "Proc")
     }
     ```
  2. `crates/vis-host-native/src/ngoai.rs`:
     - Thêm trường `pub audit_proc: bool` vào `struct Runner` (mặc định `false` trong `Default::default()`).
     - Trong `Runner::chay_raw` (ngay sau khối `if !self.cho_phep_proc { return Err(...); }`):
       ```rust
       if self.audit_proc {
           eprintln!("[audit-caps] thiếu cap[Proc] cho `{ten}`");
       }
       ```
  3. `crates/vis-cli/src/cli/run_cmd.rs:395`: truyền thêm `audit_proc: quyen.audit_proc(),` khi khởi tạo `ngoai::Runner`.

### Lỗi 2 (`ST-395b` ghi trùng 2 lần trên Unix cho FS + thiếu `mkdir_all` + thiếu `DbGuard` + thiếu dòng mô tả `usage_run`):
- **Nguyên nhân**: trên Unix, `FsGuard` gọi `self.goc_an_toan()` (`quyen_mo::goc_va_tuong_doi` → in lần 1 rồi trả `Ok(None)`) và rơi tiếp xuống `self.quyen.kiem_fs_canon()` (in lần 2!). Ngoài ra `kiem_fs_de_quy` (`fs.mkdir_all`) và `DbGuard::db_open` (`std.sqlite` file-backed) chưa ghi audit.
- **Cách vá chính xác**:
  1. `crates/vis-host-native/src/quyen/mo.rs:65-70`: **XOÁ** khối `if q.audit { ... }` trong `goc_va_tuong_doi` (giữ `if !q.bat { return Ok(None); }` như cũ để mọi nhánh rơi về `kiem_fs_canon`/`kiem_fs_de_quy` và ghi đúng **1 lần duy nhất** trên cả 3 OS).
  2. `crates/vis-host-native/src/quyen/mod.rs` (`kiem_fs_de_quy`, ngay dưới `kiem_fs_canon`):
     ```rust
     if !self.bat {
         if self.audit {
             let ghi = if can_write { " (write)" } else { "" };
             eprintln!("[audit-caps] thiếu cap[Dir]{ghi} cho `{p}`");
         }
         return Ok(());
     }
     ```
  3. `crates/vis-host-native/src/db/sqlite/guard.rs:20` (`DbGuard::db_open`): ngay sau `if path != ":memory:" && self.quyen.bat { ... }`, thêm:
     ```rust
     if path != ":memory:" && !self.quyen.bat && self.quyen.audit {
         eprintln!("[audit-caps] thiếu cap[Dir] (sqlite) cho `{path}`");
     }
     ```
  4. `crates/vis-cli/src/cli/run.rs:15` (`usage_run`): thêm dòng giải thích ngắn `\n  --audit-caps: ghi nhận ra stderr các truy cập thiếu cap[Dir]/cap[Net]/cap[Proc] mà không chặn thực thi (mâu thuẫn --strict-caps)` ngay sau dòng `--no-strict-caps: ...`.

### Lỗi 3 (`ST-395a` test âm giả trong `crates/vis-cli/tests/cli_it/strict_caps_v12.rs:85-101`):
- **Nguyên nhân**: `std.fs.read_text("/etc/hostname")` không phải cú pháp ViScript hợp lệ (đúng là `use std.fs` + `fs.read(...)`) và `/etc/hostname` không có trên Windows, nên `dirty.vis` đỏ ngay cả khi KHÔNG truyền `--strict-caps`!
- **Cách vá chính xác**: trong `vis_test_strict_caps_conformance_mau`:
  - Tạo tệp thật `let data = d.join("in.txt"); std::fs::write(&data, "ok").expect("ghi");`
  - Viết `dirty.vis` dùng đường dẫn tệp đó (escape `\` thành `/` để chạy xanh cả Windows lẫn Linux!):
    ```vis
    use std.fs

    test fn bad():
        match fs.read("<path>"):
            Ok(s):
                assert s == "ok"
            Err(_):
                assert false
    ```
  - Khẳng định **2 chiều**:
    1. Chạy `vis test dirty.vis` (KHÔNG `--strict-caps`) ⇒ **`exit == 0`** (chứng minh script hợp lệ và đọc được tệp!).
    2. Chạy `vis test --strict-caps dirty.vis` ⇒ **`exit != 0`** VÀ `stdout` hoặc `stderr` chứa `"quyền"` hoặc `"cap[Dir]"` hoặc `"VS0604"` (chứng minh bị chặn thật bởi `--strict-caps`!).

### Lỗi 4 (`ST-395b` test `audit_caps.rs` chưa kiểm stderr của VM, chưa kiểm đếm số dòng = 1, chưa có ca script thuần):
- Trong `crates/vis-host-native/tests/security_it/audit_caps.rs`:
  1. Sửa `ca()` trả về `(r1, r2)` (hoặc khẳng định trực tiếp trong `audit_caps_fs_doc_ghi_log_nhung_khong_chan` và `audit_caps_fs_vm_parity` rằng **CẢ `r1.2` (interp) LẪN `r2.2` (VM)** chứa **đúng 1 dòng** `[audit-caps] thiếu cap[Dir]` — `matches("[audit-caps] thiếu cap[Dir]").count() == 1`, VÀ không chứa `[audit-caps] thiếu cap[Proc]`!).
  2. Thêm ca mới **`audit_caps_script_thuan_khong_in_gi`**: `fn main():\n    print("ok")\n` chạy cả interp và `--vm --no-cache` với `--audit-caps` ⇒ exit `0`, stdout `"ok\n"`, **CẢ `r1.2` lẫn `r2.2` KHÔNG chứa `[audit-caps]`**!
  3. Trong `audit_caps_proc_log_nhung_khong_chan`: kiểm stderr chứa `[audit-caps] thiếu cap[Proc]` ở cả interp và `--vm`.

### Lỗi 5 (`ST-395c` `vis-host-linux/src/sandbox.rs::chon_abi` báo sai `ABI::V4` trên kernel V3):
- **Nguyên nhân**: trong `landlock 0.4.7`, `AccessFs::from_all(ABI::V4) == AccessFs::from_all(ABI::V3)` (`ABI::V4` chỉ thêm `AccessNet`, không thêm cờ `AccessFs` nào). Duyệt `[ABI::V5, ABI::V4, ABI::V3]` chỉ bằng `AccessFs::from_all` sẽ báo nhầm `ABI::V4` trên kernel V3.
- **Cách vá chính xác**: trong `vis-host-linux/src/sandbox.rs::chon_abi()`:
  - Đổi mảng ứng viên thành **`[ABI::V5, ABI::V3]`** (hai mức FS phân biệt thật sự ≥ V3: V5 có `IoctlDev`, V3 có `Truncate` — ghi chú thích rõ rằng `ABI::V4` chỉ bổ sung `AccessNet`, không đổi tập `AccessFs`).
  - Trong `vis-host-linux/tests/landlock.rs::dam_phan_abi_tra_v3_den_v5`: kiểm `v == 3 || v == 5`.

**Commit 1**: `[ST-395d] vá 5 lỗi kiểm toán Sóng 84 (audit_proc chỉ in khi exec, chống ghi trùng FS Unix, test strict-caps/VM thật, Landlock ABI V5/V3)`

---

## 2. Task 1 (Sóng 85) — `ST-396a`: `ADR-006` `#114` (Đối chiếu `source_hash` VBC1 khi nạp cache)

### Tệp sửa
1. `crates/vis-loader/src/cache.rs`
2. `crates/vis-cli/src/cli/run_cmd.rs` (dòng 439)
3. `crates/vis-cli/tests/cli_it.rs` + tệp con mới `crates/vis-cli/tests/cli_it/cache_integrity_v12.rs`

### Thiết kế chi tiết
- **`crates/vis-loader/src/cache.rs`**:
  - Giữ nguyên `nap_co_phi(k)` (không phá caller cũ).
  - Thêm hàm công khai ngay sau `nap_co_phi`:
    ```rust
    /// **ST-396a (ADR-006 #114)** — nạp artifact từ cache và đối chiếu `m.source_hash` với băm
    /// nguồn mong đợi (`vis_bytecode::format::source_hash(text)`). Lệch ⇒ trả `None` để biên dịch
    /// lại từ nguồn thật, ngăn tái dùng tệp `.vbc` bị tráo/lệch nguồn.
    pub fn nap_co_phi_kiem(
        k: &[u8; 32],
        nguon_hash: &[u8; 32],
    ) -> Option<(vis_bytecode::Module, vis_bytecode::fee::FeeTable)> {
        let (m, fee) = nap_co_phi(k)?;
        if m.source_hash != *nguon_hash {
            return None;
        }
        Some((m, fee))
    }
    ```
  - Thêm ≥ 2 unit tests trong `cache.rs::tests`:
    1. `nap_co_phi_kiem_khop_va_lech_source_hash`: lưu 1 module hợp lệ vào cache tạm (dùng `VIS_CACHE_DIR` hoặc test qua đường dẫn/khoá duy nhất; nhớ không phá môi trường test song song — kiểm tra cách `cache.rs::tests` đang test `thu_muc()` để tránh race env var, hoặc test trực tiếp hàm helper `kiem_source_hash(m, expected)` + tệp tạm riêng!).
       - *(Gợi ý sạch không race env var: tách helper `pub(crate) fn nap_tu_bytes_kiem(bytes: &[u8], nguon_hash: &[u8; 32]) -> Option<(Module, FeeTable)>` rồi `nap_co_phi_kiem` gọi nó! Unit test kiểm `nap_tu_bytes_kiem` khớp ⇒ `Some`, đổi 1 byte `nguon_hash` ⇒ `None`, và CLI E2E test kiểm với tiến trình con đặt `VIS_CACHE_DIR` riêng!)*
- **`crates/vis-cli/src/cli/run_cmd.rs:438-442`**:
  ```rust
  let nguon_hash = vis_bytecode::format::source_hash(&text);
  let tu_cache = if dung_cache {
      cache::nap_co_phi_kiem(&khoa, &nguon_hash)
  } else {
      None
  };
  ```
- **CLI E2E test (`crates/vis-cli/tests/cli_it/cache_integrity_v12.rs`, khai `#[path]` trong `cli_it.rs`) — ≥ 2 ca**:
  1. `cache_trao_vbc_khac_nguon_tu_bien_dich_lai`: đặt `VIS_CACHE_DIR` tới thư mục tạm riêng `cache_dir`; chạy `vis run --vm a.vis` (in `"A"`) và `vis run --vm b.vis` (in `"B"`) ⇒ có 2 tệp `.vbc` trong `cache_dir`; ghi đè nội dung tệp `.vbc` của `b.vis` vào tệp `.vbc` của `a.vis` (bây giờ tệp cache của `a.vis` là bytecode hợp lệ nhưng `source_hash` của `b.vis`!); chạy lại `vis run --vm a.vis` ⇒ exit `0`, stdout **PHẢI LÀ `"A\n"`** (KHÔNG phải `"B\n"`!).
  2. `cache_nguon_hop_le_van_hit_sạch`: chạy `vis run --vm a.vis` 2 lần liên tiếp cùng `VIS_CACHE_DIR` ⇒ cả 2 lần exit `0`, stdout `"A\n"`, đúng 1 tệp `.vbc` hợp lệ trong `cache_dir`.

**Commit 2**: `[ST-396a] đối chiếu source_hash VBC1 khi nạp cache để chặn tráo artifact (ADR-006 #114)`

---

## 3. Task 2 (Sóng 85) — `ST-396b`: `ADR-006` `#118` pha 1a (Hỗ trợ `"yanked": bool` trong manifest & resolver)

### Tệp sửa
1. `crates/vis-pkg/src/pkg/manifest.rs`
2. `crates/vis-pkg/src/pkg/resolver.rs`
3. `crates/vis-cli/tests/net_pkg_it.rs` + tệp con mới `crates/vis-cli/tests/net_pkg_it/pkg_v12.rs`

### Thiết kế chi tiết
- **`crates/vis-pkg/src/pkg/manifest.rs`**:
  - Thêm `pub(crate) yanked: bool,` vào `struct Manifest`.
  - Trong `manifest_tu_gia_tri`:
    ```rust
    let yanked = match lay(kv, "yanked") {
        None => false,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(format!("{nguon}: `yanked` phải là boolean")),
    };
    ```
    trả về trong `Ok(Manifest { name, version, entry, deps, files, yanked })`.
- **`crates/vis-pkg/src/pkg/resolver.rs`**:
  - Thêm `yanked: bool,` vào `struct Muc`.
  - Trong `nap()`: lưu `yanked: m.yanked` vào `Muc`.
  - Trong `tim()` (chỗ duyệt ứng viên phiên bản — đọc kỹ dòng 230–320 của `resolver.rs` trước khi sửa!):
    - Với mỗi ứng viên `muc`: nếu `muc.yanked && self.uu_tien.get(&ten) != Some(&muc.version)` ⇒ **bỏ qua** (`continue`)!
    - Trong `LoiXungDot::co` khi báo lỗi xung đột: chỉ liệt kê các phiên bản không bị yank (hoặc giữ nguyên danh sách non-yanked; nếu toàn bộ phiên bản đều bị yank thì ghi thêm lý do vào `self.loi_manh` hoặc để `co` rỗng rõ ràng).
  - Thêm ≥ 2 unit tests trong `resolver.rs` (kiểm bản cao nhất bị `yanked: true` ⇒ chọn bản thấp hơn chưa yank; khi bản bị yank nằm trong `voi_uu_tien` ⇒ vẫn giữ được).
- **CLI E2E tests trong `crates/vis-cli/tests/net_pkg_it/pkg_v12.rs` (khai `#[path = "net_pkg_it/pkg_v12.rs"] mod pkg_v12;` trong `net_pkg_it.rs`) — ≥ 3 ca**:
  1. `yanked_bi_bo_qua_khi_pkg_add`: registry có `lib@1.0.0` (chưa yank) và `lib@1.1.0` (`"yanked": true`); `vis pkg add lib --registry ...` ⇒ chọn `1.0.0` (exit 0).
  2. `yanked_khong_pha_pkg_install_tu_lock_cu`: cài `lib@1.1.0` khi chưa yank → sửa manifest trong registry thành `"yanked": true` → xoá `.vis/pkg` → chạy `vis pkg install` ⇒ vẫn exit `0` và phục hồi đúng `1.1.0`.
  3. `yanked_sai_kieu_bi_tu_choi`: manifest có `"yanked": "yes"` ⇒ `vis pkg add` báo lỗi `yanked` phải là boolean (exit 2).

**Commit 3**: `[ST-396b] hỗ trợ trường tuỳ chọn yanked trong manifest và resolver bỏ qua bản bị yank (ADR-006 #118)`

---

## 4. Task 3 (Sóng 85) — `ST-396c`: `ADR-006` `#118` pha 1b (Lệnh ngoại tuyến `vis pkg tree [--json]` & `vis pkg verify`)

### Tệp sửa
1. `crates/vis-pkg/src/pkg/lenh.rs`
2. `crates/vis-cli/src/main.rs` (dòng 24: cập nhật `vis pkg add|install|list|tree|verify` trong `usage()`)
3. `crates/vis-cli/tests/net_pkg_it/pkg_v12.rs` (thêm các ca test cho `tree` và `verify`)

### Thiết kế chi tiết
- **`crates/vis-pkg/src/pkg/lenh.rs`**:
  - Cập nhật `dung()` (dòng 30): thêm `| vis pkg tree [--json] | vis pkg verify`.
  - Trong `chay()` (dòng 37): thêm `"tree" => lenh_tree(&args[1..]),` và `"verify" => lenh_verify(&args[1..]),`.
  - **`lenh_tree(args: &[String]) -> Result<(), String>`**:
    - Nhận duy nhất cờ tuỳ chọn `--json`; mọi đối số/cờ lạ ⇒ trả `Err(format!("`tree` chỉ nhận `--json` — {}", dung()))`.
    - Đọc `khoa = doc_lock(&cwd.join("vis.lock"), true)?`.
    - Dựng `map: BTreeMap<&str, &GoiKhoa>`.
    - Nếu `--json`: in 1 dòng JSON tất định:
      - `roots`: mảng tên gốc sắp theo `BTreeMap` (`khoa.roots.keys()`; nếu rỗng thì dùng tất cả `khoa.goi.iter().map(|g| &g.name)`).
      - `packages`: mảng theo thứ tự `khoa.goi` (đã sắp theo tên): `{"name":"...","version":"...","deps":[["dep","req"],...]}` (mỗi `deps` sắp theo tên, thoát chuỗi bằng `crate::json_esc::esc`).
    - Nếu văn bản thường: duyệt từng gốc `r` trong danh sách gốc; nếu `map.get(r)` tồn tại thì in `<name> <version>` rồi đệ quy in các `deps` (`├── ` / `└── `, tiền tố con `│   ` / `    `), truyền `da_tham: &mut BTreeSet<String>` theo nhánh tổ tiên để chống vòng (nếu đã trong `da_tham` ⇒ in `<dep> <ver> (*)` và dừng nhánh).
  - **`lenh_verify(args: &[String]) -> Result<(), String>`**:
    - Không nhận đối số (`!args.is_empty()` ⇒ `Err`).
    - Đọc `khoa = doc_lock(&cwd.join("vis.lock"), true)?` và chạy `lock_con_thoa(&khoa)?`.
    - Đếm `so_tep = 0usize`. Với mỗi `g` trong `&khoa.goi`:
      - Tạo `cap: Vec<(String, String)> = Vec::new()`.
      - Với mỗi `f` trong `&g.files`:
        1. Kiểm blob `.vis/store/<f.sha256>`: đọc bytes, UTF-8, `bam(text) == f.sha256` (sai/thiếu ⇒ `Err` nêu rõ blob + gói).
        2. Kiểm tệp cài `.vis/pkg/<g.name>/<g.version>/<f.path>`: `symlink_metadata` phải tồn tại, **không là symlink**, là `is_file()`, đọc bytes, UTF-8, `bam(text) == f.sha256` (sai/thiếu/symlink ⇒ `Err` nêu rõ đường dẫn + gói).
        3. Đẩy `(f.path.clone(), f.sha256.clone())` vào `cap`, tăng `so_tep += 1`.
      - Kiểm `super::manifest::bam_cay(&cap) == g.sha256` (sai ⇒ `Err` nêu lệch `tree_sha` của gói).
    - In `println!("vis pkg verify: OK ({} gói, {so_tep} tệp)", khoa.goi.len());` và trả `Ok(())`.
- **CLI E2E tests bổ sung vào `crates/vis-cli/tests/net_pkg_it/pkg_v12.rs` — ≥ 4 ca**:
  1. `pkg_tree_van_ban_va_json_do_thi_abc`: cài đồ thị `a@1.0.0 -> b@^1.0 -> c@^1.0`; `vis pkg tree` in đủ `a 1.0.0`, `b 1.0.0`, `c 1.0.0` (exit 0); `vis pkg tree --json` parse JSON hợp lệ có đủ `roots` và `packages` với `deps`.
  2. `pkg_verify_xanh_sau_add`: sau `vis pkg add`, chạy `vis pkg verify` ⇒ exit `0`, stdout chứa `vis pkg verify: OK`.
  3. `pkg_verify_phat_hien_sua_tep_cai`: sửa 1 byte tệp trong `.vis/pkg/...` ⇒ `vis pkg verify` ⇒ exit `2`, stderr nêu băm lệch.
  4. `pkg_verify_phat_hien_sua_blob_hoac_thieu_tep`: sửa 1 byte trong `.vis/store/...` (và ca xoá 1 tệp trong `.vis/pkg/...`) ⇒ `vis pkg verify` ⇒ exit `2`.

**Commit 4**: `[ST-396c] thêm lệnh ngoại tuyến vis pkg tree và vis pkg verify kiểm toàn vẹn 3 phía (ADR-006 #118)`

---

## 5. Cổng Kiểm chứng Bắt buộc (`ps` Linux + `psvn` Windows)

Chạy tuần tự sau khi hoàn tất cả 4 commit trên **`track/v1.2`**:
1. `cargo build -p vis-cli --bins`
2. `./vis-dev gate --fast`
3. `cargo test -p vis-host-linux --test landlock -- --nocapture`
4. `cargo test -p vis-host-native --test security_it -- --nocapture`
5. `cargo test -p vis-cli --test net_pkg_it pkg_v12 -- --nocapture`
6. `cargo test -p vis-cli --test cli_it cache_integrity_v12 -- --nocapture`
7. `cargo test -p vis-cli --test cli_it strict_caps_v12 -- --nocapture`
8. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
9. `cargo clippy --workspace --all-targets -- -D warnings`
10. `./bin/vis-dag-check && ./vis-dev rules` (kiểm R8 = 39/40, 0 `unsafe`)
11. Xác nhận nhánh hiện tại là `track/v1.2`, đẩy **CHỈ lên `origin/track/v1.2`**:
    ```bash
    git push -u origin track/v1.2
    git rev-parse --short origin/main
    git rev-parse --short origin/track/v1.2
    ```
    (Xác nhận `origin/main` VẪN LÀ `176926ba`!)
12. **Kiểm chứng chéo Windows trên `psvn`**:
    - Sync `psvn` về HEAD mới của `origin/track/v1.2`, chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st396-psvn-gate.log -- ./vis-dev gate --fast`.
    - Đọc riêng tệp `.exit` trên `psvn` (bắt buộc `0`), xác nhận `strict_caps_v12`, `audit_caps`, `cache_integrity_v12`, `pkg_v12` đều PASS trên Windows.
    - **Restore `psvn` về đúng HEAD ban đầu (`0dc9207a`, `DIRTY=0`)**.
