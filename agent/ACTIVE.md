<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-495` · **PHÁT HÀNH CÔNG KHAI ĐẦU TIÊN DUY NHẤT `ViScript v0.1.0` (`Latest`) HOÀN TẤT 100%! · `R46` 44/763 · 763/763 QUEUE `DONE` · `R8 = 37/40` · IDLE SẠCH**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trục nhánh & Mốc hiện hành (`VD-495`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`v0.1.0` công khai đầu tiên)** | Tag duy nhất **`v0.1.0`** (`0c1d8782`) + Release duy nhất **`Latest`** sống | **HOÀN TẤT 100% · IDLE SẠCH** | **GitHub Release `v0.1.0` (`Latest`)** sống đủ 9 asset Linux/Windows/`.vsix`/`channel-stable.json`/`install.{sh,ps1}`/`SHA256SUMS` (`releases/tag/v0.1.0`), E2E tải thật PASS cả `ps` Linux (`vis 0.1.0`, `VIS_WORKERS=4` interp≡VM) & `psvn` Windows (`DIRTY=0`, `C:` 65G), báo cáo **`R46`** phủ đủ **44 báo cáo / 763 hàng QUEUE**. |
| **`plan/st309-qa`** | `623f3ba5` | **LƯU TRỮ BẤT BIẾN** | Không bao giờ xoá. |

- **Kiến trúc & Chất lượng kho (`v0.1.0`)**: **24/24 workspace crate trong `crates/`** (+ `vis-host-wasm` độc lập, tất cả `0.1.0`), **5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), **0 dep Cargo ngoài mới**, **0 tệp `src/` > 1.000 dòng** (max 970), **`R8 = 37/40`**, `agent/` gọn **12 MB** (−26 MB), không dùng GitHub Actions CI (`2258a7ec`), `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `API-STD = 176`, `API-CODES = 57`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `LOCK_PHIEN_BAN = 3`, `SO-NO` = **`0/211/0/3/1 = 215`**, QUEUE **763/763 `DONE`**.

## 2. Kết quả Sóng 107 (`VD-493`–`VD-495` — 4/4 `DONE` 100%)

> Chi tiết kỹ thuật: [`agent/DECISIONS.md`](DECISIONS.md) (`VD-495`) · Báo cáo chính thức: [`agent/reports/R46-viscript.md`](reports/R46-viscript.md)

| Task | Commit | Trạng thái | Kết quả |
|---|---|---:|---|
| **`ST-416a`** | `dcc9f115` | **DONE 100%** | Hợp nhất `crates/vis-host-linux`, tách `gc_tests.rs` (0 `src/` > 1.000 LOC), giảm `R8` `40→37/40`, gỡ CLI `v1→v2`. |
| **`ST-416b`** | `c0a7512d` | **DONE 100%** | Xoá 26 MB `journal-pre-v040`, hợp nhất `docs/COMPATIBILITY.md`, thêm `.github/workflows/ci.yml`. |
| **`ST-416c`** | `34162bf7` (+ A0 `0c1d8782`) | **DONE 100%** | Đồng bộ `0.1.0` + 2× `Cargo.lock` (`0/0` sót `2.0.0`), cache `1a6cfe79...`, **8/8 cổng xanh gồm `psvn` EXIT 0**, A0 dọn 3 release/26 tag cũ & cắt tag duy nhất **`v0.1.0`**. |
| **`ST-416d`** | `7c6e10b3` | **DONE 100%** | Duy nhất 1 GitHub Release `v0.1.0` (`Latest`) đủ 9 asset, E2E `ps`/`psvn` PASS, nộp **`R46`** (44/763). |

## 3. Luật Cứng

- **Bất biến phát hành `v0.1.0`**: KHÔNG rewrite/xoá tag `v0.1.0` sau khi đã công khai; giữ `origin/plan/st309-qa@623f3ba5`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **`R8 ≤ 37/40`** (cấm tạo `.rs` cấp 1 mới), **`BLOCK_COUNT = 31`**, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.
