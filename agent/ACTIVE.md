<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (**`v1.0.0` GA ĐÃ PHÁT HÀNH**, `VD-446`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-446`** ký GO Q1–Q6 Sóng 79, cắt & đẩy tag annotated **`v1.0.0` GA**) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd446.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd446.md), [`JOURNAL/tag-v100.md`](JOURNAL/tag-v100.md) · Hợp đồng `1.x` (hiệu lực GA): [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Nâng cấp: [`docs/MIGRATION-v06-to-v1.md`](../docs/MIGRATION-v06-to-v1.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — **`v1.0.0` GA ĐÃ PHÁT HÀNH** (`VD-446`, 2026-12-01)

- **Tag mới nhất**: **`v1.0.0`** (annotated, trên commit `[ST-00]` `VD-446`, `H_code` đồng nhất 100% với `015bcd18` — 0 byte mã đổi; tag trước `v1.0.0-rc1` @ `efec1e91`, `v0.6.0` @ `1cbaa38`).
- **`ST-309`**: **`DONE`** (`VD-439`). **0 lỗi P0/P1 mở**.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, 0 cạnh cấm) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS (**0 tệp > 1.000 dòng**, max `vm_frame.rs` 958); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch** (khoá trong [`bin/vis-dev`](../bin/vis-dev)); `BLOCK_COUNT = 31` (`doc-examples` OK).
- **Pre-Freeze 3-OS Lượt 1 duy nhất trên `H_code 1.0.0` (`ST-390c` / `VD-445`)**: Linux `ps` **4.002/4** (`exit 0`, `release: OK`, staging `./bin/vis-release` thật `vis` 12.071.712 B + `SHA256SUMS` 3/3 OK, `vis --version == vis 1.0.0`), macOS `mps` **3.973/3** (`exit 0`, `release: OK`), Windows `psvn` **3.916/3** (`exit 0` lượt 1, `release: OK` **0 mục sai**, **0 flake `10053`**); WASI `400×2` / sem `390/390`; `vis-diff 100k lech=0`; `./test/csv-join-smoke.sh` **22/22**; smoke `st309_fuzz_verify` 200k + `fuzz_mutate` 5p **1.256.990 ca `vi_pham=0`** + `worker_leak_it` 2/2 + `landlock` 20/20 + `security_it` **79/79**; bench yên tĩnh tuần tự (`loadavg 0,12..0,48`) **0/10 ca vi phạm Q4**.
- **Sổ nợ [`SO-NO.md`](SO-NO.md)**: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**. Báo cáo mới nhất: **`R43-viscript.{md,json}`** (PASS, **41 báo cáo / 660 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-419` §2 + `VD-434` Q4 + `VD-439` Q4 + `VD-444` §2 + `VD-446`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: mọi phát hành `1.x` (`1.0.z`, `1.1.0`, …) là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit CLI `0/1/2/101/130`, `cap[*]`.
2. **Mọi mục từ danh sách `v1.1+`/VS3 phải có ADR được A0 phê duyệt** trước khi chạm mã sản phẩm hoặc SPEC.
3. **Luật 2 Pha cho Sóng Bump / Pre-Freeze (`VD-444` §2)**: Pha 1 merge xong lên `main` → Pha 2 mới chạy 3-OS/bench/báo cáo trên đúng `H_code` cuối.
4. **CẤM chạy bench (`vis-bench`) đồng thời với gate/fuzz trên cùng máy `ps`** (`VD-439` Q4); bench luôn chạy tuần tự khi `loadavg < 2,0`.
5. **CẤM VS3-HOLD lặp / rustdoc tay / đuổi hash `HEAD`** (`VD-419` §2).

## 3. Lộ trình Hậu GA — Track **`v1.1.0`** (ADR-Gated, SemVer `1.x` Additive-Only)

- Mục tiêu trọng tâm `v1.1.0` (chọn lọc ROI cao nhất, 0 phá vỡ `1.0`):
  1. **`#31` `vis.lock` parent-walk** an toàn có biên (`.git` / `$HOME` / trần 8 bậc, giữ `LOCK_PHIEN_BAN = 2`).
  2. **Worker envelope `P2b-4b`** (profile & ADR-002 hướng tới `≤ 1,8×` W=1, 0 đổi API/VBC1, 0 `unsafe`).
  3. **`cmd` tự sinh `--help`/`-h`** + trường tuỳ chọn `deps` (`#119`) trong `vis.lock` + đánh giá `set[T]` thật (ADR-003).

## 4. Danh sách HOÃN sang **`v1.1+` / VS4** (ADR-gated)

- 16 mục VS3 trong [`SO-NO.md`](SO-NO.md) (`#12`, `#33`, `#43`, `#71`, `#72`, `#83`, `#109a`, `#113`–`#120`, `#127`, `#143`).
- `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (baseline **4002**, đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
