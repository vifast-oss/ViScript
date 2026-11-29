<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-370b — Kiểm/log trạng thái `#150` (psvn `audit_span`): **CÓ BẰNG CHỨNG MỚI** — lỗi **MÃ** trên Windows, đã xanh trên psvn từ 2026-11-25; **sổ stale, chờ A0 chốt**

> **Người làm**: Builder Agent 2 · worktree `/home/ps/viswt/st370b`, nhánh `plan/st370b`, HEAD
> `7a62191d990182ab431c3b7d11c774462a64f508` (`[ST-00] VD-401: chot Song 58 … + VD-402 mo Song 59`).
> Nền giao `main` `b92db89840be0e8b5c944123b34c1810e947e8fa` là **con của HEAD**
> (`HEAD..main` = **1**, `main..HEAD` = **0**; 1 commit đó là `b92db898` `[ST-00] QUEUE: them 4 hang ST-370a..d`,
> docs-only, **không** đụng mã). Cùng mẫu các lát journal-only gần đây: **0 dòng mã sản phẩm** trên nhánh.
> **Không** đụng repo chính, **không** merge/push/rebase/tag.
> **Lane**: journal này + log **ngoài repo** (R7), **disjoint** với `ST-370a/c/d`. **0 test mới**,
> **0 tệp `.rs` cấp 1 mới** (R8 giữ **39/40**: `crates/*/tests` cấp 1 **38** + `vis-host-linux/tests` cấp 1 **1**;
> `crates/vis-cli/tests` cấp 1 **8/15**). **Không** sửa `agent/SO-NO.md`/`QUEUE.md`/`DECISIONS.md`/`SPEC*`
> (VD-279) — `#150` **giữ nguyên `mở`** trong sổ cho A0 tự chốt.
> **Phạm vi VD-289**: **KHÔNG ssh, KHÔNG soak, KHÔNG full-gate 3 OS, KHÔNG build nặng thêm** — chỉ đọc
> log/report có sẵn trên đĩa `/home/ps/vislogs/` rồi chạy 1× `./vis-dev gate --fast` (§4).

## 1. Nguồn gốc `#150` — phân loại ban đầu (để đối chiếu cái "mới")

- `agent/archive/journal-pre-v040/st171-psvn-audit-span.md` (2026-11-17): gate psvn trên clone sạch
  (`/c/Users/ps/viscript-moi`, HEAD `ede97dc`) dừng ở L0:
  `audit_span::moi_node_hir_mang_dung_file_cua_tep_sinh_ra_no` — *"phải audit được ≥10 đơn vị đa tệp
  (thấy 0) — fixture thiếu?"* (60 passed / 1 failed trong suite `vis-cli --bin vis`).
  Đã kiểm: `git ls-files` mac = psvn = **2210**, `git status --porcelain` psvn rỗng ⇒ **không thiếu fixture**;
  R29 psvn dừng ở `cap_proc` ⇒ ca này **chưa từng chạy** trên psvn ⇒ **không phải hồi quy tách repo**,
  mà là **lỗi Windows chưa từng lộ** — nghi phân giải `./` trong `modules::load_full` (trả `None`/0 đơn vị).
- `agent/DECISIONS.md:1130` (**VD-192 · Q11 = A**, 2026-11-18): `audit_span` trên psvn thành **nợ mới
  `#150`** kèm log clone sạch; **không chặn mac/Linux**. Từ đó `#150` nằm trong nhóm "giữ mở đến khi A0
  chốt" (`VD-401`/`VD-402`: `#31`/`#150`).

## 2. Bằng chứng **MỚI** trên đĩa (read-only, sau ngày phát sinh nợ)

| # | Artefact (đĩa, đã có sẵn) | Dòng / trích dẫn | Ý nghĩa |
|---|---|---|---|
| 1 | `/home/ps/vislogs/win-full-final3.log` — psvn, `MINGW64_NT-10.0-26300`, HEAD `03a7c0ff…`, mtime `2026-11-25 09:15 +0900` | `:3063` `test audit_span::moi_node_hir_mang_dung_file_cua_tep_sinh_ra_no ... ok`; cuối log `[exit=0]` | **Ca từng đỏ nay `ok` trên Windows**, trong một `vis-gate-windows --full` **xanh** |
| 2 | `/home/ps/vislogs/peak3-psvn-result-20261127T033939Z.md` + `peak3-psvn-20261127T033939Z/psvn-gate-full.log` — psvn @ `0dc9207a…` (origin/main sau ST-322b) | gate log `:3183` `test audit_span::... ok`; `:4679` `[exit=0]`, `vis-remote-exit=0`, `gate-rc.txt=rc=0`; `test result:` **3863 passed / 0 failed**, `host_conformance` 54/54, `vis-targets` FAIL=0 | **Chốt lại trên nền mới hơn**: ca xanh, toàn gate psvn exit 0. Report ghi rõ "chain peak1 (`Command`) → peak2 (`ngau_nhien_os`) → **peak3 xanh**, BLOCKED được giải" |
| 3 | `grep -rin "audit_span.*FAILED\|audit_span.*not ok\|FAILED.*audit_span\|not ok.*audit_span" /home/ps/vislogs/` | **rỗng** | Không còn ca `audit_span` đỏ nào trong toàn bộ log trên đĩa |
| 4 | Mã hiện hành `crates/vis-loader/src/audit_span.rs:511` / `:555` (trong worktree) | hàm `moi_node_hir_mang_dung_file_cua_tep_sinh_ra_no`; assert `"phải audit được ≥10 đơn vị đa tệp (thấy {so_don_vi}) — fixture thiếu?"`; test tự quét `test/**` lấy mọi tệp có `use ./…`/`use pkg.…` rồi nạp bằng `modules::load_full` | Đúng là **ca #150**, không phải ca cùng tên khác; nằm ở `vis-loader` (đã được tách từ bin `vis-cli`) |

*Phụ lục đối chiếu*: `/home/ps/vislogs/win-full-final.log` (psvn @ `e70c4664`, 2026-11-25 09:00) cũng có
`audit_span ... ok` ở `:3155`, nhưng gate kết thúc `[exit=2]` do **lý do khác** (không dùng làm bằng chứng
gate xanh — chỉ dùng làm bằng chứng ca xanh). Log psvn peak1/peak2 (2026-11-27 01:04/03:20) đỏ ở
`unused import` (`Command`, rồi `ngau_nhien_os`) ở bước **clippy**, **không** phải `audit_span`.

## 3. Phân loại — **MÃ, đã giải trong mã hiện hành** (không phải nền, không phải hồi quy tách repo)

- `#150` là **lỗi mã**: phân giải đường dẫn tương đối `use "./…"` trong `modules::load_full` trên Windows
  (MINGW64) làm **0 đơn vị đa tệp** được nạp ⇒ assert `≥10` fail. Cùng cây, cùng fixture, mac/Linux xanh ⇒
  **không phải lỗi nền/thiếu fixture**, cũng **không phải hồi quy tách repo** (R29 psvn chưa từng chạy ca này).
- Ca này **đã xanh trên psvn** trong các log có sẵn từ **2026-11-25** (`03a7c0ff`) và chốt ở **2026-11-27**
  (`0dc9207a`, peak3 exit 0) — tức đã được giải bởi công việc winport/đường dẫn đi trước, **không phải** bởi
  lát `ST-370b` này (lát này **0 dòng mã**). VD-307 (2026-11-27) đã ghi nhận psvn peak3 PASS @ `0dc9207a`.
- Vì vậy `#150` hiện là **nợ stale trong sổ** (`SO-NO.md` §8 vẫn `2 mở / 193 đóng`, dòng VD-401 ghi
  "`#150` giữ mở"), **không phải lỗi còn sống**. Builder **không tự đóng** — A0 chốt (VD-279/VD-402).

## 4. Blast radius / cổng xác nhận 0 đổi mã

Không sửa mã ⇒ **không chạy `VIS_DIFF_N=100000 ./bin/vis-diff`** (`lech` = **N/A**), không fixture/test mới,
không đụng sổ/QUEUE/DECISIONS/SPEC, không merge/push/tag. Kiểm chứng 0 đổi mã: `git status --porcelain`
rỗng trước và sau gate (trước khi ghi journal này), `git diff --stat` rỗng.

`./vis-dev gate --fast` chạy **1 lần** với `RUSTUP_TOOLCHAIN=1.100.0`, `TMPDIR=/home/ps/vislogs/st370b-tmp`
(**đĩa**, không tmpfs), `CARGO_BUILD_JOBS=2`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_INCREMENTAL=0`;
log `/home/ps/vislogs/st370b-gate-fast.log` (sha256 ở cuối).

| Kiểm | Kết quả |
|---|---|
| Toolchain | `vis-dev: chọn cargo /home/ps/.cargo/bin/cargo (1.100.0; yêu cầu ≥ 1.100.0)` |
| `vis-dev check` | `fmt: OK`, `clippy: OK`, `luật R1..R10: OK`, `DAG self-test: OK`, `self-test case âm: OK`, `build: OK`, doc-examples OK ⇒ **PASS** |
| `report-check` | **PASS** (37 báo cáo, **576** hàng QUEUE phủ đủ) |
| L0 nextest | `Starting 3973 tests across 66 binaries (4 tests skipped)` → `Summary [64.053s] 3973 tests run: 3973 passed, 4 skipped` |
| Kết luận | **`GATE_EXIT=0`**, `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)` — khớp baseline **3973/4 skip** của `VD-401`/`VD-402` |

R8 **39/40**, **0** tệp `.rs` cấp 1 mới. Đĩa `/home/ps` **12 G → 8,8 G** trong lát này (≥ ngưỡng dừng **5 G**,
không dừng); `ST-309` vẫn `BLOCKED`.

## 5. Đề xuất Agent 0 (không tự áp)

1. **Chốt `#150` `mở → đóng`** theo dạng **"lỗi mã Windows đã được giải trong mã hiện hành, hết hạn"** —
   căn cứ §2 (psvn `03a7c0ff`/`0dc9207a`: `audit_span ... ok`, peak3 exit 0, 3863 passed/0 failed) + §3.
   **Caveat bắt buộc**: (a) bằng chứng là **log có sẵn**, **không phải lượt chạy mới** của lát này (VD-289 cấm
   ssh/3-OS) — không ghi "lát `ST-370b` sửa mã"; (b) **không** ghi "thiết kế đúng ngay từ đầu" — đúng là lỗi
   `load_full`/`./` trên Windows từng lộ (ST-171), đã xanh về sau; (c) giữ nguyên cách ghi của VD-192:
   "nợ mới, **không chặn mac/Linux**".
2. **Đính chính sổ**: `agent/SO-NO.md` §8 (dòng `Cập nhật` VD-401: "`... #150 giữ mở`") và dòng cập nhật
   `VD-402` đang **stale**. A0 tự sửa (`SO-NO.md` là tệp A0-owned), Builder **không đụng**. Sổ sau đính
   chính: tổng dòng **215 giữ nguyên**, `mở 2 → 1` / `đóng 193 → 194` (chỉ đổi nhãn, không thêm/bớt số nợ).
3. **Không tạo số nợ mới**, không mở lại `#150`. `#31` giữ nguyên (A0 đã defer ở VD-401 — cần policy
   parent-walk lock, việc khác). `ST-309` vẫn `BLOCKED`, không tag `v0.6.0`/`v1.0.0-rc1`.

---

### Phụ lục — sha256 artefact

| Tệp | sha256 |
|---|---|
| `/home/ps/vislogs/st370b-gate-fast.log` | `4c088402c57a4c9a900c11dbdf8a473a37b34556edd897284dae3a4129cc4227` |
| `/home/ps/vislogs/peak3-psvn-20261127T033939Z/psvn-gate-full.log` | `a45b002468e13c966e4db69bae7181d4656f5f86c4014c650637c2fd17498d85` (theo `sha256.txt` của peak3) |
| `/home/ps/vislogs/win-full-final3.log` | (log có sẵn, đọc trực tiếp — không chỉnh sửa) |
