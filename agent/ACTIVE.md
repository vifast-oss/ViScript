<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Trạng thái hiện hành ViScript (`VD-465` · **Track `v1.3.0` HOÀN TẤT 100% & ĐÓNG BĂNG**, mở **Track `v1.4.0` `visup` Pha 1 · Sóng 94 `ST-403a..c`** trên **`track/v1.4`**)

> **Tệp khởi động chuẩn (`AGENTS.md` §5.4)**: Chỉ nạp tệp này + phần đuôi liên quan của `QUEUE.md`/`DECISIONS.md` (không đọc cả tệp > 350 KB).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Bốn Nhánh Cách ly An toàn (`VD-457` → `VD-465`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% & ĐÓNG BĂNG tại `0f920703`)**:
  - **Sóng 84–87 `DONE` 100%**: đủ `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` (`0/202/9/3/1 = 215`). Chờ ghép lên `main` sau tag `v1.1.0`.
- **Trục C — `track/v1.3` (HOÀN TẤT 100% TÍNH NĂNG + KIỂM THỬ + `SPEC.md` + `MIGRATION` & ĐÓNG BĂNG tại `VD-465`)**:
  - **Sóng 89–92 `DONE` 100%** (`ADR-007` LSP v2 `179/179`, `ADR-008` `std.time` UTC + `std.crypto` `API-STD` 176/`HOST_69`, `ADR-009` `vis fmt --normalize-space` `25/25` + `vis doc` thư mục/CST `Suite` `7/7`, `ADR-010` `--v2-compat` + dogfooding `v13_e2e` `8/8` + `bin/vis-vscode-pack` tái lập SHA-256 + `MIGRATION-v1-to-v13.md`); PASS trọn vẹn `ps` + WASI `400×2` + `diff 100k lech=0` + **`psvn` Windows `gate --fast` exit `0`**. Chờ ghép sau tag `v1.2.0`.
- **Trục D — `track/v1.4` (HÀNH LANG TỰ TRỊ SÓNG 94 · `ADR-011` `visup` Pha 1 — CẤM chạm `main`, `track/v1.2`, `track/v1.3`)**:
  - Rẽ sạch từ mốc đóng băng `track/v1.3` (`VD-465`). Triển khai trình quản lý đa phiên bản **`visup`** (3 pha / Sóng 94–96) làm hạ tầng cầu nối trước `v2.0.0` (VS4).
- **Kiến trúc & Chất lượng**: **23 → 24 crate / 5 tầng DAG** (thêm `crates/vis-up` ở Tầng 4 với `CAM_NGANG["vis-up"]`), **0 `unsafe`** (R2), R1..R10 PASS, **R8 = 39/40 → 40/40** (đúng 1 aggregator `crates/vis-up/tests/visup_it.rs`), `BLOCK_COUNT = 31`, đĩa `ps` 16 GB trống, báo cáo mới nhất **`R43`** (QUEUE: **717 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-465`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** phá vỡ 167 hàm nền + 9 hàm `v1.3` (`API-STD` 176), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8).
4. **Cách ly 4 nhánh tuyệt đối (`VD-457`..`VD-465`)**: `main` (`176926ba`), `track/v1.2` (`0f920703`), `track/v1.3` (`VD-465`) đều **ĐÓNG BĂNG**; mọi mã Sóng 94 (`ST-403a..c`) **CHỈ đẩy lên `origin/track/v1.4`**.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); giữ đĩa `ps` ≥ 12 GB (`AGENTS.md` §6).
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0` / `v1.2.0` / `v1.3.0` / `v1.4.0`).

## 3. Hành lang Tự trị Đang Mở — Sóng 94 (`ST-403a..c`, `ADR-011` `visup` Pha 1) trên `track/v1.4`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.4`** *(tự trị 1/3)* | **W1 · `ST-403a`** *(`READY`)* | `crates/vis-up/{Cargo.toml,src/{lib,home,settings,sha,store}.rs}`, `Cargo.toml`, `bin/{vis-dag-check,vis-targets}`, `test/gate/dag-check-self-test.sh` | Khởi tạo crate `vis-up` (Tầng 4 DAG, 24 crate, `#![forbid(unsafe_code)]`, 0 dep ngoài mới — chỉ `std` + `sha2`), `$VISUP_HOME`, `settings.toml`, cài ngoại tuyến `--from-dir` có xác thực `SHA256SUMS` + rename nguyên tử. Xem [`JOURNAL/huong-dan-hanh-lang-v14-visup-pha1.md`](JOURNAL/huong-dan-hanh-lang-v14-visup-pha1.md) §1. |
| **`track/v1.4`** *(tự trị 2/3)* | **W2 · `ST-403b`** *(`READY`)* | `crates/vis-up/src/{resolve,proxy}.rs` | Phân giải 5 bậc (`+spec`, `VIS_TOOLCHAIN`, `override`, `vis-toolchain.toml`/`.vis-version` parent-walk có biên kiểu `#31`, `default`) + multi-call proxy `vis` (`argv[0]`, Unix `exec()`, Windows hardlink+spawn, chống đệ quy `VISUP_RECURSION_DEPTH`). Xem §2. |
| **`track/v1.4`** *(tự trị 3/3)* | **W3 · `ST-403c`** *(`READY`)* | `crates/vis-up/src/{cli,main}.rs`, `crates/vis-up/tests/{visup_it.rs,visup_it/*.rs}` | Trọn bộ CLI ngoại tuyến `visup` + **đúng 1 aggregator** `crates/vis-up/tests/visup_it.rs` (`R8 = 40/40`, ≥ 12 ca E2E đa nền) + PASS trọn `ps` (`gate --fast`, `vis-targets --wasm`, clippy, dag/rules) & **`psvn` Windows (`gate --fast` exit 0, `vis-up` test PASS, restore `0dc9207a` `DIRTY=0`)**. Xem §3–4. |
| **`track/v1.4`** *(sau Sóng 94)* | **Sóng 95–96 · `ST-404a..405c`** *(`READY`)* | `bin/vis-release`, `crates/vis-up`, `install.{sh,ps1}`, `editors/vscode`, `docs/VISUP.md` | Pha 2 (archive `.tar.gz`/`.zip`, HTTPS GitHub Releases + Ed25519 `visup-sig1`, `update`/`self update`) & Pha 3 (`install.sh`/`install.ps1`, tích hợp VS Code, `components`, `docs/VISUP.md`). |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B → A0 cắt tag `v1.1.0` rồi ghép tuần tự `v1.2` → `v1.3` → `v1.4`. |

## 4. Lộ trình Dài hạn (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31`, `cmd --help`, `#119` `GoiKhoa.deps`. Đợi `mps` rảnh → tag.
- **`v1.2.0`** *(Sóng 84–87 **DONE 100%** · `track/v1.2` đóng băng `0f920703`)*: `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` `202/9`.
- **`v1.3.0`** *(Sóng 89–92 **DONE 100%** · `track/v1.3` đóng băng `VD-465`)*: `ADR-007` LSP v2, `ADR-008` `std.time` UTC + `std.crypto` (`API-STD` 176), `ADR-009` `vis fmt`/`doc`, `ADR-010` `--v2-compat`/`.vsix`/dogfooding/`MIGRATION-v1-to-v13.md` + `SPEC.md`.
- **`v1.4.0`** *(Sóng 94–96 · **Đang mở Sóng 94 trên `track/v1.4`**)*: `ADR-011` **`visup`** trình quản lý đa phiên bản kiểu `rustup` (cầu nối trước `v2.0.0`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader, và `./bin/vis-targets --wasm` khi thêm/sửa crate workspace.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/202/9/3/1`), R7 (log ≤ 50 KB trong repo), **R8 ≤ 40** (`vis-up` dùng đúng 1 aggregator `visup_it.rs` ⇒ `40/40`), R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 12 GB.
