<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-326d — đóng nợ `#58`: ca `cache_fastpath` brittle (grep source) → assert hành vi

- **Nhánh**: `plan/st326d`, nền `main` = `7194bbb6`; worktree `/home/ps/viswt/st326d`.
  **Không** đụng repo chính, **không** merge/push (VD-279).
- **Lane**: duy nhất `crates/vis-cli/tests/cli_it/cache_fastpath.rs` + journal này. Aggregator
  `cli_it.rs` giữ nguyên (`#[path]` dòng 7). **0 dòng sản phẩm**, **0 tệp `.rs` cấp 1 mới**
  (R8: vis-cli **8/15**, tổng **39/40** — không đổi). Không chạy `vis-diff` (test-only).
- **Môi trường**: cargo/rustc **1.100.0** (`rust-toolchain.toml` + `RUSTUP_TOOLCHAIN=1.100.0`,
  `PATH` ưu tiên `/home/ps/.cargo/bin`), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`,
  `TMPDIR=/home/ps/vislogs/st326d-tmp` (đĩa). Đĩa đầu **28 G**, cuối **20 G** (> ngưỡng dừng 5 G).

## 1. Repro ĐỎ — mutation test-only, đổi tên hàm ⇒ đỏ dù hành vi không đổi

Đổi tên `khoa_multi` → `khoa_multi_doi_ten` **tạm thời** trong 2 tệp source của worktree
(`crates/vis-loader/src/cache.rs`, `crates/vis-cli/src/cli/run_cmd.rs`) bằng
`sed -i 's/khoa_multi/khoa_multi_doi_ten/g'`. Đây là rename thuần tuý: mã vẫn biên dịch và
**hành vi không đổi**, chỉ khác tên biểu tượng.

```
cargo test -p vis-cli --test cli_it khong_con_fast_path_khoa_v1 -- --nocapture
```

- **rc 101**, `cache_fastpath::khong_con_fast_path_khoa_v1 ... FAILED`,
  panic tại dòng 79: `phải dùng khoá multi` (assert `contains("cache::khoa_multi(")` trượt).
- Log: `/home/ps/vislogs/st326d-red.log`,
  sha256 **`bb0783efce3d2440a1bc62bc4c0c98b8280a380a45818b2dafec74467b4ba0e4`**.
- **Hoàn nguyên** bằng `git checkout --` cả 2 tệp; sha trước/sau khớp nhau:
  `cache.rs` `572a0269…b71e3563`, `run_cmd.rs` `075698cf…a8670a8f`. `git status` chỉ còn đúng
  tệp test được sửa. ⇒ Đúng triệu chứng nợ #58: ca phụ thuộc vào **tên/chuỗi source**, không phải
  hành vi.

## 2. Bản vá (test-only)

Thay 3 assert grep-source trong `khong_con_fast_path_khoa_v1` bằng assert **hành vi quan sát được**
(đã có ở `mot_module_lan_hai_byte_y_het_va_nhanh` / `module_cache_hit_khong_hoi_quy`) + kiểm
**khoá cache observable**:

1. Chạy `vis run --vm --tap` hai lần trên cùng một tệp/cache: exit 0, stdout `3\n`.
2. Hai lần **byte y hệt** (exit/stdout/stderr) — không rẽ nhánh khác.
3. **Không** có marker `(cache)` trong stderr — dấu vết của fast-path cũ đã bị bỏ.
4. Lần 2 **nhanh** (`t2 < 0.10` s) — cache hit thật, bỏ codegen.
5. Khoá observable: helper `anh_xa_vbc` lập bản đồ `(đường .vbc → mtime)`; bản đồ sau lần 2
   **bằng hệt** sau lần 1 (không thêm tệp, không ghi lại tệp). Nếu còn đường đọc khoá v1/ghi
   khoá v2 thì lần 2 trượt khoá ⇒ codegen lại + mtime đổi ⇒ đỏ.

⇒ **Giữ nguyên** bảo chứng "không còn fast-path chết" nhưng bằng hành vi, không còn nhạy rename.

## 3. Red → xanh + miễn nhiễm rename

| Lần | Lệnh | Kết quả | sha256 log |
|---|---|---|---|
| Đỏ (mutation) | targeted test | **rc 101 / 1 FAILED** | `bb0783ef…74467b4ba0e4` |
| Xanh (source gốc) | targeted test | **rc 0, 1 passed / 0 failed** | `fc4f7f59…b088ed3` |
| Xanh **dưới cùng mutation** | targeted test | **rc 0, 1 passed / 0 failed** | `08c2e117…de99f` |

Log: `/home/ps/vislogs/st326d-green-targeted.log`, `/home/ps/vislogs/st326d-mutation-newtest-green.log`.
Hàng cuối là bằng chứng trực tiếp: cùng rename từng làm ca cũ đỏ giờ **vẫn xanh** ⇒ brittleness
đã hết, trong khi assert hành vi vẫn chặn fast-path chết thật. Source đã hoàn nguyên sau mỗi mutation.

## 4. Cổng (log `/home/ps/vislogs/st326d-*.log`)

| Cổng | Kết quả | sha256 log |
|---|---|---|
| `cargo test -p vis-cli --test cli_it` | **rc 0 — 524 passed / 0 failed** | `c7888b59…b03d5af2` |
| `./vis-dev gate --fast` | **rc 0 — PASS** (`check: PASS`, L0 OK; R7/R8 fixtures ok) | `e6756786…c9e65d18` |
| `cargo clippy --workspace --all-targets -- -D warnings` | **rc 0 — Finished, 0 warning** | `e7a0e788…86eaa34d` |

Không chạy `vis-diff`/soak/fuzz: đây là thay đổi test-only, không chạm compiler/runtime/VM
(VD-289 chế độ Phát triển Kiến trúc).

## 5. Kết luận

Nợ `#58` đóng. Ca `khong_con_fast_path_khoa_v1` giờ đo hành vi, miễn nhiễm đổi tên hàm, vẫn
giữ bảo chứng "không còn fast-path chết". Không dư nợ liên quan; không mở số nợ mới.
