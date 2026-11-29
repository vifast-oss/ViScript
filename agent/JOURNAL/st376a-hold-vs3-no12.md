<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-376a — FIX có điều kiện VS3 #12 (async song song + GC) → **HOLD**

- **VD**: VD-414 (mở Sóng 65, `DECISIONS.md:5444-5452`) · nợ **#12** (nguồn VD-123; VD-372b tại `:5368` xác nhận "còn VS3")
- **Worktree**: `/home/ps/viswt/st376a`, nhánh `plan/st376a`, HEAD `c90c85eb9186280c410276e7657290089bf93597` (nền `main` `71820f2b`, sạch)
- **Vai**: Builder Agent 2 — **không** tự đóng nợ (A0-owned), không merge/push/tag, không đụng docs/sổ (`SO-NO.md`)/`QUEUE.md`
- **Đĩa**: 13G available (ngưỡng dừng < 5G — không chạm)
- **Log repro**: `/home/ps/vislogs/st376a-repro-12.log` (120 dòng, trích mã tĩnh — **không** build nặng), sha256 `f6ddfd9cc473c87baf61aeb63368a1cb7b85239e15eb4aae73bbc592b12bcbf3`

## 1. Repro (trước khi sửa) — nợ có thật, nhưng là "quyết định thiết kế", không phải lỗi

| Đối tượng | Vị trí | Bản chất |
|---|---|---|
| Mức thật #12 | `ROADMAP.md:391,407` | "worker/GC/song song thật; **chưa bật default**"; "chưa bật runtime mặc định, chưa worker/GC" |
| ST-212 | `ROADMAP.md:321` | **HOÃN** — `vd212-thiet-ke-ghi-chu.md`, re-scope ~2 tuần |
| ST-212 | `QUEUE.md:500` | **READY** (chưa làm), tiêu chí CPU `W=min(nproc,N)` ≥ `0,6×min(nproc,N,4)`, deep-copy, `VS0508` |
| Thiết kế A0 | `archive/proposals/vd212-thiet-ke-ghi-chu.md:3-7` | **CHỈ TÀI LIỆU — KHÔNG merge mã**; **VD-240 chọn hướng (b)** giữ một luồng + test grid; hướng (a) để sau |
| Điều độ | `JOURNAL/st339a-repro-59-da-xu-ly.md:39` | song song thật **đã điều độ sang VS3** theo VD-123 (#12) |
| Xác nhận | `DECISIONS.md:5368` (VD-372b) | "#12 (async song song + GC) **còn VS3**" |
| Default CLI | `cli/run_cmd.rs:25-26` | `workers = 1usize` — "mặc định 1 = đường cũ, **không đổi default**" (ST-292 P4) |
| API opt-in | `vis-interp/src/lib.rs:259,308` | `run_workers_local/parallel` đều **`#[doc(hidden)]`** (test/opt-in) |
| Đường chạy | `cli/run_cmd.rs:203,482-723` | nhánh `WorkerPool` chỉ khi `workers > 1`; `workers==1` đi một luồng |
| SPEC | `docs/SPEC.md:641` | "Không work-stealing; **không song song mặc định**; async vẫn một luồng logic" |

Hạ tầng song song **đã có** (`WorkerPool` + `SendValue::to_send` deep-copy + `VS0508` +
`WorkerMode::Parallel` + CLI `--workers N`), nhưng bị chốt opt-in/test-only. Grep `GC|garbage|
reclaim|free_list|thu hồi` trong `crates/vis-runtime/src/worker/` → **0 kết quả**: không có công
tắc GC để bật; "GC" trong #12 là chu trình `Rc` của scheduler một luồng (VD-123), không phải
hạ tầng sẵn có chờ bật default.

## 2. Đánh giá blast radius — **vượt ngưỡng "bounded"**

1. **Đụng điều độ từ chối đã thiết kế** (trigger trực tiếp của HOLD): VD-240 (A0) chọn hướng (b)
   một luồng; `ST-292 P4` ghi "không đổi default"; `ST-339a/#59` "đúng thiết kế `--vm` một luồng";
   `VD-372b` giữ #12. Bật default là đảo ngược quyết định A0 — **A0-owned**, không phải FIX.
2. **Đổi hành vi quan sát được / golden**: hướng (b) được chọn chính để giữ **0 golden đổi**;
   hướng (a) đổi **3–6 `.out` + 12–16 `.vis`** (`vd212-...:51`), VD-212 Q11 nói ~28 golden.
   Vi phạm ràng buộc "byte-identical interp↔VM" trên `test/sem/async/*.vis` (§2.3 của thiết kế).
   `print` trong `async fn` cần buffer-then-join + **VD mới định nghĩa spawn-output semantics**
   (thiết kế `:58`).
3. **Đổi SPEC công khai**: `docs/SPEC.md:641` phải viết lại; SPEC chỉ sửa qua Agent 0 (AGENTS.md §1.2).
4. **> 6 tệp**: CLI default + engine (interp/vm/runtime) + golden `.out` (~3–6) + ca `.vis`
   (~12–16) + SPEC/docs — vượt xa ngưỡng bounded.
5. `0 API công khai đổi` có giữ được (đổi default không đổi signature), nhưng các trigger (1)–(4)
   đủ để HOLD theo `VD-414 §1`. R8 (0 `.rs` cấp 1 mới) và cấm `#![allow]` không gỡ được trigger.

## 3. Quyết định

**DỪNG HOLD — giữ nguyên VS3 #12.** Đây là **lựa chọn hợp lệ** theo VD-414 §1. Không sửa mã,
không test, không chạy `vis-dev gate --fast` hay `VIS_DIFF_N=100000 ./bin/vis-diff` vì **không có
thay đổi mã** (0 dòng) — baseline **3973/3973** không bị biến đổi. Không tự đóng nợ, không đụng
docs/sổ/QUEUE. Chỉ journal này + log ngoài repo.

## 4. Gợi ý cho A0 (không tự thực hiện)

Muốn bật async song song làm default cần **VD riêng** ghi đè VD-240 / ST-292 P4 / ST-339a,
kèm (i) định nghĩa `spawn` printed-output semantics trong SPEC (A0-owned), (ii) re-record golden
interp↔VM byte-identical, (iii) đo CPU `W=min(nproc,N)` ≥ `0,6×min(nproc,N,4)`, rồi mới
`gate --fast` 3973 + `vis-diff` 100k `lech=0`. Không phải FIX bounded trong Sóng 65.

## 5. Trạng thái task

Journal-only, 1 commit `[ST-376a] journal: #12 HOLD`. Không merge, không push, không tag.
