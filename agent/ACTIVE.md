<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` + `track/v1.2` Sóng 86 `ADR-004 #83` & `pool.rs ≤ 700`, `VD-459`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-459`** nghiệm thu chốt **Sóng 84 `DONE` 4/4** & **Sóng 85 `DONE` 3/3**, mở **Sóng 86 `ST-397a..c`** trên nhánh cách ly **`track/v1.2`**) · **Runbook hiện hành (`track/v1.2`)**: [`JOURNAL/huong-dan-song86-v12.md`](JOURNAL/huong-dan-song86-v12.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Hai Trục Song song An toàn (`VD-457` → `VD-459`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — Nhánh cách ly `track/v1.2` (CHẠY NGAY trên `ps` + kiểm chéo `psvn` — CẤM merge `main` trước tag `v1.1.0`)**:
  - **Sóng 84 (`ST-395a..d`) = `DONE` 4/4** (`ADR-005` trọn bộ + `ADR-004 #127` Landlock `ABI::V5`) · **Sóng 85 (`ST-396a..c`) = `DONE` 3/3** (`ADR-006` `#114` cache `source_hash` + `#118` pha 1 `yanked`/`vis pkg tree`/`verify`), xanh 100% cả `ps` Linux + `psvn` Windows.
  - Mở **Sóng 86 (`ST-397a..c`)**: hoàn tất khối mã cuối của `v1.2.0` — `ADR-004 #83` (`gzip` chống zip-bomb + async HTTP/1.1 keep-alive pool) & `ADR-002` tách `worker/pool.rs ≤ 700` + dọn 2 nit Sóng 85.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE trên `track/v1.2`: **689 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-459`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly nhánh tuyệt đối (`VD-457`..`VD-459`)**: `main` đóng băng tại `176926ba` (`H_code 1.1.0 = f42c6c08`); mọi mã Sóng 86 (`ST-397a..c`) **CHỈ đẩy lên `origin/track/v1.2`**, **CẤM** push/merge vào `main` trước khi A0 cắt tag `v1.1.0`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0`).

## 3. Kế hoạch Đang Mở — Sóng 86 (`ST-397a..c`) trên `track/v1.2`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.2`** *(chạy NGAY)* | **W1 · `ST-397a`** *(`READY`)* | `vis-http/{Cargo.toml,src/{header,request,client,async_http,tests}.rs}`, `Cargo.lock`, `net_pkg_it.rs`, `net_pkg_it/http_v12.rs` | **`ADR-004` `#83` phần 1 (`gzip`)**: thêm `flate2` (`rust_backend`, thuần Rust, `MIT OR Apache-2.0`), `giai_nen_than` với `take(MAX_HTTP + 1)` chống zip-bomb trên sync H1 + async H1 + H2, gửi `Accept-Encoding: gzip` cho GET, ≥4 unit + ≥3 loopback E2E (`http_v12.rs`, R8 39/40). Xem [`JOURNAL/huong-dan-song86-v12.md`](JOURNAL/huong-dan-song86-v12.md) §1. |
| **`track/v1.2`** *(chạy NGAY)* | **W2 · `ST-397b`** *(`READY`)* | `vis-core/src/reactor/mod.rs`, `vis-host-native/src/async_net/{mod,conn}.rs`, `vis-http/src/async_http.rs`, `net_pkg_it/http_v12.rs` | **`ADR-004` `#83` phần 2 (async HTTP/1.1 keep-alive)**: 3 hàm mặc định `http1_pool_*` trên `FrameReactorBackend`, idle pool TTL 15 s / max 4 ở `AsyncNet` (deregister `mio::Poll` an toàn Windows `10053`), `async_http.rs` gửi `Connection: keep-alive` + retry 1 lần khi socket idle chết, ≥3 E2E tests (`http_v12.rs`). Xem §2. |
| **`track/v1.2`** *(chạy NGAY)* | **W3 · `ST-397c`** *(`READY`)* | `vis-runtime/src/worker/{pool,fast,pool_tests}.rs`, `vis-pkg/src/pkg/lenh.rs`, `vis-loader/src/cache.rs` | **`ADR-002` tách `pool.rs ≤ 700` + 2 nit Sóng 85**: tách `spawn_cpu_batch`/`spawn_shared_batch` sang `fast.rs` và unit tests sang `pool_tests.rs` (`pool.rs` 1056→≤700 dòng, 0 đổi API/hành vi); dọn `da_tham_global`/`_is_last` ở `lenh.rs`, dùng `Option` + lọc `VIS_CACHE_DIR` rỗng ở `cache.rs`; xanh `ps` + `psvn` Windows. Xem §3. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13) → A0 cắt tag `v1.1.0` rồi merge `track/v1.2`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–88 · trên `track/v1.2`)*: **Sóng 84 `DONE`** (`ADR-005` + `#127`) → **Sóng 85 `DONE`** (`ADR-006` `#114`/`#118`) → **Sóng 86 `READY`** (`ADR-004 #83` gzip/async keep-alive + `pool.rs ≤ 700`) → **Sóng 87** (E2E tích hợp, đồng bộ `SPEC.md` §12 + `SO-NO.md`, soạn `ADR-007` LSP v2 cho `v1.3.0`) → **Sóng 88** (Pre-Freeze `v1.2.0`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`std.crypto`/`std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/196/15/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
