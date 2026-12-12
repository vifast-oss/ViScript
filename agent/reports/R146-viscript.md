<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R146 — Báo cáo ViScript (thư viện thêm · fusion đọc VM · ví dụ net/fs/sqlite · i18n chốt)

- **Round:** R146
- **HEAD:** `b6c673c1` (ST-552; ST-551 `1bf2a847`; ST-550 `027fe01c`; ST-553 `7c18969b`)
- **Ngày:** 2026-12-12
- **Phạm vi:** bốn lát sau R145 — thêm `list.first`/`list.last`/`map.get` (API-STD 337→340), fusion đọc `acc = acc + xs[i]` (F2), bốn ví dụ net/http/fs/sqlite + mock, chốt i18n phase 1 (không `VIS_LANG`).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 340`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-553a (VD-632) — ba hàm thường dùng

- `list.first(list[T]) -> T?`, `list.last(list[T]) -> T?`, `map.get(map[K,V], K) -> V?`; rỗng/vắng khoá ⇒ `None`, không trap; append **cuối** registry giữ `index()` cũ.
- Đồng bộ route/dispatch, `API-STD.txt` 340 dòng, `stdid_tests` 340, `types_it` 340, docs/SPEC/CHEAT-SHEET/web 340 + tên hàm; 2 ca `st553_common` chạy interp≡VM.

### ST-550a (VD-633) — F2 fusion nhánh đọc

- `FastOp::AddListIndexToSlot` cho 6 lệnh `acc = acc + xs[i]`; `list`/`acc` local hoặc global, `idx` local; **chỉ đọc** list (0 COW); bail trước ghi khi âm/OOB/sai kiểu/tràn/global `None`/`has_writeback`/đích nhảy giữa.
- A/B: F1→F2 ×20 **135→55 ms (−59,3%)**; pre-F1→F2 **260→54 ms (−79,2%)**; canonical `listbench` **13→2 ms**; control `writebench/mapbench/sieve/fib_rec/stream_pipeline` 0,0%.

### ST-551a — bốn ví dụ + mock + smoke

- `vi-du/mang-echo.vis` (net loopback một tiến trình), `vi-du/tep-walk.vis` (fs walk/glob/copy/size/write_bytes), `vi-du/http-get.vis` + `vi-du/http-mock.py` (get/get_resp/HttpResp/redirect), `vi-du/sqlite-giao-dich.vis` (transaction/RowSet/NULL).
- `test/vi-du-smoke.sh`: đăng ký 3 ca chạy thẳng (net/fs cần `--no-strict-caps`, sqlite strict) ⇒ **132/132 PASS**; `http-get` chạy tay với mock (chưa có hạ tầng tiến trình nền trong smoke).

### ST-552 (VD-634) — chốt i18n phase 1

- Khảo sát cặp VD-511: catalog 57 mã × `vi/en/ja` đã có (Rust const, 0 dep), `vis explain --lang`, `--list`, `--json`, fail-closed exit 2, test vét cạn 57×3 đã có.
- **Không mở `VIS_LANG`**, không dịch thông điệp runtime; ghi quyết định + cập nhật `docs/chan-doan-da-ngu.md`.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại `027fe01c` (ST-550) và `1bf2a847` (ST-551); smoke **132/132**; doc-python-smoke 25/25 |
| `./vis-dev check` | **PASS** (readme 11/11, doc-examples, R1..R10) |
| `vis-diff` 100000 | **lech=0**: ST-553 (72,6 s), ST-550 (73,0 s); seed `3523158054` |
| `lang_it` / `stdlib_it` / `types_it` | **649** / **353** / **221 passed** |
| `api_std_khop_code` | **PASS** (API-STD 340 khớp registry) |
| A/B perf | `listbench` VM ×20 260→54 ms (−79,2% từ trước F1); canonical 13→2 ms |

## 3. Việc đã xong

- 3 hàm registry + dispatch + test + docs/web/API 340.
- FastOp F2 + 4 unit test; F1+F2 không đổi VBC1.
- 4 ví dụ `vi-du/` + mock + 6 ca smoke mới (3 tệp × 2 engine) + README mục 7.
- VD-632/633/634; SO-NO giữ **252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng**.

## 4. Sổ nợ

- Không đổi: **252 = 6 mở / 241 đóng**; còn mở **#225**, **#234**, **#235**, **#237**, **#249**, **#250**.
- #250 vẫn mở phần ctor trực tiếp `Box[dyn]`; ST-546 chặn coerce họ generic khác đối số.

## 5. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=340/26; 1 dependency ngoài (`regex-lite`).
- Review cặp `VD-511`: ST-550 (Iceman+Muse đo độc lập, cùng GO), ST-551 (Iceman+Muse nháp + chạy thật), ST-552 (Iceman+Muse khảo sát độc lập, cùng kết luận), ST-553 do phiên chính thi công (thêm hàm cơ học).
- Mọi lát chạm VM/runtime: `gate --fast` + `vis-diff 100000`; `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`).

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest; không tag/release mới.
- Tiếp theo (ưu tiên):
  1. Perf F3: audit top bài còn đắt (`mapbench`, `writebench`, `sort_records`, `set_ops`) — chờ cặp Iceman/Muse.
  2. Đồng bộ số liệu tài liệu còn `337`/`331`/tên hàm thiếu (audit ST-555).
  3. Tài liệu sử dụng sâu: trỏ ví dụ mới trong §4.10–4.11; thêm ví dụ `map.get`/`list.first` vào CHEAT-SHEET.
  4. Nợ #249/#250/#234/#237 khi có thiết kế.
