<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (Track `v1.1.0` Sóng 83 Pha 2 Pre-Freeze 3-OS, `VD-456`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-456`** chốt `H_code 1.1.0 = f42c6c08` đóng băng tuyệt đối & ban hành hướng dẫn từng bước Sóng 83 Pha 2 — Đợt 2A `ps`+`psvn` chạy ngay, Đợt 2B `mps`+`R44` khi `mps` rảnh) · **Hướng dẫn thực thi**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Lộ trình dài hạn: [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — Đóng băng `H_code 1.1.0` (`f42c6c08`), Thực thi **Sóng 83 Pha 2** (Đợt 2A `ps`+`psvn` chạy ngay → Đợt 2B `mps`+`R44`)

- **Tag mới nhất**: **`v1.0.0`** GA (`VD-446`); workspace hiện tại: **`1.1.0`** (`vis --version == vis 1.1.0`, đủ 2×`Cargo.lock` + `editors/vscode/package.json`, **`H_code 1.1.0` = `f42c6c08` ĐÓNG BĂNG TUYỆT ĐỐI**). **`ST-309` = `DONE`**. **0 lỗi P0/P1 mở**.
- **Nội dung đã chốt & nghiệm thu sạch cho `v1.1.0` (100% SemVer `1.x` Additive-Only)**:
  1. **`#31` `vis.lock` parent-walk an toàn** (`ST-391b`, +12 test, `ADR-001` — **ĐẠT**).
  2. **`cmd` tự sinh `--help` / `-h`** (`ST-392b` + `ST-393b` + `17181b74` + `f42c6c08`, seam `ha_stage` + `hop.rs` `Type::Str` + 8 test E2E interp/VM `cmd_help.rs`, opt-out tĩnh — **ĐẠT**).
  3. **`#119` `GoiKhoa.deps` per-package trong `vis.lock`** (`ST-392c` + `17181b74`, ẩn khi rỗng ⇒ byte-identical `v1.0.0`, giữ **`LOCK_PHIEN_BAN = 2`**, +4 test; đóng `#119` trong `SO-NO.md` ⇒ **`0 mở / 196 đóng / 15 VS3 / 3 không làm / 1 điều hướng = 215`** — **ĐẠT**).
  4. **Nền `ADR-002` `spawn_cpu_batch` (`#[doc(hidden)]`, chưa nối engine)**: `is_parallel` guard + bỏ clone thừa + 2 unit test boards (`3ab21151`, `9feb4d82` — **ĐẠT**); phần nối engine `exec.rs`/`vm/worker.rs` + tách `pool.rs ≤ 700` dời sang Track `v1.2.0`.
  5. **Tài liệu phát hành `v1.1.0` (`ST-394b`)**: **DONE** (`bab7c912` — `CHANGELOG.md`, `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md`).
- **Track `v1.2.0` đã duyệt sẵn ADR**: [`ADR-004`](../docs/adr/ADR-004-http-landlock-v12.md) (`#83` gzip + async keep-alive, `#127` Landlock `ABI::V5`) và [`ADR-005`](../docs/adr/ADR-005-strict-caps-audit-v12.md) (`#43`/`#120`/`#33` `--audit-caps`, kèm số đo corpus thật `conformance` 573/573 & `sem` 518/525) **ĐÃ ĐƯỢC A0 KÝ `ACCEPTED` TỪ `VD-452`** — **CHỈ MỞ MÃ SAU KHI A0 CẮT TAG `v1.1.0`**.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE hiện **679 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-456`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Đóng băng tuyệt đối `H_code 1.1.0 = f42c6c08` (`VD-456`)**: **CẤM** sửa bất kỳ tệp mã nào cho tới khi xong Pha 2 (`ST-394c` + `ST-394d`) trên đúng `f42c6c08`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** và **CẤM viết mã `v1.2.0` (`ADR-004`/`005`) trước khi A0 cắt tag `v1.1.0`**.

## 3. Kế hoạch Sóng 83 — Pre-Freeze 2 Pha **`v1.1.0`** (`ST-394a..d`, QUEUE 679 hàng · Runbook: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md))

| Pha | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **Pha 1** *(đã nghiệm thu)* | **W1 · `ST-394a`** *(`DONE`)* | `pool.rs`, `Cargo.toml`, 2×`Cargo.lock`, `cache.rs`, 2 version tests, `editors/vscode/package.json`, `cmd_help.rs`, `pkg_lock.rs` | **DONE (`VD-455`/`VD-456`, `H_code = f42c6c08`)**: bump `1.1.0` + 2×`Cargo.lock` (gồm `vis-host-wasm`) + re-pin `PHIEN_BAN` (`v110-2026-12-01`) + vá kiểm toán `cmd_help.rs`/`pkg_lock.rs`/`pool.rs`; `vis --version == vis 1.1.0`, `gate --fast` PASS, `vis-diff 100k lech=0`, `clippy` PASS, R8 39/40. |
| **Pha 1** *(đã nghiệm thu)* | **W2 · `ST-394b`** *(`DONE`)* | `CHANGELOG.md`, `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md` | **DONE (`VD-454`, `bab7c912`)**: mục `v1.1.0` trong `CHANGELOG.md`, `README.md` (`1.1.0`), `CHEAT-SHEET-ViScript.md` (`cmd --help`/`-h` `[ĐÃ CÓ]`), `editors/vscode/README.md` (`1.1.0`); `./vis-dev rules` OK, `BLOCK_COUNT = 31`. |
| **Pha 2** *(Đợt 2A `ps`+`psvn` chạy NGAY → Đợt 2B `mps` khi rảnh)* | **W3 · `ST-394c`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*` + `agent/JOURNAL/st394c-prefreeze-v110.md` | **Thực hiện đúng 10 bước tại [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md)** trên `H_code 1.1.0 = f42c6c08`: Đợt 2A (`ps` gate + targets + WASI `400×2` + diff `100k` + staging + `csv-join-smoke` 22/22 + 4 security smoke + `psvn` Windows lượt 1 + bench tuần tự `loadavg < 2,0`) chạy NGAY; Đợt 2B (`mps` macOS lượt 1 + nhật ký `st394c-prefreeze-v110.md`) chạy khi `mps` rảnh. |
| **Pha 2** *(sau Bước 11)* | **W4 · `ST-394d`** *(`READY`)* | `agent/reports/R44-viscript.{md,json}`, `agent/JOURNAL/tag-v110.md` | **Bước 12–13 tại [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md)**: nộp **`R44`** (`check_report.py --n 44` PASS 42/679) + **`tag-v110.md`** (phiếu A0 Q1–Q6 trống), commit **tiếng Việt có dấu**. **DỪNG CỨNG trình A0 ký GO & cắt tag annotated `v1.1.0`.** |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `1.x` Additive)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`).
- **`v1.2.0`** *(Sóng 84–88 · `1.x` Additive · `ADR-004`/`005` đã `ACCEPTED`)*: `#83` gzip + async keep-alive, `#127` Landlock `ABI::V5`, `#43`/`#120`/`#33` `--audit-caps`, `ADR-002` Bước 2 nối engine (`exec.rs`/`vm/worker.rs` + `pool.rs ≤ 700`), `ADR-006` (`#114`, `#118` pha cục bộ, `vis pkg tree`/`verify`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`datetime`/`instant`, `std.crypto`, `std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/196/15/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
