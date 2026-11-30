<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`v1.0.0-rc1` ĐÃ TAG · `ST-309` DONE → `v1.0.0` GA, `VD-439`/`VD-440`, 2026-11-30)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-439`** ký chốt Q1–Q7, cắt & đẩy tag `v1.0.0-rc1`, đóng `ST-309` · **`VD-440`** mở Sóng 77 · **`VD-441`** chốt Sóng 77 (gate 4002) · **`VD-442`** mở Sóng 78 · **`VD-443`** chốt Sóng 78 (gate 4002, `v1.0.0`), DỪNG trước tag GA) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-11-30-vd439.md`](JOURNAL/quyet-dinh-a0-2026-11-30-vd439.md), [`JOURNAL/quyet-dinh-a0-2026-11-30-vd440.md`](JOURNAL/quyet-dinh-a0-2026-11-30-vd440.md), [`JOURNAL/tag-v100-rc1.md`](JOURNAL/tag-v100-rc1.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — **`v1.0.0-rc1` ĐÃ TAG** & **Feature-Freeze `1.x`** hướng tới **`v1.0.0` GA**

- **Tag mới nhất**: **`v1.0.0-rc1`** (annotated, trên commit `[ST-00]` `VD-439`, cùng `H_code` với cây Sóng 75–76 đã verify `e5294ccd`; tag trước `v0.6.0` @ `1cbaa38`).
- **`ST-309`**: **`DONE`** (`VD-439`, 2026-11-30 — hoàn tất trọn vẹn cả `v0.6.0` lẫn `v1.0.0-rc1` + `R40`/`R41`).
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, 0 cạnh cấm) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS (**0 tệp > 1.000 dòng**, max `vm_frame.rs` 958); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch** (khoá trong [`bin/vis-dev`](../bin/vis-dev)); `BLOCK_COUNT = 31` (`doc-examples` OK).
- **Kiểm chứng 3-OS & Bảo mật (`VD-438`/`VD-439`)**: Linux `ps` **3.997/4** (`GATE_RC=0`, `rustdoc: OK`, `release: OK`), macOS `mps` **3.968/3** (`.exit=0`), Windows `psvn` **3.911/3** (`.exit=0` lượt 2); WASI `400×2` / sem `390/390`; `st309_fuzz_verify` **200.000 ca `vi_pham=0`**; `fuzz_mutate` 5p **636.997 ca `vi_pham=0`**; `worker_leak_it` 2/2 (50k task, 0 rò); `landlock` 20/20 (ABI::V3); `security_it` 79/79; `vis-diff 100k lech=0`.
- **Sổ nợ [`SO-NO.md`](SO-NO.md)**: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng**. Báo cáo mới nhất: **`R41-viscript.{md,json}`** (PASS, 39 báo cáo / 648 hàng).

## 2. Luật Vận hành Vĩnh viễn (`VD-419` §2 + `VD-434` Q4 + `VD-439` Q4/Q7)

1. **Feature-Freeze `1.x` tới `v1.0.0` GA**: **KHÔNG** thêm API std, mã lỗi, opcode VBC1, hay đổi nghĩa bề mặt đóng băng trong [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1; chỉ vá lỗi, đóng gói, dogfooding, kiểm chứng và tài liệu.
2. **CẤM chạy bench (`vis-bench`) đồng thời với gate/fuzz trên cùng máy `ps`** (`VD-439` Q4): mọi lượt bench A/B phải chạy **tuần tự độc lập** khi tải máy phẳng (`loadavg < 2,0`) để kết quả sạch, có giá trị Go/No-Go.
3. **CẤM mở task `FIX có điều kiện VS3` lặp** trên 16 mục VS3 khi chưa có ADR duyệt đổi API/SPEC riêng.
4. **CẤM mở `ST-XXXc` kiểm rustdoc thủ công** (đã tự động hoá vĩnh viễn trong `bin/vis-dev`).
5. **CẤM mở `ST-XXXd` đuổi hash `HEAD`** trong `agent/{ACTIVE,STATE,ROADMAP}.md`.
6. **Chế độ cổng `VD-289`**: dùng 1 lượt Pre-Freeze 3-OS đầy đủ + bench yên tĩnh tuần tự cho `v1.0.0` GA (không soak 24h, không fuzz 8h, không lặp 3× full gate).

## 3. Lộ trình Trọng tâm — **Pha `v1.0.0` GA** (Sóng 77–78) → **`v1.1.0`** (ADR-gated)

| Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **77** | **W1 · `ST-388a`** | `crates/vis-conformance/tests/misc_api_it/host_parity/net_http.rs` (+ audit test `set_nonblocking`) | **Vá tận gốc flake Windows `os error 10053`**: bổ sung `let _ = s.set_nonblocking(false);` sau `l.accept()` ở cả `tcp_server` (:187) & `http_server` (:294) + kiểm tra mọi `TcpListener::set_nonblocking(true)` trong test harness; lặp 20 vòng `net_client_toi_server_rust_parity` PASS 20/20 + `gate --fast` PASS. |
| **77** | **W2 · `ST-388b`** | `bin/vis-release`, `test/release/run.sh` | **Hoàn thiện đóng gói 3-OS GA**: hỗ trợ hậu tố `.exe` trên Windows/MINGW (`--target *-windows-*` / `uname -s`), sinh & tự xác minh tệp `SHA256SUMS` thật trong `$OUT_DIR` (+ cập nhật allowlist `--force` & kiểm artifact cuối), mở rộng `test/release/run.sh` phủ `.exe` + `SHA256SUMS` + case âm checksum hỏng; `test/release/run.sh` + staging thật + `gate --fast` PASS. |
| **77** | **W3 · `ST-388c`** | `crates/vis-cli/tests/cli_it/**` (0 `.rs` cấp 1 mới — R8 39/40), `test/csv-join-smoke.sh` | **Dogfooding E2E `v1.0.0` thật**: kiểm chứng trọn vòng đời người dùng trên binary `vis` (`run`/`run --vm`/`check`/`fmt --check`/`test` trên `vi-du/*.vis` + `csv-join-smoke.sh`, `cache path/clean`, `vis lsp --stdio` completion `.` & chẩn đoán đa tệp `Span.file_id`, ma trận mã thoát `0/1/2/101`); nếu phát hiện bug P0/P1 ở mã lõi thì dừng báo A0 mở `rc2`; R8 giữ **39/40**; `gate --fast` PASS. |
| **77** | **W4 · `ST-388d`** | `docs/COMPATIBILITY-v1.md`, `docs/MIGRATION-v06-to-v1.md` (mới), `docs/README.md`, `editors/vscode/README.md` | **Dọn sạch tài liệu phát hành `v1.0.0`**: bỏ hash/baseline cũ ở `COMPATIBILITY-v1.md:172`, soạn `docs/MIGRATION-v06-to-v1.md` (0 khối ```` ```vis ```` mới, giữ `BLOCK_COUNT = 31`), cập nhật `docs/README.md` & `editors/vscode/README.md`; `doc-examples` + `rules` + `gate --fast` PASS. |
| **78** | **W1 · `ST-389a`** | `Cargo.toml`, 2×`Cargo.lock`, `cache.rs`, `st289_version.rs`, `version_workspace.rs`, `README.md`, `editors/vscode/package.json` | Bump phiên bản **`1.0.0-rc1 → 1.0.0`** + `cache::PHIEN_BAN` (`1.0.0+v100-ga-...`, re-pin + `assert_ne!` khoá `1.0.0-rc1`); `vis --version == vis 1.0.0`; `gate --fast` + `vis-diff 100k lech=0`. |
| **78** | **W2 · `ST-389b`** | Khung Cao điểm 0-LLM (`VD-287`, **độc lập không chồng chéo bench**) | **Pre-Freeze 3-OS Full Gate + Real `bin/vis-release` Staging & `SHA256SUMS`** trên cả 3 OS (`ps` + `mps` + `psvn` kỳ vọng lượt 1 xanh 0 flake `10053`, WASI `400×2`, `vis-diff 100k lech=0`, đọc `.exit` thật). |
| **78** | **W3 · `ST-389c`** | **TUẦN TỰ sau `ST-389b`** (`loadavg < 2,0`) + `CHANGELOG.md` | **Bench yên tĩnh A/B `1.0.0` vs `v0.6.0`** (pin CPU, 0 hồi quy `> +1%`) + smoke `fuzz_mutate` 5p + `security_it` (build `--bins` trước) + `landlock` + cập nhật `CHANGELOG.md` mục `v1.0.0`. |
| **78** | **W4 · `ST-389d`** | `agent/reports/R42-viscript.{md,json,.json.license}`, `agent/JOURNAL/tag-v100.md` | Nộp **`R42`** (`check_report.py --all` PASS 100% QUEUE) + hồ sơ tag **`v1.0.0`** GA — **DỪNG trình A0 ký chốt tag `v1.0.0` GA**. |

## 4. Danh sách HOÃN chính thức sang **`v1.1+` / VS4** (`VD-419` §5 + `VD-434` Q4, ADR-gated)

- 16 mục VS3 trong [`SO-NO.md`](SO-NO.md) (`#12`, `#33`, `#43`, `#71`, `#72`, `#83`, `#109a`, `#113`–`#120`, `#127`, `#143`).
- `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`, `vis.lock` parent-walk (`#31`), redesign envelope worker P2b-4b (`ST-379c`), `set[T]` thật, `cmd --help` tự sinh.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB; Thấp điểm (`0,5×` + cuối tuần) chạy Sóng 77; Cao điểm (`2×`, `01:00–04:00`/`06:00–10:00 UTC` T2–T6) **0-LLM** chạy Sóng 78 (tách `ST-389b` 3-OS và `ST-389c` bench **tuần tự**, không chạy chồng).
