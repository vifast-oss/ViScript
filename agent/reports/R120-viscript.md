<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R120 — Báo cáo ViScript (Sóng 186 · parser thu hồi theo câu lệnh)

- **Round:** R120
- **HEAD:** `6d1c44c9`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-500a..b` trên `plan/std-parser-recovery` — thay nửa (ii) của VD-35.
  API-STD giữ **317**/26, `API-CODES` giữ 57 (không mã mới).

## 1. Tóm tắt

S186 (`VD-584`): parser Script thu hồi theo câu lệnh thay vì dừng ở lỗi cú pháp
đầu tiên. Một lỗi trong thân hàm không còn làm mất `FnDecl` và các khai báo
lành phía sau trong cây:

- `Parser` thêm `loi: Vec<Diagnostic>` + trần `MAX_PARSER_DIAGS = 20`
  (`parse/mod.rs`); ba helper `bao_loi` / `tai_dung_doan` / `dong_bo_cau_lenh`
  trong `parse/co_so.rs` (khôi phục `delim`, đẩy token đã ăn dở thành lá không
  bump lại, đồng bộ tới cuối dòng dừng trước `DEDENT`).
- Thu hồi ở cả `file()` (`parse/khai_bao.rs`) lẫn `suite()` khối thụt lề
  (`parse/lenh.rs`); `api.rs` drain chẩn đoán thu hồi sau chẩn đoán lex.
  Chế độ lệnh (`Mode::Command`) giữ nguyên gate một-lỗi-đầu và `cmd_file`
  không đổi một dòng.
- Review độc lập diff bắt được một điểm: `INDENT` thừa ở đầu vòng thu hồi bị
  nuốt lặng (thụt lề sai cấp được chấp nhận 0 chẩn đoán) — đã bỏ `Indent` khỏi
  hai stray-set và khóa bằng ca `thut_le_sai_cap_phai_thanh_chan_doan`.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `cargo test -p vis-syntax --test syntax_it` | PASS 76/76 (thêm T1/T2/T3/T12 + ca INDENT sai cấp; helper `day_du_la` khóa token không rơi) |
| Kỳ vọng cũ sửa kèm lý do | `hai_loi_doc_lap…` giữ 2 chẩn đoán (đo thật: token `$` không vào luồng sig); `doc_fixtures` khối loại trừ ≥1 lỗi + lossless; LSP completion fallback 54→55 (tên hàm f được thu hồi) |
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | `lech=0` (95.471 chương trình; chạy lại sau sửa P1) |

## 3. Thay đổi

- 11 tệp (parser lõi + tests); `agent/DECISIONS.md` — `VD-584`;
  `QUEUE` **943**; index **573**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- Conformance giữ nguyên **577/577** (không đổi corpus nào).

## 5. Kiểm chứng subagent

Thiết kế Đường A + kiểm chứng P11–P20, checklist áp dụng lát 0–1, review độc
lập diff trước merge (không lỗi chặn merge; P1 INDENT đã sửa và khóa test,
giới hạn còn lại `match_body` chưa thu hồi theo arm ghi rõ trong review).

## 6. Việc tiếp theo

- **Sóng legacy purge** (sóng 2 theo bản đồ v3) — hồ sơ mở sóng đã đóng gói
  (`legacy-opening-pack.md`): P2 xoá `AsyncNet::new`, P3 atomic sổ mã
  (VS0111/VS0205 → VS0511/VS0512, giữ 57), P1 `--vm` tách lát riêng chờ A0.
- **Web W1** khi có lệnh triển khai: rebuild wasm từ HEAD + chép pack + deploy `jp`.
