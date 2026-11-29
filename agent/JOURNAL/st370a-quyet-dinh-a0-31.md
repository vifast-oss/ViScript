<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-370a — gói QUYẾT ĐỊNH A0 cho `#31` (lock parent-walk) — journal-only: 2 lựa chọn, khuyến nghị (a) đóng kèm caveat

- **Nhánh** `plan/st370a`, worktree `/home/ps/viswt/st370a`. Nền đề bài **`main` `b92db898`**
  (`[ST-00] QUEUE: them 4 hang ST-370a..d (VD-402)` — docs-only, chỉ 4 hàng `QUEUE`).
  HEAD checkout là **`7a62191d`** (`VD-401: chot Song 58 … + VD-402 mo Song 59`) — **1 commit trước**
  nền đề bài; `b92db898` là con trực tiếp, **0 đổi mã/test**. Giữ nguyên HEAD để tuân lệnh
  **KHÔNG merge/push** (không fast-forward nhánh, không đụng repo chính) ⇒ cổng chạy tại
  `7a62191d` với số test y hệt nền đề bài (**3973**).
- **Lane**: journal-only, **disjoint** với `b` (`#150`), `c` (docs audit), `d` (HEAD hygiene).
  **Không sửa mã**, **không đổi public API**, **không** sửa `agent/SO-NO.md` / `QUEUE.md` /
  `DECISIONS.md` / `SPEC*` (VD-279); `#31` giữ nguyên `mở` cho A0 chốt tại **VD-403**.
  **0 test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** = 38 `crates/*/tests/*.rs` + 1
  `vis-host-linux/tests/*.rs`; `crates/vis-cli/tests` cấp 1 **8/15`). **Không** chạy `vis-diff`
  (0 dòng mã sản phẩm đổi) ⇒ `lech` = **N/A** (VD-289 Phát triển Kiến trúc).
- **Môi trường**: **không rebuild/repro lại** — dùng lại log ST-369a (§1). Gate tự build với
  `TMPDIR=/home/ps/vislogs/st370a-tmp` (**đĩa**, không tmpfs), `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`, `RUSTUP_TOOLCHAIN=1.100.0`.
  Đĩa đầu **13 G** → cuối **9,2 G** (> ngưỡng dừng 5 G ⇒ không HOLD vì disk).

## 1. Kiểm chứng log ST-369a — tồn tại + sha (không build lại)

Artifact nằm ngoài repo (R7). Log tổng hợp đối chiếu:
`/home/ps/vislogs/st370a-evidence-a0-31.log` (42 dòng, sha
`7edb58bc7761e075970d8bcc92490601b95398fe2482699fdb1b7c552643fced`).

| Kiểm | Giá trị |
|---|---|
| File | `/home/ps/vislogs/st369a-repro-before.log` — **tồn tại**, 2670 B / 50 dòng |
| sha256 **đo hiện tại** (full file, gồm dòng sha cuối) | `33053a095445cc0a11ad00e0157d398054e8117c8e889fb1d7d9aaaa77162a23` |
| Dòng sha **tự ghi** trong log | `3fc8f789118fbd60f6413a7cf35f3d43c45e503f5697140b102e97e237ed7f6d` |
| `sha256(head -n -1 log)` | `3fc8f789118fbd60f6413a7cf35f3d43c45e503f5697140b102e97e237ed7f6d` |
| Journal ST-369a ghi nhận | `3fc8f789…` (khớp giá trị tự ghi) |

→ **Không có thay đổi artifact**: `3fc8f789…` là digest của nội dung *trước khi append dòng sha tự-tham-chiếu*;
`33053a09…` là digest của file hoàn chỉnh hiện tại. Đây là artifact tự-tham chiếu thường gặp, không phải lệch nội dung. Script repro vẫn còn: `/home/ps/vislogs/st369a-repro-1.sh` (sha `b3628ea2…`).

## 2. Tóm tắt bằng chứng (không tự sinh thêm số)

UTC repro `2026-11-29T01:21:42Z`, HEAD `a044b1e3`, 4 ca:

| Ca | Kỳ vọng | Kết quả đo được |
|---|---|---|
| (0) `pkg add http@1.0.0` tại root | exit 0 | exit 0; tạo `vis.lock` + `.vis/pkg/{http,util}` |
| (1) `vis.lock` có `entry` | ST-90 đã xong | **2** `"entry":"src/main.vis"` ⇒ vế entry **ĐÃ XONG** |
| (2) `vis check root/main.vis` (main_dir=root, có lock) | pass | `ok 1`, exit **0** |
| (3) `vis check sub/main.vis` (main_dir=`sub`, lock ở cha) | pass nếu parent-walk | `VS0706 1:1 chưa cài gói http`, exit **1** |
| (4) copy lock + `.vis` xuống `sub/` rồi check | pass | `ok 1`, exit **0** |

→ (3) vs (4) cô lập nguyên nhân: **không phải entry, không phải package store**, mà là **lock chỉ tìm trong `main_dir`**.

- **Đã xong**: `entry` (ST-90) + `pkg gc --root` (ST-288/VD-282) — 2/3 vế.
- **Còn lại**: leo ngược tìm `vis.lock` ngoài `main_dir`; root cause ở loader, **không phải lock module**:
  `nap.rs:118` (`main_dir.join("vis.lock").is_file()` → `VS0706`), `nap.rs:121` (`doc_khoa_cua(&main_dir)`),
  `nap.rs:126-132` (`.vis/pkg` từ `main_dir`), `duong_dan.rs:124/144/18/41`; `main_dir` suy từ
  `main_path.parent()` (`nap.rs:458-462`).

## 3. Bàn giao A0 — **2 lựa chọn; khuyến nghị (a)** (chốt tại VD-403)

Builder **không tự đóng nợ** (VD-279). Cả 2 lựa chọn đều **không tuyên bố "đã fix parent-walk"** — vì code không đổi.

### (a) — KHUYẾN NGHỊ: đóng `#31` kèm caveat phạm vi, bằng VD mới

- Căn cứ: 2/3 vế đã xong bằng mã + test có sẵn (`entry` ST-90, GC ST-288). Vế còn lại là **hành vi thiết kế hiện hành**: `vis.lock` chỉ được tìm trong `main_dir` (script đặt ở `sub/` phải có lock ngay trong `sub/` — ca (4) xanh), không phải regression.
- **Caveat bắt buộc ghi nguyên văn trong VD** (không được ghi "đã fix parent-walk"):
  *"main_dir-only là thiết kế hiện hành; entry đã lưu ở ST-90; parent-walk defer GĐ 3 theo VD-282."*
- Cách chốt: A0 (`[ST-00]`) cập nhật `SO-NO.md` (`#31`: `mở → đóng`, kèm caveat, nguồn = log ST-369a + journal này + VD mới) và `§8` đếm thật (dự kiến **215 = 1 mở / 194 đóng / 16 / 3 / 1**, từ **2/193** hiện hành — kiểm lại khi đóng); **không** đổi mã, **không** đổi số lịch sử VD-282/VD-401. Không mở task policy trong Sóng 59.
- Đây là "đóng có phạm vi" đúng lựa chọn hợp lệ đã được VD-282 gợi ý ("tách nợ hoặc đóng có phạm vi").

### (b) — Tài trợ task policy riêng (không tự làm trong Sóng 59)

- Khi chọn: A0 đánh giá parent-walk là tính năng cần có, không chỉ là caveat. Phải chốt trước khi giao Builder:
  (1) dừng leo ở đâu (`root` / `.git` / `vis.toml`); (2) gặp nhiều `vis.lock` chọn cái nào (gần nhất? báo mơ hồ?); (3) `.vis/pkg` nằm ở root lock hay `main_dir`; (4) hành vi với `vis check/run`, LSP overlay và bản WASI; (5) đổi public API: `lib.rs:15 pub mod lock_meta`, `lock_meta.rs:276 pub fn doc_khoa_cua` — A0 quyết mở rộng hay giữ chữ ký cũ.
- **Blast radius**: luân chuyển "gốc lock" qua `giai_pkg` / `doc_tep_goi` / `tach_pkg` / `rel_cua` + giữ nguyên kiểm SHA/diagnostics; dùng chung cho `check/run` + LSP + WASI ⇒ **VD-289 chế độ Phát triển Kiến trúc: Builder KHÔNG tự refactor lớn**; chỉ A0 cấp task riêng, kèm gate + `vis-diff lech=0` khi chạm loader.
- Khi đó `#31` mới chuyển `mở → đóng` sau repro ca (3) xanh **mà không copy lock xuống `sub/`**.

## 4. Cổng xác nhận 0 đổi mã

Lần 1 (`/home/ps/vislogs/st370a-gate-fast-collision.log`, sha `947e57c2…`) **FAIL oan** ở fixture âm của máy kiểm báo cáo: `not ok 3 - fixture bad-status bị bắt nhưng sai lý do` — do **va chạm tệp tạm cố định `/tmp/vrepfx.out`** của `test/report/run_fixtures.sh` với lát khác chạy đồng thời (kiểm trực tiếp `check_report.py --file fixtures/bad-status.json --json-only` cho **8** dòng chứa `queue` ⇒ fixture đúng). Không đổi mã, không sửa script; chạy lại.

Lần 2 (canonical) `./vis-dev gate --fast` ⇒ **PASS, `GATE_EXIT=0`**, log `/home/ps/vislogs/st370a-gate-fast.log`
(4277 dòng, sha `0d655e8959869aa75f7bd421a7346a5a619fbea44346a63e6233dfda41cb11b2`, kèm `.exit` + `.sha256`):

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG self-test: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: 20/20` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **576** hàng QUEUE phủ đủ); fixture âm 5/5 `OK` |
| L0 test | `Summary [114.800s] 3973 tests run: 3973 passed (1 slow), 4 skipped`; `--- L0 test: OK` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

Đúng baseline **3973/3973, 4 skip** của VD-401/VD-402 ⇒ không hồi quy. **Không chạy `vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM (VD-289) ⇒ `lech` = **N/A**. Kiểm chứng 0 đổi mã: `git status --porcelain` rỗng trước và sau gate (trước khi ghi journal này). Đĩa **13 G → 9,2 G** (> 5 G). R8 **39/40**.

## 5. Kết luận ngắn cho A0

- Bằng chứng ST-369a đầy đủ, nguyên vẹn; **không** rebuild, **không** đổi API, **không** đụng repo chính.
- Chọn **(a)** để đóng `#31` kèm caveat như §3; hoặc **(b)** tài trợ task policy riêng. Builder khuyến nghị **(a)** và **không tự áp dụng** lựa chọn nào — sổ/QUEUE/VD thuộc A0 (`[ST-00]`).
