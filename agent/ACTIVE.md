<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-481` · **Nghiệm thu `ST-411d` (`402af71c`, 7/7 Cổng Xanh & KPI `6,60×`) · Mở Hành lang Liên hoàn `ST-411e` (Chốt 100% `#12`) + Sóng 103 `ST-412a..d` Tiền `v2.0.0-beta.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-481`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`402af71c`) | **SÓNG 102B `DONE` → HÀNH LANG LIÊN HOÀN `ST-411e` + SÓNG 103 (`ST-412a..d`)** | `ST-411d` (`402af71c`) xanh 7/7 cổng (kể cả `psvn` Windows EXIT 0, `StealPool` thật KPI **`6,60×`**, 80k soak 0 deadlock, `VIS_WORKERS`/budget, `chan(0)` W=4 interp/VM, WASI `400×2`, `vis-diff 100k lech=0`). Mở hành lang liên hoàn: `ST-411e` vá nốt 15 dòng soundness `Value::Fn`/`Value::Enum` ở `gc.rs:216` (khép 100% `#12` = **`9/9` VS3**), nối ngay **Sóng 103 (`ST-412a..d`)** hoàn tất toàn bộ Pha 3 `ADR-013`/`ADR-014` → sẵn sàng cắt **`v2.0.0-beta.1`**. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0`, `ST-411e` chốt **9/9** mục VS3), QUEUE **749 hàng** (`R44` 42 báo cáo).

## 2. Hành lang Liên hoàn `ST-411e` + Sóng 103 trên `origin/track/v2.0` (`VD-481`)

> Runbook chi tiết: [`agent/JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Chốt S102** | **`ST-411e`** (vá 15 dòng `Value::Fn`/`Value::Enum` `gc.rs:216` + siết `drop(env_cl)`/`drop(c)` + `collect()` cuối `vis-vm`) | **READY** | Khép dứt điểm 100% `#12` (**9/9** nợ `chuyển VS3`). |
| **`track/v2.0` · Sóng 103** | **`ST-412a`** (`ADR-013` Pha 3 `#118`: Ed25519 fail-closed HTTPS + chống hạ cấp + Checksum DB `VIS_SUMDB_URL`) | **READY** | `sumdb.rs`, `[trust].keys`, `VIS_PKG_KEYS`, `--offline`, `VS0708`, mock tests. |
| **`track/v2.0` · Sóng 103** | **`ST-412b`** (`ADR-014` Pha 3A: `VIS_PLUGIN_ABI_V2 = 2` + `stream[T]` kéo lười giữ `Value` 32B) | **READY** | `PluginValue::Set`/`PluginSpan`, `VisStream` `.map`/`.filter`/`.take`/`.skip`/`.collect`/`.count`/`.first`, parity interp ≡ VM. |
| **`track/v2.0` · Sóng 103** | **`ST-412c`** (`ADR-014` Pha 3B: `dyn Trait` đa hình động 0 `unsafe` giữ `Value` 32B) | **READY** | Soft-keyword `dyn <Trait>`, `Type::DynTrait`, `Value::Dyn`, kiểm tĩnh `VS0412`, `list[dyn Show]` & trait người dùng, parity interp ≡ VM. |
| **`track/v2.0` · Sóng 103** | **`ST-412d`** (`ADR-014` Pha 3C: `vis migrate` + `docs/MIGRATION-v1-to-v2.md` + trọn 7/7 cổng) | **READY** | `vis migrate [--dry-run] [--write] [--json]` idempotent, `BLOCK_COUNT = 31` (0 khối `vis` trong docs), xanh 7/7 cổng gồm `psvn` → **DỪNG CỨNG trình A0 cắt `v2.0.0-beta.1`**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.



