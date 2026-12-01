<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn Thực thi Chi tiết Sóng 84 — Track `v1.2.0` trên Nhánh Cách ly `track/v1.2` (`ST-395a..c`, `VD-457`, 2026-12-01)

> **Bối cảnh**: `mps` vẫn đang bận nên `main` giữ **ĐÓNG BĂNG TUYỆT ĐỐI** tại `H_code 1.1.0 = f42c6c08` (Đợt 2A `ps`+`psvn` đã PASS 9/9; khi `mps` rảnh sẽ chạy nốt Đợt 2B trên `main` để A0 cắt tag `v1.1.0`).
> Để không lãng phí năng lực máy `ps`, Agent 0 mở **Sóng 84 (`ST-395a`, `ST-395b`, `ST-395c`)** triển khai trọn **`ADR-005`** (`#43`, `#120`, `#33` pha 1) + **`#127`** của **`ADR-004`** (Landlock `ABI::V5`) — **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **100% additive `1.x`** — chạy **CÁCH LY HOÀN TOÀN trên nhánh `track/v1.2`**.

---

## 0. Luật Cứng Bắt buộc (Đọc kỹ trước khi gõ 1 dòng mã)

1. **NHÁNH LÀM VIỆC DUY NHẤT: `track/v1.2`** — khởi tạo bằng:
   ```bash
   git fetch origin
   git checkout -B track/v1.2 origin/track/v1.2
   ```
   **CẤM TUYỆT ĐỐI** commit hoặc `git push origin main`, **CẤM** merge `track/v1.2` vào `main` cho tới khi `v1.1.0` được A0 cắt tag. Mọi lần đẩy chỉ dùng **`git push origin track/v1.2`**.
2. **Mỗi task 1 commit riêng (`[ST-395a]`, `[ST-395b]`, `[ST-395c]`)** bằng **tiếng Việt có dấu đầy đủ** (`AGENTS.md` §3). **KHÔNG** sửa `agent/QUEUE.md` / `agent/SO-NO.md` trên `main` (chỉ có thể ghi kết quả vào `agent/QUEUE.md` ở commit `[ST-00]` cuối cùng trên `track/v1.2`, hoặc để nguyên cho A0 kiểm toán trước).
3. **Luật R8 = 39/40 — CẤM TẠO TỆP `.rs` CẤP 1 MỚI TRONG `tests/`**: mọi tệp test tích hợp mới bắt buộc đặt trong thư mục con (`cli_it/`, `security_it/`) và khai `#[path = "..."] mod ...;` trong aggregator sẵn có (`cli_it.rs`, `security_it.rs`).
4. **0 `unsafe`**, **0 phụ thuộc Cargo mới**, **0 đổi `API-STD` (167) / `API-CODES` (56) / `VBC1` / `LOCK_PHIEN_BAN` (2) / hành vi mặc định `1.0`**.
5. **KHÔNG tự chấm `DONE` nếu chưa có diff thật & test thật pass**.

---

## 1. Task 1 — `ST-395a`: `ADR-005` `#43` (`--sandbox-check`/`--dry` nhận `--strict-caps`) & `#120` (`vis test --strict-caps`)

### Tệp sửa (4 tệp)
1. `crates/vis-cli/src/main.rs` (dòng 24)
2. `crates/vis-cli/src/cli/run.rs` (dòng 138–183)
3. `crates/vis-cli/src/cli/run_cmd.rs` (dòng 247–262)
4. `crates/vis-cli/tests/cli_it.rs` + tệp con mới `crates/vis-cli/tests/cli_it/strict_caps_v12.rs`

### Thiết kế chi tiết từng dòng
- **`crates/vis-cli/src/main.rs:24`** (`#120`): bổ sung `[--strict-caps]` vào đoạn `vis test [...]` trong chuỗi `usage()`.
- **`crates/vis-cli/src/cli/run.rs:138-161`** (`in_sandbox_check`):
  - Đổi chữ ký: `pub(crate) fn in_sandbox_check(caps: &[quyen::CapKhai], strict_caps: bool, no_strict_caps: bool) -> ExitCode`.
  - Dòng 2 `cưỡng chế runtime:`: hiển thị `"bật"` khi `!caps.is_empty() || strict_caps` (ngược lại `"tắt"`).
  - Giữ nguyên 3 dòng cũ (`landlock: ...`, `cưỡng chế runtime: ...`, `cap điều kiện: ...`) và mã thoát `0`/`3`/`4`.
  - **Chỉ khi `strict_caps || no_strict_caps`**: in thêm 1 dòng ra **stdout**:
    - Nếu `strict_caps`: `println!("strict-caps: bật");`
    - Nếu `no_strict_caps`: `println!("strict-caps: tắt");`
  - *(Khi không truyền cờ nào trong 2 cờ này, giữ y nguyên 3 dòng cũ để không phá bất kỳ test cũ nào.)*
- **`crates/vis-cli/src/cli/run.rs:167-183`** (`run_dry`):
  - Đổi chữ ký: `pub(crate) fn run_dry(tep: &str, text: &str, mode: Mode, strict_caps: bool, no_strict_caps: bool) -> ExitCode`.
  - **BẤT BIẾN QUAN TRỌNG (`security_it/cap.rs:46-49,61`)**: hai test cũ so sánh `assert_eq!(err, ...)` từng byte khi **không** truyền `--strict-caps`/`--no-strict-caps`! Do đó:
    - Giữ **y nguyên 100%** đầu ra `stderr` khi `!strict_caps && !no_strict_caps`.
    - **Chỉ khi `strict_caps || no_strict_caps`**: in thêm 1 dòng cuối ra **stderr**:
      - Nếu `strict_caps`: `eprintln!("strict-caps: bật");`
      - Nếu `no_strict_caps`: `eprintln!("strict-caps: tắt");`
- **`crates/vis-cli/src/cli/run_cmd.rs:254,261`**: truyền `strict_caps, no_strict_caps` vào `in_sandbox_check(&caps, strict_caps, no_strict_caps)` và `run_dry(&tep, &text, che_do, strict_caps, no_strict_caps)`. (Kiểm tra mâu thuẫn `strict_caps && no_strict_caps` tại dòng 195 đã chạy trước nên không cần lặp.)
- **Test mới (`crates/vis-cli/tests/cli_it/strict_caps_v12.rs`, khai `#[path = "cli_it/strict_caps_v12.rs"] mod strict_caps_v12;` trong `cli_it.rs`) — bắt buộc ≥ 5 ca**:
  1. `sandbox_check_voi_strict_caps`: tệp không khai `cap`, chạy `vis run --sandbox-check --strict-caps f.vis` ⇒ `stdout` chứa `cưỡng chế runtime: bật` và `strict-caps: bật` (exit 0 trên Linux / 3 trên nền khác).
  2. `sandbox_check_voi_no_strict_caps`: `stdout` chứa `strict-caps: tắt`.
  3. `dry_voi_strict_caps_va_mac_dinh`: chạy `--dry --strict-caps` ⇒ `stderr` chứa `(không khai báo quyền)` và `strict-caps: bật`, `stdout` rỗng, exit 0; chạy `--dry` thường ⇒ `stderr == "(không khai báo quyền)\n"` (không có dòng `strict-caps:`).
  4. `usage_liet_ke_vis_test_strict_caps`: chạy `vis` không đối số ⇒ `stderr` chứa `vis test` và `[--strict-caps]`.
  5. `vis_test_strict_caps_conformance_mau`: chạy `vis test --strict-caps` trên 1 tệp `test fn` sạch (không đụng FS/Net/Proc) ⇒ exit 0, và 1 tệp đọc FS không khai `cap` dưới `vis test --strict-caps` ⇒ exit ≠ 0 (chặn thật).

**Commit 1**: `[ST-395a] hoàn thiện --strict-caps cho --sandbox-check, --dry và usage vis test (ADR-005 #43, #120)`

---

## 2. Task 2 — `ST-395b`: `ADR-005` `#33` Pha 1 Additive (`vis run --audit-caps` chỉ ghi nhận, không chặn)

### Tệp sửa
1. `crates/vis-host-native/src/quyen/mod.rs` (dòng 61–70, 291–302, 511–545, và kiểm `kiem_fs`)
2. `crates/vis-host-native/src/quyen/mo.rs` (dòng 60–68)
3. 6 chỗ khởi tạo struct literal `Quyen { ... }` trong test của `vis-host-native` (thêm `audit: false`):
   - `crates/vis-host-native/src/net/quyen.rs:122`
   - `crates/vis-host-native/src/quyen/st174.rs:61`
   - `crates/vis-host-native/src/quyen/st295.rs:78`
   - `crates/vis-host-native/src/quyen/st311b.rs:48`
   - `crates/vis-host-native/src/quyen/tests.rs:24`
   - `crates/vis-host-native/src/db/sqlite/tests/sqlite_b.rs:305`
4. `crates/vis-cli/src/cli/run_cmd.rs` + `crates/vis-cli/src/cli/run.rs` (`usage_run`)
5. `crates/vis-host-native/tests/security_it.rs` + tệp con mới `crates/vis-host-native/tests/security_it/audit_caps.rs`

### Thiết kế chi tiết từng dòng
- **`crates/vis-host-native/src/quyen/mod.rs`**:
  - Thêm trường `pub audit: bool` vào `struct Quyen` (mặc định `false` trong `Quyen::tao` và 6 chỗ test literal).
  - Thêm phương thức `pub fn dat_audit(&mut self, audit: bool) { self.audit = audit; }` trên `impl Quyen`.
  - **Điểm kiểm FS (`quyen/mo.rs:65` `goc_va_tuong_doi` và hàm `kiem_fs` của `Quyen` trong `quyen/mod.rs`)**:
    - Khi `!q.bat`: nếu `q.audit` là `true`, in 1 dòng ra stderr:
      ```rust
      let ghi = if can_write { " (write)" } else { "" };
      eprintln!("[audit-caps] thiếu cap[Dir]{ghi} cho `{p}`");
      ```
      rồi **VẪN trả `Ok(None)` / `Ok(())`** (KHÔNG chặn!).
  - **Điểm kiểm Proc (`quyen/mod.rs:513` `cho_phep_proc`)**:
    - Nếu `!self.siet && self.audit && !self.moc.iter().any(|c| c.kind == "Proc")`:
      `eprintln!("[audit-caps] thiếu cap[Proc]");`
      rồi **VẪN trả `true`** (KHÔNG chặn!).
  - **Điểm kiểm Net (`quyen/mod.rs:519` `kiem_net`)**:
    - Khi `!self.bat`: nếu `self.audit` là `true`, in `eprintln!("[audit-caps] thiếu cap[Net] cho `{dia_chi}`");` rồi **VẪN trả `Ok(())`** (KHÔNG chặn!).
  - *(Khi `self.audit == false`: không in bất kỳ dòng nào, hành vi 1.0 giữ nguyên 100%.)*
- **`crates/vis-cli/src/cli/run_cmd.rs` & `cli/run.rs`**:
  - Nhận cờ `--audit-caps` (`audit_caps = true`) trong vòng lặp đối số của `vis run`.
  - Cập nhật `usage_run()` (`cli/run.rs:15`) bổ sung `[--audit-caps]` + giải thích ngắn.
  - Kiểm tra mâu thuẫn ngay sau dòng 198:
    ```rust
    if audit_caps && strict_caps {
        eprintln!("vis run: `--audit-caps` và `--strict-caps` mâu thuẫn nhau");
        return ExitCode::from(2);
    }
    ```
  - Khi tạo `Quyen` xong (`quyen::tao(...)`), gọi `quyen.dat_audit(audit_caps);` (cả nhánh interp lẫn VM dùng chung cùng đối tượng `quyen`).
- **Test mới (`crates/vis-host-native/tests/security_it/audit_caps.rs`, khai `#[path = "security_it/audit_caps.rs"] mod audit_caps;` trong `security_it.rs`) — bắt buộc ≥ 5 ca**:
  1. `audit_caps_fs_doc_ghi_log_nhung_khong_chan`: script đọc tệp trong thư mục tạm không khai `cap[Dir]`, chạy `vis run --audit-caps f.vis` ⇒ exit **0**, `stdout` in đúng nội dung tệp, `stderr` chứa `[audit-caps] thiếu cap[Dir]`.
  2. `audit_caps_fs_vm_parity`: cùng kịch bản chạy `vis run --vm --audit-caps f.vis` ⇒ exit **0**, `stdout` khớp interp, `stderr` chứa `[audit-caps] thiếu cap[Dir]`.
  3. `audit_caps_proc_log_nhung_khong_chan`: script chạy lệnh ngoài (dùng `test-child` hoặc `.vish`) không khai `cap[Proc]` với `--audit-caps` ⇒ exit **0**, `stderr` chứa `[audit-caps] thiếu cap[Proc]`.
  4. `audit_caps_mau_thuan_strict_caps_exit_2`: `vis run --audit-caps --strict-caps f.vis` ⇒ exit **2**, `stderr` nêu rõ mâu thuẫn.
  5. `mac_dinh_khong_co_audit_caps_im_lang`: chạy `vis run f.vis` (không cờ) ⇒ exit **0**, `stderr` **không** chứa `[audit-caps]`.

**Commit 2**: `[ST-395b] thêm cờ opt-in --audit-caps ghi nhận thiếu quyền không chặn thực thi (ADR-005 #33 pha 1)`

---

## 3. Task 3 — `ST-395c`: `ADR-004` `#127` (Landlock `ABI::V5` `IOCTL_DEV` đàm phán mềm)

### Tệp sửa (3 tệp)
1. `vis-host-linux/src/sandbox.rs`
2. `vis-host-linux/tests/landlock.rs`
3. `crates/vis-cli/src/cli/run.rs` (hàm `probe_landlock` dòng 110–135)

### Thiết kế chi tiết từng dòng
- **`vis-host-linux/src/sandbox.rs`**:
  - **BẤT BIẾN QUAN TRỌNG (`security_it/st295_sandbox_proc.rs:67`)**: test đòi `err.contains("sandbox: landlock ABI=") && err.contains("mức=đầy đủ")`!
  - Nếu yêu cầu `ABI::V5` mù quáng trên kernel chỉ hỗ trợ V3/V4, `restrict_self()` sẽ trả `PartiallyEnforced` (`mức=một phần`) ⇒ **làm gãy test**!
  - **Giải pháp đàm phán chính xác**:
    1. Viết hàm công khai `pub fn chon_abi() -> Option<ABI>` và `pub fn abi_toi_da() -> Option<u8> { chon_abi().map(|a| a as u8) }` duyệt giảm dần `[ABI::V5, ABI::V4, ABI::V3]`: với mỗi ứng viên `cand`, dựng ruleset ở chế độ `CompatLevel::HardRequirement` (`Ruleset::default().set_compatibility(CompatLevel::HardRequirement).handle_access(AccessFs::from_all(cand)).and_then(|r| r.create()).is_ok()` — kiểm tra chính xác API của crate `landlock = "0.4.7"` có sẵn trong cargo cache; chỉ tạo rồi drop fd, **KHÔNG** gọi `restrict_self()`).
    2. Trong `ap_dung_voi_execute`: gọi `let abi = chon_abi().ok_or_else(|| LoiSandbox::KhongHoTro("kernel không hỗ trợ Landlock ABI >= V3".to_string()))?;` thay cho dòng cố định `let abi = ABI::V3;`.
       - Trên kernel ≥ 6.10 (ABI V5): `abi = ABI::V5` (`AccessFs::from_all(ABI::V5)` tự gồm `IoctlDev`), `restrict_self()` đạt `FullyEnforced` (`mức=đầy đủ`), `kq.abi == 5`.
       - Trên kernel 5.19..6.9 (ABI V3/V4): tự chọn `ABI::V4` hoặc `ABI::V3`, vẫn đạt `FullyEnforced` (`mức=đầy đủ`), `kq.abi == 4` hoặc `3`.
       - Trên kernel < V3 hoặc không có Landlock: trả `Err(LoiSandbox::KhongHoTro(...))` ⇒ fail-closed exit `3`.
    3. Kiểm tra `quyen()` cho tệp đơn (`la_tep == true`): nếu `abi >= ABI::V5` và `c.ghi == true`, giữ quyền hợp lệ trên tệp (`ReadFile | WriteFile | Truncate`, không thêm quyền chỉ hợp lệ trên thư mục để tránh `EINVAL`).
- **`vis-host-linux/tests/landlock.rs`**:
  - Cập nhật 3 dòng hardcode `3` (`dòng 56, 59, 148`): đổi thành `assert!((3..=5).contains(&kq.abi), ...)` và `kq.dong().starts_with("sandbox: landlock ABI=") && kq.dong().contains("mức=đầy đủ")`.
  - Thêm 1 unit/integration test `dam_phan_abi_tra_v3_den_v5` kiểm `abi_toi_da()` trả `Some(v)` với `(3..=5).contains(&v)` trên runner `ps` có Landlock.
- **`crates/vis-cli/src/cli/run.rs:110-135`** (`probe_landlock`):
  - Giữ nguyên tiền tố `"landlock: có (LSM: ...)"` và mã thoát `0`/`3`/`4` (để không phá `security_it/sandbox.rs`).
  - Trên `#[cfg(target_os = "linux")]` khi `co == true`: gọi `vis_host_linux::sandbox::abi_toi_da()`, nếu `Some(v)` thì nối thêm `, ABI=V{v}` vào trong ngoặc (vd: `landlock: có (LSM: ..., ABI=V3)` hoặc `ABI=V5`). Trên nền khác không gọi `vis_host_linux` (giữ build 3-OS xanh).

**Commit 3**: `[ST-395c] nâng Landlock đàm phán mềm ABI::V5 IOCTL_DEV và hiển thị ABI ở --sandbox-check (ADR-004 #127)`

---

## 4. Cổng Kiểm chứng Bắt buộc trên `track/v1.2` trước khi đẩy & báo cáo

Chạy tuần tự sau khi hoàn tất cả 3 commit trên nhánh **`track/v1.2`**:
1. `cargo build -p vis-cli --bins`
2. `./vis-dev gate --fast` (PASS, ghi rõ tổng số test pass/skip)
3. `cargo test -p vis-host-linux --test landlock -- --nocapture` (PASS, ghi rõ `ABI=V?` thực tế trên kernel `ps`)
4. `cargo test -p vis-host-native --test security_it -- --nocapture` (PASS, ghi rõ số ca pass)
5. `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`)
6. `cargo clippy --workspace --all-targets -- -D warnings` (PASS)
7. `./bin/vis-dag-check` (`OK — 23 crate / 5 tầng, 0 cạnh cấm`) + `./vis-dev rules` (`--- rules: OK`, R8 = 39/40, 0 `unsafe`)
8. Xác nhận `git branch --show-current == track/v1.2`, đẩy **CHỈ lên `origin/track/v1.2`**:
   ```bash
   git push -u origin track/v1.2
   ```
   và kiểm `git rev-parse --short origin/main` **KHÔNG ĐỔI** (vẫn ở commit `[ST-00]` `VD-457`).
9. **Kiểm chứng chéo Windows trên máy `psvn` (khuyến nghị mạnh vì `ST-395a/b/c` chạm `cli/run.rs` `cfg(linux)` và `vis-host-native/quyen`)**:
   - Sync `psvn` sang commit HEAD của `origin/track/v1.2`, chạy `./bin/vis-remote psvn --require-clean --log /home/ps/vislogs/st395-psvn-gate.log -- ./vis-dev gate --fast` (xác nhận biên dịch Windows sạch 0 warning và tất cả test `strict_caps_v12` + `audit_caps` PASS trên Windows), đọc `.exit`, rồi **restore `psvn` về HEAD ban đầu (`0dc9207a`, `DIRTY=0`)**.
