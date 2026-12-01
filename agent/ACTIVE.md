<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` · `track/v1.2` xong `v1.2.0` · `track/v1.3` chạy Sóng 89 `ADR-007`, `VD-461`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-461`** nghiệm thu chốt 100% Track `v1.2.0` trên `track/v1.2`, đồng bộ `SPEC.md` + `SO-NO.md` `202/9`, ký `ACCEPTED` [`ADR-007`](../docs/adr/ADR-007-lsp-v2-vsix-v13.md) & mở **Sóng 89 `ST-399a..c`** trên nhánh cách ly **`track/v1.3`**) · **Runbook hiện hành (`track/v1.3`)**: [`JOURNAL/huong-dan-song89-v13.md`](JOURNAL/huong-dan-song89-v13.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Ba Nhánh Cách ly An toàn (`VD-457` → `VD-461`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% TÍNH NĂNG + ĐẶC TẢ `v1.2.0` & ĐÓNG BĂNG tại `VD-461`)**:
  - **Sóng 84 (`ST-395a..d`) = `DONE` 4/4** · **Sóng 85 (`ST-396a..c`) = `DONE` 3/3** · **Sóng 86 (`ST-397a..d`) = `DONE` 4/4** · **Sóng 87 (`ST-398a`/`b`) = `DONE` 2/2**.
  - Đủ 100% `ADR-004` (`#83`, `#127`), `ADR-005` (`#43`, `#120`, `#33` pha 1), `ADR-006` (`#114`, `#118` cục bộ), `pool.rs = 687 ≤ 700`, `SPEC.md` đồng bộ §6/§8/§9/§12, `SO-NO.md` đóng 6 mục VS3 (**`0/202/9/3/1 = 215`**), xanh cả `ps` (gồm WASI `400×2`, `csv-join-smoke 22/22`, `vis-diff 100k lech=0`) lẫn `psvn` Windows. Chờ ghép lên `main` + Sóng 88 Pre-Freeze sau khi cắt tag `v1.1.0`.
- **Trục C — `track/v1.3` (CHẠY NGAY Sóng 89 trên `ps` + kiểm chéo `psvn` — CẤM chạm `main` & `track/v1.2`)**:
  - Rẽ từ `origin/track/v1.2` tại `VD-461`, thực thi **`ADR-007` (`ACCEPTED`) — LSP v2 (`references`/`rename` scope-aware + cross-file workspace, `codeAction` `quickfix` `use std.<mod>`) & `bin/vis-vscode-check`**, **0 phụ thuộc Cargo mới**, **0 `unsafe`**, **R8 = 39/40**.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE trên `track/v1.2`/`track/v1.3`: **695 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-461`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly 3 nhánh tuyệt đối (`VD-457`..`VD-461`)**: `main` đóng băng tại `176926ba` (`v1.1.0`), `track/v1.2` đóng băng tính năng tại `VD-461` (`v1.2.0`); mọi mã Sóng 89 (`ST-399a..c`) **CHỈ đẩy lên `origin/track/v1.3`**, **CẤM** push/merge vào `main` hoặc `track/v1.2`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0` / `v1.2.0` / `v1.3.0`).

## 3. Kế hoạch Đang Mở — Sóng 89 (`ST-399a..c`, `ADR-007`) trên `track/v1.3`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.3`** *(chạy NGAY)* | **W1 · `ST-399a`** *(`READY`)* | `vis-lsp/src/{analysis/{host,workspace}.rs,features/dinh_nghia.rs,server/run.rs}`, `vis-lsp/tests/{lsp_it.rs,lsp_it/lsp_v2.rs}` | **`textDocument/references` scope-aware & cross-workspace**: `cac_tai_lieu_mo`, `pham_vi_cuc_bo`, `thu_thap_van_ban_workspace` (ưu tiên overlay, cap 200 tệp, loại vị trí bị biến cục bộ che khuất); ≥ 2 test trong `lsp_v2.rs` (R8 39/40). Xem [`JOURNAL/huong-dan-song89-v13.md`](JOURNAL/huong-dan-song89-v13.md) §1. |
| **`track/v1.3`** *(chạy NGAY)* | **W2 · `ST-399b`** *(`READY`)* | `vis-lsp/src/{features/doi_ten.rs,server/run.rs}`, `vis-lsp/tests/lsp_it/lsp_v2.rs` | **`textDocument/rename` scope-aware & đa tệp**: tái dùng `pham_vi_cuc_bo` + `thu_thap_van_ban_workspace`; biến cục bộ chỉ đổi trong hàm hiện tại; ký hiệu cấp tệp đổi xuyên workspace trả `WorkspaceEdit.changes` đa URI tất định; ≥ 2 test trong `lsp_v2.rs`. Xem §2. |
| **`track/v1.3`** *(chạy NGAY)* | **W3 · `ST-399c`** *(`READY`)* | `vis-lsp/src/{features/code_action.rs,server/run.rs}`, 8 snapshot `lsp_it`, `lsp_v2.rs`, `bin/vis-vscode-check` | **`codeAction` `quickfix` (`use std.<mod>`) & `bin/vis-vscode-check`**: `codeActionKinds: ["source.fixAll","quickfix"]`, lọc `context.only`, cập nhật 8 snapshot `lsp_it`, ≥ 2 test trong `lsp_v2.rs`, thêm `bin/vis-vscode-check` kiểm VS Code extension ngoại tuyến. Xem §3. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13) → A0 cắt tag `v1.1.0` rồi ghép `track/v1.2`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–87 **DONE 100%** · `track/v1.2` đóng băng tại `VD-461`)*: `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` `202/9` (đóng 6 VS3). Chờ ghép + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **`v1.3.0`** *(Sóng 89–93 · trên `track/v1.3`)*: **Sóng 89 `READY`** (`ADR-007` LSP v2 + `bin/vis-vscode-check`), tiếp theo `ADR-008` (`std.time`/`std.crypto`/`std.csv`/`toml` đích danh VD) & `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/202/9/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
