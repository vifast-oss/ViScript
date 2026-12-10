<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R125 — Báo cáo ViScript (Web redesign · giao diện hoàn chỉnh đồng bộ theme ViFast)

- **Round:** R125
- **HEAD:** `f2a50667`
- **Ngày:** 2026-12-10
- **Phạm vi:** `ST-505a..b` trên `plan/web-redesign` (làm lại giao diện web theo
  chỉ đạo chủ dự án: CSS tử tế, playground nhúng vào bài học, engine mặc định VM,
  tham chiếu theme của ViFastOs/ViFastTts/ViFastKey).
- API-STD giữ **317**/26, `API-CODES` giữ 57; wasm giữ sha `095aadbd…` (0 tệp Rust đổi).

## 1. Tóm tắt

Web redesign (`VD-589`): bản lát repo (VD-588) dùng được nhưng thô đã được làm
lại cho dùng thật, đồng bộ nhận diện hệ sinh thái ViFast (giấy kem ấm
`#FFF8EC`, điểm nhấn đỏ `#C0392B`, dải topline đỏ/vàng, wordmark
`Vi`+`Fast` nghiêng — cùng token với vifast.org/key.vifast.org):

- Trang chính: điều hướng dính, chip giới thiệu, sidebar bài học (dropdown giữ
  hợp đồng cũ + danh sách bấm được + lọc theo tên), mô tả bài đang chọn, editor
  tối có gutter số dòng + tô cú pháp (scanner dùng chung `web/highlight.js`),
  thanh chạy với segmented VM/Interp (**mặc định VM** qua
  `playground.json["defaultEngine"]`), sao chép mã/tải `.vis`, Ctrl+Enter chạy
  nhanh, status pill + badge exit màu theo kết quả.
- Nhúng playground vào bài học: `web/playground.js` gắn widget (ô soạn tô màu +
  Chạy + kết quả, worker dùng chung hàng đợi tuần tự) vào **12 bài tour**,
  trang bắt-đầu-nhanh và widget demo VS0413 ở trang lỗi-thường-gặp; mọi khối mã
  tĩnh `pre.code` trong guide cũng được tô màu khi tải trang.
- `web/deploy/nginx.conf`: asset có đuôi không tồn tại trả 404 thật (location
  regex đuôi tệp + `^~ /assets/` giữ immutable), đường không đuôi vẫn fallback index.
- Review độc lập diff bắt 2 lỗi P1 (gutter lệch cỡ chữeditor; timeout spawn
  worker trùng) — đã sửa và kiểm chứng độc lập đạt trước khi commit.

## 2. Kiểm chứng

| Ca | Kết quả |
|---|---|
| `bin/vis-wasm-suite --no-build --require-runtime` | **30/30** |
| E2 trên `web/dist` mới (harness CDP, trang chính) | **24/24 hai lần liên tiếp** (giữ đủ id cũ) |
| Widget tour (CDP/agent-browser cục bộ + live) | 12/12 widget render; Bài 1 + Bài 12 chạy đúng stdout; VS0413 exit 2 đúng chẩn đoán; chồng hàng đợi + timeout cô lập đạt |
| Chụp màn hình Chrome headless | trang chính + tour đối chiếu trực quan đạt (theme ViFast, tô cú pháp đọc được) |
| `./vis-dev gate --fast` (`ps`) | PASS (gồm smoke 78/78) |
| `./vis-dev gate --fast` (`psvn`) | PASS 4369/4369 |

## 3. Thay đổi

- 16 tệp (`web/**` giao diện + widget + highlight, `bin/vis-web-build`,
  `web/deploy/nginx.conf`); `agent/DECISIONS.md` — `VD-589`;
  `QUEUE` **953**; index **578**.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** trên cả `ps` và `psvn` (4369/4369, smoke 78/78).
- Conformance giữ nguyên **577/577**; suite wasm **30/30**.
- Không cần `vis-diff`: 0 tệp Rust đổi (diff chỉ web/script/sổ).

## 5. Kiểm chứng subagent

Review diff độc lập hai lượt (Iceman + Muse: XSS an toàn qua escape từng
đoạn, hợp đồng id E2 giữ nguyên, CSP đủ quyền), kiểm chứng sửa P1/P2 độc lập,
kiểm thử widget thật trên Chrome (kể cả chồng hàng đợi và timeout cô lập),
kiểm thử site sống hai lượt độc lập đều đạt trước khi redesign deploy.

## 6. Việc tiếp theo

- **Deploy lại bản redesign lên `jp`** thực hiện ngay sau báo cáo này (đã nghiệm
  thu trực tiếp bằng agent-browser trên site sống: VM mặc định, sidebar, tour
  12 widget, VS0413 — xem JOURNAL deploy).
- **Bin-hardening đợt 3 (B `-e`)** theo bản đồ v3.
