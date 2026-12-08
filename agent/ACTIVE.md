<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-485` · **Kiểm toán Sóng 103B (`a49963dd`, `f3b537f1`, 6/7 Cổng `ps` Xanh) · Mở Lát Vá Chốt `ST-412f` + Cổng 7 `psvn` Tiền `v2.0.0-beta.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-485`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`f3b537f1`) | **SÓNG 103B ĐÃ ĐẨY (6/7 CỔNG) → LÁT CHỐT `ST-412f` + `psvn`** | `ST-412c` (`a49963dd`: `dyn Trait` 32B, 0 opcode mới, `dyn_v20` 5/5) và `ST-412d` (`f3b537f1`: `vis migrate`, `MIGRATION-v1-to-v2.md` `BLOCK_COUNT=31`, `migrate_v20` 3/3) xanh 6/7 cổng `ps` (gồm WASI `400×2`, `vis-diff 100k lech=0`, `worker_leak_it` 50k). A0 tái hiện bắt **2 lỗi P0** (`migrate.rs:230-242` hỏng tệp khi `.span` trước `fn main()` + fallback `[deps]`; `gc.rs` quên `Value::Dyn` ở `visit_edges`) + 2 P1 + thiếu Cổng 7 `psvn` (`/c/Users/ps/viscript-moi` qua `bin/vis-remote psvn`). Mở **`ST-412f`** (1 commit cuối) → cắt **`v2.0.0-beta.1`**! |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **751 hàng** (`R44` 42 báo cáo).

## 2. Lát Vá Chốt Cuối Sóng 103 trên `origin/track/v2.0` (`VD-485`)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-485`)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 103A** | **`ST-412a` + `ST-412b` + `ST-412e`** (`f0f86d49..21b007b2`) | **DONE** | `#118` Ed25519+SumDB, `VIS_PLUGIN_ABI_V2=2`, `stream[T]` lười thật + GC sound. |
| **`track/v2.0` · Sóng 103B** | **`ST-412c` + `ST-412d`** (`a49963dd..f3b537f1`) | **DONE (bán phần)** | `dyn Trait` (`dyn_v20` 5/5) + `vis migrate` (`migrate_v20` 3/3) + 6/7 cổng `ps` xanh; 2 P0 + 2 P1 + `psvn` chốt tại `ST-412f`. |
| **`track/v2.0` · Chốt Sóng 103 (chạy NGAY)** | **`ST-412f`** (Vá 2 P0 `migrate.rs`/`gc.rs` + 2 P1 `hop.rs`/`vis_bin()` + chạy **Cổng 7 `psvn`** qua `bin/vis-remote psvn`) | **READY** | 1 commit gọn → xanh đủ **7/7 cổng gồm `psvn`** (`/c/Users/ps/viscript-moi`, dọn `target` `C:` ≥ 20G) → **DỪNG CỨNG trình A0 cắt `v2.0.0-beta.1`**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 ≤ 40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
