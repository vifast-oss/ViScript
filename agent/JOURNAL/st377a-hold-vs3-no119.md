<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-377a — FIX có điều kiện VS3 #119 (lock v2 không ghi deps) → **HOLD**

- **VD**: VD-416 (mở Sóng 66, `DECISIONS.md:5466-5474`), nợ **#119** (nguồn `archive/journal-pre-v040/st129-lock.md` §9 **#112**, dòng 115-120); `ST-371b` (`JOURNAL/st371b-audit-vs3-st126-129.md:39`) audit "Còn VS3 (đúng)"; A0 `VD-405` (`JOURNAL/quyet-dinh-a0-2026-11-29-vd405.md`) giữ VS3.
- **Worktree**: `/home/ps/viswt/st377a`, nhánh `plan/st377a`, HEAD `8f6feec5896099925c36ca7ad38363e5ca9de339` (nền `main` `3abe1115`, `merge-base = HEAD`, sạch).
- **Vai**: Builder Agent 2 — **không** tự đóng nợ (A0-owned), không merge/push/tag, không đụng docs/sổ (`SO-NO.md`)/`QUEUE.md`/`DECISIONS.md`/`SPEC*`.
- **Đĩa**: 13G available (ngưỡng dừng < 5G — không chạm).
- **Log repro**: `/home/ps/vislogs/st377a-repro-119.log` (mã tĩnh, **không** build nặng), sha256 ghi ở §5.

## 1. Repro (trước khi sửa) — gap có thật, chưa thu hẹp

| Đối tượng | Vị trí | Bằng chứng |
|---|---|---|
| Journal gốc #112 | `archive/st129-lock.md:119` | lock 2 **không** ghi quan hệ dep (chỉ `version_req` tổng hợp); muốn kiểm "đồ thị còn nhất quán" phải giải lại — VS3 |
| Ghi lock | `crates/vis-pkg/src/pkg/khoa.rs:15-61` `gia_tri_khoa` | mỗi gói chỉ `name`,`version`,`version_req`,`entry`,`sha256`,`files` — **không** `deps` |
| Gộp req | `khoa.rs:84-106` `rang_buoc_hieu_luc` | AND(`roots` + mọi `g.deps`) → `sort/dedup/join` thành **một** chuỗi; mất danh tính cha→con |
| Kiểm lock | `khoa.rs:143-173` `lock_con_thoa` | chỉ kiểu từng gói với `version_req` của chính nó + root có gói/thoả; **không** dựng cạnh ⇒ vẫn phải giải lại |
| Nguồn deps | `crates/vis-pkg/src/pkg/goi.rs:26-34,86-94` `GoiCai.deps` | deps có thật lúc giải (từ manifest) nhưng `tao_khoa` (`khoa.rs:176-213`) **không copy** vào `GoiKhoa` |
| Cấu trúc lock | `crates/vis-loader/src/lock_meta.rs:104-114,244-260` `GoiKhoa`/`doc_lock` | không có trường `deps`; đọc lại lock không lấy được deps |
| grep `deps` trong `crates/` | chỉ `pkg/manifest.rs:107`, `pkg_sig.rs:16,90`, test | **0** lần trong `khoa.rs`/`lock_meta.rs` ⇒ vis.lock không mang deps |

=> Đúng lời journal #112; ST-371b/VD-405 không có VD nào thu hẹp sau đó. Gap còn nguyên.

## 2. Đánh giá blast radius — **vượt ngưỡng "bounded"**

1. **API công khai đổi** (trigger trực tiếp): `GoiKhoa` là `pub struct` trong `pub mod lock_meta` (`vis-loader/src/lib.rs:15`), không `#[non_exhaustive]`. Thêm trường `deps` là breaking change với struct-literal ngoài workspace; `Khoa` (pub) dính theo.
2. **Định dạng lock đổi — tương thích ngược**: thêm `deps` vào `packages[]` làm đổi mọi golden byte; cần `Option` + migration trong `Khoa::can_migrate`/`nang_cap_lock` (`lock_meta.rs:128-149`) để lock cũ còn đọc được. Đây là thay đổi định dạng, không phải sửa nội bộ.
3. **> 6 tệp**: `vis-loader/src/lock_meta.rs`, `vis-pkg/src/pkg/khoa.rs`, `vis-pkg/src/pkg/lenh.rs` (`list --json` :279-302, add/update :99-102/257-260), `vis-cli/tests/net_pkg_it/pkg_lock.rs` (:227,316), `vis-cli/tests/net_pkg_it/vs3_pkg_gc.rs` (:184-194), `vis-cli/tests/net_pkg_it/vs3_pkg_gc_multi.rs`/`pkg.rs` (+ có thể docs/SPEC mô tả định dạng lock, A0-owned).
4. R8 (0 `.rs` cấp 1 mới — aggregator `net_pkg_it.rs:1-30` dùng `#[path]`) và cấm `#![allow]` **giữ được**, nhưng không gỡ các trigger (1)-(3).

Không thỏa điều kiện bounded "≤ 6 tệp, 0 API công khai đổi" của VD-416 §1.

## 3. Quyết định

**DỪNG HOLD — giữ nguyên VS3 #119.** Lựa chọn hợp lệ theo VD-416 §1. Không sửa mã, không test, **không** chạy `./vis-dev gate --fast` (baseline **3973/3973** không bị biến đổi) hay `VIS_DIFF_N=100000 ./bin/vis-diff` (không đụng runtime/VM) vì **0 dòng mã đổi**. Không tự đóng nợ, không đụng docs/sổ/QUEUE. Journal #112 giữ nguyên ("y nguyên journal #112"). Chỉ journal này + log ngoài repo.

## 4. Gợi ý cho A0 (không tự thực hiện)

Muốn đóng #119 cần **VD riêng** cho phép: (i) đổi `pub struct GoiKhoa` (hoặc tách lock-internal struct / `#[non_exhaustive]`), (ii) chuẩn hoá định dạng lock 2→3 hoặc thêm `deps` optional kèm policy migration rõ, (iii) re-record mọi golden lock + cập nhật SPEC nếu định dạng lock được mô tả ở đó; rồi mới `gate --fast` 3973 + `vis-diff` 100k `lech=0`. Không phải FIX bounded trong Sóng 66.

## 5. Trạng thái task

Journal-only, 1 commit `[ST-377a] journal: #119 HOLD`. Log: `/home/ps/vislogs/st377a-repro-119.log`, sha256 `7b6c7d6219bfa4e9a6f1f02a7144d9368f6446829144b8d4de3b8efd26c84b11`. Không merge, không push, không tag.
