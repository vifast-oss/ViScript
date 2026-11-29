<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-378b — Repro-first audit VS3 `#71` (rendezvous / wait-set) — STALE

- **Người làm**: Builder Agent 2 (lane **journal-only**), 2026-11-29.
- **Worktree** `/home/ps/viswt/st378b`, nhánh `plan/st378b`, HEAD `56ddd37a`; nền giao `main`
  `f899b6a3` là +1 commit (4 dòng `QUEUE` `ST-378a..d`), `git merge-base main HEAD` = HEAD ⇒ bám
  đúng mốc. **Không** đụng repo chính, **không** merge/push, **không** đụng lane a/c/d.
- **Phạm vi**: 0 dòng mã sản phẩm, **KHÔNG** tự đổi sổ (`agent/SO-NO.md` §4/§5/§8 A0-owned),
  `DECISIONS.md`, `QUEUE.md`, `SPEC*`, báo cáo `R<n>`. **Không** chạy `vis-diff` (VD-289).
- **Log ngoài repo (R7)**: repro `/home/ps/vislogs/st378b-audit-20261129T025729Z.log`;
  gate `/home/ps/vislogs/st378b-gate-fast.log`, sha256
  `72f29eff60736e2d380808cdeb34abd4fe345254901ccab3298355e54e24f1dc`.
- **Đĩa**: 13 G trước, 8,2 G sau gate (> 5 G) ⇒ không dừng.

## 1. Câu hỏi

`#71` (nguồn R15 §5 / VD-123) nằm trong §5 "Nợ chuyển VS3" (`SO-NO.md:317`) và dòng chính
(`SO-NO.md:158`): *"Không rendezvous: `chan(0)` bị từ chối runtime `VS0505` nhưng exit 1, không
phải 2; chưa có wait-set"*. Mục này **không** nằm trong danh sách đã audit ở các sóng 60–66,
nên được chọn cho lane này (cùng lane còn audit `#83`, journal riêng).

## 2. Repro-first — bằng chứng (file:line / grep hit)

| Vế của `#71` | Hiện trạng | Bằng chứng |
|---|---|---|
| "chưa có wait-set" | **Đã xong** | `crates/vis-runtime/src/rt/chan.rs:2` header `VS3-2a/2b — wait-set rendezvous chan(0)`; `:145` `send_waiters.push_back`, `:176` + `:305` `recv_waiters.push_back`, `:182` `close_rendezvous` đánh thức; `crates/vis-runtime/src/rt/select.rs:2` wait-set nhiều kênh. |
| "không rendezvous" | **Đã xong (có phạm vi)** | `chan.rs:41` `let rendezvous = frame && cap == 0`; `:108` `send_rendezvous`, `:156` `recv_rendezvous`. Test `crates/vis-conformance/tests/async_api_it/vs3_chan0.rs:2` (VS3-2a) có **13** `#[test]` (grep hit trong log), interp↔VM. |
| "exit 1, không phải 2" | **Lỗi thời** | `crates/vis-runtime/src/rt/ops.rs:49` giữ `cap == 0 && !frame.enabled ⇒ VS0505`; `JOURNAL/st372b-audit-vs3-12-16-17-19.md:45/67` ghi rõ ca hiện hành assert **exit 101** theo R9/C1 (VD-123 ghi exit 1). |
| Đường đồng bộ | **Giữ có chủ đích** | `vs3_chan0.rs:4` "runtime mặc định vẫn từ chối `chan(0)`"; VD-282 (`DECISIONS.md:3897`) đóng `#19` có phạm vi: rendezvous frame/async 13/13, runtime đơn luồng từ chối là đúng thiết kế. |
| Tiền lệ A0 | **Đã đóng cùng bản chất** | VD-282 (`DECISIONS.md:3895`) đóng `#16` (wait-set + close `d060f5a`, 13/13) và `#17` (timeout + select 17+25 ca). `JOURNAL/st372b-…md:54-56` đã phán quyết `#16/#17/#19` STALE. |

## 3. Phán quyết

**STALE** — `#71` là bản trùng của `#16`/`#17`/`#19` theo nghĩa R15, đã được VS3-2a/2b triển
khai và A0 đóng tại VD-282; sổ `SO-NO.md:158/317` vẫn mang văn phạm cũ. Không có by chứng nào
cho thấy wait-set/rendezvous còn thiếu.

## 4. Đề xuất Agent 0 (không tự thực hiện)

1. Thêm note đóng/thu hẹp cho `#71` ở `SO-NO.md:158` trỏ VD-282 + VS3-2a/2b, **cùng phạm vi với
   `#19`** (frame/async 13/13; runtime đồng bộ từ chối đúng thiết kế). Giữ nguyên số gốc (R5),
   không mở lại nợ đã đóng.
2. Đính chính cụm "exit 1, không phải 2" → "exit 101 theo R9/C1" nếu A0 thấy cần; không sửa VD-123
   (VD-142).
3. `#72` (drain/wait-set, `SO-NO.md:159/318`) có cùng nguồn VD-123 nhưng **không** nằm trong phạm
   vi audit này — để A0 quyết riêng; lane này không phán quyết `#72`.
4. `SO-NO.md`, `DECISIONS.md`, `QUEUE.md`, `SPEC*`, `R<n>` **không bị sửa** trong lane này.

## 5. Cổng

`TMPDIR=/home/ps/vislogs/st378b-tmp CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 ./vis-dev gate --fast`
⇒ **EXIT 0 / PASS**; `L0 summary: 3973 tests run: 3973 passed, 4 skipped` (khớp baseline);
`vis-dev check: PASS`, `report-check: PASS` (37 báo cáo, 608 hàng QUEUE), self-test R1..R10 OK;
R8 self-test (`> 15 test binary vis-cli`, `> 40 tổng`) xanh — **R8 39/40**, không tạo tệp `.rs`
cấp 1 mới. Không chạy diff/nightly/soak.

## 6. Trạng thái

Journal-only, 1 commit `[ST-378b] journal: VS3 #71 stale`. Không merge, không push.
