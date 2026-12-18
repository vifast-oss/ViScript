<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Bộ bài đăng giới thiệu ViScript (Facebook + group)

Mục tiêu: người mới học lập trình hiểu được ViScript là gì và biết bấm gì trước; người làm kỹ thuật thấy đủ chi tiết để thử và đánh giá. Bài chính dài vừa phải, có hai nhánh đọc rõ ràng; bản group ngắn hơn để không bị chìm.

## Tệp copy nhanh

- [`BAI-DANG-FACEBOOK.txt`](BAI-DANG-FACEBOOK.txt) — bài chính, dán thẳng lên Facebook cá nhân.
- [`BAI-DANG-GROUP.txt`](BAI-DANG-GROUP.txt) — bản ngắn cho group, **không có URL trong thân bài** để tránh bị coi là spam.
- [`COMMENT-DAU.txt`](COMMENT-DAU.txt) — comment đầu cho bài cá nhân: 3 bước bắt đầu + lệnh cài + link benchmark.
- [`COMMENT-DAU-GROUP.txt`](COMMENT-DAU-GROUP.txt) — comment link cho group, chỉ dùng nếu group cho phép link ở comment.

## Vì sao bài này chia hai nhánh

- **Người mới**: chỉ cần thấy code chạy được, tour có bài 1 một dòng, lỗi tiếng Việt, và không phải cài gì.
- **Người kỹ thuật**: cần `type`/`impl`, `int?`/`Some`/`None`, đơn vị đo trong kiểu, `spawn`/`await`/`chan`, 0 unsafe, 318 hàm/26 module, hiệu năng thật và link benchmark.
- Không trộn hai nhánh vào một đoạn dài; ai thuộc nhóm nào đọc đúng phần đó.

## Ảnh quảng bá

- `web/brand/fb-viscript-1080x1350.png` — ảnh dọc 1080×1350 (xuất 2×, 2160×2700) cho Facebook/group; đính kèm bài đăng. Ảnh có sẵn domain, headline, code mẫu và thông số 0.4.0.
- `web/brand/fb-viscript-cai-dat-1080x1350.png` — ảnh bổ sung về cài đặt: Windows, Linux, macOS (Apple Silicon + Intel), lệnh một dòng và lựa chọn không cần cài (web). Dùng khi bài đăng nhấn vào trải nghiệm cài đặt.
- `web/brand/og-viscript.png` — ảnh ngang 1200×630 cho link preview/OG, đồng bộ style với ViFastOs/ViFastKey/ViFastTts.
- Nguồn SVG: `web/brand/fb-viscript-1080x1350.svg` và `web/brand/og-viscript.svg`.

## Trước khi bấm đăng

- [ ] **Ảnh/clip**: đính kèm `fb-viscript-1080x1350.png`; nếu muốn thêm, dùng clip 10–15 giây cảnh bấm mũi tên trong mini game trên điện thoại.
- [ ] **Link ở dòng 2** (bài chính) hoặc **comment đầu** (group chặn link). Đừng để link sau đoạn code dài, mobile sẽ bị "Xem thêm" che.
- [ ] **Kiểm tra group**: luật self-promo/link, và đổi 1–2 câu mở đầu khi cross-post để không bị coi là spam.
- [ ] **Facebook Sharing Debugger**: dán URL `https://viscript.vifast.org` để refresh cache và xem card OG. Trang đã có `og:title`, `og:description`, `og:image` (`/brand/og-viscript.png`, 1200×630).
- [ ] **Benchmark**: `./bin/vis-bench-compare --self-test` đã PASS 11/11; nếu ai chạy lại thì phải thấy đúng 11 case. Bảng kết quả ở [`../BENCHMARKS.md`](../../BENCHMARKS.md).
- [ ] **Cài đặt**: bản 0.4.0 có asset Linux x86_64, Windows x86_64, macOS aarch64 và x86_64; installer một dòng đã chạy thử trên Linux (`vis 0.4.0`). Windows/macOS nên thử lại trên máy thật trước khi trả lời comment.
- [ ] **Đọc to** bài một lần và thử trên mobile; câu nào phải thở giữa chừng thì cắt.

## Cách đăng

1. Đăng bài chính ở trang cá nhân trước, ghim nếu cần.
2. Sau 1–2 giờ, đăng bản group; mỗi group đổi câu mở đầu và kiểm tra luật link. Bản group **không có URL trong thân bài**; nếu group cho phép link ở comment, dùng `COMMENT-DAU-GROUP.txt`, nếu không thì để ảnh có domain và trả lời người comment.
3. Comment đầu bằng `COMMENT-DAU.txt` cho bài cá nhân; trả lời comment trong 1–2 giờ đầu để bài có tương tác.
4. Với group kỹ thuật (Rust/Python/CNTT), có thể thay câu mở đầu bằng chi tiết `type`/`impl` hoặc benchmark; với group học sinh, mở bằng tour và mini game.

## Những câu không nên viết

- "Nhanh hơn Python" chung chung: chỉ đúng ở một số bài; bài chính đã nói rõ phần tính toán có bài chậm hơn 2–4 lần.
- "Không cần cài gì" cho bản CLI: chỉ đúng với bản web. Bản CLI cài bằng một dòng `visup`.
- "Ổn định cú pháp": đang 0.x, cú pháp có thể chỉnh; bài đã ghi rõ.
- "Thay thế Rust/Go": chưa phải mục tiêu; ViScript là ngôn ngữ script/học tập, chạy local và trên web.
