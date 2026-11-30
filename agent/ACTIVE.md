<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (Sóng 79 — Chốt Pre-Freeze 3-OS `v1.0.0` GA, `VD-444`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-444`** NO-GO tạm Sóng 78, ban hành Luật 2 Pha Pre-Freeze & mở **Sóng 79 `ST-390a..d`** · trước đó `VD-439` tag `v1.0.0-rc1` & `ST-309 = DONE`, `VD-441` Sóng 77, `VD-443` Sóng 78) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd444.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd444.md), [`JOURNAL/tag-v100.md`](JOURNAL/tag-v100.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — **`Cargo.toml = 1.0.0` đã landed**, Chốt Sóng 79 trước khi cắt Tag **`v1.0.0` GA**

- **Tag mới nhất**: **`v1.0.0-rc1`** (`VD-439` @ `efec1e91`; tag trước `v0.6.0` @ `1cbaa38`). Tag **`v1.0.0` GA** tạm giữ 1 Sóng (Sóng 79) để làm xanh 100% cổng Windows `psvn` và chạy Pre-Freeze trên đúng `H_code 1.0.0`.
- **`ST-309`**: **`DONE`** (`VD-439`). **0 lỗi P0/P1 ở mã lõi** (không cần `v1.0.0-rc2`).
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, 0 cạnh cấm) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS (**0 tệp > 1.000 dòng**, max `vm_frame.rs` 958); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch** (khoá trong [`bin/vis-dev`](../bin/vis-dev)); `BLOCK_COUNT = 31` (`doc-examples` OK).
- **Nền đã đạt tới Sóng 78 (`VD-441`/`VD-443`)**: workspace & `cache::PHIEN_BAN` đã bump **`1.0.0`** (`ST-389a`, `vis --version == vis 1.0.0`, `vis-diff 100k lech=0`); Linux `ps` **4.002/4** (`GATE_RC=0`, `rustdoc: OK`, `release: OK`, staging thật + `SHA256SUMS` OK); macOS `mps` **3.973/3** (`.exit=0`); WASI `400×2` / sem `390/390`; smoke `fuzz_mutate` 5p **1.256.990 ca `vi_pham=0`** + `security_it` 79/79; bench yên tĩnh `ST-389c` (`load 0,48–1,64`) 8/10 ca `0,0%`, `mapbench/vm −3,0%`, `mapbench/interp +1,5%` (= 1 tick, A0 chấp nhận ngưỡng GA `≤ +2,0%`).
- **Sổ nợ [`SO-NO.md`](SO-NO.md)**: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**. Báo cáo mới nhất: **`R42-viscript.{md,json}`** (PASS, 40 báo cáo / 656 hàng).

## 2. Luật Vận hành Vĩnh viễn (`VD-419` §2 + `VD-434` Q4 + `VD-439` Q4/Q7 + `VD-444` §2)

1. **Feature-Freeze `1.x` tới `v1.0.0` GA**: **0 đổi** `crates/*/src/`, `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (1), `LOCK_PHIEN_BAN` (2), `Cargo.toml`.
2. **Luật 2 Pha cho Sóng Bump / Pre-Freeze (`VD-444` §2)**: **CẤM** chạy Pre-Freeze 3-OS / bench / báo cáo cuối song song trên nền cũ trước khi lát sửa mã/script đã merge lên `main` — bắt buộc **Pha 1 merge xong `main` → Pha 2 chạy kiểm chứng trên đúng `H_code` cuối**.
3. **CẤM chạy bench (`vis-bench`) đồng thời với gate/fuzz trên cùng máy `ps`** (`VD-439` Q4): mọi lượt bench chạy **tuần tự** khi `loadavg < 2,0`; ngưỡng GA là `0` ca hồi quy `> +2,0%` (`≤ +2 ms` cho benchmark ngắn).
4. **CẤM mở task `FIX có điều kiện VS3` lặp**, **CẤM `ST-XXXc` rustdoc tay**, **CẤM `ST-XXXd` đuổi hash `HEAD`** (`VD-419` §2).
5. **Chế độ cổng `VD-289`**: 1 chu kỳ Pre-Freeze 3-OS lượt 1 + staging thật + bench 5 vòng (không soak 24h, không fuzz 8h, không lặp 3× full gate).

## 3. Lộ trình Trọng tâm — **Sóng 79 (`ST-390a..d`, 2 Pha Tuần tự)** → Tag **`v1.0.0` GA** → **`v1.1.0`** (ADR-gated)

| Pha | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **Pha 1** | **W1 · `ST-390a`** | `test/release/run.sh`, `bin/vis-release` | **Sửa dứt điểm 6 lỗi MINGW `test/release/run.sh` + fallback Python `bin/vis-release`**: tính `HOST_EXE` (`.exe` MINGW) cho bước 5/6; đổi `[ ! -e "$dir/vis" ]` bước 7/8 sang `! ls -A "$dir" \| grep -qx 'vis'`; regex `'^[0-9a-f]{64} [ *]vis(\.exe)?$'`; `bin/vis-release:316` `split(None, 1)` + strip `*`. **KPI**: `test/release/run.sh` PASS 100% trên `ps` **và** `psvn` Windows (`--- release: OK`, 0 mục sai) + `gate --fast` PASS (**4002/4**). |
| **Pha 1** | **W2 · `ST-390b`** | `test/csv-join-smoke.sh` | **Đồng bộ `test/csv-join-smoke.sh` với hợp đồng exit `1.0`**: cập nhật kỳ vọng exit code theo `VD-241 §3/T5` & `VD-259`, giữ 100% kiểm tra stdout + `cmp -s vi-du/*.out` (`interp` + `VM`). **KPI**: `./test/csv-join-smoke.sh` PASS **22/22** trên `vis 1.0.0` + `gate --fast` PASS. |
| **Pha 2** *(sau `a+b` merge)* | **W3 · `ST-390c`** | `agent/JOURNAL/st390c-prefreeze-v100.md` (0-LLM `VD-287`, chạy **tuần tự**) | **Pre-Freeze 3-OS Lượt 1 trên đúng `H_code 1.0.0`**: (1) `ps` **4002/4**, `mps` **3973/3**, `psvn` **lượt 1 PASS** (`release: OK` 0 sai + L0 đủ ca + 0 flake `10053`, đọc `.exit` thật); (2) `vis-targets` + WASI `400×2` + `vis-diff 100k lech=0`; (3) staging `./bin/vis-release` thật cho **`vis 1.0.0`** + `SHA256SUMS` verify exit `0` + `--version == vis 1.0.0` trên **cả 3 OS**; (4) **SAU KHI 3-OS xong (`loadavg < 2,0`)**: bench yên tĩnh 5 vòng A (`v0.6.0`) vs B (`vis 1.0.0`), `0` ca `> +2,0%` (`≤ +2 ms`), không tuyên bố cải thiện. |
| **Pha 2** *(sau `c` merge)* | **W4 · `ST-390d`** | `agent/reports/R43-viscript.{md,json,.json.license}`, `agent/JOURNAL/tag-v100.md`, `CHANGELOG.md` | Nộp **`R43`** phủ **660/660** hàng QUEUE (`check_report.py --all` PASS 41/660) tại `head` chứa `1.0.0` + `ST-390a/b/c`; điền đủ số liệu thật `.exit`/sha của `ST-390c` vào `tag-v100.md` & `CHANGELOG.md` — **DỪNG trình A0 ký & cắt tag `v1.0.0` GA** (KHÔNG tự tag, KHÔNG mở Sóng 80). |
| **Hậu GA** | **Track `v1.1.0`** | ADR-gated (A0 mở sau tag `v1.0.0`) | Mở có chọn lọc bằng ADR riêng: P2b-4b chunk-local worker envelope (`ST-379c`), `vis.lock` parent-walk (`#31`) + `deps` (`#119`), `set[T]` thật, `cmd --help` tự sinh, và các mục VS3 ROI cao nhất. |

## 4. Danh sách HOÃN chính thức sang **`v1.1+` / VS4** (`VD-419` §5 + `VD-434` Q4, ADR-gated)

- 16 mục VS3 trong [`SO-NO.md`](SO-NO.md) (`#12`, `#33`, `#43`, `#71`, `#72`, `#83`, `#109a`, `#113`–`#120`, `#127`, `#143`).
- `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`, `vis.lock` parent-walk (`#31`), redesign envelope worker P2b-4b (`ST-379c`), `set[T]` thật, `cmd --help` tự sinh.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (baseline **4002**, đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB; Thấp điểm (`0,5×` + cuối tuần) chạy Pha 1 (`ST-390a/b`); Cao điểm (`2×`, `01:00–04:00`/`06:00–10:00 UTC` T2–T6) **0-LLM** chạy Pha 2 (`ST-390c` 3-OS rồi bench tuần tự).
