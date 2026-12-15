<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R184: Sóng cứng hoá hậu `v0.7.0` ST-883..984 (70 commit ST, VD-913..925)

- **Round:** R184 (nối R183)
- **HEAD nghiệm thu:** `98462726c82a3184b34634dd6a468bf65c18dc88` (cập nhật theo commit sổ `[ST-00]` Cách A)
- **Ngày:** 2026-12-16
- **Trạng thái:** 1455 hàng DONE (ST-883..984 + nền R183), 2 hàng READY (ST-950b/972), `blocked: []`.

## 1. Bối cảnh & phạm vi

Sau `v0.7.0` Latest (`R183`/`VD-912`), 70 commit ST (ST-883..984) vào `main` trong ngày 2026-12-15..16 cùng commit sổ cục bộ `35769304` (mốc max `src/` 997 dòng). Đợt `[ST-00]` này chốt sổ hồi tố QUEUE lên 1457 hàng, thêm `VD-913..925` (914 mục trong `DECISIONS-INDEX`), regen `API-STD.txt` 457→461, đồng bộ SPEC/README/web 5 ngữ/ADR-026/ADR-031/CHANGELOG.

## 2. Kết quả theo nhóm

- Bảo mật/đúng đắn/gói: ST-883, 884, 885, 886, 887, 888, 889, 890, 893, 896, 897, 898, 899, 907, 913, 920, 922, 923, 928, 930, 935, 939, 949.
- Chẩn đoán/HTTP/proc/API/GC/nội suy: ST-945, 950, 953, 954, 955, 956, 960, 963, 966, 975, 984.
- Sửa từ rà soát độc lập ST-984: `72e334b1` (nhánh non-Linux `tmp_publish_con_song`) + `10ccdb7a` (đóng tệp tạm trước khi xoá ở nhánh lỗi `ghi_atomic`).
- `commits[]` trong JSON phủ đủ 70 hash ST `f02e0174..10ccdb7a`; commit `[ST-00] 35769304` ghi nhận riêng là sổ cục bộ trước đợt này.

## 3. Bằng chứng cổng & rà soát

- Cổng chạy lại tại HEAD chốt sổ `98462726`: `./vis-dev gate --fast` **PASS** (clippy workspace `-D warnings`, rustdoc, luật R1..R11, DAG 5 tầng, self-test, `L0 test` toàn bộ xanh, examples-smoke 268/268, web-lessons 145/145; log `/tmp/opencode/logs/gate3.log`); `VIS_DIFF_N=100000 ./bin/vis-diff` **lech=0** (`DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=83.3 toc_do=1200/s seed=3523158054`; dài 2000 seed `20261115` lech=0; log `/tmp/opencode/logs/visdiff-100k.log`).
- Rà soát độc lập cặp Muse + model free: `st987/st988` (GC 1A/1B không blocker), `st990` (ST-984 PASS, phát hiện nhánh non-Linux đã vá), `st991` (xếp hạng ứng viên rẻ sóng sau), `st973/st974/st971` (các sóng trước không lỗi trên Thấp).

## 4. Thay đổi hành vi thấy được

`VD-917` (cap[Net] bỏ tự phát loopback, json.encode trần 512, regex trần khuếch đại, fs.temp_* qua cap ghi strict-caps), `VD-920` (HTTP 1xx/204/304/HEAD, `Content-Length: 0`), `VD-921` (proc.run vượt trần 8 MiB ⇒ `Err`), `VD-922` (+4 API, url.parse port 0..=65535), `VD-925` (staging vendor/tmp publish/sua_toml nguyên tử hơn).

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `VBC1 VERSION = 2`, `Value 32B`, `FastOp ≤ 32`, R8 37/40 (`vis-cli/tests` 8/15), R1-mềm 0 mục, max `src/` 997 (`value/map.rs`), `API-STD = 461/29`, `API-CODES = 59`. Sổ: QUEUE/DECISIONS/DECISIONS-INDEX/ACTIVE/STATE/ROADMAP/KE-HOACH/CHANGELOG/ADR-026/ADR-031/JOURNAL + README/docs/web 5 ngữ.

## 6. Bước kế

`ST-950b` (proc.spawn idle timeout — đã mở khoá bằng VD-915 + ADR-031) và `ST-972` (HTTP H3 keep-alive/chunked) chờ Agent 0 chốt ADR/khung v0.8/v1.0; các ứng viên rẻ `st991` (sync HTTP HEAD, nối DocChunked, body_raw, tmp pkg còn lại) có thể vá nhanh nếu được duyệt.
