<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-469` · **Sóng 97 Đánh bóng Thực chiến `v1.4.0` `ST-406a..c`** trên **`track/v1.4`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Bốn Nhánh `1.x` Cách ly Fast-Forward (`VD-457` → `VD-469`)

| Nhánh | Mốc | Trạng thái | Tóm tắt bàn giao |
|---|---|---|---|
| **`main`** | **`v1.1.0`** | **ĐÓNG BĂNG (`176926ba`)** · chờ `mps` Đợt 2B | `#31` `vis.lock` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps`; Đợt 2A (`ps`+`psvn`) PASS 9/9. |
| **`track/v1.2`** | **`v1.2.0`** | **100% DONE & ĐÓNG BĂNG (`0f920703`)** | `ADR-004`/`005`/`006`, `SPEC.md`, `SO-NO.md` (`202/9`). Fast-forward sạch trên `main`. |
| **`track/v1.3`** | **`v1.3.0`** | **100% DONE & ĐÓNG BĂNG (`2602cfb5`)** | `ADR-007`/`008`/`009`/`010`, `API-STD` 176, `SPEC.md`, `MIGRATION-v1-to-v13.md`. Fast-forward sạch trên `track/v1.2`. |
| **`track/v1.4`** | **`v1.4.0`** | **Sóng 94–96 `DONE` · Mở Sóng 97 Đánh bóng (`VD-469`)** | `ADR-011` **`visup`** (`24 crate / 5 tầng`, `R8 = 40/40`, `SPEC.md` §9.11, `docs/VISUP.md`); Sóng 97 (`ST-406a..c`) hoàn thiện tải mạng `install.sh`/`install.ps1`, triệt `ETXTBSY`, `VISUP_CA_CERT` + test TLS `rustls`, `show`/`list --json` & chạy `install.ps1` thật trên `psvn`. |

- **Kiến trúc & Chất lượng**: **24 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 40/40**, `BLOCK_COUNT = 31`, `API-STD` = **176**, `API-CODES` = **56**, `SO-NO` = **`0/202/9/3/1 = 215`**, đĩa `ps` 15 GB trống, QUEUE **722 hàng**.

## 2. Hành lang Tự trị Đang Mở — Sóng 97 Đánh bóng `v1.4.0` (`ST-406a..c`) trên `track/v1.4`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.4`** *(tự trị 1/3)* | **W1 · `ST-406a`** *(`READY`)* | `install.sh`, `install.ps1`, `test/visup/install_test.sh`, `docs/VISUP.md` | Hoàn thiện tải mạng thật kèm xác thực SHA-256 bắt buộc (`curl`/`wget` & `Invoke-WebRequest`/TLS 1.2, `channel-<ch>.json`, `--url`/`--sha256`), test mock HTTP cục bộ (bản cụ thể, kênh `stable`, tamper bị từ chối). Xem [`JOURNAL/huong-dan-hanh-lang-v14-song97-danh-bong.md`](JOURNAL/huong-dan-hanh-lang-v14-song97-danh-bong.md) §1. |
| **`track/v1.4`** *(tự trị 2/3)* | **W2 · `ST-406b`** *(`READY`)* | `crates/vis-up/src/net.rs`, `crates/vis-up/tests/{visup_it.rs,visup_it/*.rs}` | Triệt tiêu 100% race `ETXTBSY` bằng `RwLock` (10/10 lượt song song không `--test-threads=1`); bổ sung `VISUP_CA_CERT` PEM root CA (dưới `net-sig`, 0 crate mới) & test HTTPS TLS `rustls` thật cục bộ (CA tin cậy PASS, CA lạ bị chặn, redirect `https→http` bị chặn trên TLS thật). Xem §2. |
| **`track/v1.4`** *(tự trị 3/3)* | **W3 · `ST-406c`** *(`READY`)* | `crates/vis-up/src/cli.rs`, `visup_it/store_cli.rs`, `docs/VISUP.md` | Thêm `visup show --json` & `visup list --json` (opt-in, 0 đổi mặc định) + chạy `install.ps1` PowerShell thật trên Windows `psvn` + xanh trọn cổng `ps` (5× song song + `gate --fast` + `vis-targets --wasm` + `diff 100k lech=0`) & `psvn` (`DIRTY=0`). Xem §3–4. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `R44`, `tag-v110.md` | Khi `mps` rảnh chạy Đợt 2B → cắt tag `v1.1.0` → lần lượt ghép fast-forward `v1.2` → `v1.3` → `v1.4`. |

## 3. Luật Cứng Vĩnh viễn

- **Cách ly 4 nhánh**: `main` (`176926ba`), `track/v1.2` (`0f920703`), `track/v1.3` (`2602cfb5`) **ĐÓNG BĂNG**; chỉ push lên `origin/track/v1.4`.
- **Commit tiếng Việt có dấu UTF-8** (`VD-453`), tách `[ST-###]` khỏi `[ST-00]` (`VD-279`), **0 `unsafe`**, **0 dep Cargo ngoài mới**, **R8 = 40/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, `BLOCK_COUNT = 31`, đĩa `ps` ≥ 12 GB, **CẤM tự cắt `git tag`**.
