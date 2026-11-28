<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-364c — `docs/design-66-cache.md`: thiết kế cache `ThanhVien` cho fix `#66` (docs-only)

- **Nhánh** `plan/st364c`, worktree `/home/ps/viswt/st364c`. Nền đề bài `main 4918b8cf`;
  worktree lúc nhận việc ở `f48930ce` (= `main~1`) nên đã đưa nhánh lên đúng `4918b8cf` bằng
  `git reset --hard` (cây sạch, chưa có commit, **không** merge/ghi vào repo chính).
- **Lane**: `docs/design-66-cache.md` + journal này. **0** dòng mã sản phẩm, **0** test, **0** dep,
  **0** tệp `.rs` cấp 1 mới, **không** đụng `crates/` (disjoint với `ST-364a`), **không**
  `#![allow(...)]`, **không** cargo/gate/vis-diff, **không** merge/push/tag, không đổi
  `QUEUE`/`DECISIONS`/`SO-NO`/`SPEC`.
- Đĩa: đầu **12 G** → cuối **8,9 G** (`df -h /home/ps`), luôn **> ngưỡng dừng 5 G**.

## 1. Nội dung tài liệu

`docs/design-66-cache.md` (157 dòng) gồm:

1. **Vấn đề + bằng chứng**: đường gọi completion sau `.` từ `server/run.rs:185-190` qua
   `tra_loi_completion`/`ds_goi_y` tới `tu_van_ban_sua` (lex → parse → lower → `gom` chèn
   sentinel `__vis`). Median **63,502 ms** so với **0,925 ms** của đường cache `KetQua`,
   **68,64×**, `all_equal_result=True` ⇒ gap hiệu năng, không phải sai kết quả. Log nguồn
   `/home/ps/vislogs/st354a-repro-66.log` (sha `137aa08f…99d1ce8`) và
   `/home/ps/vislogs/st360a-evidence-66.log` (sha `8e04ada7…49e363`); log B cho thấy latency
   tăng gần tuyến tính theo số dòng (1,224 → 12,105 → 43,760 → 83,121 ms).
2. **Thiết kế đề xuất**: `tv_cache: RefCell<HashMap<(uri, kq.text, byte), Rc<ThanhVien>>>` trong
   `AnalysisHost`, interior mutability để **không đổi chữ ký** `tra_loi_completion`/`ds_goi_y`;
   `text` dùng `kq.text` đã NFC/CRLF, `byte` cùng miền với `vi_tri::byte_tu_vi_tri`; cache
   `ThanhVien` **thô**, lọc prefix/sort/`truncate(200)` sau cache. Context request gắn host
   hiện hành (guard RaII), không hồi sinh cache `thread_local!` toàn cục. Invalidate bằng cách
   mở rộng `xoa_cache()` (gọi từ `mo()`/`dong()`) — clear để giới hạn bộ nhớ, khoá đã chứa text
   nên correctness không phụ thuộc vào clear. Có ghi phương án đã cân nhắc (cache ngay trong
   `KetQua`) để A0 so sánh.
3. **Caveat**: bộ nhớ, isolation giữa host, correctness khi text đổi, `RefCell` vay chéo / `Rc`
   không `Send`, R8 (0 test cấp 1 mới), cấm `#![allow]`, blast radius chỉ `vis-lsp`, và lợi ích
   thực tế có thể nhỏ hơn 68,64× (client thường gửi một completion mỗi lần gõ).
4. **Trạng thái**: tài liệu là đề xuất; mã/test/đo lường do `ST-364a` thực hiện; `ST-364b` audit
   rustdoc; Agent 0 chốt `[ST-00]`, không tự đóng nợ `#66`.

## 2. Cổng

| Kiểm | Kết quả | log | sha256 |
|---|---|---|---|
| `./vis-dev rules` | **OK** (`--- rules: OK`) | `st364c-rules.log` | `36846bda2389faf4d8bf7efd4dba6aecbdfa7ea9e2c1744668c90a19b8dffc96` |
| `python3 test/report/check_report.py --all` | **PASS (37 báo cáo, 556 hàng QUEUE phủ đủ)** | `st364c-report-check.log` | `bd3a443a6a7a2806ad62d23d10cc8a74442a396deba0c759ab3c7ea621856e45` |
| `git diff --check` | **sạch** (rc 0, 0 byte) | `st364c-diff-check.log` | `e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855` |

Cả ba log nằm tại `/home/ps/vislogs/st364c-*.log`. Không chạy `gate`/`cargo`/`vis-diff` vì đề bài
docs-only (VD-289). R6 (danh sách cấm `test/gate/cu-cam.txt`) đã được `rules` quét qua tệp mới.

## 3. Blocker / việc còn lại

Không blocker. Tài liệu nằm thẳng trên `main 4918b8cf`, không xung đột với lane `ST-364a` (chỉ
đụng `docs/` + `agent/JOURNAL/`). Chờ Agent 0 review/merge; worktree & nhánh dọn theo VD-288
**sau khi** merge (không tự dọn ở đây).
