<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R143 — Báo cáo ViScript (Sóng ST-531 + ST-530: #245 R6 và #251)

- **Round:** R143
- **HEAD:** `93e31262` (tip ST-530a; ST-531a ở `af94ee49`; sóng ST-531 mở `c5400066`, ST-530 mở `2b443298`)
- **Ngày:** 2026-12-12
- **Phạm vi:** hai sóng nợ tiếp nối — **ST-531** đóng #245 (R6: hết `VS0412` kép khi subject `{error}` + pattern tuple/list; chốt ngữ nghĩa annot `let … else`) và **ST-530** đóng #251 (contextual typing cho lambda HOF + lan `Unknown` qua toán tử).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 331`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-531a (VD-624) — #245 R6

- `tyck/pat/gan.rs`: nhánh `HPat::Tuple`/`HPat::List` truyền `trong = trong_cau_truc || !subj.is_error()` thay vì luôn `true` — subject `{error}` ở gốc không còn gắn cờ provenance cho lá, nên điểm dùng có annot không in thêm `VS0412`.
- Giữ nguyên: subject `Unknown` (lambda chưa chú thích) và tuple lồng trong ctor (`Ok((a,b))`) vẫn `VS0412`; `VS0402` của `match` trên kiểu chưa xác định vẫn bắt buộc nhánh `_` (luật ST-514 #222).
- Chốt ngữ nghĩa **R3**: annot trên `let … else` so với **kiểu payload đã bóc** — `let Ok(v): str = h("s")` chạy, `: Result[str,str]` bị `VS0412`; khoá bằng 2 test.
- R2/R4/R5 giữ hành vi: có biên annot bị chặn; free-use không biên là hợp đồng #242 (`destr242free`).

### ST-530a (VD-625) — #251

- **A — contextual typing**: thêm chồng `muc_tieu_lambda`; `kiem_method` đẩy `elem` của `list`/`stream` cho `map`/`filter`/`any`/`all`/`find`/`each`; nhánh `HExpr::Lambda` lấy kiểu kỳ vọng cho tham số chưa chú thích (annot tường minh thắng; elem `{error}`/`Unknown`/`T` không đẩy).
- **B — lan `Unknown`**: `==`/`!=`, so sánh thứ tự, `and`/`or` trả `Unknown` khi vế `Unknown` (giữ `{error}` → `bool`); `kieu_nut(Bin)` chỉ trả kiểu khi cả hai vế sạch; predicate `filter`/`any`/`all`/`find` nhận thêm `Unknown`.
- Kết quả: `let w: int = x.upper() + 1` và `let r: bool = x.upper() == "hi"` (lambda chưa chú thích) thành `VS0412`; `xs.filter((a) => a.upper() == "x")` trên `list[int]` thành `VS0403`; `a + "s"` thành `VS0414`. Free-use không biên vẫn chạy.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `93e31262`; smoke 126/126, 0 fail |
| `psvn` | **hoãn** theo `VD-618` |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`, 67,6 s |
| `lang_it` | **631 passed** (12 test `st531_r6`, 8 test `st530_lambda_ctx`) |
| `stdlib_it` | **350 passed** |
| Ca R6 | `match`/`for`/`if let`/`let` tuple trên `khong_co()`: chỉ còn `VS0301` (+`VS0402` của `match`), không `VS0412` |
| Ca #251 | hai ca annot Bin/Eq bị `VS0412`; filter list[int] bắt `VS0403`/`VS0414` |
| Đối chứng | `Unknown` tuple vẫn `VS0412`; `filter/map` thường và free-use vẫn chạy cả hai engine |

## 3. Việc đã xong

- `tyck/pat/gan.rs`: công thức `trong` cho Tuple/List + comment R6.
- `tyck/mod.rs`: trường `muc_tieu_lambda`; `tyck/expr/mod.rs`: nhánh Lambda; `tyck/expr/goi.rs`: `hof_elem_ky_vong` + vòng đối số; `tyck/expr/toan_tu.rs`: Eq/Ord/And/Or; `tyck/hop_phantom.rs`: `kieu_nut(Bin)`.
- Test mới `lang_it/st531_r6.rs` (12) + `lang_it/st530_lambda_ctx.rs` (8), khai `#[path]` trong aggregator `lang_it.rs`.
- Ghi sổ: `VD-624` (đóng #245), `VD-625` (đóng #251); QUEUE thêm ST-531/531a/531b + ST-530/530a/530b.

## 4. Sổ nợ

- **251 = 6 mở / 240 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Đã đóng trong đợt: **#245**, **#251**.
- Còn mở: **#225**, **#234**, **#235**, **#237**, **#249**, **#250**.
- Hướng kế: đo perf (test/bench) hoặc #250/#237 (đang chạy recon cặp đôi); #225/#235 cần VD đảo Q-F/Q-A của A0.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=331/26; 1 dependency ngoài (`regex-lite`).
- Review cặp `VD-511`: ST-531 có Muse tái hiện R6 + Iceman đối chiếu (probe Iceman thiếu dòng dùng nên kết luận “không tái hiện”; phiên chính đo lại xác nhận R6 thật). ST-530 có Iceman + Muse cùng chọn A; phiên chính đo B và giữ cả hai vì `lang_it 631` + diff 100k sạch.
- `gate --fast` + `vis-diff 100000 lech=0`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`); commit `[ST-00]` tách khỏi `[ST-531a]`/`[ST-530a]`.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo (ưu tiên):
  1. **Sóng perf ST-532**: đo `test/bench/*` trên binary release, chọn 1–2 điểm nóng từ thiết kế cặp đôi (Iceman + Muse) rồi A/B trước khi commit.
  2. **#250/#237**: chờ recon cặp đôi trong `/tmp/opencode/audit-fleet/ST-534-*` và `ST-535-*`.
  3. **Tài liệu sử dụng**: rà 10 API mới + 10 công thức, bổ sung ví dụ chạy được (cặp ST-533).
- Câu hỏi mã lỗi đa ngữ: giữ kết luận tại `docs/chan-doan-da-ngu.md`; dùng `vis explain --lang vi|en|ja` cho 57 mã.
