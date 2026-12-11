<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R138 — Báo cáo ViScript (Sóng ST-523: 4 phương thức lõi cho `list`/`set`)

- **Round:** R138
- **HEAD:** `bf9cf7ea` (tip sóng ST-523, mở ở `6ec356da`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-523a — thêm `list.to_set`, `set.symmetric_diff`, `set.is_subset`,
  `set.is_superset`; không đổi API-STD.
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  `API-STD = 323`/26 module; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

Bốn **phương thức lõi** mới, chọn theo review cặp đôi thay vì mở `std.set` (sẽ tốn module 27
và API 327):

- `list.to_set() -> set[T]`: bỏ trùng theo `eq_value` cấu trúc, giữ một bản mỗi giá trị
  (bản xuất hiện đầu), thứ tự chèn như `VisSet`/`list.unique`.
- `set.symmetric_diff(other) -> set[T]`: `(A\B theo thứ tự A) ++ (B\A theo thứ tự B)`.
- `set.is_subset(other) -> bool` / `is_superset(other) -> bool`: ngắn mạch; tập rỗng là con
  của mọi tập.
- **Khoá hợp lệ**: `list[fn].to_set()` bị chối `VS0412` cùng luật literal `set{…}` (bịt đường
  lách suy luận `set[fn]`); tyck áp `la_kieu_khoa_hop_le` cho `T`.
- **NaN**: giữ nguyên hành vi `eq_value` — `[NaN, NaN].to_set().len() == 2`,
  `s.is_subset(s) == false` khi `s` chứa NaN, `s.symmetric_diff(s)` giữ 2 bản NaN. Đã khoá test,
  không “vá” NaN.
- `METHODS` 53 → **57** (2 hàng S1 + 55 method lõi); sổ tay 54 → **58** phương thức;
  **API-STD giữ 323**, 26 module.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `bf9cf7ea` (fmt, clippy, R1..R10, docs, L0, smoke 126/126) |
| `gate --fast` trên `psvn` | **PASS** tại `bf9cf7ea`; `git pull --ff-only` sạch; smoke 126/126, 0 fail |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 68,3 s |
| `lang_it` | **608 passed** (thêm `set_to_set_subset_symmetric_diff`, `to_set_fn_bi_tu_choi`) |
| `vis-lsp` | **34 passed** (nhãn `to_set`/`symmetric_diff`/`is_subset`/`is_superset`) |
| `stdlib_it` | **345 passed**; smoke 126/126 |
| Tài liệu | `vis-docs-check` 215 liên kết / 58 tệp; 7 snippet `docs/phuong-thuc-loi.md` đều `vis check` PASS |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-STD 323; R1/R8 giữ |

## 3. Việc đã xong

- `builtin_method.rs`: thêm 4 biến thể + 4 hàng `DacThu::Thuong`; `METHODS` 57; chữ ký
  `list.to_set(list[T]) -> set[T]`, `set.symmetric_diff/set.is_subset/set.is_superset`.
- `tyck/expr/goi.rs`: nhánh list `Thuong` áp `la_kieu_khoa_hop_le` riêng cho `ListToSet`
  (chối `fn`/`chan`/`task`/`cap`/`dyn`/`stream` ở mọi độ sâu ⇒ `VS0412`).
- `builtin/method.rs`: `to_set` dùng `VisSet::from_items`; `symmetric_diff` lọc hai chiều rồi
  `from_unique`; `is_subset/is_superset` dùng `all` ngắn mạch; thông báo lỗi list cập nhật.
- `lower/trait_impl/sieu.rs`: thêm 4 tên vào danh sách method chép tay.
- Test: `set_v20.rs` thêm parity interp/VM cho `to_set` (list lồng, NaN), subset/superset/
  symmetric_diff, và ca từ chối `list[fn].to_set()`.
- Docs: `docs/phuong-thuc-loi.md` 58 phương thức (list 17, set 13) + ví dụ; `SPEC`/`COMPATIBILITY`/
  `CHEAT-SHEET`/`ViScript-thiet-ke` cập nhật set 13; README/getting-started 58.

## 4. Sổ nợ

- **Không đổi**: **250 = 11 mở / 234 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Sóng này không đóng/mở nợ; là bổ sung thư viện lõi. Hai nợ hẹp #239/#240 đang được review
  cho Sóng ST-524 (literal số cho `float`/`float?`).

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=323; 1 dependency ngoài.
- Review cặp đôi `VD-511`: Iceman + Muse Ember 1.1 (`opencode/muse-ember-1.1-free`) đều
  **SỬA NHẸ RỒI GIỮ**; Muse bắt thêm đường lách `list[fn].to_set()` và yêu cầu chốt NaN/thứ tự.
- `gate --fast` + `vis-diff 100000 lech=0`; cổng `ps` + `psvn`; commit `[ST-00]` tách khỏi
  `[ST-523a]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo: Sóng ST-524 vá #239/#240 (`let x: float = -1`, `let x: float? = 1`), sau đó
  cân nhắc #245 hoặc các nợ hẹp còn lại.
