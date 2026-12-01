<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (Track `v1.1.0` Sóng 81–83 & Lộ trình Dài hạn `v1.1`–`v2.0`, `VD-449`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-449`** duyệt `ADR-002`/`ADR-003` kèm hiệu đính kỹ thuật, ban hành [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) 4 chân trời `v1.1.0 → v2.0.0`, mở **Sóng 81 `ST-392a..d`** & uỷ quyền hành lang tự trị Sóng 82–83 tới Pre-Freeze `v1.1.0` + `R44`) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd449.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd449.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Lộ trình dài hạn: [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — Track **`v1.1.0`** (`1.1.0-dev`, Sóng 80 `DONE` → Sóng 81 `READY`)

- **Tag mới nhất**: **`v1.0.0`** GA (annotated, `VD-446`); workspace hiện tại: **`1.1.0-dev`** (`ST-391a` / `VD-448`, `vis --version == vis 1.1.0-dev`). **`ST-309` = `DONE`**. **0 lỗi P0/P1 mở**.
- **Sóng 80 (`DONE` 4/4, `VD-448`)**: mở `1.1.0-dev` + cache re-pin (`ST-391a`), **`#31` `vis.lock` parent-walk** theo `ADR-001` với +12 test trong aggregator (`ST-391b`, gate 4.014 trên nhánh riêng / baseline gộp ≥ 4.002), profile yên tĩnh `load 1.48` & **`ADR-002`** (`ST-391c`), **`ADR-003`** (`ST-391d`).
- **Phê duyệt ADR (`VD-449`)**: **`ADR-002`** (`ACCEPTED`, 2 bước có HOLD cứng), **`ADR-003`** (`ACCEPTED` có 2 hiệu đính bắt buộc tại §7: A dùng `vis_hir::cmdsig::help_text` + `lower/cmd/stage.rs::ha_stage`; B dùng `GoiKhoa.deps` tuỳ chọn trong `packages[]` ẩn khi rỗng, giữ `LOCK_PHIEN_BAN = 2`; C giữ `set{…} = list[T]` suốt `1.x`, hoãn `set[T]` sang `v2.0.0`/VS4).
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS (0 tệp > 1.000 dòng); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch** (khoá trong [`bin/vis-dev`](../bin/vis-dev)); `BLOCK_COUNT = 31`; **Sổ nợ [`SO-NO.md`](SO-NO.md)**: `215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng`; báo cáo mới nhất **`R43`** (PASS, 41 báo cáo / QUEUE hiện **668 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-449`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **ADR-gated**: mọi mục trong [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) phải có ADR ở trạng thái `ACCEPTED` trước khi viết mã sản phẩm.
3. **Luật 2 Pha Pre-Freeze (`VD-444` §2)**: Pha 1 merge bump/docs lên `main` trước → Pha 2 mới chạy tuần tự 3-OS/bench/`R<n>` trên đúng `H_code` cuối.
4. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
5. **CẤM VS3-HOLD lặp / rustdoc tay / đuổi hash `HEAD`** (`VD-419` §2).

## 3. Hành lang Tự trị Track **`v1.1.0`** (**Sóng 81 `ST-392a..d`** → Sóng 82 → Sóng 83 `R44`, Dừng trước tag `v1.1.0`)

| Sóng | Luồng / Task | Phạm vi tệp (disjoint 100%) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **81** | **W1 · `ST-392a`** | `crates/vis-runtime/src/worker/pool.rs` (+ `ctx.rs`), `vs3_worker_eval_p2b_overhead.rs`, test con worker | **`ADR-002` Bước 1 (`CpuPure` envelope)**: thêm `#[doc(hidden)] pub fn spawn_cpu_batch` (0 `unsafe`, 0 đổi API/VBC1), unit test slots/cancel/`VS0506`/0 leak. Đo tuần tự ở `loadavg < 2,0`: KPI **`pool4_none_fast ≤ 4,3 ms` & `W=4/W=1 ≤ 1,8×`**; trượt ⇒ ghi HOLD trung thực, không đụng engine. `gate --fast` + `vis-diff 100k lech=0`. |
| **81** | **W2 · `ST-392b`** | `crates/vis-hir/src/cmdsig.rs`, `crates/vis-types/src/lower/cmd/stage.rs`, `crates/vis-cli/tests/cli_it/**` (R8 **39/40**) | **`ADR-003` A (`cmd --help`/`-h`, hiệu đính seam `VD-449`)**: hàm thuần `cmdsig::help_text(&CmdSig)` + hạ exact `--help`/`-h` trong `ha_stage` (trước sugar & đối số, tôn trọng opt-out `named` `help`/`h`) thành `HExpr::Lit(Str(...))` (`last_stage_ty = Type::Str`). Parity interp+VM+WASI, pipe `\| lines`, ngoại chương trình nguyên vẹn. `gate --fast` + `vis-diff 100k lech=0`. |
| **81** | **W3 · `ST-392c`** | `crates/vis-loader/src/lock_meta.rs`, `crates/vis-pkg/src/pkg/khoa.rs`, `crates/vis-cli/tests/net_pkg_it/**` (R8 **39/40**) | **`ADR-003` B (`#119` `vis.lock` `deps`, hiệu đính schema `VD-449`)**: thêm `GoiKhoa.deps: BTreeMap<String, String>` tuỳ chọn trong từng phần tử `packages[]` (điền từ `GoiCai.deps`, ẩn khi rỗng ⇒ 0 deps byte-identical `v1.0.0`, giữ **`LOCK_PHIEN_BAN = 2`**). Roundtrip đồ thị đa gói + tương thích 2 chiều `1.0 ↔ 1.1`. `gate --fast` + `vis-diff 100k lech=0`. |
| **81** | **W4 · `ST-392d`** | `docs/SPEC.md` (chỉ phần `#31`), `docs/adr/ADR-004-http-landlock-v12.md` (mới), `docs/README.md` | Đồng bộ `SPEC.md` cho **`#31` parent-walk** đã landed (`ST-391b`, giữ `BLOCK_COUNT = 31` & R10) + soạn **`ADR-004`** (`PROPOSED` cho `v1.2.0`: `#83` HTTP keep-alive/gzip/TLS & `#127` Landlock `ABI::V5` `IOCTL_DEV`, đối chiếu mã thật, R6 sạch). `doc-examples` (31) + `rules` + `gate --fast`. |
| **82** *(tự mở)* | **`ST-393a..d`** | Engine `exec.rs`/`vm/worker.rs` (hoặc fallback test nếu W1 HOLD), E2E `1.0↔1.1`, `SPEC.md` §12 + `SO-NO.md` (`#119`), `ADR-005` | **W1**: `ADR-002` Bước 2 (`P2B_BATCH ≤ 1,8×`, `vis-diff 100k lech=0`) *nếu `ST-392a` đạt `≤ 1,8×`*, hoặc fallback gia cố E2E/WASI nếu HOLD. **W2**: E2E liên phiên bản `v1.1.0`. **W3**: đồng bộ `SPEC.md` §12 + đóng `#119` (`16 → 15 VS3`). **W4**: soạn `ADR-005` (`PROPOSED` cho `#33`/`#43`/`#120` opt-in). |
| **83** *(tự mở)* | **`ST-394a..d`** *(2 Pha)* | Pha 1 bump `1.1.0` + docs → Pha 2 3-OS lượt 1 + WASI + bench yên tĩnh + `R44` + `tag-v110.md` | Tuân thủ tuyệt đối **Luật 2 Pha `VD-444` §2**. **DỪNG sau Sóng 83 (`R44`)** trình A0 cắt tag **`v1.1.0`** và duyệt `ADR-004`/`ADR-005` mở track **`v1.2.0`**. **KHÔNG tự tag**, **KHÔNG viết mã `ADR-004`/`005` trước khi A0 ký `ACCEPTED`**. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `1.x` Additive)*: `#31` parent-walk (`DONE`), `P2b-4b` (`ADR-002`), `cmd --help` (`ADR-003` A), `#119` `GoiKhoa.deps` (`ADR-003` B).
- **`v1.2.0`** *(Sóng 84–88 · `1.x` Additive)*: `ADR-004` (`#83`, `#127`), `ADR-005` (`#43`, `#120`, `#33` opt-in), `ADR-006` (`#114`, `#118` pha cục bộ, `vis pkg tree`/`verify`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`datetime`/`instant`, `std.crypto`, `std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (baseline ≥ **4002**, đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
