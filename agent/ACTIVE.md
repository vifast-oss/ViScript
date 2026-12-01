<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` + `track/v1.2` vá `ST-397d` & Sóng 87 E2E `v1.2.0`, `VD-460`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-460`** nghiệm thu `ST-397a`/`c` `DONE`, bắt 4 lỗi nghiêm trọng `ST-397b` ⇒ `ST-397d` & mở **Sóng 87 `ST-398a`** trên nhánh cách ly **`track/v1.2`**) · **Runbook hiện hành (`track/v1.2`)**: [`JOURNAL/huong-dan-song87-v12.md`](JOURNAL/huong-dan-song87-v12.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Hai Trục Song song An toàn (`VD-457` → `VD-460`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — Nhánh cách ly `track/v1.2` (CHẠY NGAY trên `ps` + kiểm chéo `psvn` — CẤM merge `main` trước tag `v1.1.0`)**:
  - **Sóng 84 (`ST-395a..d`) = `DONE` 4/4** · **Sóng 85 (`ST-396a..c`) = `DONE` 3/3** · **Sóng 86**: `ST-397a` (`gzip`) = **`DONE`**, `ST-397c` (`pool.rs = 687 ≤ 700`) = **`DONE`**, `ST-397b` (async keep-alive) chờ vá 4 lỗi A0 bắt được ở **`ST-397d`**.
  - Mở **Sóng 87 (`ST-398a`)**: bộ E2E liên chuỗi toàn bộ tính năng `v1.2.0` (`cli_it/v12_e2e.rs`) + WASI `400×2` + `csv-join-smoke 22/22` + `psvn` Windows; sau khi nghiệm thu, **A0** sẽ trực tiếp đồng bộ `SPEC.md` §12, đóng 6 mục VS3 trong `SO-NO.md` (`202/9`) và biên soạn `ADR-007` (LSP v2 cho `v1.3.0`).
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE trên `track/v1.2`: **691 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-460`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly nhánh tuyệt đối (`VD-457`..`VD-460`)**: `main` đóng băng tại `176926ba` (`H_code 1.1.0 = f42c6c08`); mọi mã `ST-397d` + `ST-398a` **CHỈ đẩy lên `origin/track/v1.2`**, **CẤM** push/merge vào `main` trước khi A0 cắt tag `v1.1.0`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0`).

## 3. Kế hoạch Đang Mở — `ST-397d` & Sóng 87 (`ST-398a`) trên `track/v1.2`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.2`** *(chạy NGAY)* | **W0 · `ST-397d`** *(`READY`)* | `vis-http/src/{header,async_http}.rs`, `net_pkg_it/http_v12.rs` | **Vá 4 lỗi nghiêm trọng `ST-397b` (`VD-460`)**: không xoá `pool_key` trong `dat_lai_sau_chuyen_huong`; gọi `host.note_handle` khi lấy từ pool; thống nhất 3 nhánh retry stale qua `st.dong(host)` + `dat_lai_sau_chuyen_huong()` (chống rò socket & treo EOF); bật keep-alive cho `Head`; thêm `nen_gzip` thuần Rust bỏ `python3`; siết test `http_v12` khẳng định chính xác `"r1\nr2\n"` / `"c1\nc2\n"` / `"s1\ns2\n"` trên server ≥ 2 kết nối. Xem [`JOURNAL/huong-dan-song87-v12.md`](JOURNAL/huong-dan-song87-v12.md) §1. |
| **`track/v1.2`** *(chạy NGAY)* | **W1 · `ST-398a`** *(`READY`)* | `vis-cli/tests/{cli_it.rs,cli_it/v12_e2e.rs}` | **Sóng 87 E2E tích hợp `v1.2.0`**: ≥ 3 ca liên chuỗi `yanked`→`pkg add`→`tree`→`verify`→`run --vm --audit-caps`+tráo `.vbc`+`--sandbox-check --strict-caps` (R8 39/40) + WASI `400×2` + `csv-join-smoke 22/22` + `psvn` Windows. Xem §2. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13) → A0 cắt tag `v1.1.0` rồi merge `track/v1.2`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–88 · trên `track/v1.2`)*: **Sóng 84 `DONE`** → **Sóng 85 `DONE`** → **Sóng 86** (`ST-397a/c DONE`, vá `ST-397d` cho `ST-397b`) → **Sóng 87 `READY`** (`ST-398a` E2E + A0 đồng bộ `SPEC.md`/`SO-NO.md` + `ADR-007`) → **Sóng 88** (Pre-Freeze `v1.2.0`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`std.crypto`/`std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/196/15/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
