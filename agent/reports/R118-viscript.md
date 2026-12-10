<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R118 — Báo cáo ViScript (Sóng 185 · chính sách lỗi đồng nhất cho stdlib)

- **Round:** R118
- **HEAD:** `0e6048ce`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-498a..b` trên `plan/std-error-policy` — đổi kênh lỗi của một số hàm
  stdlib về `Result` (phá vỡ tương thích có chủ đích ở tiền phát hành).
  API-STD vẫn **317**/26 (4 chữ ký đổi sang `Result`), `API-CODES` giữ 57.

## 1. Tóm tắt

S185 thống nhất chính sách lỗi theo bảng 7 hàng đã chốt ở review error-policy
(`VD-582`):

- `json.encode`/`json.encode_pretty` và `base64.encode`/`base64.encode_url` trả
  `Result[str, Error]` (lỗi dữ liệu NaN/inf, phần tử ngoài 0..=255 thành `Err`).
  Đường sugar `| to json` giữ hành vi cũ qua builtin nội bộ `$json:encode[_pretty]`
  (bóc `Ok`, `Err` thành trap) nên pipeline không đổi chữ ký.
- Tràn số học (`math.gcd`/`lcm`, `math.abs_int` tại `i64::MIN`) phát `VS0507`
  thay `VS0501`.
- `list.take`/`list.drop` với `n` âm thành trap thay vì kẹp 0 lặng.
- `url.parse_query` giữ **thứ tự xuất hiện đầu** (đổi sang `VisMap`);
  `url.build_query` giữ sắp khoá tất định.
- Bump khóa cache `PHIEN_BAN` `2026-12-09 → 2026-12-10` (khóa mới ghim
  `b2e6a309…`): bytecode cache cũ biên dịch từ callee `std.json.encode` không
  được tái dùng với runtime mới (bài học cổng `psvn`: cache cũ làm
  `| to json` in `Ok(...)` dù nguồn đã đúng).

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4364/4364 |
| `VIS_DIFF_N=100000 ./bin/vis-diff` | `lech=0` (95.471 chương trình chạy) |
| Conformance corpus | 575/575 (thêm `take-am-trap`/`drop-am-trap`; `encode-nan-trap` → `encode-nan-err`) |
| 11 golden `test/std/json_encode_*.out` | bọc `Ok(...)` theo kênh mới, `stdlib_it` xanh |

## 3. Thay đổi

- 61 tệp: registry + dispatch (`base64`/`time_json`/`math`/`list`/`url`), sugar
  `$json:encode`, khóa cache `vis-loader`; kỳ vọng test/golden và ví dụ
  `json-cau-hinh` theo kênh mới; `agent/DECISIONS.md` — `VD-582`;
  `QUEUE` **939**; index **571**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4364/4364, smoke 78/78).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0**.
- Conformance: **575/575**.

## 5. Kiểm chứng subagent

Thiết kế error-policy cuối (bảng 7 hàng) và checklist điểm chạm đã đối chiếu
bằng grep trước khi áp; ca NaN chuyển từ `.trap` sang `Err` được khóa bằng
corpus `encode-nan-err`/`encode-pretty-nan-err` chạy cả hai engine.

## 6. Việc tiếp theo

- **S186 parser recovery (Đường A, VD thay VD-35)** — nháp VD đã soạn, chờ mở sóng.
- **Web W1** (`viscript.vifast.org`): rebuild wasm từ HEAD (pack hiện đóng băng
  bản cũ trước S185) rồi chép vào repo và deploy `jp` khi có lệnh triển khai.
