<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R185: Sóng cứng hoá hậu `v0.7.0` ST-993..1166 (185 commit ST, VD-926..927)

- **Round:** R185 (nối R184)
- **HEAD nghiệm thu:** `b2059c9520746ed606e0dbb24ccafea842fbad66` (cập nhật theo commit sổ `[ST-00]` Cách A)
- **Ngày:** 2026-12-16
- **Trạng thái:** 1627 hàng DONE (ST-993..1166 + nền R184), 2 hàng READY (ST-950b/972), `blocked: []`.

## 1. Bối cảnh & phạm vi

Sau `v0.7.0` Latest (`R183`/`VD-912`) và `R184`/`VD-913..925`, 185 commit ST (`[ST-###]`) vào `main` trong ngày 2026-12-16 (172 ID `ST-993..1166`, thiếu `ST-995`/`ST-1043`) cùng 5 commit `[ST-00]` sổ phụ (`a6eb467f`, `a9467f96`, `c8d9badb`, `ef30eccc`, `a0c17621`). Đợt `[ST-00]` này chốt sổ hồi tố QUEUE lên 1629 hàng (1627 DONE + 2 READY), thêm `VD-926` (chốt sóng) và `VD-927` (kế hoạch `v0.8.0`), 916 mục trong `DECISIONS-INDEX`; không đổi `API-STD` (461/29), `API-CODES` (59), `Cargo.toml`/`Cargo.lock`, tag/Release `v0.7.0`.

## 2. Kết quả theo nhóm

- HTTP/URL/header/cookie (ST-993, 996..999, 1002..1006, 1010, 1021..1022, 1029, 1031, 1040..1042, 1051, 1073, 1094, 1096, 1103, 1111, 1118, 1128, 1139, 1150, 1153..1154, 1159, 1164, 1166): HEAD sync không chờ thân, framing/chunked/redirect/1xx/Transfer-Encoding chặt hơn, header trùng Authorization/Cookie lọc uniform H1/H2, helper `co_ctl_header` chặn CTL trong giá trị header client/server/visup (giữ HTAB), `parse_url` bỏ fragment/CTL, JSON `\u` chỉ nhận hex, cookie `Max-Age`/`Expires` kiểm chữ số/ngày.
- Đọc/ghi an toàn & TOCTOU (ST-994, 1072, 1074..1083, 1085, 1087..1089, 1095, 1098..1100, 1102, 1105, 1108..1110, 1112..1114, 1119..1121, 1124..1125, 1130..1132, 1135..1136, 1149, 1163, 1165): `O_NONBLOCK` + kiểm handle tệp thường/cỡ/symlink cho watch/bench/LSP/vis-up/bundle/repl/init/lock/history, đọc có trần (`take`), ghi atomic `create_new`, fail-closed khi `vis.lock` không phải tệp thường, tar.gz chặn FIFO + PAX chỉ chữ số, `History::add` chặn FIFO/trần 16 MiB trước khi append.
- Parser/TOML/số/settings/runtime (ST-1036, 1061..1063, 1068..1070, 1090..1091, 1093, 1097, 1101, 1104, 1115..1116, 1126, 1133..1134, 1140..1141, 1143, 1146, 1148, 1155..1158, 1160..1161): TOML float/int chặt, từ chối `+` trong `0x/0o/0b` và `\u/\U`, từ chối control thô/CR đơn core+loader, settings tách comment/key-value ngoài chuỗi cho khoá `[overrides]` chứa `=`, lock/PAX/semver chỉ chữ số, `bytes.write_u64_*` từ chối số âm, `str.*` kiểm trần sau case-fold, sparse alias kiểm `la_ten_hop_le`.
- LSP/CLI/công cụ (ST-1000, 1001, 1007, 1010..1012, 1018, 1033, 1044..1050, 1052..1060, 1064..1067, 1071, 1084, 1086, 1092, 1106..1107, 1115, 1117, 1120, 1122..1123, 1127, 1129, 1137..1138, 1142, 1144..1145, 1147, 1151..1152, 1162): LSP URI `file:` hoa/thường/một slash/relative/localhost an toàn, percent-decode chỉ 2 chữ số hex, `byte_tu_vi_tri` kẹp giữa cặp surrogate, completion có ngân sách quét thư mục 4096/256, render thay C0/C1/ESC/bidi/U+061C, help/usage + kiểm đối số `vis cache`/`explain`, `vis init` không ghi xuyên symlink, `--interp` parity thật.
- `commits[]` trong JSON phủ đủ 172 ID / 185 hash `9bb2c76e..ba817739`; 5 commit `[ST-00]` sổ phụ và commit sổ R185 ghi nhận riêng.

## 3. Bằng chứng cổng & rà soát

- Cổng chạy tại HEAD chốt sổ `b2059c9520746ed606e0dbb24ccafea842fbad66`: `./vis-dev gate --fast` **PASS** (`vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`; log `/home/ps/vislogs/gate-b1.log`, sha256 `80902331f9280616780817b971d1ff4e58004fef87e23063283da544ff226981`) — clippy workspace `-D warnings`, rustdoc, luật R1..R11, DAG 5 tầng, self-test, L0 test xanh, examples-smoke 268/268 PASS, web-lessons 145/145.
- `VIS_DIFF_N=100000 ./bin/vis-diff` **lech=0** (`DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=84.7 toc_do=1180/s seed=3523158054`; log `/home/ps/vislogs/visdiff-final.log`, sha256 `9ecc8722e8c8aa472ac4ba50cf1244e6db37c1424dd508026286fe3223bcdbf6`).
- Rà soát độc lập cặp Muse Ember 1.1 + Iceman/Beam: ST-1138..1154 PASS, ST-1156..1163 Muse PASS, ST-1164..1166 Beam PASS; ghi chú nhỏ không chặn vào watch-list `v0.8` (`VD-927`).

## 4. Thay đổi hành vi thấy được

`VD-926`: header HTTP chứa CTL bị từ chối/lọc ở client/server/visup (giữ HTAB); `parse_url` bỏ fragment/CTL và JSON `\u` chặt; TOML core+loader từ chối `+` radix/escape, control thô/CR đơn; LSP percent-decode/surrogate clamp; vis-up settings giữ `=` trong khoá quote, archive tar.gz chặn FIFO/PAX `+N`; vish-edit history chặn FIFO/trần 16 MiB; pkg sparse alias hợp lệ; fs mở O_NONBLOCK + trần + atomic. `VD-927`: kế hoạch `v0.8.0` sạch nợ, phá vỡ tương thích `0.7` được phép, mở khoá `ST-950b`/`ST-972`.

## 5. Bất biến & tệp sổ

`0 unsafe`, 0 dep Cargo mới, `VBC1 VERSION = 2`, `Value 32B`, `FastOp ≤ 32`, R8 37/40 (`vis-cli/tests` 8/15), R1-mềm 0 mục, max `src/` 998 (`crates/vis-cli/src/repl.rs`), `API-STD = 461/29`, `API-CODES = 59`. Sổ: QUEUE/DECISIONS/DECISIONS-INDEX/ACTIVE/STATE/ROADMAP/KE-HOACH/CHANGELOG/JOURNAL + trio R185.

## 6. Bước kế

`VD-927` chốt kế hoạch `v0.8.0` (5 sóng 0.8-A..E): `ST-950b` (`proc.spawn` timeout tổng/idle, `stderr` 3 chế độ, kill nhóm + reap, mã lỗi ổn định) và `ST-972` (HTTP/1.1 server chunked/keep-alive/pipelining, cap/timeout, HEAD/204/304) đã mở khoá READY thi công; bắt đầu 0.8-A sạch nợ nền tảng (gom helper fs về `vis-core`, parser trùng, xoá shim legacy, tách file sát R1). Không nhảy `v1.0.0` khi chưa duyệt; tag/Release `v0.7.0` giữ nguyên.
