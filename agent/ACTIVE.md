<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (Track `v1.1.0` Sóng 82–83 & Lộ trình Dài hạn `v1.1`–`v2.0`, `VD-450`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-450`** nghiệm thu Sóng 81, tháo HOLD `ADR-002` sang Bước 2, chỉ đạo xử lý 2 nhánh review `st392b-fast`/`st392c-help`, mở **Sóng 82 `ST-393a..c` + `ST-392d`** & uỷ quyền **Sóng 83 `ST-394a..d`** Pre-Freeze 2 Pha `v1.1.0` + `R44`) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd450.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd450.md), [`JOURNAL/quyet-dinh-a0-2026-12-01-vd449.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd449.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Lộ trình dài hạn: [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — Track **`v1.1.0`** (`1.1.0-dev`, Sóng 81 `DONE` 3/4 → Sóng 82 `READY`)

- **Tag mới nhất**: **`v1.0.0`** GA (annotated, `VD-446`); workspace hiện tại: **`1.1.0-dev`** (`vis --version == vis 1.1.0-dev`). **`ST-309` = `DONE`**. **0 lỗi P0/P1 mở**.
- **Sóng 81 (`VD-450`)**: **`ST-392c`** (`#119` `GoiKhoa.deps` per-package, ẩn khi rỗng, `LOCK_PHIEN_BAN = 2`, +3 test, `bfcde4b1`) **DUYỆT SẠCH `DONE`**; **`ST-392a`** (`ADR-002` Bước 1 `4f4e626a`, `pool4_none 15,0 → 3,5 ms` = **-77%**, `1,46×` so với nền W=1 cũ `2,4 ms`) **A0 THÁO HOLD → `DONE` Bước 1**, giao Bước 2 cho `ST-393a`; **`ST-392b`** (`cmd --help`/`-h`, `bfcde4b1`) `DONE` có **3 điểm vá/test giao `ST-393b`**; **`ST-392d`** (SPEC + `ADR-004`) chạy làm luồng W4 Sóng 82.
- **Sóng 82 (đang chạy)**: **`ST-393a` DONE** (commit `f8a0cd3f` — cherry-pick `4f4e626a` + OutcomeBoard 1-lần + tách `worker/fast.rs` (`pool.rs` 963 dòng) + cmdsig blank line + stage.rs over-scan fix; OutcomeBoard publish trong FastBatch; gate PASS, `vis-diff 100k lech=0`, clippy PASS; `st392b-fast`/`st392c-help` đã xoá). **`ST-393b` DONE** (commit `8afcd3f7` — cmdsig blank line + stage.rs over-scan fix + hop.rs last_stage_ty ưu tiên Str + 8 E2E tests; gate PASS, diff 100k lech=0). **`ST-393c`/`ST-392d`** đang `READY`.
- **Lệnh dọn nhánh BẮT BUỘC (`VD-288`, `VD-450` §1)**:
  - **`st392b-fast`**: **CHỈ `git cherry-pick 4f4e626a`** (CẤM `git merge` vì chứa commit `deps` cũ `97948cb8`/`fd1861ea`), rồi xoá nhánh cục bộ & trên `origin`.
  - **`st392c-help` (`23d76f62`)**: **CẤM MERGE** (thiết kế cũ sửa `cli/run_cmd.rs` đã lỗi thời), xoá ngay cục bộ & trên `origin`.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS (**0 tệp > 1.000 dòng**); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; baseline gate **`4022`** (`bfcde4b1`), `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (PASS, QUEUE hiện **671 hàng**); sổ nợ **`SO-NO.md`** hiện `215 = 0/195/16/3/1` (sẽ cập nhật `196 đóng / 15 VS3` ở `ST-393c`).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-450`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Tách commit tuyệt đối (`VD-279`)**: commit `[ST-###]` chỉ chứa mã/test; commit `[ST-00]` chỉ chứa `agent/**`/tài liệu quản trị (KHÔNG gộp như `bfcde4b1`, không ghi đè mất nội dung `ACTIVE.md`).
3. **Luật 2 Pha Pre-Freeze (`VD-444` §2)**: Pha 1 merge bump/docs lên `main` trước → Pha 2 mới chạy tuần tự 3-OS/bench/`R<n>` trên đúng `H_code` cuối.
4. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
5. **ADR-gated & Cấm lặp (`VD-419` §2)**: chỉ viết mã khi ADR ở trạng thái `ACCEPTED`; cấm VS3-HOLD lặp / rustdoc tay / đuổi hash `HEAD`.

## 3. Hành lang Tự trị Hoàn tất **`v1.1.0`** (**Sóng 82** → **Sóng 83 `R44`**, Dừng trước tag `v1.1.0`)

| Sóng | Luồng / Task | Phạm vi tệp (disjoint 100%) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **82** | **W1 · `ST-393a`** | `vis-runtime/src/worker/{mod,pool,fast}.rs`, `vis-interp/src/rt/exec.rs`, `vis-vm/src/vm/worker.rs`, `vs3_worker_eval_p2b_overhead.rs`, test worker | **`ADR-002` Bước 2**: **CHỈ cherry-pick `4f4e626a`** + xoá `st392b-fast`; tách `worker/fast.rs` (`pool.rs ≤ 700`); sửa `OutcomeBoard` publish đúng 1 lần khi `Some`; nối `spawn_cpu_batch` ở `exec.rs` & `vm/worker.rs`; đo tuần tự `loadavg < 2,0`: KPI **`P2B_BATCH W=4/W=1 ≤ 1,8×`** (trượt ⇒ HOLD trung thực tầng engine, 0 `unsafe`/`Box::leak`), `worker_leak_it`/`st317b`/`st317a_f2_budget`/`vs3_worker_frame` PASS, `gate --fast` + `vis-diff 100k lech=0`. |
| **82** | **W2 · `ST-393b`** | `crates/vis-hir/src/cmdsig.rs`, `crates/vis-types/src/lower/cmd/stage.rs`, `crates/vis-cli/tests/cli_it/**` (R8 **39/40**) | **Vá 3 điểm `ST-392b` + E2E**: bỏ `out.push('\n')` thừa `cmdsig.rs:393`; sửa `stage.rs:181-208` chỉ quét con trực tiếp (bỏ `CmdGroup`/`CmdClosure`/`CmdFlag` value); thêm **≥ 8 ca E2E** interp + VM (`cmd --help`/`-h`, tham số bắt buộc, opt-out `--help`/`--h`, builtin `ls`/`where`, pipe `\| lines`, `echo (foo --help)`, `-- --help`, ngoại chương trình); **xoá `st392c-help` (CẤM merge)**; `gate --fast` + `vis-diff 100k lech=0`. |
| **82** | **W3 · `ST-393c`** | `crates/vis-cli/tests/net_pkg_it/**` (R8 **39/40**), `agent/SO-NO.md`, `docs/adr/ADR-005-strict-caps-audit-v12.md` | **E2E `v1.1.0` + `#119` + `ADR-005`**: test đa chặng `A → B → C` `GoiKhoa.deps`, khẳng định gói 0 deps byte-identical `v1.0.0`, kết hợp `#31` parent-walk + `GoiKhoa.deps`, WASI smoke; đóng **`#119`** ở `SO-NO.md` (`196 đóng / 15 VS3`, R5 PASS); soạn **`ADR-005`** (`PROPOSED` cho `#33`/`#43`/`#120` opt-in, không chạm `docs/README.md`); `gate --fast`. |
| **82** | **W4 · `ST-392d`** | `docs/SPEC.md`, `docs/adr/ADR-004-http-landlock-v12.md`, `docs/README.md` | **SPEC `v1.1.0` + `ADR-004`**: cập nhật `docs/SPEC.md` (`#31` parent-walk + §12 `cmd --help`/`#119`, giữ `BLOCK_COUNT = 31` & R10); soạn **`ADR-004`** (`PROPOSED` cho `#83` HTTP keep-alive/gzip/TLS & `#127` Landlock `ABI::V5`, 0 `unsafe`, R6 sạch); cập nhật `docs/README.md` (`ADR-004`/`005`); `doc-examples` (31) + `rules` + `gate --fast`. |
| **83** *(tự mở)* | **`ST-394a..d`** *(Luật 2 Pha)* | **Pha 1**: `ST-394a` bump `1.1.0` + re-pin cache; `ST-394b` `CHANGELOG`/`README`/`CHEAT-SHEET`/`vscode` → merge `main`. **Pha 2 (tuần tự)**: `ST-394c` 3-OS lượt 1 + staging `bin/vis-release` + `SHA256SUMS` + WASI + bench yên tĩnh; `ST-394d` `R44` + `tag-v110.md` | **DỪNG CỨNG sau Sóng 83 (`R44`)** trình Agent 0 ký cắt tag **`v1.1.0`** và phê duyệt **`ADR-004`/`ADR-005`** mở Track **`v1.2.0`** (Sóng 84–88). **KHÔNG tự tag**, **KHÔNG viết mã `ADR-004`/`005` trước khi A0 ký `ACCEPTED`**. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `1.x` Additive)*: `#31` parent-walk (`DONE`), `P2b-4b` (`ADR-002` Bước 2), `cmd --help` (`ADR-003` A), `#119` `GoiKhoa.deps` (`ADR-003` B).
- **`v1.2.0`** *(Sóng 84–88 · `1.x` Additive)*: `ADR-004` (`#83`, `#127`), `ADR-005` (`#43`, `#120`, `#33` opt-in), `ADR-006` (`#114`, `#118` pha cục bộ, `vis pkg tree`/`verify`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`datetime`/`instant`, `std.crypto`, `std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (baseline ≥ **4022**, đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
