<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (Track `v1.1.0` Sóng 83 Pre-Freeze 2 Pha, `VD-453`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-453`** kiểm toán `17181b74`, yêu cầu vá lỗi hồi quy `pool.rs` `Sequential` `W=1`, uỷ quyền trọn Pha 1 `ST-394a`+`ST-394b` trên `ps` & ban hành luật commit tiếng Việt có dấu; nối tiếp `VD-452`) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-12-01-vd453.md`](JOURNAL/quyet-dinh-a0-2026-12-01-vd453.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Lộ trình dài hạn: [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — Chuẩn bị Phát hành **`v1.1.0`** (**Sóng 83 `ST-394a..d`**, 2 Pha)

- **Tag mới nhất**: **`v1.0.0`** GA (`VD-446`); workspace hiện tại: **`1.1.0-dev`** (`vis --version == vis 1.1.0-dev`). **`ST-309` = `DONE`**. **0 lỗi P0/P1 mở**.
- **Nội dung đã chốt trên `main` cho `v1.1.0` (100% SemVer `1.x` Additive-Only)**:
  1. **`#31` `vis.lock` parent-walk an toàn** (`ST-391b`, +12 test, `ADR-001`).
  2. **`cmd` tự sinh `--help` / `-h`** (`ST-392b` + `ST-393b` + vá assertion `17181b74`, seam `ha_stage` + `hop.rs` `Type::Str` + 8 test E2E interp/VM `cmd_help.rs`, opt-out tĩnh — **ĐẠT**).
  3. **`#119` `GoiKhoa.deps` per-package trong `vis.lock`** (`ST-392c` + test 0-deps `17181b74`, ẩn khi rỗng ⇒ byte-identical `v1.0.0`, giữ **`LOCK_PHIEN_BAN = 2`**, +4 test; đóng `#119` trong `SO-NO.md` ⇒ **`0 mở / 196 đóng / 15 VS3 / 3 không làm / 1 điều hướng = 215`** — **ĐẠT**).
  4. **Nền `ADR-002` `spawn_cpu_batch` (`#[doc(hidden)]`, chưa nối engine)**: giữ nền envelope sạch — **cần vá lỗi hồi quy `pool.rs:697-722` (`is_parallel`) & clone thừa `:889` do `17181b74` gây ra trong phần còn lại của `ST-394a`**; phần nối engine `exec.rs`/`vm/worker.rs` dời sang Track `v1.2.0`.
- **Track `v1.2.0` đã chuẩn bị sẵn ADR**: [`ADR-004`](../docs/adr/ADR-004-http-landlock-v12.md) (`#83` gzip + async keep-alive, `#127` Landlock `ABI::V5`) và [`ADR-005`](../docs/adr/ADR-005-strict-caps-audit-v12.md) (`#43`/`#120`/`#33` `--audit-caps`, kèm số đo corpus thật `conformance` 573/573 & `sem` 518/525) đã được A0 trực tiếp biên soạn & ký **`ACCEPTED`** — **CHỈ MỞ MÃ SAU KHI TAG `v1.1.0` ĐƯỢC CẮT**.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE hiện **679 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452` + `VD-453`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff thực (`VD-452`)**; tách commit `[ST-###]` (mã/test) khỏi `[ST-00]` (`agent/**`, `VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Luật 2 Pha Pre-Freeze (`VD-444` §2 + `VD-453`)**: Builder **được phép và bắt buộc** làm trọn Pha 1 (`ST-394a` gồm bump `1.1.0` + `ST-394b` gồm `CHANGELOG`/docs) và merge lên `main` TRƯỚC → Pha 2 (`ST-394c` + `ST-394d`) mới chạy tuần tự trên đúng `H_code 1.1.0`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** và **CẤM viết mã `v1.2.0` (`ADR-004`/`005`) trước khi A0 cắt tag `v1.1.0`**.

## 3. Kế hoạch Sóng 83 — Pre-Freeze 2 Pha **`v1.1.0`** (`ST-394a..d`, QUEUE 679 hàng)

| Pha | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **Pha 1** *(chạy ngay trên `ps`)* | **W1 · `ST-394a`** *(còn phần vá `pool.rs` + bump `1.1.0`)* | `pool.rs`, `Cargo.toml`, 2×`Cargo.lock`, `cache.rs`, 2 version tests, `editors/vscode/package.json` | **(1) Vá hồi quy `17181b74` ở `pool.rs`**: lưu `let is_parallel = matches!(mode, PoolMode::Parallel { .. });` trước `match mode` (`:611`), chỉ skip fast task ở `:697-722` khi `is_parallel && ...`; bỏ `result.clone()` thừa ở `:889` khi không có board; thêm 2 unit test gọn `fast_boards_sequential_w1` + `fast_boards_parallel_w4` trong `pool.rs`. **(2) Bump `1.1.0-dev → 1.1.0` (uỷ quyền rõ cho Builder)**: `Cargo.toml`, 2×`Cargo.lock`, `cache.rs` (`PHIEN_BAN = 1.1.0+v110-release-2026-12-01`, re-pin `khoa_cache_ghim`, `assert_ne!` vs `1.1.0-dev` & `1.0.0`), 2 version tests, `editors/vscode/package.json`. KPI: `vis --version == vis 1.1.0`, `gate --fast`, `vis-diff 100k lech=0`, `clippy --all-targets -D warnings`, R8 39/40, commit tiếng Việt có dấu. |
| **Pha 1** *(chạy ngay trên `ps`)* | **W2 · `ST-394b`** | `CHANGELOG.md`, `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/README.md` | **Tài liệu `v1.1.0` (uỷ quyền rõ cho Builder)**: mục `v1.1.0` trong `CHANGELOG.md` (`#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps`, hợp đồng `1.x` §1 giữ nguyên) + đồng bộ `README`/`CHEAT-SHEET`/`vscode`; `doc-examples` (`BLOCK_COUNT = 31`) + `rules` (R6/R10) + `readme` tests + `gate --fast`. **Merge xong `a+b` lên `main` rồi mới sang Pha 2.** |
| **Pha 2** *(tuần tự khi `mps` rảnh)* | **W3 · `ST-394c`** | Chỉ chạy cổng & log ngoài repo `/home/ps/vislogs/st394c-*` | **Pre-Freeze 3-OS lượt 1 trên đúng `H_code 1.1.0`**: `ps` Linux + `mps` macOS + `psvn` Windows (lượt 1 exit 0, 0 flake, `release: OK` + staging `./bin/vis-release` & `SHA256SUMS` 3 OS) + WASI `400×2` / `vis-wasm-sem 390/390` + `vis-diff 100k lech=0` + `csv-join-smoke` 22/22 + security smoke + bench yên tĩnh tuần tự (`loadavg < 2,0`, 0/10 ca hồi quy `> +2,0%` vs `v1.0.0`). |
| **Pha 2** *(sau `c`)* | **W4 · `ST-394d`** | `agent/reports/R44-viscript.{md,json}`, `agent/JOURNAL/tag-v110.md` | Nộp **`R44`** (42 báo cáo / 679 hàng QUEUE) + hồ sơ **`tag-v110.md`** (điền số đo thật + phiếu duyệt A0 Q1–Q6 trống). **DỪNG CỨNG trình A0 ký cắt tag annotated `v1.1.0`.** |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `1.x` Additive)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`).
- **`v1.2.0`** *(Sóng 84–88 · `1.x` Additive · `ADR-004`/`005` đã `ACCEPTED`)*: `#83` gzip + async keep-alive, `#127` Landlock `ABI::V5`, `#43`/`#120`/`#33` `--audit-caps`, `ADR-002` Bước 2 nối engine (`exec.rs`/`vm/worker.rs` + `pool.rs ≤ 700`), `ADR-006` (`#114`, `#118` pha cục bộ, `vis pkg tree`/`verify`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`datetime`/`instant`, `std.crypto`, `std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/196/15/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
