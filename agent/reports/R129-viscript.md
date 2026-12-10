<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R129 — Báo cáo ViScript (Nhập bàn phím io.read_line + dữ liệu đầu vào web · hợp nhất đợt web song song)

- **Round:** R129
- **HEAD:** `8e3f8577` (merge `plan/web-stdin-input` vào `main`)
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-511a` trên `plan/web-stdin-input` + bốn commit web song song ở
  worktree `main` (`75e4e908`, `34e9bcb5`, `44e7db39`, `3f2e6669`); `ST-512a` READY cho 0.4.0.
- API-STD **318**/26 (thêm `io.read_line`), `API-CODES` giữ 57; wasm web xây lại
  từ mã có host io mới (sha mới nằm trong `web/dist/SHA256SUMS` của lượt đóng gói).

## 1. Tóm tắt

- **`io.read_line()`**: đọc một dòng từ stdin native (bỏ `\n` rồi `\r` cuối, EOF trả
  `Ok("")`, cap 8 MiB/dòng), dispatch từ chối ở frame async như `read_stdin`;
  trait `IoHost` có mặc định `Err` cho host chưa hỗ trợ. Registry thêm ở cuối bảng
  nên chỉ số `StdId` cũ không đổi; `API-STD` 317 → 318.
- **Đường nhập trên web**: Worker truyền ô dữ liệu đầu vào của trang sân chơi qua
  env `VIS_INPUT` (trần 64 KiB, bỏ ký tự NUL); host WASM phục vụ `read_line`/
  `read_stdin` từ hàng đợi nhập trong bộ nhớ, fd0 vẫn là mã nguồn. Runner của
  interp và VM chuyển sang bản `_sys` có IoHost cho cả đồng bộ lẫn async.
- **Bài tour Bài 4 `nhap-ban-phim`** chèn sau bài đặt tên tiếng Việt, các bài sau
  đánh số lại thành tour 20 bài; sân chơi có ô dữ liệu đầu vào với nhãn rõ ràng.
- **Hợp nhất với đợt web song song** ở worktree `main`: nạp WASM lười theo lần chạy
  đầu, metadata SEO/OG và thẻ canonical cho các trang, ảnh quảng bá cài đặt đa nền
  tảng, icon sao chép trong góc khối lệnh (kèm padding chừa chỗ), bộ tài liệu bài
  đăng Facebook trong `docs/launch/`. Xung đột hợp nhất ở `web/app.js` (giữ lazy
  worker cộng thêm dữ liệu đầu vào) và `web/guide/tour.html` (giữ khối SEO, đổi 19 → 20 bài).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| Native pipe | `printf` hai dòng + phần dư vào chương trình đọc hai lần `read_line` rồi `read_stdin`: đúng thứ tự, cả `--vm` lẫn interp |
| Unit test (`sleep_va_read_stdin`, đếm 318) | PASS |
| Trình duyệt cục bộ | Bài nhập bàn phím với dữ liệu `Minh`/`18` ra đúng hai dòng chào; để trống ra mặc định; widget và REPL không hồi quy |
| Trình duyệt sau hợp nhất | sân chơi chạy qua đường lazy-worker mới cộng dữ liệu đầu vào đúng; khối tĩnh có icon copy góc phải với padding chừa chỗ |
| E2E bài học | trách nhiệm của cổng: smoke 94/94 |
| `./vis-dev gate --fast` (`ps`) | PASS trên cây đã hợp nhất |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 ở commit tính năng trước hợp nhất; cây hợp nhất chỉ thêm các thay đổi web phía worktree `main` đã được phiên song song kiểm chứng |

## 3. Thay đổi

- Commit tính năng `f1777b81` (32 tệp): lõi `io.read_line` (trait, dispatch,
  registry, hai host, env `VIS_INPUT`), mặt web (worker/app/playground),
  bài `nhap-ban-phim`, `examples.json`, đồng bộ số đếm 318, VD-595.
- Bốn commit phía worktree `main`: lazy WASM/SEO/OG + ảnh quảng bá + tài liệu
  bài đăng + thu nhỏ icon copy; commit hợp nhất `8e3f8577`.

## 4. Cổng

- `gate --fast` PASS trên `ps` (cây hợp nhất) và `psvn` (commit tính năng);
  smoke 94/94; conformance 577/577 không đổi.

## 5. Kiểm chứng subagent

Thiết kế patch `read_line` cho host, khảo sát đường đưa stdin qua Worker (env
`VIS_INPUT` được kiểm chứng nguyên lý trên bản thử ngoài repo, kể cả dữ liệu
64 KiB nguyên vẹn), quét điểm chạm 318 hàm/version, rà soát tài liệu và UX/CSS
trước phát hành 0.3.0. Lỗi gọi `update <số-bản>` ở nhánh ghim của installer đã được sửa trong đợt 0.3.0 trước đó theo thiết kế này.

## 6. Việc tiếp theo

- **Phát hành 0.4.0 (ST-512a)**: bump từ cây hợp nhất này, build asset ba nền
  tảng, GitHub Release, E2E cài đặt và deploy web từ tag.
