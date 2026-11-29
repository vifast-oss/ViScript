<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-371b — Audit VS3 `#113`/`#114`/`#115`/`#118`/`#119` (ST-126..129 §8) — journal-only, đề xuất A0

- **Nhánh** `plan/st371b`, worktree `/home/ps/viswt/st371b`, HEAD
  `ba2c6371b87ddd58c8c6f4def1a11285c10a319b` (`[ST-00] journal: cong dinh ky VD-289 cuoi Song 59`).
  Nền giao `main` `d66411ee` (`[ST-00] QUEUE: them 4 hang ST-371a..d` (VD-404)) là **1 commit sau**
  HEAD; `git merge-base main HEAD` = HEAD ⇒ worktree bám đúng mốc, khác biệt duy nhất là 4 dòng QUEUE
  (không đụng lane này). **Không** đụng repo chính, **không** merge/push/tag, **không** diff.
- **Lane**: journal này + log **ngoài repo** (R7):
  `/home/ps/vislogs/st371b-audit-vs3-st126-129.log`, `/home/ps/vislogs/st371b-gate-fast.log`,
  `TMPDIR=/home/ps/vislogs/st371b-tmp` (đĩa riêng, không tmpfs). `CARGO_BUILD_JOBS=2`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture**, **không** đụng `agent/SO-NO.md`
  (`§5`/`§6` A0-owned), `DECISIONS.md`, `QUEUE.md`, `SPEC*`, hay báo cáo `R<n>`.
- **Nguồn sự thật**: 4 journal đã archive tại `agent/archive/journal-pre-v040/` (đường dẫn cũ
  `JOURNAL/st126..129` trong SO-NO/R23 giờ trỏ vào đây) §8/§9; `agent/SO-NO.md` §5 (dòng 321–326)
  + §6 (dòng 201–207); `agent/reports/R23-viscript.md` §6 (dòng 119–125); mã hiện hành tại HEAD.

## 1. Ánh xạ số (SO-NO số mới ← journal-local số cũ)

| SO-NO | Journal | Nội dung | Ghi chú |
|---|---|---|---|
| **#113** | `st126-dong-bang-api.md` §8 **#105** | `TEN_THE` không ràng buộc lúc biên dịch | VS3 |
| **#114** | `st126-dong-bang-api.md` §8 **#106** | `hash nguồn` VBC1 ≠ khoá cache, không đối chiếu | VS3 |
| **#115** | `st127-semver.md` §8 **#108** | quy ước "điền 0" khi thiếu thành phần phiên bản | VS3 |
| **#116** | `st128-resolver.md` §8 **#109** | `next_block()` = 801 | ngoài phạm vi yêu cầu, vẫn VS3 |
| **#117** | `st128-resolver.md` §8 **#110** | `@1.2.3` = ghim | **đóng ở ST-354b** (VD-370) |
| **#118** | `st128-resolver.md` §8 **#111** | yanked + registry mạng + chữ ký | VS3 |
| **#119** | `st129-lock.md` **§9 #112** (không phải §8) | lock không ghi quan hệ phụ thuộc | VS3 |
| **#142** | `st129-lock.md` §9 **#113** | `pkg update <tên>` ghim mọi gói | **đóng ở ST-288** |

## 2. Kết quả audit — mục nào stale / còn VS3

| # | Kết luận | Bằng chứng mã hiện hành |
|---|---|---|
| **113** | **Stale / thu hẹp** | `crates/vis-conformance/tests/lib_api_it/api_dong_bang.rs:229-316`: `moi_lenh()` liệt kê **mọi** biến thể `Instr` + assert `lenh.len() == TEN_THE.len()` (297-301), `tag() == chỉ số` (303-308), `ten_the(tag).unwrap_or_else(panic)` (309-310) — đúng phương án "script kiểm `match` của `tag()`" mà nợ #105 đề xuất, bắt ca "thêm biến thể mà quên thêm tên". `format.rs:386` `TEN_THE` đã **53→55** (ST-246 thêm `Format`/`IndexOpt`); `st246_version_compat.rs:67` khoá `SO_THE == 55`. Caveat: danh sách là **thủ công**, không phải macro/`variant_count` sinh tự động — nếu quên ở **cả hai** danh sách thì test không thấy. |
| **114** | **Thu hẹp một phần** (core cross-check vẫn VS3) | `crates/vis-bytecode/src/codegen.rs:224` vẫn `hash: source_hash(text)` (văn bản tệp chính); `crates/vis-loader/src/cache.rs::khoa_multi` vẫn là hash closure riêng, có `bang_the_hash()`. **Không có** chỗ đối chiếu `source_hash` ↔ khoá cache trong loader/verifier (grep 0 hit). **Nhưng** ST-246 (VD-244) đưa `VERSION` vào khoá + `load_verified` từ chối artifact v1: `st246_cache_compat.rs` (`artifact_v1_sai()` → nếu tái dùng in `999` thay vì `42`) chứng minh hậu quả "bytecode cũ dùng nhầm" đã bị chặn; `cache.rs::PHIEN_BAN` có 20+ nhãn đổi ngữ nghĩa (vd241…st367a) ⇒ cache cũ tự vô hiệu. Dư nợ: trường `source_hash` vẫn là bản sao không ai kiểm (chưa VBC2 header). |
| **115** | **Còn VS3** (đúng) | `crates/vis-loader/src/semver.rs:12` vẫn ghi "thiếu thành phần … điền 0 khi so sánh"; `san()` :174-214 và ca :511-527 khoá `>1.2 = >1.2.0` (không theo Cargo `>=1.3.0`). `DECISIONS.md` **không** có VD nào đổi quy ước này — vẫn là lựa chọn Agent 2 chờ A0. |
| **118** | **Stale 2/3 — chỉ còn `yanked`** | `registry mạng`: **xong** — `crates/vis-pkg/src/pkg/registry_http.rs` (VS3-5a/5b, VD-271, HTTP/HTTPS index+tarball). `chữ ký`: **xong** — `crates/vis-pkg/src/pkg_sig.rs` Ed25519 trên `vispkg-sig1`, `VS0708` (ST-288/VD-273), `crates/vis-pkg/tests/sig_it/{vs3_registry_https,vs3_registry_sig}.rs`. `SO-NO.md:117` (#30) và `:169` (#82, ST-349b/VD-360) đã ghi nhận registry HTTP/S + `pkg gc`. `yanked`: **chưa có** — grep `yanked` toàn `crates/` = 0 (chỉ còn ở journal/SO-NO/R23). |
| **119** | **Còn VS3** (đúng) | `crates/vis-pkg/src/pkg/khoa.rs::gia_tri_khoa` (14-60) chỉ ghi `lock`/`roots`/`packages`; mỗi gói = `name`,`version`,`version_req`,`entry`,`sha256`,`files` — **không** có trường `deps` (name→req). `rang_buoc_hieu_luc` (83+) gộp AND ràng buộc gốc+dep nhưng chỉ lưu chuỗi tổng hợp; `install` kiểm từng gói với `version_req` của chính nó ⇒ muốn kiểm "đồ thị còn nhất quán" vẫn phải giải lại, y nguyên lời journal #112. `#142` (soft-pin ST-288) là nợ khác, không đóng #119. |

## 3. Đề xuất A0 (chỉ đề xuất — sổ giữ nguyên)

1. **#113**: đính chính từ "không có ràng buộc" → "có danh sách `moi_lenh()` thủ công + assert trong
   `api_dong_bang` (bắt quên tên khi thêm thẻ); chưa sinh tự động lúc biên dịch". Có thể **đóng kèm
   caveat** hoặc giữ VS3 ở mức hẹp "macro/variant_count".
2. **#114**: đính chính hậu quả đã được chặn bởi ST-246 `VERSION` + `bang_the_hash`; giữ VS3 chỉ
   phần "chưa đối chiếu `source_hash` khi nạp (VBC2)" hoặc **đóng kèm caveat "đã thu hẹp"**.
3. **#118**: **thu hẹp thành `yanked`/phiên bản rút chỉ** (registry HTTP(S) + Ed25519/VS0708 đã xong
   ở VS3-5a/b/c). Không mở lại việc đã làm; nếu muốn theo dõi riêng thì cấp số nợ mới cho `yanked`.
4. **#115**, **#119**: **giữ nguyên `chuyển VS3`** (audit xác nhận còn đúng).
5. Ngoài phạm vi: `#116` vẫn VS3; `#117` đã đóng ST-354b; `#142` đã đóng ST-288 — không đề xuất đổi.
6. `agent/SO-NO.md` §5 (dòng 321–326) và §6 (dòng 201–207) **không bị sửa** trong lane này; A0 tự
   cập nhật khi chốt.

## 4. Cổng + phạm vi

- `TMPDIR=/home/ps/vislogs/st371b-tmp CARGO_BUILD_JOBS=2 ./vis-dev gate --fast` ⇒ **EXIT 0 / PASS**
  (`L0 summary: 3973 tests run: 3973 passed, 4 skipped` — khớp baseline 3973; `vis-dev check: PASS`;
  `report-check: PASS`, 37 báo cáo/580 hàng QUEUE).
- Log `/home/ps/vislogs/st371b-gate-fast.log`, sha256
  `b5a4f10715ee3ca003a5be736008ec4c062ecda58a040024c512b57cc4590f93`.
- Audit summary `/home/ps/vislogs/st371b-audit-vs3-st126-129.log`.
- **R8 39/40** (self-test "tổng > 40 bị bắt" PASSED ở dòng 161 của log); **không** tạo tệp `.rs` cấp 1
  mới, **không** chạy `vis-diff` (không đụng compiler/runtime/VM).
- Disk trước cổng: `/` 12G avail (> 5G) ⇒ không dừng.
