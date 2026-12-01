<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# agent/ACTIVE.md — Bảng điều khiển tác chiến hiện hành (`main` đóng băng `v1.1.0` + Track `v1.2.0` Sóng 84 trên `track/v1.2`, `VD-457`, 2026-12-01)

> **Quyết định mới nhất**: [`DECISIONS.md`](DECISIONS.md) (**`VD-457`** ghi nhận Đợt 2A `ps`+`psvn` PASS 9/9, giữ `main` đóng băng tại `H_code 1.1.0 = f42c6c08` chờ `mps` rảnh & mở **Sóng 84 `ST-395a..c`** trên nhánh cách ly **`track/v1.2`**) · **Runbook Sóng 84 (`track/v1.2`)**: [`JOURNAL/huong-dan-song84-v12.md`](JOURNAL/huong-dan-song84-v12.md) · **Runbook Pha 2 (`main` khi `mps` rảnh)**: [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md) · Hợp đồng `1.x`: [`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) · Lộ trình dài hạn: [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md).
> **Nguồn HEAD (`VD-419` §2.3)**: Không gõ hash `HEAD` cứng; dùng `git rev-parse --short HEAD`.

## 1. Hai Trục Song song An toàn (`VD-457`)

- **Trục A — `main` (ĐÓNG BĂNG TUYỆT ĐỐI cho `v1.1.0`, `H_code = f42c6c08`)**:
  - Tag mới nhất: **`v1.0.0`** GA (`VD-446`); workspace `main`: **`1.1.0`**. **`ST-309` = `DONE`**, **0 lỗi P0/P1 mở**.
  - Sóng 83 Pha 1 **`DONE` 2/2** (`ST-394a` `f42c6c08`, `ST-394b` `bab7c912`). Đợt 2A (`ps` + `psvn`, Bước 1–9) **PASS 9/9 exit 0** (`ps` gate, WASI `400×2`/`sem 390/390`, `vis-diff 100k lech=0`, staging `vis 1.1.0` `SHA256SUMS` 3/3 OK, `csv-join-smoke 22/22`, `landlock 20/20`, `security_it 79/79`, `psvn` lượt 1 xanh & restore `DIRTY=0`, bench `loadavg 0,19` Q4 `0/10`).
  - Đợi `mps` rảnh → chạy nốt **Đợt 2B** (Bước 10–13 trên `main`) → A0 ký GO & cắt tag annotated **`v1.1.0`**.
- **Trục B — Nhánh cách ly `track/v1.2` (CHẠY NGAY trên `ps` — CẤM merge vào `main` trước tag `v1.1.0`)**:
  - Triển khai **Sóng 84 (`ST-395a..c`)** từ [`ADR-005`](../docs/adr/ADR-005-strict-caps-audit-v12.md) (`#43`, `#120`, `#33` pha 1) & [`ADR-004`](../docs/adr/ADR-004-http-landlock-v12.md) (`#127` Landlock `ABI::V5`) — **0 phụ thuộc mới**, **0 `unsafe`**, **100% additive `1.x`**.
- **Kiến trúc & Chất lượng**: **23 crate / 5 tầng DAG** (`./bin/vis-dag-check` OK) + `vis-host-wasm`; **0 `unsafe`** (R2); R1..R10 PASS; **R8 = 39/40** (`vis-cli/tests` 8/15); **23/23 crate rustdoc sạch**; `BLOCK_COUNT = 31`; `vis-diff 100k lech=0`; báo cáo mới nhất **`R43`** (QUEUE hiện **682 hàng**).

## 2. Luật Vận hành Vĩnh viễn (`VD-279` + `VD-288` + `VD-419` §2 + `VD-439` Q4 + `VD-444` §2 + `VD-452`..`VD-457`)

1. **Hợp đồng SemVer `1.x` ([`docs/COMPATIBILITY-v1.md`](../docs/COMPATIBILITY-v1.md) §1)**: dòng `1.x` là **additive-only** — **KHÔNG** xoá/đổi tên/đổi nghĩa `API-STD` (167), `API-CODES` (56), `API-VBC1` (53+2 + `Span.file_id`), `VIS_PLUGIN_ABI_V1` (`= 1`), `LOCK_PHIEN_BAN` (`= 2`), exit `0/1/2/101/130`, `cap[*]`.
2. **Không tự chấm `DONE` nếu chưa có diff/bằng chứng thực (`VD-452`/`VD-454`)**; tách commit `[ST-###]` khỏi `[ST-00]` (`VD-279`).
3. **Luật Commit Tiếng Việt Có Dấu (`VD-453`)**: mọi thông điệp commit (`[ST-00]`, `[ST-###]`, `[REVIEW]`) bắt buộc viết **tiếng Việt có dấu đầy đủ** (UTF-8), không dùng tiếng Việt không dấu.
4. **Cách ly nhánh tuyệt đối (`VD-457`)**: `main` đóng băng tại `H_code 1.1.0 = f42c6c08`; mọi mã Sóng 84 (`ST-395a..c`) **CHỈ đẩy lên `origin/track/v1.2`**, **CẤM** push/merge vào `main` trước khi A0 cắt tag `v1.1.0`.
5. **CẤM chạy bench/profile đồng thời với gate/fuzz trên `ps`** (`VD-439` Q4); luôn chạy tuần tự ở `loadavg < 2,0`.
6. **CẤM tự cắt `git tag`** (chỉ A0 cắt tag `v1.1.0`).

## 3. Kế hoạch Đang Mở — Sóng 84 trên `track/v1.2` (chạy NGAY trên `ps`) & Sóng 83 Pha 2B trên `main` (khi `mps` rảnh)

| Nhánh / Sóng | Luồng / Task | Phạm vi tệp (disjoint) | Mục tiêu & KPI nghiệm thu |
|---|---|---|---|
| **`track/v1.2`** *(chạy NGAY trên `ps`)* | **W1 · `ST-395a`** *(`READY`)* | `vis-cli/src/{main.rs,cli/run.rs,cli/run_cmd.rs}`, `cli_it.rs`, `cli_it/strict_caps_v12.rs` | **`ADR-005` `#43` + `#120`**: thêm `[--strict-caps]` vào usage `vis test` (`main.rs:24`); truyền `strict_caps`/`no_strict_caps` vào `in_sandbox_check` & `run_dry` (giữ byte-identical mặc định khi không truyền cờ để giữ `cap.rs:46-49,61`); +≥5 test trong `cli_it/strict_caps_v12.rs` (R8 39/40). Xem [`JOURNAL/huong-dan-song84-v12.md`](JOURNAL/huong-dan-song84-v12.md) §1. |
| **`track/v1.2`** *(chạy NGAY trên `ps`)* | **W2 · `ST-395b`** *(`READY`)* | `vis-host-native/src/quyen/{mod,mo}.rs` (+6 test literals), `cli/{run_cmd,run}.rs`, `security_it.rs`, `security_it/audit_caps.rs` | **`ADR-005` `#33` pha 1 (`--audit-caps`)**: `Quyen.audit: bool` + `dat_audit()`, ghi `[audit-caps] thiếu cap[...]` ra `stderr` không chặn ở 3 điểm FS/Proc/Net khi `audit && !siet`; cờ `vis run --audit-caps` (mâu thuẫn `--strict-caps` ⇒ exit `2`); +≥5 test trong `security_it/audit_caps.rs` (R8 39/40). Xem [`JOURNAL/huong-dan-song84-v12.md`](JOURNAL/huong-dan-song84-v12.md) §2. |
| **`track/v1.2`** *(chạy NGAY trên `ps`)* | **W3 · `ST-395c`** *(`READY`)* | `vis-host-linux/src/sandbox.rs`, `vis-host-linux/tests/landlock.rs`, `cli/run.rs` (`probe_landlock`) | **`ADR-004` `#127` (Landlock `ABI::V5`)**: `chon_abi()` / `abi_toi_da()` đàm phán mềm `[V5, V4, V3]` với `HardRequirement` (giữ `Muc::Day` `"mức=đầy đủ"` trên V3/V4/V5, fail-closed `< V3`); báo `ABI=V<n>` ở `probe_landlock` (`cfg(linux)`); cập nhật `landlock.rs` + test đàm phán. Xem [`JOURNAL/huong-dan-song84-v12.md`](JOURNAL/huong-dan-song84-v12.md) §3. |
| **`main`** *(chờ `mps` rảnh)* | **Sóng 83 · `ST-394c`+`d`** *(`READY`)* | Log `/home/ps/vislogs/st394c-*`, `st394c-prefreeze-v110.md`, `R44`, `tag-v110.md` | Đợt 2A (`ps`+`psvn`) đã PASS 9/9 trên `f42c6c08`; khi `mps` rảnh chạy Đợt 2B (Bước 10–13 trong [`JOURNAL/huong-dan-song83-pha2.md`](JOURNAL/huong-dan-song83-pha2.md)) → A0 cắt tag `v1.1.0` rồi merge `track/v1.2`. |

## 4. Lộ trình Dài hạn 4 Chân trời (Chi tiết tại [`docs/ROADMAP-LONG-TERM.md`](../docs/ROADMAP-LONG-TERM.md))

- **`v1.1.0`** *(Sóng 80–83 · `main` đóng băng `f42c6c08`)*: `#31` parent-walk, `cmd --help`/`-h`, `#119` `GoiKhoa.deps` (`LOCK_PHIEN_BAN = 2`). Đợi `mps` rảnh chạy Đợt 2B → cắt tag.
- **`v1.2.0`** *(Sóng 84–88 · đang mở trên `track/v1.2`)*: **Sóng 84** (`#43`, `#120`, `#33` `--audit-caps`, `#127` Landlock V5) → **Sóng 85** (`#83` gzip + async keep-alive, `ADR-002` Bước 2 nối engine + `pool.rs ≤ 700`) → **Sóng 86–88** (`ADR-006` `#114`/`#118` cục bộ + Pre-Freeze `v1.2.0`).
- **`v1.3.0`** *(Sóng 89–93 · `1.x` Additive)*: `ADR-007` (LSP v2 + `.vsix`), `ADR-008` (`std.time`/`std.crypto`/`std.csv`/`toml` đích danh VD), `ADR-009` (`vis fmt` sâu & `vis doc`).
- **`v2.0.0` / VS4** *(Major Breaking)*: `#12`/`#71`/`#72` true concurrency + GC/`ref`/`weak`, `vis.toml`/MVS/`LOCK_PHIEN_BAN = 3`/`#115`/`#118` mạng, `dyn Trait`/`stream`/`set[T]`/`Error.span`/`#33` mặc định/`#143`/`#109a`/`#113`/`#116`/`VIS_PLUGIN_ABI_V2`.

## 5. Cổng & Luật cứng (Áp cho mọi Sóng)

- **Cổng mỗi lát**: `./vis-dev gate --fast` PASS (đã gồm `rustdoc -D warnings`); thêm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM/cache/loader.
- **Luật cứng**: **0 `unsafe`** (R2), R1 ≤ 1.500 (mềm < 1.000), R5 (`SO-NO = 0/196/15/3/1`), R7 (log ≤ 50 KB trong repo, log cổng ra `/home/ps/vislogs/`), **R8 = 39/40 — CẤM TẠO `.rs` CẤP 1 MỚI**, R9, R10 (`API-CODES.txt` ↔ `SPEC.md`), `BLOCK_COUNT = 31`, không `.github/workflows/`.
- **Quản trị nhánh (`AGENTS.md` §6)** & **Lịch DeepSeek (`VD-287`, `AGENTS.md` §5)**: merge xong dọn worktree/nhánh trong 24h; ≤ 8 worktree; đĩa > 10 GB.
