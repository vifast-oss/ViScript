<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` · `track/v1.2` xong `v1.2.0` · `track/v1.3` gỡ chặn đĩa `ps` + `ST-400d` & Sóng 91 `ADR-009`, `VD-463`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-463`** kiểm toán sạch `ST-399d` + Sóng 90 `17ec5db2..9ea303ab`, dọn đĩa `ps` gỡ chặn `gate --fast`/`psvn` + `ST-400d`, ký `ACCEPTED` [`ADR-009`](../docs/adr/ADR-009-fmt-doc-v13.md) & mở **Sóng 91 `ST-401a..c`** trên **`track/v1.3`**) · **Runbook hiện hành (`track/v1.3`)**: [`JOURNAL/huong-dan-song91-v13.md`](JOURNAL/huong-dan-song91-v13.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Ba Nhánh Cách ly An toàn (`VD-457` → `VD-463`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI tại `176926ba` / `H_code 1.1.0 = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0**. Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — `track/v1.2` (HOÀN TẤT 100% TÍNH NĂNG + ĐẶC TẢ `v1.2.0` & ĐÓNG BĂNG tại `0f920703`)**:
  - **Sóng 84–87 `DONE` 100%**: đủ `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` (`0/202/9/3/1 = 215`). Chờ ghép lên `main` + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **Trục C — `track/v1.3` (CHẠY NGAY trên `ps` sau dọn đĩa ≥ 15 GB + kiểm chéo `psvn` — CẤM chạm `main` & `track/v1.2`)**:
  - Sóng 89 (`ST-399a..d`, `17ec5db2`) + Sóng 90 (`ST-400a..c`, `9ea303ab`, `API-STD` 176 hàm, `HOST_69`, WASI `400×2`, `diff 100k lech=0`): mã đã kiểm toán sạch, chờ dọn đĩa `ps` + vá nhỏ **`ST-400d`** + chạy đủ `gate --fast` & `psvn` để chốt `DONE` đồng bộ.
  - Mở **Sóng 91 (`ST-401a..c`, `ADR-009` `ACCEPTED`)**: `vis fmt --normalize-space` opt-in & `vis doc` thư mục/`--public-only`/`cmd`/`use ./`, **0 crate mới**, **0 `unsafe`**, **R8 = 39/40**.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE trên `track/v1.3`: **703 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-463`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa 167 hàm nền `API-STD` (đã cộng 9 hàm đích danh `VD-462`/`ADR-008` ⇒ 176), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly 3 nhánh tuyệt đối (`VD-457`..`VD-463`)**: `main` đóng băng tại `176926ba` (`v1.1.0`), `track/v1.2` đóng băng tại `0f920703` (`v1.2.0`); mọi mã `ST-400d` + `ST-401a..c` **CHỈ đẩy lên `origin/track/v1.3`**, **CẤM** push/merge vào `main` hoặc `track/v1.2`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); giữ đĩa `ps` ≥ 10 GB (`AGENTS.md` §6).
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0` / `v1.2.0` / `v1.3.0`).

## 3. Kế hoạch Đang Mở — `ST-400d` & Sóng 91 (`ST-401a..c`, `ADR-009`) trên `track/v1.3`

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.3`** *(chạy NGAY)* | **W0 · `ST-400d`** *(`READY`)* | Dọn đĩa `ps`, `dinh_nghia.rs`, `lsp_v2.rs`, `stdlib_v13.rs` | **Dọn đĩa `ps` ≥ 15 GB** (`vis-gc-targets --apply` + `/tmp/vis-*` + log cũ) + vá 1 dòng `pham_vi_cuc_bo` (`Span::new(sau_ten, f.span.end)`) + test `rename_tham_so_trung_ten_ham_khong_cham_ten_ham` + vector RFC 4231/key >64B/mốc âm/năm nhuận trong `stdlib_v13.rs`. Xem [`JOURNAL/huong-dan-song91-v13.md`](JOURNAL/huong-dan-song91-v13.md) §0 & §2. |
| **`track/v1.3`** *(chạy NGAY)* | **W1 · `ST-401a`** *(`READY`)* | `vis-fmt/src/lib.rs`, `vis-cli/src/cli/fmt.rs` | **`ADR-009` `vis fmt --normalize-space` (opt-in)**: `FmtOptions::normalize_space`, `format_mode_opts`, gom dòng trống & chuẩn hoá khoảng trắng trong dòng an toàn (lossless token + idempotent 100%, 0 đổi mặc định). Xem §3. |
| **`track/v1.3`** *(chạy NGAY)* | **W2 · `ST-401b`** *(`READY`)* | `vis-cli/src/{cli/doc.rs,main.rs}` | **`ADR-009` `vis doc` thế hệ mới**: hỗ trợ thư mục đa module (`md` có mục lục + liên kết `use ./`, `json`), cờ `--public-only`, trích tài liệu `cmd`, giữ 100% tương thích ngược tệp đơn. Xem §4. |
| **`track/v1.3`** *(chạy NGAY)* | **W3 · `ST-401c`** *(`READY`)* | `vis-cli/tests/{cli_it.rs,cli_it/fmt_doc_v13.rs}` | **`ADR-009` E2E + khép cổng Sóng 89–91**: ≥ 6 ca `fmt_doc_v13` (R8 39/40), PASS đầy đủ `./vis-dev gate --fast` trên `ps` + WASI `400×2` + `diff 100k lech=0` + **`psvn` Windows** (`gate --fast` + `vis-lsp` + `stdlib_v13` + `fmt_doc_v13`, restore `0dc9207a` `DIRTY=0`). Xem §5–6. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13) → A0 cắt tag `v1.1.0` rồi ghép `track/v1.2`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–87 **DONE 100%** · `track/v1.2` đóng băng `0f920703`)*: `ADR-004`/`005`/`006`, `pool.rs = 687`, `SPEC.md`, `SO-NO.md` `202/9` (đóng 6 VS3). Chờ ghép + Sóng 88 Pre-Freeze sau tag `v1.1.0`.
- **`v1.3.0`** *(Sóng 89–93 · trên `track/v1.3`)*: **Sóng 89–90** (mã xong, chờ cổng sau dọn đĩa `ps` + `ST-400d`) → **Sóng 91 `READY`** (`ADR-009` `vis fmt --normalize-space` & `vis doc`) → **Sóng 92** (dogfooding + đồng bộ `SPEC.md` + `vis check --v2-compat`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/202/9/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
