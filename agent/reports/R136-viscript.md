<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R136 — Báo cáo ViScript (Sóng ST-521: đếm scalar, sổ tay phương thức, `bytes.from_list`)

- **Round:** R136
- **HEAD:** `2e1b5e1b` (tip sóng ST-521, mở ở `7b8c131c`)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-521a (`char_count`), ST-521b (`docs/phuong-thuc-loi.md` + vá SPEC),
  ST-521c (`bytes.from_list`, API 322→323).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  1 dependency ngoài (`regex-lite`); tag/release **PAUSED** (`v0.4.0` vẫn Latest).

## 1. Tóm tắt

Sóng ST-521 đóng ba việc sau review cặp đôi (Iceman + SubQ; Muse rate-limit):

- **Đếm scalar**: `std.str.char_count` ngoài ASCII bỏ bộ lọc byte không-continuation, dùng
  `s.chars().count()`. Đo trên `str.repeat("ế", 250000)` 2000 vòng (50M scalar): release
  **51 → 13 ms** (~3,9×), debug **1227 → 13 ms** (~94×). ASCII vẫn `s.len()` O(1); phương
  thức `str.len` giữ nguyên vì đo release không cải thiện.
- **Tài liệu**: thêm `docs/phuong-thuc-loi.md` — sổ tay **54 phương thức lõi** (list 16,
  str 7, map 6, set 10, stream 7, chan 5, Span 1, Error 1, `show` phổ quát 1), 7 snippet
  đều `vis check` PASS. Vá sai số phương thức: `set` **8 → 10** (thêm `is_empty`/`stream`),
  `stream` **9 → 7** (bỏ nhãn giả `next`/`fold`/`for_each`, đúng bảng LSP).
- **Thư viện**: thêm `std.bytes.from_list(list[int]) -> Result[bytes, Error]` — nghịch đảo
  `bytes.list` và là cầu `fs.read_bytes` (list[int]) → `bytes`; phần tử ngoài `0..=255` ⇒
  `Err`, rỗng ⇒ bytes rỗng. **API-STD 322 → 323**, vẫn 26 module; `test/std` 78 → **79**.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `b0948798` (ST-521a), `17831a32` (ST-521b), `2e1b5e1b` (ST-521c) |
| `gate --fast` trên `psvn` | **PASS** tại `2e1b5e1b`; `git pull --ff-only` sạch; smoke 126/126, 0 fail |
| `vis-diff` 100000 | **lech=0**, seed `3523158054`: 71,4 s sau ST-521a; 69,8 s sau ST-521c |
| `test/std` / `stdlib_it` | **79 ca**; `stdlib_it` **345 passed**; `types_it stdlib_ty` **62** |
| API freeze | `lib_api_it` **3/3**; `agent/API-STD.txt` regen đúng **323** hàm, 26 module |
| Tài liệu | `vis-docs-check` 215 liên kết / 58 tệp; `doc-examples` 31 khối (không đổi) |
| Web | `tra-cuu.html` đếm động **323** `<li>`; tổng `<small>` cũng 323; `web/index.html` 323 |
| Bất biến | 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; R1/R8 giữ |

## 3. Việc đã xong theo lát

### 3.1 ST-521a — `char_count` ngoài ASCII

- `stdlib/str/parse.rs`: nhánh ngoài ASCII từ `s.bytes().filter(|b| (b & 0xC0) != 0x80).count()`
  đổi sang `s.chars().count()`; giữ fast-path ASCII `s.len()`; cập nhật chú thích + test khoá
  hai đường trùng nhau. `docs/BENCHMARKS.md` ghi chú đo lại.
- Đã thử hợp nhất phương thức `str.len` dùng chung `char_count`: release **không đổi**
  (21 ms cả hai), debug ASCII chậm hơn ~13% ⇒ **hoàn nguyên** phần này, chỉ giữ vá `char_count`.
- A/B thật trên binary `vis`: release 51 → 13 ms; debug 1227 → 13 ms; ASCII 21–25 ms không đổi.

### 3.2 ST-521b — sổ tay phương thức + vá SPEC

- `docs/phuong-thuc-loi.md`: 54 phương thức lõi, bảng chữ ký + ví dụ chạy thật cho từng kiểu;
  ghi rõ `list.push`/`set.add`/`set.remove` trả bản mới, `stream.collect/count/first` tiêu thụ
  luồng, `chan.recv_timeout/send_timeout` cần đường frame async.
- Vá `docs/SPEC.md` (set 10, stream 7), `docs/COMPATIBILITY.md`, `CHEAT-SHEET-ViScript.md`,
  `docs/ViScript-thiet-ke.md`; trỏ từ `docs/README.md` + `docs/getting-started.md`.

### 3.3 ST-521c — `bytes.from_list`

- `registry.rs`: `BytesFromList => "bytes.from_list": [Ty::List(&Ty::Int)] -> Ty::ResultBytesErr`;
  `ty.rs`: thêm `ResultBytesErr` (+ `sang_type`, `ten`); `api_dong_bang.rs` in
  `Result[bytes, Error]`; `helper.rs` xếp vào nhóm kiểu trả.
- `dispatch/bytes.rs`: kiểm từng phần tử là `int` (sai ⇒ trap `VS0501`) và trong `0..=255`
  (sai ⇒ `Err` với chỉ số + giá trị, không cắt dở); rỗng ⇒ `Ok(bytes)`.
- Test `test/std/bytes_from_list.vis`: round-trip `[0,1,255]` + `bytes.hex` `0001ff`, rỗng,
  UTF-8 `[86,105]` → `Vi`, `256`/`-1` ⇒ `Err` đúng thông điệp. API-STD regen 323; docs/web 323.

## 4. Sổ nợ

- **Không đổi**: **250 = 11 mở / 234 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.
- Sóng không đóng/mở nợ nào; các nợ hẹp #245/#248/#249/#250 giữ nguyên.
- Ghi nhận: `std.set` chưa có module (chỉ phương thức lõi); `map.entries`/`fs.remove_all` tiếp
  tục không làm theo quyết định trước.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=323; 1 dependency ngoài.
- Review cặp đôi `VD-511`: Iceman soát thiết kế; Muse Ember 1.1 **rate-limit** (cả
  `opencode-go/muse-ember-1.1-free`), thay bằng SubQ Savant 1.4 Free cùng vai — SubQ phát hiện
  `list.any/all/find/filter` đã là phương thức lõi nên **không mở API trùng**, và chỉ ra SPEC
  sai số phương thức set/stream.
- Mỗi lát chạm runtime: `gate --fast` + `vis-diff 100000 lech=0`; cổng `ps` + `psvn`; commit
  `[ST-00]` tách khỏi `[ST-521x]`; thông điệp tiếng Việt có dấu.

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo gợi ý:
  1. Cân nhắc `std.set` module (`from_list`, `is_subset`, `symmetric_diff`) nếu có nhu cầu thật.
  2. Tiếp tục nợ hẹp #245/#248/#249/#250 nếu ưu tiên soundness.
  3. Thêm fast-path ASCII cho các phương thức chuỗi khác nếu đo thấy điểm nóng.
