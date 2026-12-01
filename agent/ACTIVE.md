<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (Track `v1.1.0` Sóng 82b trên `ps` → Sóng 83 `v1.1.0` Pre-Freeze, `VD-451`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-451`** kiểm toán Sóng 82 `8da0edf9`: duyệt sạch `ST-393b`, bác viết lại `ADR-004`/`ADR-005`, mở **Sóng 82b `ST-393d..g`** chạy ngay trên `ps` trong lúc `mps` bận để khép 4 khoảng hở trước Pre-Freeze `v1.1.0` Sóng 83) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd451.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd451.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Lộ trình dài hạn: [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — Track **`v1.1.0`** (`1.1.0-dev`, Sóng 82b `READY` trên `ps`; `mps` đang bận)

- **Tag mới nhất**: **`v1.0.0`** GA (`VD-446`); workspace hiện tại: **`1.1.0-dev`** (`vis --version == vis 1.1.0-dev`). **`ST-309` = `DONE`**. **0 lỗi P0/P1 mở**.
- **Nghiệm thu Sóng 82 (`VD-451`, `8da0edf9`)**:
  - **Đạt chuẩn**: 2 nhánh `st392b-fast`/`st392c-help` đã xoá trên `origin` (`VD-288`); commit `[ST-###]` tách sạch khỏi `[ST-00]` (`VD-279`); **`ST-393b`** (`8afcd3f7`, vá `cmdsig.rs:393`, `stage.rs` direct-children, `hop.rs` `last_stage_ty` `Type::Str`, +8 E2E `cmd_help.rs`) **DUYỆT SẠCH `DONE`**.
  - **Sóng 82b (đang chạy trên `ps`)**: **`ST-393d` DONE** (cherry-pick `4f4e626a` + OutcomeBoard 1-lần + tách `worker/fast.rs` (pool 963) + cmdsig blank line + stage.rs over-scan fix; gate PASS, diff 100k lech=0, clippy PASS, commit `f8a0cd3f`); **`ST-393e` DONE** (`#119` đóng trong `SO-NO.md` dòng 207 + §8 196/15, commit `a0bc45b8`); **`ST-393f` DONE** (commit `1f0a0fc9`); **`ST-393g` DONE** (commit `06fb81ad`) (`ADR-004`/`ADR-005` đã được A0 viết lại đúng hiện trạng mã, chờ Builder đồng bộ SPEC/README và đo corpus).
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS (0 tệp > 1.000 dòng, `pool.rs` 963 cần giảm ≤ 700); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE hiện **675 hàng**); `SO-NO.md` bảng chính/§8 hiện `0/195/16` (sẽ đóng `#119` ⇒ `0/196/15` ở `ST-393e`).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-451`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **ADR-gated có đối chiếu mã thật**: mọi ADR trước khi A0 duyệt phải có SPDX, R6 sạch, bảng dẫn chứng `tệp:dòng` thật; **KHÔNG viết mã `v1.2.0` trước khi A0 ký `ACCEPTED` và tag `v1.1.0`**.
3. **Luật 2 Pha Pre-Freeze (`VD-444` §2)** & **Tách commit `[ST-###]`/`[ST-00]` (`VD-279`)**.
4. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
5. **CẤM VS3-HOLD lặp / rustdoc tay / đuổi hash `HEAD`** (`VD-419` §2).

## 3. Kế hoạch Ngay trên `ps`: **Sóng 82b (`ST-393d..g`)** → **Sóng 83 (`ST-394a..d`, `v1.1.0` Pre-Freeze)**

| Sóng | Luồng / Task | Phạm vi tệp (disjoint 100%) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **82b** *(chạy ngay trên `ps`)* | **W1 · `ST-393d`** | `crates/vis-runtime/src/worker/{pool,fast}.rs`, `crates/vis-interp/src/rt/exec.rs`, `crates/vis-vm/src/vm/worker.rs`, example/test worker | **`ADR-002` Bước 2 THẬT + R1**: chuyển `spawn_cpu_batch`/runner sang `fast.rs` (**`pool.rs ≤ 700`**); nối `exec.rs:143` & `vm/worker.rs:176` cho lô `CpuPure` (tĩnh, không `SharedBudget`); đo tuần tự `loadavg < 2,0`: KPI **`P2B_BATCH W=4/W=1 ≤ 1,8×`** (trượt ⇒ HOLD trung thực tầng engine, 0 `unsafe`/`Box::leak`); `worker_leak_it`/`st317b`/`st317a_f2_budget`/`vs3_worker_frame` PASS; `gate --fast` + `vis-diff 100k lech=0`. |
| **82b** *(chạy ngay trên `ps`)* | **W2 · `ST-393e`** | `crates/vis-cli/tests/net_pkg_it/**` (R8 **39/40**), `agent/SO-NO.md` | **E2E `v1.1.0` + Sửa đúng `SO-NO.md`**: test đồ thị đa chặng `A → B → C` `GoiKhoa.deps`, khẳng định 0 deps byte-identical `v1.0.0`, kết hợp `#31` parent-walk + `GoiKhoa.deps`, WASI smoke (`vis-wasm-sem`); sửa đúng `SO-NO.md` **dòng `#119` (:207)** `chuyển VS3 → đóng` & **§8 (:422-429)** ⇒ **`0/196/15/3/1 = 215`** (`rules` R5 PASS); `gate --fast`. |
| **82b** *(chạy ngay trên `ps`)* | **W3 · `ST-393f`** | `docs/SPEC.md`, `docs/adr/ADR-004-http-landlock-v12.md`, `docs/README.md` | **SPEC `v1.1.0` + Viết lại `ADR-004`**: cập nhật `docs/SPEC.md` (`#31`, §12:1052 `cmd --help` đã có, §12.1 `#119` đóng ⇒ 15 VS3, giữ `BLOCK_COUNT = 31` & R10); viết lại `ADR-004` (SPDX, R6, dẫn chứng `tệp:dòng` thật: `tls.rs`/`vis-http`/`sandbox.rs`, đúng phạm vi `#83` gzip + `async_http.rs:669` keep-alive & `#127` `ABI::V5` `IOCTL_DEV`, 0 bịa `cap[Net]`); cập nhật `docs/README.md`; `doc-examples` + `rules` + `gate --fast`. |
| **82b** *(chạy ngay trên `ps`)* | **W4 · `ST-393g`** | `docs/adr/ADR-005-strict-caps-audit-v12.md` (không chạm `docs/README.md`), log `/home/ps/vislogs/st393g-*` | **Viết lại `ADR-005` có đo corpus thật**: đối chiếu `tệp:dòng` thật (`vistest/run.rs` đã có `--strict-caps`, `main.rs:24`, `run_cmd.rs:247-262` `#43`); chạy đo thực tế `vis test --strict-caps` trên `test/sem` & `test/conformance` ghi tỷ lệ thật vào `ADR-005`; thiết kế `--audit-caps` additive (giữ default `1.0`, 0 mã lỗi mới); `doc-examples` + `rules` (R6) + `gate --fast`. |
| **83** *(tự mở sau 82b)* | **`ST-394a..d`** *(2 Pha)* | **Pha 1 (chạy ngay trên `ps`)**: `ST-394a` bump `1.1.0` + cache re-pin; `ST-394b` `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode` → merge `main`. **Pha 2 (khi `mps` rảnh)**: `ST-394c` 3-OS lượt 1 + staging `bin/vis-release`/`SHA256SUMS` + WASI + bench yên tĩnh; `ST-394d` `R44` + `tag-v110.md` | **Nếu `mps` đã rảnh**: chạy hết Pha 2 rồi **DỪNG CỨNG** trình A0 cắt tag **`v1.1.0`** & duyệt `ADR-004`/`005`. **Nếu `mps` vẫn bận sau Pha 1**: dừng sạch sau Pha 1 để A0 duyệt trước `ADR-004`/`005` (giữ `main` đóng băng `1.1.0` chờ `mps`; **CẤM** đẩy mã `v1.2.0` trước tag `v1.1.0`). |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `1.x` Additive)*: `#31` parent-walk (`DONE`), `P2b-4b` (`ADR-002`), `cmd --help` (`DONE`), `#119` `GoiKhoa.deps` (`DONE`).
- **`v1.2.0`** *(Sóng 84–88 · `1.x` Additive, chờ A0 duyệt `ADR-004`/`005`)*: `ADR-004` (`#83` gzip + async keep-alive, `#127` Landlock `ABI::V5` `IOCTL_DEV`), `ADR-005` (`#43`/`#120`/`#33` `--audit-caps` opt-in), `ADR-006` (`#114`, `#118` pha cục bộ, `vis pkg tree`/`verify`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`datetime`/`instant`, `std.crypto`, `std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (baseline ≥ **4030**, đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
