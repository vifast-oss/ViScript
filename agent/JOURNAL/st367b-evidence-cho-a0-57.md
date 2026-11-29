<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-367b — gói bằng chứng A0 cho `#57` (journal-only): frontend `--vm` chạy lại dù cache codegen hit — **2 lựa chọn, khuyến nghị (a) chốt kèm caveat**

- **Nhánh** `plan/st367b`, worktree `/home/ps/viswt/st367b`, HEAD
  `12a6904d36ca6c92abdfddce2a871b4054c49fd9` (`[ST-00] VD-394: chot Song 55 … + VD-395 mo Song 56`).
  Nền giao `main` `fa6a694d4ec27861e678d500661d57c9b7488e2d`
  (`[ST-00] VD-396: refine Song 56 (fix #99 that) + QUEUE ST-367a..d`) là **con trực tiếp** của HEAD
  (`git log HEAD..main` = đúng 1 commit docs-only, `git log main..HEAD` rỗng, `merge-base = HEAD`,
  `git diff --stat main...HEAD` rỗng) ⇒ cùng mẫu các lát trước, **0 dòng mã sản phẩm** trên nhánh.
  **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal-only, disjoint với `a` (`a` sửa bytecode/VM). **Không sửa mã**, **không đổi VM**,
  **không** sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); `#57` giữ nguyên `mở`
  cho A0. **0 test mới**, **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40** —
  `find crates/*/tests vis-host-linux/tests -maxdepth 1 -name '*.rs'` = **39**,
  `crates/vis-cli/tests` cấp 1 = **8/15**). **Không** chạy `vis-diff` (0 mã sản phẩm đổi).
- **Môi trường**: repro scaling dùng **binary có sẵn** `/home/ps/ViScript/target/debug/vis` (sha
  `cd83c6c4edce899a765bfc0149be71aace385fabfabc6674bc0ccfcc387de2d1`, `vis 0.6.0`) — **không build
  nặng cho repro**. Gate tự build riêng ở `CARGO_TARGET_DIR=/home/ps/vistmp/st367b-target`,
  `TMPDIR=/home/ps/vistmp/st367b-tmp` (**đĩa**, không tmpfs), `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, toolchain `RUSTUP_TOOLCHAIN=1.100.0`
  (`cargo 1.100.0 (3acc79c0c)`, vis-dev tự chọn `/home/ps/.cargo/bin/cargo`). Đĩa đầu **9,7 G** →
  cuối **7,4 G** (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk).

## 1. Kiểm chứng 3 log có sẵn — tồn tại + sha khớp

Mọi artifact nằm **ngoài repo** (R7). Log tổng hợp đối chiếu:
`/home/ps/vislogs/st367b-evidence-index.log` (sha
`aaa9ce1409294415fe42ce7f3f5fe26148226db7115a6579231efaf05da80600`, driver
`st367b-evidence-index.sh` sha `afb81960edb4126be7ce84c538c761d7386711c17ed966ec6d7500eb5b60382c`).

| Artifact | Kích thước | sha256 đo lại | Khớp journal gốc? |
|---|---:|---|---|
| `/home/ps/vislogs/st356b-repro-57.log` | 2451 B | `a11bebfbf6bfd05789a5f57aa3d5db34d164a2b41af930be5b523e0e93dad489` | **YES** (ST-356b) |
| `/home/ps/vislogs/st356b-repro-57-strace.log` | 811 B | `46e22dd459b37da4caad029d1b5ceb0921d420717e7d0a3cfe315d60ec0aad5c` | **YES** (ST-356b) |
| `/home/ps/vislogs/st365b-repro-cachehit.log` | 1935 B | `7d2ace0f398b249a0785818473f0c11a49687f07e65b4f936879f019246c7dae` | **YES** (ST-365b) |

Trích đoạn khoa (đã đối chiếu trong index log): `wall_ms=7 exit=0` ×3; `[VS0208 count] 1` ×3;
`VS0208: run1=1 run2=1 run3=1`; strace cache ấm `2× openat …st356b-repro-input.vis` rồi mới
`1× openat …81323aba….vbc`; ST-365b `source opens on warm run: 2`, `vbc opens on warm run: 1`.
Ba log **chưa bị thay đổi** kể từ lúc chốt ⇒ dùng lại được, không cần build/repro lại.

## 2. Repro scaling nhẹ trên tệp lớn — xác nhận chi phí frontend tăng theo nguồn

Driver `/home/ps/vislogs/st367b-scaling-repro.sh` (sha
`176f01d8a4e3d09f12f629350ac1ead33ccf500829ef412fb668b383245940f3`), log
`/home/ps/vislogs/st367b-evidence-scaling.log` (sha
`4960442cc1d5ba06e165ee93d96ff0a0dd5327fc1f1c8e28bfa62a5239ee9f5c`). Dùng một binary duy nhất,
cache riêng `XDG_CACHE_HOME=/home/ps/vislogs/st367b-scale-cache`. Dọn `vifast/` trước mỗi size,
giữ nguyên cho 2 lần sau. Ca: `N` dòng `let aI = I` phẳng + `let k="a"` + `let m={[k]:1}` + `print(m)`;
`{[k]:1}` phát `VS0208` ở lower ⇒ đầu dò "frontend đã chạy lại".

| N | bytes | wall lần 1 / 2 / 3 (ms, debug) | exit | `VS0208` | steps | `.vbc` mtime (3 lần) | stdout |
|---:|---:|---|---:|---:|---:|---|---|
| 200 | 3 641 | 12 / 14 / 14 | 0 | **1 / 1 / 1** | 412 | `…09:40:20.2723369200` (không đổi) | `{[a]: 1}` |
| 2 000 | 39 841 | 64 / 89 / 68 | 0 | **1 / 1 / 1** | 4012 | `…09:40:20.4363387710` (không đổi) | `{[a]: 1}` |
| 5 000 | 102 841 | 232 / 300 / 222 | 0 | **1 / 1 / 1** | 10012 | `…09:40:20.8993439990` (không đổi) | `{[a]: 1}` |

**Strace cache ấm (N=5 000, không `--tap`)**: `2× openat` tệp nguồn `flat-5000.vis` rồi mới `1×
openat` tệp `.vbc` read-only, exit 0 — **thứ tự y hệt log ST-356b/ST-365b** dù binary mới hơn.

**Kết luận scaling**: ở mọi kích thước, `.vbc` **cùng mtime** ⇒ cache codegen **hit thật**, nhưng
`VS0208` vẫn `1/1/1` và loader vẫn mở lại nguồn ⇒ **frontend chạy lại trước khi tra cache**. wall
tăng theo nguồn (~12 ms ở 200 dòng → ~250 ms ở 5 000 dòng) ⇒ chi phí lặp là **parse/lower/tyck**,
không phải overhead cố định của CLI. Đây là bằng chứng bổ sung định lượng cho caveat của lựa chọn (a).

*Ghi chú ngoài phạm vi (không mở nợ, không sửa)*: lần thử đầu dùng chuỗi biểu thức `0+1+…+(N-1)`
bị `stack overflow` ở N ≥ 2 000 (recursive-descent); đổi sang `let` phẳng thì chạy sạch. Phát hiện
này **không thuộc `#57`**, không đưa vào sổ nợ, không sửa mã.

## 3. Đối chiếu mã nguồn (kế thừa ST-356b/ST-365b, **không tự sửa**)

| Địa điểm | Đọc được gì |
|---|---|
| `run_cmd.rs:233-246,272-281` | Nguồn `read_to_string` vô điều kiện; comment **ST-87b/VD-109** ghi rõ **fast-path cache một tệp đã bị BỎ** (đọc khoá v1 trong khi mọi ghi dùng khoá v2 ⇒ nhánh chết). Đường duy nhất: nạp module → frontend → `khoa_multi` (hit chỉ bỏ codegen). |
| `cache.rs:68-134` | `khoa_multi(files, mode)` xây khoá từ **`loaded.files` = output frontend** ⇒ muốn tra cache phải chạy frontend trước. Khoá phủ `PHIEN_BAN`/`VERSION`/bảng thẻ/4 trục phiên bản ⇒ invalidate đúng. |
| `modules/state.rs:21-35,58-91` | `cache_phu` là `thread_local!` **theo tiến trình**, chỉ nhớ text tệp phụ trong cùng 1 lần load ⇒ **không có cache frontend liên tiến trình**. |
| `vis-lsp/analysis/host.rs:42,120-136` (ST-354a/VD-370) | `kq_cache: HashMap<uri,(text,Rc<KetQua>)>` — **LSP đã cache `KetQua`** cho đường phân tích chính (nhóm PLAIN ~0,9 ms) ⇒ editor không chịu chi phí lặp; riêng completion sentinel `#66` là góc khác. |
| `agent/SO-NO.md:144` | Vẫn ghi nguyên văn "*mọi lần `--vm` vẫn parse/lower/check (~1 ms tệp nhỏ) rồi mới tra cache codegen; không còn đường bỏ frontend*" — góc này **đã được ghi nhận trong `#57`**. |

⇒ `--vm` CLI là **một lần parse cho mỗi lời gọi tiến trình** (inherent); LSP (tiến trình dài hạn) đã
cache. Không có lỗi correctness: stdout/exit như nhau ở mọi lần trong cả 3 log cũ và scaling.

## 4. Bàn giao A0 — **2 lựa chọn, khuyến nghị (a)**

Builder **không tự đóng nợ** (VD-279). Đây là tiền đề để A0 chốt `#57`:

### (a) — **Khuyến nghị**: chốt "đúng thiết kế / hết hạn, kèm caveat" bằng VD mới

- Căn cứ: kiến trúc hiện hành cố ý **luôn chạy frontend, chỉ cache codegen** (ST-87b xoá fast-path
  v1 vì nhánh chết); `--vm` CLI là một lần parse mỗi tiến trình, không có đường bỏ frontend;
  LSP đã cache `KetQua` (ST-354a/VD-370) nên editor không chịu chi phí lặp; không hồi quy correctness.
- **Caveat measured bắt buộc ghi trong VD**: tệp nhỏ ~**7 ms**/lần (log ST-356b/365b); tệp lớn
  **~12 → ~68 → ~250 ms** theo 200 → 2 000 → 5 000 dòng (log scaling này); warm run vẫn `VS0208
  1/1/1` + `2×` mở nguồn. Đây **không** phải "frontend đã được cache", mà là "chi phí frontend lặp
  được chấp nhận". Không tuyên bố đã có cache liên tiến trình.

### (b) — Tài trợ task riêng "cache frontend liên tiến trình"

- Khi nào chọn: A0 đánh giá chi phí lặp trên tệp lớn là đáng fix thật. Cần chốt:
  (1) khoá `(rel, text/mtime, mode, deps, bảng thẻ, PHIEN_BAN)` + invalidate khi đổi compiler;
  (2) chỉ định path được bỏ frontend (tối thiểu `--vm` cache ấm, không đổi warning/diag), đồng bộ
  `cache::khoa_multi`;
  (3) xử lý nhánh vẫn cần frontend mỗi lần (chẩn đoán/`Severity::Warning` `VS0208`, `--tap`,
  `--dump-deps`, `--sandbox-check`/`--dry`, `use pkg.*`/strict-caps, `--stdin` (VD-270 vốn tắt cache),
  LSP cache phiên `#81`);
  (4) ca đỏ-trước + gate 3 OS + `vis-diff` `lech=0` + bump `PHIEN_BAN`; đóng `#57` khi repro
  chuyển sang "lần 2 không còn `VS0208` / loader không mở lại nguồn".
- **Blast radius** toàn bộ compiler/runtime/VM + 3 OS ⇒ **VD-289 chế độ Phát triển Kiến trúc: Builder
  KHÔNG tự refactor lớn**; chỉ A0 cấp task riêng.

## 5. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` với env mục "Môi trường" ⇒ **PASS, `GATE_EXIT=0`**, log
`/home/ps/vislogs/st367b-gate-fast.log` (sha
`d11a532866e92c82d27f54bf60d6226b18fef4a76f3498c19d355b0ce4c8dacd`, kèm `.exit` + `.sha256`):

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `toolchain: OK`, `release: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 564 hàng QUEUE phủ đủ) |
| L0 test | `Summary [66.236s] 3971 tests run: 3971 passed, 4 skipped`; `--- L0 test: OK` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

Đúng baseline **3971/3971, 4 skip** ⇒ không hồi quy. **Không chạy
`VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM
(VD-289 Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain`
và `git diff --stat` rỗng trước gate; sau gate vẫn rỗng (trước khi ghi journal này); `git diff --stat
main...HEAD` rỗng. R8 **39/40**, 0 tệp `.rs` cấp 1 mới. Đĩa cuối **7,4 G** (> 5 G).

## 6. Phạm vi lát & sổ nợ

Journal-only, **0 dòng mã sản phẩm**, **0 test mới**, **0 diff**, R8 **39/40**. Repo chính nguyên
vẹn, **không** merge/push/tag. Sổ `agent/SO-NO.md` giữ nguyên `#57 = mở`; `#9`/`#23`/`#57`/`#99`
GIỮ MỞ (theo VD-396: Song 56); gap `#205` giữ; `ST-309` vẫn `BLOCKED`; không tuyên bố phát hành;
VD-289 (Phát triển Kiến trúc) tiếp diễn. Chỉ gói bằng chứng để **A0 quyết riêng**.

- Commit: `[ST-367b] journal: #57 evidence-cho-A0` (chỉ tệp journal này).
- Evidence: `st367b-evidence-index.log` (sha `aaa9ce14…`) + `st367b-evidence-scaling.log` (sha
  `4960442c…`), driver tương ứng ngoài repo.
- Gate: `st367b-gate-fast.log` — PASS **3971/3971**, 4 skip, exit 0, sha `d11a5328…`.
