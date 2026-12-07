<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-478` · **Kiểm toán Sóng 101 `ST-410a..c` · Mở Lát vá `ST-410d` Khép Panic `.vish` `co_so.rs:558` & 4 Khe hở `Type::Set` trên `track/v2.0`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-478`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`57dfcf1f`) | **SÓNG 101B (`ST-410d` — 1 commit vá cuối trước Sóng 102)** | `ST-410a` (MVS + `vis pkg lock`), `ST-410b` (`Error.span: Span?`), `ST-410c` (`set[T]` 32B) đã push (`clippy`/WASI `400×2`/`vis-diff 100k lech=0`/DAG/`rules` PASS). A0 chẩn đoán `doc-examples` FAIL do panic thật ở `co_so.rs:558` trên `.vish` (`left: 5, right: 2`) + 4 khe hở `Type::Set` ⇒ vá gọn trong `ST-410d` để xanh trọn 7/7 cổng. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` đã đóng 8/9 mục VS3, còn duy nhất `#12`), QUEUE **740 hàng** (`R44` 42 báo cáo).

## 2. Sóng 101B Đang mở trên `origin/track/v2.0` (`VD-478`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 101B** | **`ST-410d`** (vá panic `.vish` `co_so.rs:558` + 4 khe hở `Type::Set` + xanh 7/7 cổng) | **READY** | Sửa `co_so.rs:440,558` (`span_id = RecId(error_id.0 + 2)`), `declare_builtin_traits` + `hop.rs:417` tra `rec_by_name`; bổ sung `Type::Set` ở `hop.rs` (`hop_nhat`/`same`/`coerce_cond`), `tyck/mod.rs`, `lower/generic.rs`, `trait_impl/{json,sinh}.rs`, `codegen/than.rs`; thêm 3 ca hồi quy; xanh `gate --fast` (`ps` + `psvn` Windows gồm `doc-examples`!) → **DỪNG CỨNG trình A0 mở Sóng 102 (`#12`)**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
