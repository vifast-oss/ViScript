<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` · `track/v1.2` xong `v1.2.0` · `track/v1.3` vá `ST-399d` & Sóng 90 `ADR-008`, `VD-462`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-462`** kiểm toán Sóng 89 bắt 4 lỗi `L1..L4` ⇒ `ST-399d`, ký `ACCEPTED` [`ADR-008`](../docs/adr/ADR-008-stdlib-v13-time-crypto.md) phê duyệt đích danh +9 hàm `std.*` `167 → 176` & mở **Sóng 90 `ST-400a..c`** trên **`track/v1.3`**) · **Runbook hiện hành (`track/v1.3`)**: [`JOURNAL/huong-dan-song90-v13.md`](JOURNAL/huong-dan-song90-v13.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Ba Nhánh Cách ly An toàn (`VD-457` → `VD-462`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% TÍNH NĂNG + ĐẶC TẢ `v1.2.0` & ĐÓNG BĂNG tại `0f920703`)**:
  - **Sóng 84–87 `DONE` 100%**: đủ `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` (`0/202/9/3/1 = 215`). Chờ ghép lên `main` + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **Trục C — `track/v1.3` (CHẠY NGAY `ST-399d` + Sóng 90 trên `ps` + kiểm chéo `psvn` — CẤM chạm `main` & `track/v1.2`)**:
  - Sóng 89 (`ST-399a..c`, `8272685f..a2fe89e7`) đã xanh 174/174 `vis-lsp` cả `ps`+`psvn`, cần vá 4 lỗi kiểm toán A0 ở **`ST-399d`** trước khi chốt `DONE`.
  - Mở **Sóng 90 (`ST-400a..c`, `ADR-008` `ACCEPTED`)**: thêm đích danh **9 hàm `std.*` thuần cộng** (`167 → 176`, `MODULES` `10 → 11`: `std.time` UTC + `std.crypto`), **0 crate ngoài mới** (`sha2` đã có sẵn), **0 `unsafe`**, **R8 = 39/40**, parity native ≡ WASI.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE trên `track/v1.3`: **699 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-462`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa 167 hàm nền `API-STD` (chỉ cộng 9 hàm đích danh `VD-462`/`ADR-008` ⇒ 176), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly 3 nhánh tuyệt đối (`VD-457`..`VD-462`)**: `main` đóng băng tại `176926ba` (`v1.1.0`), `track/v1.2` đóng băng tại `0f920703` (`v1.2.0`); mọi mã `ST-399d` + `ST-400a..c` **CHỈ đẩy lên `origin/track/v1.3`**, **CẤM** push/merge vào `main` hoặc `track/v1.2`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0` / `v1.2.0` / `v1.3.0`).

## 3. Kế hoạch Đang Mở — `ST-399d` & Sóng 90 (`ST-400a..c`, `ADR-008`) trên `track/v1.3`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.3`** *(chạy NGAY)* | **W0 · `ST-399d`** *(`READY`)* | `vis-lsp/src/features/{code_action,dinh_nghia,doi_ten}.rs`, `lsp_v2.rs`, `bin/vis-vscode-check` | **Vá 4 lỗi kiểm toán Sóng 89 (`VD-462`)**: quickfix chèn 1 dòng tại chỗ + quét HIR cho tệp chưa lưu/cache hit + dùng `vis_hir::stdlib::MODULES`; `references` dùng `vis_syntax::lex` + loại header tên hàm + sắp `(uri, start)`; siết `lsp_v2` ≥ 9 ca; `vis-vscode-check` dùng `shutil.which` + kiểm đủ khoá & 3 `.license`. Xem [`JOURNAL/huong-dan-song90-v13.md`](JOURNAL/huong-dan-song90-v13.md) §1. |
| **`track/v1.3`** *(chạy NGAY)* | **W1 · `ST-400a`** *(`READY`)* | `vis-hir/src/stdlib/registry.rs`, `vis-runtime/src/stdlib{.rs,/dispatch/time_json.rs}`, `host_parity/mod.rs` | **`ADR-008` `std.time` (+3 hàm UTC thuần)**: `time.format_utc`, `time.parse_utc`, `time.from_utc` (năm `0000..=9999`, ISO-8601 + offset `±HH:MM`, 0 crate mới), nâng `host_parity` `HOST_66 → HOST_69`. Xem §2. |
| **`track/v1.3`** *(chạy NGAY)* | **W2 · `ST-400b`** *(`READY`)* | `vis-runtime/{Cargo.toml,src/stdlib{.rs,/dispatch/{mod,crypto}.rs}}`, `registry.rs`, `Cargo.lock`, `vis-host-wasm/Cargo.lock` | **`ADR-008` `std.crypto` (+6 hàm, `MODULES` `10 → 11`)**: `sha256`, `sha256_bytes`, `hmac_sha256` (RFC 2104), `ct_eq`, `hex_encode`, `hex_decode`, tái dùng `sha2 = { workspace = true }` (0 crate ngoài mới), đồng bộ `vis-host-wasm/Cargo.lock`. Xem §3. |
| **`track/v1.3`** *(chạy NGAY)* | **W3 · `ST-400c`** *(`READY`)* | `agent/API-STD.txt`, `stdid_tests.rs`, `stdlib_ty.rs`, `cli_it/{cli_it.rs,stdlib_v13.rs}`, `lsp_v2.rs` | **`ADR-008` đồng bộ `API-STD` (`167 → 176`) & kiểm thử**: `VIS_FREEZE_REGEN=1` đúng +9 hàm, E2E interp≡VM `stdlib_v13.rs` (R8 39/40, RFC 4231), `use std.crypto` quickfix, WASI `400×2`, `vis-diff 100k lech=0`, xanh `ps` + `psvn` Windows. Xem §4–5. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13) → A0 cắt tag `v1.1.0` rồi ghép `track/v1.2`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–87 **DONE 100%** · `track/v1.2` đóng băng `0f920703`)*: `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` `202/9` (đóng 6 VS3). Chờ ghép + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **`v1.3.0`** *(Sóng 89–93 · trên `track/v1.3`)*: **Sóng 89** (`ST-399a..c` chờ vá `ST-399d`) → **Sóng 90 `READY`** (`ADR-008` `std.time` UTC + `std.crypto`, `167 → 176`) → **Sóng 91** (`ADR-009` `vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/202/9/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
