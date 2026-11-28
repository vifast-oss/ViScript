<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-360b — xác minh lại `#57` từ log có sẵn: frontend `--vm` vẫn chạy trước cache `.vbc` — **GAP VẪN CÒN, GIỮ NỢ `mở`, đề xuất A0 GIỮ MỞ**

- **Nhánh** `plan/st360b`, worktree `/home/ps/viswt/st360b`, HEAD
  `e7858891c086b80657d4f6a92586ec7622df1dbc` (`[ST-00] VD-380: chot Song 48 … + VD-381 mo Song 49`).
  Nền giao `main` `1bdecfc479d136d0ccc305c5fdac03ebe18d93ee` (`[ST-00] QUEUE: them 4 hang
  ST-360a..d`, VD-381) là **con trực tiếp** của HEAD (`git log HEAD..main` = đúng 1 commit docs-only,
  `git log main..HEAD` rỗng) ⇒ cùng mẫu với các lát trước, **0 dòng mã sản phẩm** trên nhánh.
  **Không** đụng repo chính, **không** merge/push/tag/rebase.
- **Lane**: journal-only, **chỉ đọc/xác minh log có sẵn** — **không** build mới, **không** repro mới,
  **không** sửa VM/codegen/loader, **không** test/fixture mới, **không** diff. Mọi artifact nằm **ngoài
  repo** (R7). **Không** sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*` (VD-279); nợ `#57`
  giữ nguyên `mở`. R8 giữ **39/40** (39 tệp `.rs` cấp 1 trong `crates/*/tests/` + `vis-host-linux/tests/`;
  `crates/vis-cli/tests` cấp 1 = **8/15**).
- **Môi trường**: đĩa `/dev/nvme0n1p2` đầu **14 G** → cuối **7,0 G** (> ngưỡng dừng 5 G ⇒ **không**
  HOLD vì disk). Gate dùng `TMPDIR=/home/ps/vistmp/st360b/gate-tmp` (**đĩa**, không tmpfs),
  `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, toolchain `RUSTUP_TOOLCHAIN=1.100.0`.

## 1. Nguồn bằng chứng (đã có từ ST-356b, không tạo lại)

| Artifact | sha256 | Ghi chú |
|---|---|---|
| `/home/ps/vislogs/st356b-repro-57.log` | `a11bebfbf6bfd05789a5f57aa3d5db34d164a2b41af930be5b523e0e93dad489` | trung hệt giá trị ghi trong journal ST-356b |
| `/home/ps/vislogs/st356b-repro-57-strace.log` | `46e22dd459b37da4caad029d1b5ceb0921d420717e7d0a3cfe315d60ec0aad5c` | trung hệt giá trị ghi trong journal ST-356b |
| `/home/ps/vislogs/st360b-evidence-2026-11-28T22:10Z.log` | `ff13f0159fca94c13190ae9aaa34a17e4b11f4e33a1a2416ac7a499031f6c634` | bản tóm tắt đối chiếu của lát này (ghi đè lên 2 log gốc, không đổi dữ liệu) |

Hai log gốc **chưa bị thay đổi** kể từ lúc ST-356b chốt (sha khớp) ⇒ bằng chứng dùng lại được, không cần
chạy lại binary hay build lại nguồn (đúng yêu cầu journal-only của lát này).

## 2. Đối chiếu — `VS0208` **1/1/1** dù cache codegen hit thật

3 lần `vis run --vm --tap <f>` cùng một binary, cache ấm:

| Lần | `wall_ms` | exit | `VS0208` | `.vbc` (số / mtime) | stdout |
|---|---:|---:|---:|---|---|
| 1 (cache lạnh → tạo cache) | 7 | 0 | **1** | 1 / `2026-11-29T06:07:09.4872341210` | `{[a]: 1}` |
| 2 (cache ấm) | 7 | 0 | **1** | 1 / `2026-11-29T06:07:09.4872341210` | `{[a]: 1}` |
| 3 (cache ấm) | 7 | 0 | **1** | 1 / `2026-11-29T06:07:09.4872341210` | `{[a]: 1}` |

Dòng `SUMMARY` trong log gốc: `VS0208: run1=1 run2=1 run3=1`. Cả 3 lần stderr đều có
`TAP version 13` / `1..1` / `warning VS0208 …` / `ok 1 … (steps=12)`. Tệp `.vbc` **cùng mtime** ở cả
3 lần ⇒ không ghi lại ⇒ cache codegen **hit thật**, nhưng `VS0208` (phát ra ở lower/frontend) **vẫn
được in lại mỗi lần** ⇒ parse/lower/check đã chạy lại trước khi tra cache.

**Strace bổ trợ** (cache ấm, không `--tap`): `2× openat` tệp nguồn `st356b-repro-input.vis` rồi mới
`1× openat` tệp `.vbc` (read-only), tiến trình kết thúc exit 0. Thứ tự "mở nguồn → rồi mới mở cache"
khớp chính xác mô tả của `#57`.

## 3. Kiểm chứng không có fix mới kể từ VD-374

- `git log --oneline e67943e1..main -- crates/vis-cli/src/cli/run_cmd.rs crates/vis-loader crates/vis-types/src/lower`
  → **rỗng**: không có commit nào đụng đường frontend/loader/lower kể từ lúc A0 chốt VD-374 (chot
  Song 45, `#57` GIỮ MỞ).
- `agent/SO-NO.md:144` vẫn ghi dòng `| 57 | Frontend chạy mỗi lần … | R13 §5 | **mở** |`.
- `agent/DECISIONS.md` VD-374: `#57` **gap thật, GIỮ MỞ**, blast radius lớn ⇒ A0 quyết riêng,
  KHÔNG tự sửa; VD-376…VD-380 tiếp tục giữ `#57` mở.
- `agent/QUEUE.md` (trên `main`) dòng `ST-360b`: "*Chỉ cập nhật bằng chứng `VS0208` 1/1/1 dù cache
  hit, KHÔNG tự đổi VM; nếu vẫn gap ⇒ giữ nợ, journal + gate; A0 quyết riêng*".

## 4. Kết luận: **gap vẫn còn — KHÔNG phải "đã xử lý"**

Bằng chứng hành vi (1/1/1 + strace) khớp với kết luận ST-334c/ST-356b, môi trường nền mới hơn
(HEAD `e7858891`, sau VD-380/VD-381) nhưng **không có thay đổi mã** nào làm hết hạn nợ. Vì vậy lát
này **KHÔNG** commit dạng `#57 da xu ly`, **KHÔNG** đề xuất A0 đóng hết hạn.

**Đề xuất A0 (không tự áp): GIỮ MỞ `#57`**, nhất quán VD-374. Khi mở task riêng cần chốt:
(a) định nghĩa khoá cache frontend liên tiến trình `(rel, text/mtime, mode, deps, bảng thẻ,
PHIEN_BAN)` + invalidate khi đổi compiler; (b) chỉ định path được bỏ frontend (tối thiểu `--vm`
cache ấm, không warning/diag đổi), đồng bộ `cache::khoa_multi`; (c) xử lý các nhánh vẫn phụ thuộc
frontend mỗi lần (chẩn đoán/`Severity::Warning` `VS0208`, `--tap`, `--dump-deps`,
`--sandbox-check`/`--dry`, `use pkg.*`/strict-caps, `--stdin`, LSP cache phiên `#81`); (d) ca
đỏ-trước + gate 3 OS + `vis-diff` `lech=0` + `PHIEN_BAN` bump. Hoặc nếu A0 chấp nhận kiến trúc
"luôn chạy frontend, chỉ cache codegen" (~7 ms tệp nhỏ debug, không hồi quy ST-87b) thì đóng dạng
`không làm có lý do` bằng **VD mới**, ghi rõ caveat measured. Builder không tự đóng (VD-279).

## 5. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` với `TMPDIR=/home/ps/vistmp/st360b/gate-tmp`, `CARGO_BUILD_JOBS=2`,
`CARGO_PROFILE_DEV_DEBUG=0`, `RUSTUP_TOOLCHAIN=1.100.0` ⇒ **PASS, `GATE_EXIT=0`**, log
`/home/ps/vislogs/st360b-gate-2026-11-28T22:10:33Z.log` (sha256
`2991c15c34d2d10eb88e541923ff992453a64a475936e13efdc4e3647327c503`, kèm `.sha256` + `.exit`).

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `build: OK`, `readme-examples: OK` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, 536 hàng QUEUE phủ đủ) |
| L0 test | `Summary [124.567s] 3965 tests run: 3965 passed (1 slow), 4 skipped`; `--- L0 test: OK` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

Cùng số **3965/3965, 4 skip** với mốc VD-380 ⇒ không hồi quy. **Không chạy
`VIS_DIFF_N=100000 ./bin/vis-diff`**: 0 dòng mã sản phẩm đổi, không đụng compiler/runtime/VM (VD-289
chế độ Phát triển Kiến trúc) ⇒ `lech` = **N/A**. **Kiểm chứng 0 đổi mã**: `git status --porcelain` và
`git diff --stat` rỗng trước gate; sau gate chỉ có đúng tệp journal này (chưa commit), `git diff
--stat main...HEAD` rỗng; R8 **39/40**, 0 tệp `.rs` cấp 1 mới. Đĩa cuối **7,0 G** (> 5 G).

## 6. Phạm vi lát & bàn giao

Journal-only, **0 dòng mã sản phẩm**, **0 test mới**, **0 diff**, R8 **39/40**. `git status --porcelain`
sạch trước khi ghi journal; **không** merge/push, repo chính nguyên vẹn. Sổ `agent/SO-NO.md` giữ
nguyên `#57 = mở`; `#9`/`#23`/`#57`/`#66`/`#99` GIỮ MỞ (VD-380: **215 = 8 mở / 187 đóng / 16 / 3 / 1**);
gap `#205` giữ; `ST-309` vẫn `BLOCKED`; không tag, không tuyên bố phát hành; VD-289 (Phát triển
Kiến trúc) tiếp diễn.

- Commit: `[ST-360b] journal: #57 van gap` (chỉ tệp journal này).
- Evidence: `/home/ps/vislogs/st360b-evidence-2026-11-28T22:10Z.log`.
- Gate: `/home/ps/vislogs/st360b-gate-2026-11-28T22:10:33Z.log` — PASS 3965/3965, 4 skip, exit 0.
- Disk cuối **7,0 G** (> 5 G) ⇒ không HOLD.
