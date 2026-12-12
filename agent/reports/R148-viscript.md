<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R148 — Báo cáo ViScript (thư viện thường dùng · docs sâu · kiểm chứng độc lập)

- **Round:** R148
- **HEAD:** `2f2164b6` (ST-566; ST-565 `0cf018cd`; ST-564 `5c1fb648`; ST-560 `7b6126ed`; ST-561 `0034d207`)
- **Ngày:** 2026-12-12
- **Phạm vi:** sóng sau R147 — 9 hàm thư viện mới (API-STD 342→351), ví dụ `don-thu-muc.vis`, tài liệu sử dụng (web/cookbook/CHEAT/SPEC/BENCHMARKS), kiểm chứng độc lập R147 (Iceman+Muse) và đo lại perf F3..F7 (Muse).
- Bất biến: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; `API-STD = 351`; 1 dependency ngoài; tag/release **PAUSED**.

## 1. Tóm tắt

### ST-560 (VD-641) — sáu hàm thường dùng

- `list.find/position/any/all`, `map.keys_sorted`, `str.reverse`; callback gọi đúng một lần/phần tử, dừng sớm; `all` rỗng ⇒ `true`; `keys_sorted` khoá không so được ⇒ `VS0501`; `str.reverse` đảo **scalar** Unicode.
- Append cuối registry; 2 ca parity; API 348.

### ST-564 (VD-642) — `list.stdev`

- Độ lệch chuẩn **dân số** `sqrt(Σ(x-mean)²/n)`; rỗng ⇒ `None`; IEEE 754 (NaN lan truyền, `±inf` ⇒ NaN); phần tử lạ ⇒ `VS0501`.
- **Không thêm `list.get`**: trùng method lõi `xs.get(i)` và làm vỡ test LSP `completion_khong_them_phuong_thuc_loi`; API 349.

### ST-565 (VD-643) — `time.format(ms, fmt)`

- UTC, dải `0000..=9999`; `%Y %m %d %H %M %S %f %%`; `%` lạ/cuối ⇒ `Err`; 7 ca parity; host-parity 85→86; API 350.

### ST-566 (VD-644) — `fs.modified(path)`

- Epoch **mili-giây** cho tệp/thư mục; `symlink_metadata` (symlink ⇒ `Err`, không đi theo); đường cap dùng `statat(SYMLINK_NOFOLLOW)`; host trait + guard + mock; host-parity 86→87; API 351.

### ST-561 — tài liệu sử dụng

- Web: sửa số đếm fs/list/map (26/40/12), tổng 351; thêm mục `time.format`, `fs.modified`, `keys_sorted`, `reverse`.
- `vi-du/don-thu-muc.vis` + 6 ca smoke (tổng **138/138**); cookbook “đọc map an toàn”, “dọn cây tạm”; CHEAT/SPEC/thu-vien/BENCHMARKS đồng bộ.

### ST-562/563 — kiểm chứng độc lập

- Iceman+Muse đối chiếu R147: invariant 342/57/VBC1/Value/0 unsafe khớp; phát hiện smoke đã lên 138 và QUEUE thiếu hàng ST-555b/560/561 — đã vá.
- Muse đo lại perf: mapbench **−68,8%**, map_lookup **−41,2%**, opt-bench **−47,1%**, trim/fib_rec 0%.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** tại ST-560/564/565/566 (smoke **138/138**, host-parity **13/13**) |
| `vis-diff` 100000 | **lech=0** ×4 lát: 72,1 s · 69,5 s · 71,8 s · 71,4 s (seed `3523158054`) |
| Test đích | `st560_common` 2 ca, `st564_common` 1 ca, `st565_common` 1 ca, `st566_common` 1 ca |
| `api_std_khop_code` | **PASS** (API-STD 351 khớp registry) |
| Docs | `vis-docs-check` 220 liên kết; doc-python 25/25; smoke 138/138 |

## 3. Sổ nợ

- SO-NO giữ **252 = 6 mở / 241 đóng / 0 VS3 / 4 không làm / 1 điều hướng**; còn mở #225/#234/#235/#237/#249/#250.
- Không thêm `list.get` (method lõi); `time.format`/`fs.modified` đã xong, không còn đề xuất audit treo.

## 4. Bất biến và quy trình

- 0 `unsafe`; VBC1=2; Value 32 B; API-CODES=57; API-STD=351/26; 1 dependency ngoài (`regex-lite`).
- Review cặp `VD-511`: audit stdlib (Iceman/Muse), docs (Iceman/Muse), kiểm chứng (Iceman/Muse), perf (Muse). Phiên chính implement + gate/diff.
- `psvn`/3-OS hoãn tới Pha Phát hành (`VD-618`).

## 5. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** `v0.4.0` vẫn Latest.
- Tiếp theo:
  1. Rà benchmark compare đầy đủ sau F3..F7 để chọn lát VM kế tiếp (`fib_rec` ~20 ms, ROI thấp).
  2. Ví dụ/cookbook cho `time.format`, `fs.modified`, `list.stdev`.
  3. Nợ #249/#250/#234/#237 khi có thiết kế; cân nhắc `map.entries`/`str.split_whitespace` nếu có nhu cầu thật.

## Phụ lục

- Sau head `2f2164b6`, `ST-561g` mở rộng `vi-du/thoi-gian.vis` (`time.format`), `thong-ke.vis` (`list.stdev`), `tep-walk.vis` (`fs.modified`) ⇒ smoke hiện **144/144**.
- `list.get` **không** được thêm: trùng method lõi `xs.get(i)` và test LSP khoá `get` là core-only.

## 6. Ghi chú đo lường

- A/B perf dùng binary release `ps`, `taskset -c 2`, median 7–11; `--time` phân giải 1 ms nên lát <1 ms phải xen kẽ ≥15 cặp.
- Trước head `2f2164b6`, `list.get` bị loại sau khi test LSP khoá `get` là core-only; đã ghi ở VD-642.
- Mọi số liệu test/smoke lấy từ log gate tại HEAD tương ứng, không chép từ báo cáo cũ.
- Sau head, `ST-568` (VD-645) đổi F6/F7 sang `VisMap::get_str`: map_lookup **10→8 ms (−20%)**, opt-bench **9→8 ms (−11,1%)**, 0 hồi quy; diff 100k `lech=0`.
