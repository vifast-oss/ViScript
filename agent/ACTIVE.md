<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` · `track/v1.2` xong `v1.2.0` · `track/v1.3` Hành lang Tự trị Sóng 92 `ADR-010`, `VD-464`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-464`** chốt **Sóng 89–90 `DONE` 8/8** + `ST-401a`/`c` `DONE`, ký `ACCEPTED` [`ADR-010`](../docs/adr/ADR-010-v2-compat-vsix-v13.md) & ủy quyền **Hành lang Tự trị 5 bước `ST-401d` + Sóng 92 `ST-402a..d`** khép trọn Track `v1.3.0`) · **Runbook hiện hành (`track/v1.3`)**: [`JOURNAL/huong-dan-hanh-lang-v13-song92.md`](JOURNAL/huong-dan-hanh-lang-v13-song92.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Ba Nhánh Cách ly An toàn (`VD-457` → `VD-464`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% TÍNH NĂNG + ĐẶC TẢ `v1.2.0` & ĐÓNG BĂNG tại `0f920703`)**:
  - **Sóng 84–87 `DONE` 100%**: đủ `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` (`0/202/9/3/1 = 215`). Chờ ghép lên `main` + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **Trục C — `track/v1.3` (HÀNH LANG TỰ TRỊ DÀI HẠN KHÉP TRỌN TRACK `v1.3.0` — CẤM chạm `main` & `track/v1.2`)**:
  - **Sóng 89 (`ST-399a..d`) = `DONE` 4/4** (`ADR-007` LSP v2 `179/179`) · **Sóng 90 (`ST-400a..d`) = `DONE` 4/4** (`ADR-008` `API-STD` 176, `HOST_69`, WASI `400×2`, `diff 100k lech=0`) · **Sóng 91**: `ST-401a`/`c` `DONE` (`vis-fmt` 25/25, `fmt_doc_v13` 6/6), vá `chu_ky_cmd` + `bin/vis-release` Windows ở **`ST-401d`**.
  - **Sóng 92 (`ST-402a..d`, `ADR-010` `ACCEPTED`)**: `vis check --v2-compat`, dogfooding đa module `v13_e2e`, `bin/vis-vscode-pack` `.vsix` tái lập SHA-256, `docs/MIGRATION-v1-to-v13.md`, kết thúc bằng trọn cổng `ps` + WASI + `psvn` Windows exit 0.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; đĩa `ps` 16 GB trống; báo cáo mới nhất **`R43`** (QUEUE trên `track/v1.3`: **708 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-464`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa 167 hàm nền `API-STD` (đã cộng 9 hàm đích danh `VD-462`/`ADR-008` ⇒ 176), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly 3 nhánh tuyệt đối (`VD-457`..`VD-464`)**: `main` đóng băng tại `176926ba` (`v1.1.0`), `track/v1.2` đóng băng tại `0f920703` (`v1.2.0`); mọi mã Hành lang Tự trị (`ST-401d` + `ST-402a..d`) **CHỈ đẩy lên `origin/track/v1.3`**, **CẤM** push/merge vào `main` hoặc `track/v1.2`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); giữ đĩa `ps` ≥ 10 GB (`AGENTS.md` §6).
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0` / `v1.2.0` / `v1.3.0`).

## 3. Hành lang Tự trị Đang Mở — `ST-401d` & Sóng 92 (`ST-402a..d`, `ADR-010`) trên `track/v1.3`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.3`** *(tự trị 1/5)* | **W0 · `ST-401d`** *(`READY`)* | `cli/doc.rs`, `fmt_doc_v13.rs`, `bin/vis-release`, `bin/vis-vscode-check` | Cắt `chu_ky_cmd` chuẩn tới `NodeKind::Suite` (+ test `doc_cmd_khong_nuot_than_lenh`); vá fallback `vis_release_canon` (`python3`/`python`/`py -3`/`realpath -m`/bash) & `vis-vscode-check` mở xanh 100% `psvn` Windows `gate --fast`. Xem [`JOURNAL/huong-dan-hanh-lang-v13-song92.md`](JOURNAL/huong-dan-hanh-lang-v13-song92.md) §1. |
| **`track/v1.3`** *(tự trị 2/5)* | **W1 · `ST-402a`** *(`READY`)* | `cli/{v2_compat.rs,check.rs}`, `cli_it/{cli_it.rs,v13_e2e.rs}` | **`ADR-010` `vis check --v2-compat`**: 4 quy tắc `V2-CAPS`/`V2-CHAN0`/`V2-ERRSPAN`/`V2-SET` (TAP `stderr` + `--json` + `--stdin`), 0 đổi mặc định/exit/56 mã `API-CODES`, ≥ 3 test `v13_e2e.rs` (R8 = 39/40). Xem §2. |
| **`track/v1.3`** *(tự trị 3/5)* | **W2 · `ST-402b`** *(`READY`)* | `cli_it/v13_e2e.rs` | **`ADR-010` Dogfooding đa module `v1.3.0`**: ≥ 2 kịch bản E2E nối liền `std.crypto` + `std.time` + `use ./lib/*` + `cmd` + `fmt --normalize-space` + `doc <dir> --public-only` + `check --v2-compat` + `run`/`--vm` + `lsp`. Xem §3. |
| **`track/v1.3`** *(tự trị 4/5)* | **W3 · `ST-402c`** *(`READY`)* | `bin/vis-vscode-pack`, `cli_it/v13_e2e.rs` | **`ADR-010` `bin/vis-vscode-pack`**: đóng gói `.vsix` chuẩn OPC ngoại tuyến tái lập 100% SHA-256 (0 `npm`/`vsce`, timestamp cố định `1980-01-01`), + test SHA-256 2 lần chạy. Xem §4. |
| **`track/v1.3`** *(tự trị 5/5)* | **W4 · `ST-402d`** *(`READY`)* | `docs/MIGRATION-v1-to-v13.md`, `docs/README.md` | **`ADR-010` tài liệu nâng cấp & trọn cổng**: soạn `MIGRATION-v1-to-v13.md` (` ```text `, `BLOCK_COUNT = 31`, KHÔNG sửa `SPEC.md`) + PASS trọn vẹn `ps` (`gate --fast`, WASI `400×2`, `csv-join-smoke 22/22`, `diff 100k lech=0`) & **`psvn` Windows (`gate --fast` exit 0, restore `0dc9207a` `DIRTY=0`)**. Xem §5–6. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13) → A0 cắt tag `v1.1.0` rồi ghép `track/v1.2` → `track/v1.3`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–87 **DONE 100%** · `track/v1.2` đóng băng `0f920703`)*: `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` `202/9` (đóng 6 VS3). Chờ ghép + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **`v1.3.0`** *(Sóng 89–92 · trên `track/v1.3`)*: **Sóng 89–90 `DONE` 8/8** · **Sóng 91** (`ST-401a`/`c` `DONE`, vá `ST-401d`) → **Hành lang Tự trị Sóng 92 `READY`** (`ADR-010`: `--v2-compat`, dogfooding, `vis-vscode-pack`, `MIGRATION-v1-to-v13.md`) → A0 đồng bộ `SPEC.md` khép trọn `v1.3.0`.
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/202/9/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
