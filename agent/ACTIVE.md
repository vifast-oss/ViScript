<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`v0.6.0` ĐÃ TAG → `v1.0.0-rc1`, `VD-434`/`VD-435`, 2026-11-30)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-434`** ký Go Q1–Q6 & tag `v0.6.0` · **`VD-435`** mở Sóng 75 · **`VD-436`** chốt Sóng 75 `1.0.0-rc1` · **`VD-437`** mở Sóng 76 · **`VD-438`** chốt Sóng 76, DỪNG trước tag `v1.0.0-rc1`) · Nhật ký: [`JOURNAL/quyet-dinh-a0-2026-11-30-vd434.md`](JOURNAL/quyet-dinh-a0-2026-11-30-vd434.md), [`JOURNAL/quyet-dinh-a0-2026-11-30-vd438.md`](JOURNAL/quyet-dinh-a0-2026-11-30-vd438.md), [`JOURNAL/tag-v060.md`](JOURNAL/tag-v060.md) · Bản lưu lịch sử (`VD-142`): [`archive/state/ACTIVE-2026-11-28.md`](archive/state/ACTIVE-2026-11-28.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Mốc Hiện hành — **`v0.6.0` ĐÃ TAG** (`VD-434`) & Pha Cắt **`v1.0.0-rc1`**

- **Tag mới nhất**: **`v0.6.0`** (annotated, trên commit `[ST-00]` `VD-434`, cùng `H_code` với cây 3-OS đã verify `f354867f`; tag trước `v0.5.5`).
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK, 0 cạnh cấm) + `vis-host-wasm`; **~122k LOC**; **0 `unsafe`** (R2); R1..R10 PASS (**0 tệp > 1.000 dòng**, max `vm_frame.rs` 958); **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch** và đã khoá vĩnh viễn vào [`bin/vis-dev`](../bin/vis-dev) (`ST-379a`, vá 3-OS `ST-382a`).
- **Kiểm thử 3-OS tươi (`VD-431` / `ST-385a`)**: Linux `ps` **3.989 passed / 4 skipped** (`GATE_RC=0`, `rustdoc: OK`, `release: OK`), macOS `mps` **3.960/3** (`ST-384a`, `.exit=0`), Windows `psvn` **3.903/3** + `release: PASS` (`ST-384b`, `.exit=0`); WASI `400×2` / sem `390/390`; bench yên tĩnh `ST-383b` 10 ca **0 hồi quy `> +1%`** (load phẳng `1.42 → 1.43`, không tuyên bố cải thiện); `vis-diff 100k lech=0`.
- **Sổ nợ [`SO-NO.md`](SO-NO.md)**: **215 = 0 mở / 195 đóng / 16 VS3 / 3 không làm / 1 điều hướng** (`VD-403`..`VD-434`). Báo cáo mới nhất: **`R40-viscript.{md,json}`** (PASS, 38 báo cáo).
- **`ST-309`**: giữ **`BLOCKED`** trong Bước 2 (`v1.0.0-rc1`); A0 chuyển `BLOCKED → DONE` ngay sau khi Sóng 75–76 hoàn tất, `R41` nộp và tag **`v1.0.0-rc1`** được ký.

## 2. Luật Vận hành Vĩnh viễn (`VD-419` §2 + `VD-434` Q4)

1. **CẤM mở task `FIX có điều kiện VS3` lặp** trên 16 mục VS3 khi chưa có ADR duyệt đổi API/SPEC riêng.
2. **CẤM mở `ST-XXXc` kiểm rustdoc thủ công** (đã tự động hoá vĩnh viễn trong `bin/vis-dev`).
3. **CẤM mở `ST-XXXd` đuổi hash `HEAD`** trong `agent/{ACTIVE,STATE,ROADMAP}.md`.
4. **Ngưỡng giá trị Sóng**: mỗi Sóng phải có **≥ 3/4 luồng** là mã sản phẩm, test thật, fuzz/bench/verify đo được, hoặc tài liệu đặc tả/phát hành gắn trực tiếp mốc mục tiêu.
5. **Chế độ cổng `VD-289`**: dùng 1 chu kỳ ngắn có mục tiêu cho `v1.0.0-rc1` (không soak 24h, không fuzz 8h, không lặp 3× full gate).

## 3. Lộ trình Trọng tâm — **`v1.0.0-rc1`** (Sóng 75–76) → **`v1.0.0` GA** (Sóng 77–78)

| Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **75** | **W1 · `ST-386a`** | `Cargo.toml`, `Cargo.lock`, `vis-host-wasm/Cargo.lock`, `crates/vis-loader/src/cache.rs`, `crates/vis-cli/tests/cli_it/st289_version.rs`, `crates/vis-conformance/tests/misc_api_it/version_workspace.rs` | Bump workspace version **`0.6.0 → 1.0.0-rc1`**; thêm `+v100-rc1-2026-11-30` vào `cache::PHIEN_BAN`, re-pin `khoa_cache_ghim` + `assert_ne` khoá `0.6.0`, cập nhật `BAN = "1.0.0-rc1"`; `vis --version == vis 1.0.0-rc1`; gate + `vis-diff 100k lech=0`. |
| **75** | **W2 · `ST-386b`** | `crates/vis-bytecode/tests/st309_fuzz_verify.rs`, `crates/vis-bytecode/tests/bytecode_it/**`, `crates/vis-vm/tests/diff_100k.rs` | Gia cố fuzz & diff hậu-`ST-311`: crafted/boundary/truncated VBC1 cho `Span.file_id` (`#99`) + sinh ngẫu nhiên `int(x)`/`float(x)` (gồm `NaN`/tràn `VS0507`) và `Shape.Circle(r)` trong `diff_100k`; **0 `.rs` cấp 1 mới (giữ R8 39/40)**; `vis-diff 100k lech=0` + gate. |
| **75** | **W3 · `ST-386c`** | `README.md`, `CHEAT-SHEET-ViScript.md`, `editors/vscode/package.json`, `vi-du/**` | Đồng bộ tài liệu người dùng & VS Code extension cho `v1.0.0-rc1`: cập nhật `int()`/`float()`, `Shape.Circle`, LSP std-method, sửa đường dẫn test cũ (`cli_it`) trong `CHEAT-SHEET`, bump `editors/vscode` `0.1.0 → 1.0.0-rc1`; `python3 test/readme-examples.py` + `doc-examples` + gate PASS. |
| **75** | **W4 · `ST-386d`** | `docs/COMPATIBILITY-v1.md`, `docs/README.md` | Soạn hợp đồng ổn định & tương thích SemVer `1.x` (đóng băng: `API-STD` 167, `API-CODES` 56, `API-VBC1` 53 + `Span.file_id`, `VIS_PLUGIN_ABI_V1`, `LOCK_PHIEN_BAN=2`, exit codes `0/1/2/101/130` vs thử nghiệm/hoãn `v1.1+`); giữ `BLOCK_COUNT=31` (`doc-examples` PASS) + `rules` OK. |
| **76** | **W1 · `ST-387a`** | Khung Cao điểm 0-LLM (`VD-287`) | **3-OS Full Gate + Packaging Dry-Run** trên cây `1.0.0-rc1` (`ps` + `mps` + `psvn` + WASI `400×2` + `bin/vis-release` kiểm gói & SHA256SUMS, đọc `.exit` thật). |
| **76** | **W2 · `ST-387b`** | Khung Cao điểm 0-LLM (`VD-287`) | **RC1 Targeted Security & Resilience Smoke** (~15 phút): `st309_fuzz_verify` (`Span.file_id`), `fuzz_mutate` 5 phút (0 vi phạm), `worker_leak_it`, `security_it` + `landlock`, `vis-diff 100k ×3` seed `lech=0`. |
| **76** | **W3 · `ST-387c`** | `CHANGELOG.md` + bench yên tĩnh | Bench yên tĩnh A/B (`1.0.0-rc1` vs `v0.6.0`, pin CPU, 0 hồi quy `> +1%`) + cập nhật `CHANGELOG.md` mục `v1.0.0-rc1`. |
| **76** | **W4 · `ST-387d`** | `agent/reports/R41-viscript.{md,json,.json.license}`, `agent/JOURNAL/tag-v100-rc1.md` | Nộp **`R41`** phủ 100% hàng `QUEUE.md` (`check_report.py --all` PASS) + hồ sơ tag `v1.0.0-rc1` trình A0 cắt tag và chuyển `ST-309` `BLOCKED → DONE`. |
| **77–78** | **`v1.0.0` GA** | Feature-freeze (bugfix-only) | Dogfooding thực tế (CLI/ViShell/LSP/packaging 3-OS), chỉ vá P0/P1 (cắt `rc2` nếu cần) → 1 lượt Pre-Freeze 3-OS đầy đủ → tag **`v1.0.0`** GA. |

## 4. Danh sách HOÃN chính thức sang **`v1.1+` / VS4** (`VD-419` §5 + `VD-434` Q4, ADR-gated)

- 16 mục VS3 trong [`SO-NO.md`](SO-NO.md) (`#12`, `#33`, `#43`, `#71`, `#72`, `#83`, `#109a`, `#113`–`#120`, `#127`, `#143`).
- `ref[T]`/`weak[T]`, `dyn Trait`, `stream`/`Future` lười, `datetime`/`instant`, `vis.toml`/MVS/`sum.vifast.org`, `vis.lock` parent-walk (`#31`), redesign envelope worker P2b-4b (`ST-379c`), `set[T]` thật, `cmd --help` tự sinh.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB; Thấp điểm (`0,5×` + cuối tuần) chạy Sóng 75 viết mã thật; Cao điểm (`2×`, `01:00–04:00`/`06:00–10:00 UTC` T2–T6) **0-LLM** chạy Sóng 76 3-OS / fuzz smoke / bench.
