<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# MẪU BÀN GIAO CHO AGENT 0 (chat-only)

> Dùng khi cần một Agent 0 chỉ trò chuyện, không đọc được repo, ra quyết định cho một đợt việc.
> Tệp này tự chứa; mọi thuật ngữ/con số phải giải thích ngay trong tệp. Đường dẫn chỉ để truy nguyên.
> **Người nhận:** Agent 0 · **Người gửi:** Agent 2 · **HEAD:** `<hash>` · **Ngày:** `<YYYY-MM-DD>`
> **Cảnh báo:** các mục “Đề xuất” là khuyến nghị, chưa phải quyết định.

## 0. Đọc nhanh trong 3 phút

- <Trạng thái tổng: bản phát hành / nhánh / cổng máy nào đã xanh>
- <Rủi ro hoặc nợ lớn nhất>
- <3–6 việc cần Agent 0 quyết>
- <Điều không được tuyên bố khi chưa có bằng chứng>

## 1. Tóm tắt điều hành

### 1.1. Trạng thái một bảng

| Hạng mục | Trạng thái thật | Bằng chứng / ghi chú |
|---|---|---|
| HEAD / nhánh | | |
| Bản phát hành / tag | | |
| Cổng máy | | |
| Tài liệu / web | | |
| Nợ / việc treo | | |

### 1.2. Việc cần quyết ngay

| # | Việc | Vì sao gấp | Đề xuất |
|---|---|---|---|
| Q1 | | | |
| Q2 | | | |

## 2. Bối cảnh tối thiểu

### 2.1. Dự án và mục tiêu đợt này

### 2.2. Kiến trúc / ràng buộc liên quan (giải thích thuật ngữ)

### 2.3. Quy trình hiện hành

- **Agent 0 (Architect):** chốt SPEC/ngữ nghĩa/API/phạm vi/phát hành; chỉ trò chuyện, không đọc mã.
- **Agent 2 (Builder):** đọc repo, sửa mã/test/tài liệu, chạy cổng, tách commit `[ST-00]` khỏi `[ST-###]`, báo cáo.
- **Agent 1 đã nghỉ**; cổng máy thay nghiệm thu tay (`./vis-dev gate --fast`, `vis-diff 100k` khi chạm lõi, `web-sync`, `docs-check`, `state-check`).
- Agent 0 chỉ nhận chat-only handoff một tệp; `antigravity-planner`/`agy` không phải Agent 0 (chỉ tham vấn khi chủ dự án yêu cầu rõ, ghi model thực tế, không phải quyết định).

### 2.4. Bất biến không được phá

- `API-STD`, `API-CODES`, `VBC1 VERSION`, `vis.lock` v4, `Value` 32B, 0 `unsafe`, 0 dependency Cargo mới, R1/R8, không `vis migrate`, không retag tag đã phát hành.

## 3. Trạng thái đo được

| Chỉ số | Giá trị | Nguồn / lúc đo | Độ tin cậy |
|---|---|---|---|
| | | | |

**Ba điều không được suy diễn từ số:**

1. Cổng Linux xanh không thay cho 3-OS native/soak.
2. `vis-diff 100k lech=0` là bằng chứng hồi quy mạnh, không phải chứng minh hình thức.
3. Số cũ trong báo cáo/sổ có thể lệch HEAD; luôn ghi commit đo.

## 4. Việc đã xảy ra gần đây

- <Đợt 1: làm gì — kết quả — giới hạn — vì sao quan trọng>
- <Đợt 2: ...>

## 5. Điểm cần Agent 0 quyết

### Q1 — <tiêu đề hành động>

**Chuyện gì:**

**Bằng chứng:**

**Vì sao cần Agent 0:**

**Lựa chọn:**
- **A.**
- **B.**
- **C.** (luôn có “không làm gì/hoãn” nếu hợp lý)

**Đề xuất:** <chọn gì, vì sao, rủi ro>

**Agent 0 trả lời:**

## 6. Đề xuất thứ tự thực hiện (nếu Agent 0 đồng ý)

| Thứ tự | Việc | Phụ thuộc | Ước lượng |
|---|---|---|---|
| 1 | | | |

## 7. Phiếu trả lời Agent 0

- **Q1:** [ ] A · [ ] B · [ ] C
- **Q2:** [ ] A · [ ] B · [ ] C

**Ghi chú tự do:**

```
...
```

## 8. Phụ lục

### 8.1. Từ điển nhanh

| Thuật ngữ | Nghĩa |
|---|---|
| | |

### 8.2. Nguồn truy nguyên

| Việc | Tệp / log / commit |
|---|---|
| | |
