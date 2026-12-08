<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R45 — Báo cáo chính thức ViScript (Sóng 99–106 · phát hành v2.0.0 GA)

- **Round:** R45
- **HEAD (nguồn sự thật):** `f7b89b39e5236447f915f95bd94a4cb37ca73dcc` (`origin/main`, tag annotated `v2.0.0`)
- **Ngày:** 2026-12-08
- **Phạm vi:** tổng kết hành trình `v1.4.1` → `v2.0.0` (Sóng 99–106), xuất bản GitHub Release `v2.0.0` (Latest) + E2E.

## 1. Tóm tắt điều hành

Sóng 99–106 hoàn tất lộ trình `v2.0.0`: chuẩn bị ADR/khung (Sóng 99), triển khai trọn 3 Major ADR trên `track/v2.0` (Sóng 100–103: ADR-012/013/014), vá chốt LSP/E2E/docs/deadlock (Sóng 104–105), rồi đóng băng và phát hành GA (Sóng 106). Không có `unsafe`, không thêm dependency Cargo ngoài mới, DAG 24 crate / 5 tầng giữ nguyên, `size_of::<Value>() == 32`.

## 2. Mốc phát hành

| Mốc | Giá trị |
|---|---|
| Tag/commit GA | `v2.0.0` @ `f7b89b39e5236447f915f95bd94a4cb37ca73dcc` |
| GitHub Release v2.0.0 | https://github.com/vifast-oss/ViScript/releases/tag/v2.0.0 (**Latest**) |
| GitHub Release v2.0.0-beta.1 | https://github.com/vifast-oss/ViScript/releases/tag/v2.0.0-beta.1 (Pre-release) |
| Nhánh bảo trì 1.x | `origin/release/v1.4` @ `03d3725f` (giữ `v1.4.1`) |
| Bản vá 1.x | https://github.com/vifast-oss/ViScript/releases/tag/v1.4.1 |

## 3. Bảng số liệu tái lập được

| Chỉ số | Giá trị |
|---|---|
| Hàng QUEUE (phủ đủ báo cáo) | 759 |
| SO-NO | `0 mở / 211 đóng / 0 chuyển VS3 / 3 không làm / 1 điều hướng = 215` (`0 VS3`) |
| Kiến trúc | 24 crate / 5 tầng DAG |
| `unsafe` | 0 |
| R8 (tệp test .rs cấp 1 trong workspace test) | 39/40 |
| BLOCK_COUNT (doc-examples khối vis/vish) | 31 |
| API-STD / API-CODES | 176 / 57 |
| VBC1 VERSION / ABI plugin | 2 / V2=2 (tương thích V1) |
| `size_of::<Value>()` | 32 |
| Pre-Freeze GA (ST-415a, `266553ae`) | 8/8 PASS (gate --fast ps+psvn, clippy -D warnings, dag+vscode-check+rules, wasm 390/390+28/28+400x2, vis-diff 100k lech=0, worker_leak 50k 0 rò, staging vis/vsup/vscode-pack, psvn DIRTY=0 C:65G) |

## 4. Nội dung kỹ thuật chính (Sóng 99–106)

- **Sóng 99 (ST-407e, ST-408a..c, VD-473-474):** vá UTF-8 panic vis-lex; chốt ADR-012/013/014, scaffold gate-warn v2.0.
- **Sóng 100 (ST-409a..f, VD-475-477):** `vis.toml` thuần Rust, SemVer chặt (#115), `LOCK_PHIEN_BAN=3`; strict-caps mặc định (#33), `NamePolicy::Strict` (#143), `next_code_in_block` (#109a/#116), `Instr::ten_the()` 0 wildcard (#113); `chan(0)` rendezvous + wait-set drain interp≡VM (#71/#72).
- **Sóng 101 (ST-410a..d, VD-477-479):** MVS + `vis pkg lock` + `manifest_hash`; `Span`/`Error.span: Span?`/`Span.to_str()`; `set[T]` (8 phương thức lõi).
- **Sóng 102 (ST-411a..e, VD-479-482):** `SendValue`/`SharedChan` (std::sync, 0 unsafe); M:N `StealPool` (`VIS_WORKERS`, KPI >=1.6x); `CycleTracker` 0 unsafe (#12).
- **Sóng 103 (ST-412a..f, VD-481-486):** Ed25519 fail-closed + SumDB (`VS0708`); `VIS_PLUGIN_ABI_V2=2`; `stream[T]` kéo lười (9 phương thức lõi); `dyn Trait` 0 unsafe; `vis migrate` 5 luật (`V2-ERRSPAN/CAPS/SET/CHAN0/LOCK`).
- **Sóng 104 (ST-413a..b, VD-486-487):** đóng băng `v2.0.0-beta.1`, E2E, tag pre-release.
- **Sóng 105 (ST-414a..d, VD-488-489):** hoàn thiện vis-lsp/VSCode v2.0 (184/184), v20_e2e 5/5, vá P0 deadlock `interp + VIS_WORKERS>=2 + SharedChan` bằng `Host::flush_pending_workers()`, fuzz 2 phút 15.315.291 ca / 0 vi phạm, đính chính docs.
- **Sóng 106 (ST-415a..b, VD-490-491):** đóng băng `H_code v2.0.0` GA (8/8 cổng), cắt tag `v2.0.0`, xuất bản GitHub Release Latest + E2E ps/psvn + R45.

## 5. E2E phát hành (GA)

- **ps (Linux x86_64):** install.sh `--version 2.0.0 --no-modify-path` từ release thật; `visup 2.0.0`; `visup update stable` + `default stable`; `vis 2.0.0`; `vis migrate --help`; kịch bản v2.0 (set/stream/dyn Show + spawn/chan(0) rendezvous, `VIS_WORKERS=4`) interp & `--vm` stdout `2/6/ok/7` khớp. PASS.
- **psvn (Windows x86_64):** install.ps1 `-Version 2.0.0 -NoModifyPath`; `visup.exe 2.0.0`; update/default stable; `vis.exe 2.0.0`. PASS. Dọn sạch `DIRTY=0`, `C:` 65G trống.
- **mps (macOS):** chưa đóng gói trong đợt này; macOS bổ sung sau.

Chi tiết asset/SHA và log: `agent/JOURNAL/release-v200-ga-e2e.md`.

## 6. Ghi chú

- Báo cáo này chỉ tổng kết; nguồn sự thật là code/test + SPEC + DECISIONS.
- Không bump version, không rewrite tag, không sửa QUEUE/DECISIONS/ACTIVE/ROADMAP/STATE trong commit R45.
