<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-482` · **Sóng 102 `DONE` 100% (`cc8bd956`, `9/9` Nợ `chuyển VS3` Đóng Sạch!) · Mở Sóng 103A `ST-412a..b` → Sóng 103B `ST-412c..d` Tiền `v2.0.0-beta.1`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Trạng thái 2 Trục Nhánh (`VD-482`)

| Trục / Nhánh | Mốc | Trạng thái | Tóm tắt |
|---|---|---|---|
| **`main` (`1.4.x`)** | Tag **`v1.4.1`** (`5c57c8b4`) + Release sống | **ỔN ĐỊNH · HOÀN TẤT 100%** | GitHub Release **`v1.4.1`** sống đủ 9 asset Linux/Windows (`releases/tag/v1.4.1`), giữ bất biến cho dòng `1.x`. |
| **`track/v2.0` (VS4)** | `2.0.0-alpha.1` (`cc8bd956`) | **SÓNG 102 `DONE` 100% (`9/9` VS3!) → MỞ SÓNG 103A (`ST-412a..b`)** | `ST-411e` (`cc8bd956`: `with_node_values()` không clone, soundness `Value::Fn`/`Value::Enum`, 7/7 GC tests PASS, `ps` `gate --fast` PASS) chính thức khép trọn **Sóng 102 (`ADR-012`) & `9/9` nợ `chuyển VS3` (`#12` đóng sạch!)**. Tách Sóng 103 thành 2 chặng gọn: **Sóng 103A (`ST-412a..b`)** → kiểm toán giữa chặng → **Sóng 103B (`ST-412c..d`)** → cắt **`v2.0.0-beta.1`**. |

- **Kiến trúc & Chất lượng hiện hành**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `size_of::<Value>() == 32`, `SO-NO` = **`0/202/9/3/1 = 215`** (`1.x`; trên `track/v2.0` **9/9 mục `chuyển VS3` đã đóng sạch 100%**!), QUEUE **749 hàng** (`R44` 42 báo cáo).

## 2. Sóng 103 Đang mở trên `origin/track/v2.0` (`VD-482` — Chạy Sóng 103A Trước)

> Runbook chi tiết: [`agent/JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md`](JOURNAL/huong-dan-song103-pha3-beta1-track-v20.md)

| Nhánh / Sóng | Luồng / Task | Trạng thái | Ghi chú |
|---|---|---:|---|
| **`track/v2.0` · Sóng 103A (chạy NGAY)** | **`ST-412a`** (`ADR-013` Pha 3 `#118`: Ed25519 fail-closed HTTPS + chống hạ cấp + Checksum DB `VIS_SUMDB_URL`) | **READY** | `sumdb.rs`, `[trust].keys`, `VIS_PKG_KEYS`, `--offline`, `VS0708`, mock tests. |
| **`track/v2.0` · Sóng 103A (chạy NGAY)** | **`ST-412b`** (`ADR-014` Pha 3A: `VIS_PLUGIN_ABI_V2 = 2` + `stream[T]` kéo lười giữ `Value` 32B) | **READY** | `PluginValue::Set`/`PluginSpan`, `VisStream` `.map`/`.filter`/`.take`/`.skip`/`.collect`/`.count`/`.first`, cập nhật `gc.rs` (`Stream` + `Enum`), parity interp ≡ VM → xanh `gate --fast`/`clippy`/`dag`/`rules` → **DỪNG CỨNG trình A0 trước Sóng 103B**. |
| **`track/v2.0` · Sóng 103B (kế tiếp)** | **`ST-412c`** (`ADR-014` Pha 3B: `dyn Trait` đa hình động 0 `unsafe` giữ `Value` 32B) | **READY** | Chạy sau khi A0 nghiệm thu Sóng 103A. |
| **`track/v2.0` · Sóng 103B (kế tiếp)** | **`ST-412d`** (`ADR-014` Pha 3C: `vis migrate` + `docs/MIGRATION-v1-to-v2.md` + trọn 7/7 cổng) | **READY** | Chạy sau `ST-412c`, trọn 7/7 cổng gồm `psvn` → **trình A0 cắt `v2.0.0-beta.1`**. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly tuyệt đối `main` (`1.x`) ↔ `track/v2.0` (`2.0`)**: CẤM merge/push mã `2.0` vào `main`; KHÔNG rewrite tags `v1.0.0`–`v1.4.1` hay `R44`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, giữ `origin/plan/st309-qa@623f3ba5`, đĩa `ps` ≥ 12 GB & `psvn` `C:` ≥ 20 GB.




