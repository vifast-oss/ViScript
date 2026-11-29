<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-369a — Repro-first nợ #31: HOLD, giữ nợ chờ A0 (`VD-400`)

> **Người làm**: Builder Agent 2 · worktree `plan/st369a`, nền `a044b1e3` (= `main` 6667c2d9 trừ 1 commit QUEUE).
> **Phạm vi**: repro + đánh giá blast radius; KHÔNG sửa code, KHÔNG đụng docs/sổ/QUEUE, KHÔNG merge/push/tag.
> **Kết luận**: **HOLD** — không fix; nợ #31 giữ mở, chờ A0 chốt phạm vi (đúng lựa chọn hợp lệ của VD-400 §1).

## 1. Repro TRƯỚC (đã chạy, không build nặng)

- Script: `/home/ps/vislogs/st369a-repro-1.sh`
- Log: `/home/ps/vislogs/st369a-repro-before.log`
- sha256(log): `3fc8f789118fbd60f6413a7cf35f3d43c45e503f5697140b102e97e237ed7f6d`
- UTC `2026-11-29T01:21:42Z`, HEAD `a044b1e38eaf08bd2504a274107bde79b91ca140`, disk lúc đó 5.9 G.
- Dùng `target/debug/vis` có sẵn (`./vis` → cargo 1.100.0); `export RUSTUP_TOOLCHAIN=1.100.0` để cargo shim không rơi về 1.99.1 khi chạy ngoài repo (repo có `rust-toolchain.toml`, thư mục tạm thì không).

Ca tối thiểu: `vis pkg add http@1.0.0 --registry test/pkg/registry` tại root dự án tạm, rồi đặt `main.vis` ở root và `sub/main.vis` (cùng nội dung `use pkg.http\nprint(1)\n`).

| Ca | Kỳ vọng | Kết quả đo được |
|---|---|---|
| (0) `pkg add` tại root | exit 0 | exit 0; `vis.lock` + `.vis/pkg/{http,util}` tạo ra |
| (1) `vis.lock` có `entry` | ST-90 đã xong | `"entry":"src/main.vis"` **2 lần** (http + util) — xác nhận vế entry ĐÃ XONG |
| (2) `vis check main.vis` (main_dir = root, có lock) | pass | `ok 1`, exit **0** |
| (3) `vis check sub/main.vis` (main_dir = `sub`, lock + `.vis/pkg` ở cha) | pass nếu có parent-walk | `VS0706 1:1 chưa cài gói \`http\``, exit **1** |
| (4) copy `vis.lock` + `.vis` xuống `sub/` rồi check lại | pass | `ok 1`, exit **0** |

→ (3) vs (4) cô lập đúng nguyên nhân: **không phải entry, không phải package store**, mà là **lock chỉ được tìm trong `main_dir`**.

## 2. Xác nhận các vế đã xong (không còn việc trong lock module)

- `crates/vis-pkg/src/pkg/khoa.rs`: `gia_tri_khoa()` ghi `entry` khi `Some` (dòng 40–42); `tao_khoa()` luôn set `entry: Some(g.entry.clone())` (dòng 187); mọi đường ghi (`add`/`install`/`update`/`remove`/`migrate` ở `lenh.rs`) đều đi qua `ghi_lock → gia_tri_khoa`.
- `crates/vis-loader/src/lock_meta.rs`: `doc_lock()` đọc `entry` (dòng 237–243), lock cũ ⇒ `None` + fallback quy ước; `chon_tep_pkg()` (`modules/duong_dan.rs:54–68`) dùng đúng `entry` rồi mới fallback.
- `pkg gc --root` (ST-288) đã xong theo `SO-NO.md` §8 / VD-282.
→ **Vế "lock chưa lưu entry" và vế pk/GC đã đóng bằng mã + test có sẵn; không có gì để "sửa lưu entry thật" trong lock module.**

## 3. Vế còn lại — root cause (nằm ở loader, KHÔNG phải lock module)

- `crates/vis-loader/src/modules/nap.rs:118` — `if !self.main_dir.join("vis.lock").is_file()` ⇒ trả `VS0706` ngay cả khi lock ở thư mục cha.
- `crates/vis-loader/src/modules/nap.rs:121` — `doc_khoa_cua(&self.main_dir)`; `nap.rs:126–132` — `.vis/pkg` cũng ghép từ `main_dir`.
- `crates/vis-loader/src/modules/duong_dan.rs:124` — `doc_khoa_cua(main_dir)` trong `doc_tep_goi`; `duong_dan.rs:144` — đọc `main_dir/.vis/pkg/...`; `duong_dan.rs:18/41` — `rel_cua`/`tach_pkg` nhận diện package tree theo `main_dir`.
- `main_dir` được suy từ `main_path.parent()` (`nap.rs:458–462`), không phải cwd — nên script đặt ở `sub/` sẽ tìm lock ở `sub/`.

## 4. Blast radius → KHÔNG sửa, HOLD

Lý do đủ để dừng theo tiêu chí "đổi public API / SPEC / >6 tệp" của VD-400 §1 và ST-369a:

1. **Không nằm trong "chỉ lock module + test"**: vế còn lại nằm ở `vis-loader::modules` (đường nạp `use pkg.*`), không phải `vis-pkg::pkg::khoa`/`lock_meta`. Sửa ở lock module (`doc_khoa_cua` thành leo ngược) là **đổi public API**: `lib.rs:15` khai `pub mod lock_meta`, hàm `doc_khoa_cua` là `pub fn` (`lock_meta.rs:276`) — VD-400 cấm tự đổi API/SPEC.
2. **Thay đổi ngữ nghĩa quan sát được**: phải quyết định policy leo ngược (dừng ở đâu: root/.git/vis.toml; gặp nhiều lock thì chọn cái nào; `.vis/pkg` nằm ở root hay main_dir; có báo chẩn đoán mơ hồ hay không) — đây là quyết định phạm vi, VD-282 đã ghi rõ **"CẦN A0 … ưu tiên thấp GĐ 3 / tách nợ hoặc đóng có phạm vi"**, A0 chưa chốt.
3. **Ảnh hưởng đường nạp dùng chung**: muốn đúng phải luân chuyển "gốc lock" qua `giai_pkg`, `doc_tep_goi`, `tach_pkg`, `rel_cua` và giữ nguyên kiểm SHA/diagnostics; cùng bộ nạp này phục vụ `vis check/run`, LSP overlay và bản WASI ⇒ rủi ro hành vi rộng dù chỉ 2–3 tệp mã nguồn + 1 tệp test.
4. **VD-400 §1**: `ST-369a` là "ca tối thiểu, KHÔNG tự đổi API/SPEC; nếu hết hạn ⇒ docs-only journal, A0 đóng". Repro-first ở đây để **cung cấp bằng chứng cho A0**, không phải tự mở rộng phạm vi.

Ước tính nếu A0 duyệt: ~3 tệp (`vis-loader/src/modules/{nap,duong_dan}.rs` + test trong submodule `crates/vis-cli/tests/net_pkg_it/pkg.rs` có sẵn, R8: **0 `.rs` cấp 1 mới**, 0 crate mới, cấm `#![allow]`) — nhưng kèm thay đổi public behavior ⇒ vẫn cần A0 chốt trước.

## 5. Cổng / đĩa

- **Không chạy `gate --fast` / `vis-diff`**: lát này **0 dòng code**, và đĩa đã tụt từ 7.3 G → **3.6 G (< 5 G)** trong lúc chạy (các worktree `st369b`/`st369c` đang build). Theo lệnh dừng của nhiệm vụ, không khởi động build/gate/diff.
- Baseline ghi nhận từ `DECISIONS.md` VD-400: **3973 passed / 4 skipped** (không đo lại trong lát này).
- Log repro + sha như §1; script repro giữ ngoài repo (`/home/ps/vislogs/`), thư mục dự án tạm đã dọn.

## 6. Đề xuất cho A0

Giữ `#31` **mở** với phạm vi thu hẹp: "tìm `vis.lock` leo ngược thư mục cha ngoài `main_dir`". A0 chọn một trong:

- **(a) Đóng có phạm vi**: coi 2/3 vế (entry ST-90 + GC ST-288) là đủ, ghi caveat "lock vẫn chỉ tìm ở `main_dir`" — không đụng code.
- **(b) Mở rộng GĐ 3**: duyệt policy leo ngược + API, giao Builder làm đúng 3 tệp như §4 kèm gate/diff; khi đó mới chuyển trạng thái.

Không tự áp dụng (a) lẫn (b): sổ/QUEUE thuộc A0 (`[ST-00]`).
