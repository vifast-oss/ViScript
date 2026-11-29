<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-369b — repro-first `#186`: **ĐÃ ĐƯỢC SỬA TỪ ST-316b**, hai engine cùng từ chối `VS0413`/exit 2 (byte-bằng, không tác dụng phụ) — chỉ **sổ nợ stale**; `0` dòng mã đổi

- **Nhánh** `plan/st369b`, worktree `/home/ps/viswt/st369b`, HEAD
  `a044b1e38eaf08bd2504a274107bde79b91ca140` (`[ST-00] VD-399: chot Song 57 … + VD-400 mo Song 58`).
  Nền giao `main` `6667c2d9e4fc684aef19ed200bc06538fb2aea9a` (VD-400, 4 hàng QUEUE `ST-369a..d`) là
  **con của HEAD** (`git rev-list --count HEAD..main` = **3**, `main..HEAD` = **0**; 3 commit đó là
  `6667c2d9` + `c50f9ca1`/`b7ae2220` docs-only của `ST-369d`). Cùng mẫu các lát journal-only gần đây:
  **0 dòng mã sản phẩm** trên nhánh. **Không** đụng repo chính, **không** merge/push/rebase/tag.
- **Lane**: journal này + driver/log **ngoài repo** (R7), **disjoint** với `ST-369a/c/d`. **0 test mới**,
  **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40**: `crates/*/tests` cấp 1 **38** + `vis-host-linux/tests`
  cấp 1 **1**; `crates/vis-cli/tests` cấp 1 **8/15**). **Không** sửa `agent/SO-NO.md`/`QUEUE.md`/
  `DECISIONS.md`/`SPEC*` (VD-279) — `#186` **giữ nguyên `mở`** trong sổ cho A0 tự chốt.
- **Môi trường**: repro **không build nặng / không ssh** — dùng binary có sẵn
  `/home/ps/vistmp/final-st367b-target/debug/vis` (`vis 0.6.0`, mtime `2026-11-29 10:07:52 +0900`,
  hậu `ST-316b`), sau đó **lặp lại bằng binary vừa build từ HEAD** `target/debug/vis`
  (sha256 `a07686c3…`, §Phụ lục). Gate chạy với `TMPDIR=/home/ps/vislogs/st369b-tmp` (**đĩa**, không
  tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`,
  `RUSTUP_TOOLCHAIN=1.100.0`. Đĩa đầu **6,0 G** → cuối **8,6 G** (không chạm ngưỡng dừng **5 G**).
  `ST-309` vẫn `BLOCKED`.

## 1. Repro — chương trình KHÔNG hợp lệ (`let` cấp tệp + `fn main` gán lại biến)

Hai log: `/home/ps/vislogs/st369b-repro-20261129T012113Z.log` (binary có sẵn ST-367b) và
`/home/ps/vislogs/st369b-repro-head-20261129T012520Z.log` (binary **fresh từ HEAD**). Cùng một tệp
đầu vào, **kết quả byte-bằng nhau trên cả hai binary**. Nguồn repro là ca khoá của
`crates/vis-cli/tests/lang_it/st316b.rs` (xem §2).

| Ca (tệp trong `/home/ps/vistmp/st369b-repro/`) | Lệnh | Exit | stdout | stderr | Đọc |
|---|---|---|---|---|---|
| `exact.vis`: `let x: int = 1` + `fn main(): x = 2; print(x)` | `run` (interp) | **2** | **rỗng** | `exact.vis:4:5: error VS0413: không gán được cho \`let\`/tham số (chỉ \`var\` mới gán được, §4.1)` | **từ chối tĩnh**, không chạy thân hàm |
| cùng ca | `run --vm --no-cache` | **2** | **rỗng** | **y hệt interp từng byte** | **không còn lệch thông điệp** |
| cùng ca | `check` | **1** | TAP `not ok 1 … # VS0413 4:5 …` | rỗng | cũng đỏ (trước ST-316b từng xanh oan) |
| `exact-side.vis`: thêm `print("TOPLEVEL-SIDE-EFFECT")` cấp tệp + `print("MAIN-RAN")` trong `main`, vẫn `x = 2` | `run` / `run --vm` | **2 / 2** | **cả hai rỗng** | `VS0413` tại `5:5`, byte-bằng | **không bên nào thực thi có tác dụng phụ** — điều kiện nâng mức của A0 **không xảy ra** |
| `pattern.vis`: `let (a, b) = (1, 2)` + `a = 3` | `run` / `run --vm` | **2 / 2** | rỗng | `VS0413` `4:5`, byte-bằng | pattern cấp tệp cũng bất biến |
| `var-ok.vis` (đối chứng dương): `var x: int = 1` + `x = 2; print(x)` | `run` / `run --vm` | **0 / 0** | `2` / `2` | rỗng | `var` vẫn gán được, hai engine cùng in `2` |
| `hon-hop.vis` / `hon-hop-side.vis`: `let x = 1` + `fn main` **không gán lại** | `run` / `run --vm` | **0 / 0** | `MAIN-RAN` (câu lệnh cấp tệp bị bỏ theo thiết kế) | rỗng | **không phải repro #186** — đây là chương trình hợp lệ; chỉ ghi để phân biệt bề mặt |

`cmp -s` trên `stderr` của `exact.run` và `exact.run_--vm_--no-cache` ⇒ **BYTE-IDENTICAL**
(`sha256` cả hai = `f5f81c9a…`, Phụ lục). Kết luận repro: **cả hai engine cùng từ chối trước mọi
tác dụng phụ** ⇒ rơi đúng nhánh **"chỉ lệch thông điệp / đã xử lý"** của giao việc, **không phải gap
thật**, **không nâng mức**.

## 2. Bằng chứng mã — `#186` đã đóng từ `ST-316b` (`da5590e3`, `VD-293`)

| Lớp | Vị trí | Nội dung |
|---|---|---|
| Fix | commit `da5590e3` `[ST-316b] #199 … + #186 parity + #145 + #47`, nền `5cbb7853` | `crates/vis-types/src/tyck/{mod.rs,gan.rs}`, `crates/vis-hir/src/symbols.rs`: cờ `let_cap_tep[sym]` được ghi **trước** khi kiểm thân hàm; `gan.rs` báo `VS0413` dù `ty_of` còn `{error}` **chỉ** cho ràng buộc `let` cấp tệp ⇒ lỗi tĩnh, chặn trước codegen/runtime |
| Test khoá | `crates/vis-cli/tests/lang_it/st316b.rs` (3 ca) | `gan_vao_let_cap_tep_hai_engine_cung_tu_choi` assert `exit` bằng nhau `=2`, `stderr` **y hệt**, chứa `VS0413` + `không gán được cho \`let\`/tham số` + `:4:5:`, `stdout` rỗng, `check` đỏ; 2 ca còn lại phủ pattern + đối chứng `var` |
| Audit độc lập | `agent/JOURNAL/review-st316b.md` §4 (Gatekeeper, `da5590e3`) | "nền `5cbb7853` **interp exit 1 `VS0405`**, **VM exit 0 in `2`**, `check` **xanh** ⇒ đúng lỗi được mô tả. Nay: **cả 2 engine exit 2**, cùng `VS0413` … y hệt, `check` exit 1"; 3/3 ca xanh, luật R1..R9/DAG PASS, cổng 3870/3870 |
| Sổ | `agent/QUEUE.md` hàng `ST-316b` (VD-293) | ghi rõ "đóng **`#186`** (interp `VS0405`/exit 1 vs VM exit 0 → cả hai `VS0413`/exit 2)" |
| **Không nhất quán** | `agent/SO-NO.md:276`, dòng cập nhật `VD-399` (`#31`/`#150`/`#186` giữ mở) | vẫn ghi `#186` **"mở — chờ xử lý riêng, không chặn đợt này"** dù `ST-316b`/`VD-293` đã đóng. Đây là **sổ stale**, không phải lỗi còn sống; repro §1 xác nhận mã hiện hành đã đúng |

Các nợ `ST-237` phát hiện cùng đợt (`#157..#166`) đã được `ST-238` xử lý; riêng `#186` được A0 tách
ra "báo riêng, không phải hồi quy" (`agent/QUEUE.md` hàng `ST-238`) rồi đóng ở `ST-316b`. Lát này
**không sửa lại mã**, chỉ tái lập trạng thái hiện hành và chỉ ra chỗ sổ cần A0 đính chính.

## 3. Blast radius — không tự đổi mã, không tự đóng nợ (VD-289)

Để "sửa" `#186` thêm lần nữa sẽ đụng cùng lúc `vis-types/src/tyck/{gan,mod}.rs`,
`vis-hir/src/symbols.rs`, `vis-cli/tests/lang_it/st316b.rs`, parity interp↔VM, cache bytecode,
`vis-diff` 100k và gate 3 OS — trong khi **không có lỗi để sửa**. Builder dừng ở đây: **0 dòng mã**,
0 fixture/test mới, **không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`** (`lech` = **N/A** khi 0 đổi mã),
không đụng sổ nợ/DECISIONS/QUEUE/SPEC, không merge/push/tag. Kiểm chứng 0 đổi mã:
`git status --porcelain` trước gate rỗng; sau gate vẫn rỗng (trước khi ghi journal này),
`git diff --stat` rỗng, `git diff --stat main...HEAD` rỗng.

## 4. Cổng xác nhận 0 đổi mã

`./vis-dev gate --fast` với env như trên, log `/home/ps/vislogs/st369b-gate-fast.log`
(sha256 Phụ lục) ⇒ **PASS, `GATE_EXIT=0`**, khớp **baseline 3973** của `VD-397`/`VD-399`
(HEAD `a044b1e3`, không hồi quy):

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG self-test: OK`, `self-test case âm: OK`, `build: OK`, `readme-examples: 20/20 khối xanh` ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **572** hàng QUEUE phủ đủ) |
| L0 nextest | `Starting 3973 tests across 66 binaries (4 tests skipped)` → `Summary [80.760s] 3973 tests run: 3973 passed, 4 skipped` |
| Kết luận | `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` |

R8 **39/40**, 0 tệp `.rs` cấp 1 mới (đúng yêu cầu giao việc). **Không chạy `vis-diff`** (0 đổi mã).

## 5. Đề xuất Agent 0 (không tự áp)

1. **Chốt `#186` `mở → đóng` theo dạng "đã fix thật từ `ST-316b`/`VD-293`, hết hạn"** — căn cứ
   repro §1 (binary fresh từ HEAD: interp ≡ VM byte-bằng, `VS0413`/exit 2, `stdout` rỗng, `check` đỏ)
   + test `lang_it/st316b.rs` 3/3 + audit `review-st316b.md` §4. **Caveat bắt buộc**: không ghi
   "lát `ST-369b` sửa chẩn đoán" (lát này **0 dòng mã**), không ghi "thiết kế đúng ngay từ đầu"
   (đúng là **fix thật** ở `da5590e3`; trước đó VM từng ghi ô global và in `2`).
2. **Đính chính sổ**: `agent/SO-NO.md:276` và dòng cập nhật `VD-399` (`#31`/`#150`/`#186` giữ mở)
   đang **stale** so với `agent/QUEUE.md` hàng `ST-316b`. A0 tự sửa (`SO-NO.md` là tệp A0-owned),
   Builder **không đụng**. Sổ sau đính chính: tổng dòng **215 giữ nguyên**, `mở 3 → 2` / `đóng 192 → 193`
   (chỉ đổi nhãn, không thêm/bớt số nợ).
3. **Giữ nguyên cách đóng của `ST-238`**: `#186` "không phải hồi quy, báo riêng" — lát này chỉ báo
   lại trạng thái đã đóng kèm bằng chứng tái lập; **không** mở lại nợ, **không** tạo số nợ mới.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st369b-repro-20261129T012113Z.log` | `efcab8fc5cf6955b5f5be9e01fbe38a2c92e03f8811599f4fb252037d020b169` |
| `/home/ps/vislogs/st369b-repro-head-20261129T012520Z.log` | `0e960ff1ace8e1ea249a25e172b0caa6aecb77baedc93363c73d021df0989416` |
| `/home/ps/viswt/st369b/target/debug/vis` (binary fresh từ HEAD, repro lượt 2) | `a07686c3fa26f2afa631f80b0d3804fc09b9b6e9d8766bb6373fd2cb0e191135` |
| `/home/ps/vistmp/st369b-repro/exact.run.err` = `exact.run_--vm_--no-cache.err` | `f5f81c9a9fd92c2a474c82882554b12f59b0f19f2bf08947a110daaee58d4391` |
| `/home/ps/vislogs/st369b-gate-fast.log` | `8482a9002af7f6a383fcc381ca327fbad27e435072ddedfc50e99d5f8c3e0dc8` |

> Binary có sẵn `/home/ps/vistmp/final-st367b-target/debug/vis` dùng ở lượt 1 đã bị dọn bởi
> `vis-gc-targets` của luồng khác **sau khi repro**; vì vậy lượt 2 chạy lại bằng binary vừa build từ
> HEAD (sha ở bảng trên) để artefact luôn tái lập được. Cả hai lượt cho kết quả byte-bằng nhau.
