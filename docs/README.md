<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Mục lục tài liệu ViScript

**Tiếng Việt (chuẩn)** · [English](en/README.md) · [日本語](ja/README.md) · [简体中文](zh/README.md) · [한국어](ko/README.md)

- Phiên bản tài liệu hiện hành: `v0.90.0` (2026-12-26).
- **Chiến lược ngôn ngữ (0.90.0)**: tiếng Việt là ngôn ngữ gốc/chuẩn của tài liệu và mã nguồn nội bộ; tiếng Anh có bản dịch lõi tại `docs/en/`; tiếng Nhật, Trung, Hàn được duy trì tại `docs/ja/`, `docs/zh/`, `docs/ko/`. Tài liệu lịch sử nằm trong `docs/archive/`.

## 1. Phạm vi

Tài liệu này là mục lục chuẩn cho hệ thống tài liệu ViScript. Các liên kết dưới đây được phân nhóm theo mục đích sử dụng: khởi đầu, đặc tả/ngữ nghĩa, tham chiếu CLI/thư viện chuẩn, hướng dẫn thực hành, chuyển ngữ từ ngôn ngữ khác, và tài liệu vận hành/kỹ thuật.

## 2. Khởi đầu và tham chiếu nhanh

| Tài liệu | Nội dung |
|---|---|
| [`getting-started.md`](vi/guide/getting-started.md) | Hướng dẫn khởi đầu: cài đặt, chạy chương trình đầu tiên, quy ước CLI (nguồn web `/guide/getting-started`). |
| [`tour.md`](vi/guide/tour.md) | Lộ trình 23 bài chạy được ngay (nguồn web `/guide/tour`). |
| [`common-errors.md`](vi/guide/common-errors.md) | Lỗi thường gặp & mã thoát (nguồn web `/guide/common-errors`). |
| [`cli.md`](vi/cli.md) | Sổ tay CLI: lệnh, cờ, mã thoát, mẫu sử dụng trong CI. |
| [`faq.md`](vi/faq.md) | Câu hỏi thường gặp: `size`/`kib`, `float`, `//`/`%`, chỉ mục chuỗi, `check` và trap runtime, `main -> Result`, đa ngữ. |
| [`xu-ly-cheat-sheet.md`](vi/xu-ly-cheat-sheet.md) | Bảng tra cứu nhanh cú pháp và mẫu chạy được. |
| [`xu-ly-lo-trinh.md`](vi/xu-ly-lo-trinh.md) | Lộ trình học 5 cấp, kèm bài tập và tiêu chí tự kiểm tra. |

## 3. Đặc tả, tương thích và thiết kế

| Tài liệu | Nội dung |
|---|---|
| [`SPEC-lex.md`](SPEC-lex.md) | Đặc tả từ vựng: token, literal, escape, nội suy, mã lỗi `VS01xx`. |
| [`SPEC.md`](SPEC.md) | Đặc tả ngôn ngữ (chuẩn tắc): cú pháp, kiểu, quyền, CLI, ABI plugin, nền tảng. |
| [`COMPATIBILITY.md`](COMPATIBILITY.md) | Hợp đồng ổn định và tương thích công khai cho `v0.90.0` (2026-12-26; SemVer `0.x`). |
| [`nang-cap-0.11-len-0.12.md`](vi/nang-cap-0.11-len-0.12.md) | Hướng dẫn nâng cấp từ 0.11.x lên 0.12.0 (`path`/`PathLike`, web toàn bộ docs + tìm kiếm, LSP/REPL mở rộng, tối ưu hiệu năng; không đổi API/format). |
| [`nang-cap-0.89-baffix-0.90.md`](vi/nang-cap-0.89-baffix-0.90.md) | Hướng dẫn nâng cấp 0.89 → `v0.90.0` (2026-12-26, `VD-1204`; bản chuẩn bị phát hành): mở rộng đường nhanh `bytes` cho `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.88-replace-0.89.md`](vi/nang-cap-0.88-replace-0.89.md) | Hướng dẫn nâng cấp 0.88 → `v0.89.0` (2026-12-26, `VD-1202`; bản trước): đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.87-coll-0.88.md`](vi/nang-cap-0.87-coll-0.88.md) | Hướng dẫn nâng cấp 0.87 → `v0.88.0` (2026-12-26, `VD-1200`; bản trước): đường nhanh không đối số `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.86-misc-0.87.md`](vi/nang-cap-0.86-misc-0.87.md) | Hướng dẫn nâng cấp 0.86 → `v0.87.0` (2026-12-26, `VD-1198`; bản trước): gom đường nhanh `str` vào `goi_ham_str.rs`, thêm `split`/`trim_matches`/`trim_start_matches`/`trim_end_matches`/`lines`/`split_whitespace`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.85-split-0.86.md`](vi/nang-cap-0.85-split-0.86.md) | Hướng dẫn nâng cấp 0.85 → `v0.86.0` (2026-12-26, `VD-1196`; bản trước): mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.84-str-0.85.md`](vi/nang-cap-0.84-str-0.85.md) | Hướng dẫn nâng cấp 0.84 → `v0.85.0` (2026-12-26, `VD-1194`; bản trước): mở rộng đường nhanh `str` một đối số (`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`), `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.83-lookup-0.84.md`](vi/nang-cap-0.83-lookup-0.84.md) | Hướng dẫn nâng cấp 0.83 → `v0.84.0` (2026-12-26, `VD-1192`; bản trước): đường nhanh tra cứu một đối số `list`/`map`/`bytes`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.82-bidx-0.83.md`](vi/nang-cap-0.82-bidx-0.83.md) | Hướng dẫn nâng cấp 0.82 → `v0.83.0` (2026-12-26, `VD-1190`; bản trước): đường nhanh 4 phương thức `bytes` `index_of`/`count` (mở rộng đường nhanh `bytes`), `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.81-bytes-0.82.md`](vi/nang-cap-0.81-bytes-0.82.md) | Hướng dẫn nâng cấp 0.81 → `v0.82.0` (2026-12-26, `VD-1188`; bản trước): đường nhanh vị từ `bytes` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.80-parse-0.81.md`](vi/nang-cap-0.80-parse-0.81.md) | Hướng dẫn nâng cấp 0.80 → `v0.81.0` (2026-12-26, `VD-1186`; bản trước): đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.79-meta-0.80.md`](vi/nang-cap-0.79-meta-0.80.md) | Hướng dẫn nâng cấp 0.79 → `v0.80.0` (2026-12-26, `VD-1184`; bản trước): đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.78-upper-0.79.md`](vi/nang-cap-0.78-upper-0.79.md) | Hướng dẫn nâng cấp 0.78 → `v0.79.0` (2026-12-26, `VD-1182`; bản trước): đường nhanh `str.upper`/`str.lower` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.77-trim-0.78.md`](vi/nang-cap-0.77-trim-0.78.md) | Hướng dẫn nâng cấp 0.77 → `v0.78.0` (2026-12-26, `VD-1180`; bản trước): đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.76-pred-0.77.md`](vi/nang-cap-0.76-pred-0.77.md) | Hướng dẫn nâng cấp 0.76 → `v0.77.0` (2026-12-26, `VD-1178`; bản trước): đường nhanh họ vị từ `str` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.75-isascii-0.76.md`](vi/nang-cap-0.75-isascii-0.76.md) | Hướng dẫn nâng cấp 0.75 → `v0.76.0` (2026-12-26, `VD-1176`; bản trước): đường nhanh `str.is_ascii()` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.74-prefix-0.75.md`](vi/nang-cap-0.74-prefix-0.75.md) | Hướng dẫn nâng cấp 0.74 → `v0.75.0` (2026-12-26, `VD-1174`; bản trước): đường nhanh `str.starts_with`/`ends_with` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.73-contains-0.74.md`](vi/nang-cap-0.73-contains-0.74.md) | Hướng dẫn nâng cấp 0.73 → `v0.74.0` (2026-12-26, `VD-1172`; bản trước): đường nhanh `str.contains(sub)` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.72-std-lookup-0.73.md`](vi/nang-cap-0.72-std-lookup-0.73.md) | Hướng dẫn nâng cấp 0.72 → `v0.73.0` (2026-12-26, `VD-1170`; bản trước): tra `sig_of(std/*)` O(1) qua `StdId::from_name`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.71-set-add-0.72.md`](vi/nang-cap-0.71-set-add-0.72.md) | Hướng dẫn nâng cấp 0.71 → `v0.72.0` (2026-12-26, `VD-1168`; bản trước): đường nhanh `set.add(v)`/`set.remove(v)` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.70-push-0.71.md`](vi/nang-cap-0.70-push-0.71.md) | Hướng dẫn nâng cấp 0.70 → `v0.71.0` (2026-12-26, `VD-1166`; bản trước): đường nhanh `list.push(v)` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.69-pool-0.70.md`](vi/nang-cap-0.69-pool-0.70.md) | Hướng dẫn nâng cấp 0.69 → `v0.70.0` (2026-12-26, `VD-1164`; bản trước): pool `Vec` tạm cho `call_hfn_than`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.68-set-0.69.md`](vi/nang-cap-0.68-set-0.69.md) | Hướng dẫn nâng cấp 0.68 → `v0.69.0` (2026-12-26, `VD-1162`; bản trước): đường nhanh `set.union/intersect/diff` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.67-len-0.68.md`](vi/nang-cap-0.67-len-0.68.md) | Hướng dẫn nâng cấp 0.67 → `v0.68.0` (2026-12-26, `VD-1160`; bản trước): đường nhanh `set.has(k)` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.66-len-0.67.md`](vi/nang-cap-0.66-len-0.67.md) | Hướng dẫn nâng cấp 0.66 → `v0.67.0` (2026-12-26, `VD-1158`; bản trước): đường nhanh `.is_empty()` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.65-len-0.66.md`](vi/nang-cap-0.65-len-0.66.md) | Hướng dẫn nâng cấp 0.65 → `v0.66.0` (2026-12-26, `VD-1156`; bản trước): `.len()` chuỗi ASCII nhanh, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.64-len-0.65.md`](vi/nang-cap-0.64-len-0.65.md) | Hướng dẫn nâng cấp 0.64 → `v0.65.0` (2026-12-26, `VD-1154`; bản trước): đường nhanh `map.get`/`has` một đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.63-len-0.64.md`](vi/nang-cap-0.63-len-0.64.md) | Hướng dẫn nâng cấp 0.63 → `v0.64.0` (2026-12-26, `VD-1152`; bản trước): đường nhanh `.len()` không đối số, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.62-len-0.63.md`](vi/nang-cap-0.62-len-0.63.md) | Hướng dẫn nâng cấp 0.62 → `v0.63.0` (2026-12-26, `VD-1150`; bản trước): đường nhanh gán ghép `x += rhs` biến đơn, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.61-len-0.62.md`](vi/nang-cap-0.61-len-0.62.md) | Hướng dẫn nâng cấp 0.61 → `v0.62.0` (2026-12-26, `VD-1148`; bản trước): đường nhanh literal nguyên thập phân + bỏ cấp phát float không `_`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.60-len-0.61.md`](vi/nang-cap-0.60-len-0.61.md) | Hướng dẫn nâng cấp 0.60 → `v0.61.0` (2026-12-26, `VD-1146`; bản trước): ghi trực tiếp ô env `xs[i]=v` (`list`/`map`), `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.59-len-0.60.md`](vi/nang-cap-0.59-len-0.60.md) | Hướng dẫn nâng cấp 0.59 → `v0.60.0` (2026-12-26, `VD-1144`; bản trước): ước lượng sức chứa O(1) `HExpr::Interp`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.58-len-0.59.md`](vi/nang-cap-0.58-len-0.59.md) | Hướng dẫn nâng cấp 0.58 → `v0.59.0` (2026-12-26, `VD-1142`; bản trước): fast path so sánh + `%` int trong `HExpr::Bin`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.57-len-0.58.md`](vi/nang-cap-0.57-len-0.58.md) | Hướng dẫn nâng cấp 0.57 → `v0.58.0` (2026-12-26, `VD-1140`; bản trước): cấp phát sẵn bộ đệm `HExpr::Interp`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.56-len-0.57.md`](vi/nang-cap-0.56-len-0.57.md) | Hướng dẫn nâng cấp 0.56 → `v0.57.0` (2026-12-26, `VD-1138`; bản trước): guard `worker_tick` inline + `worker_tick_cham`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.55-len-0.56.md`](vi/nang-cap-0.55-len-0.56.md) | Hướng dẫn nâng cấp 0.55 → `v0.56.0` (2026-12-26, `VD-1136`; bản trước): tách `charge` fast path inline + `charge_cham`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.54-len-0.55.md`](vi/nang-cap-0.54-len-0.55.md) | Hướng dẫn nâng cấp 0.54 → `v0.55.0` (2026-12-26, `VD-1134`; bản trước): bỏ `charge` khi ngân sách tắt, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.53-len-0.54.md`](vi/nang-cap-0.53-len-0.54.md) | Hướng dẫn nâng cấp 0.53 → `v0.54.0` (2026-12-26, `VD-1132`; bản trước): đường nhanh `x = x + rhs`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.52-len-0.53.md`](vi/nang-cap-0.52-len-0.53.md) | Hướng dẫn nâng cấp 0.52 → `v0.53.0` (2026-12-26, `VD-1130`; bản trước): kiến trúc & hiệu năng assign-var fast path + inline value-ops, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.51-len-0.52.md`](vi/nang-cap-0.51-len-0.52.md) | Hướng dẫn nâng cấp 0.51 → `v0.52.0` (2026-12-26, `VD-1128`; bản trước): kiến trúc & hiệu năng đường nhanh `int op int` trong `HExpr::Bin`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.50-len-0.51.md`](vi/nang-cap-0.50-len-0.51.md) | Hướng dẫn nâng cấp 0.50 → `v0.51.0` (2026-12-26, `VD-1126`; bản trước): kiến trúc & hiệu năng đường nhanh `assign_depth`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.49-len-0.50.md`](vi/nang-cap-0.49-len-0.50.md) | Hướng dẫn nâng cấp 0.49 → `v0.50.0` (2026-12-26, `VD-1124`; bản trước): kiến trúc & hiệu năng băm FNV bảng ký hiệu nội bộ interpreter, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.48-len-0.49.md`](vi/nang-cap-0.48-len-0.49.md) | Hướng dẫn nâng cấp 0.48 → `v0.49.0` (2026-12-26, `VD-1122`; bản trước): kiến trúc & hiệu năng đường nóng interpreter, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.47-len-0.48.md`](vi/nang-cap-0.47-len-0.48.md) | Hướng dẫn nâng cấp 0.47 → `v0.48.0` (2026-12-26, `VD-1120`; bản trước): kiến trúc & hiệu năng fast-path ngân sách tắt, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.46-len-0.47.md`](vi/nang-cap-0.46-len-0.47.md) | Hướng dẫn nâng cấp 0.46 → `v0.47.0` (2026-12-26, `VD-1118`; bản trước): kiến trúc & hiệu năng băm FNV cho `EnvMap` interpreter, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.45-len-0.46.md`](vi/nang-cap-0.45-len-0.46.md) | Hướng dẫn nâng cấp 0.45 → `v0.46.0` (2026-12-26, `VD-1116`; bản trước): kiến trúc & hiệu năng định dạng `Show`/JSON không cấp phát tạm, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.44-len-0.45.md`](vi/nang-cap-0.44-len-0.45.md) | Hướng dẫn nâng cấp 0.44 → `v0.45.0` (2026-12-26, `VD-1114`; bản trước): kiến trúc & hiệu năng nội suy `show_into`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.43-len-0.44.md`](vi/nang-cap-0.43-len-0.44.md) | Hướng dẫn nâng cấp 0.43 → `v0.44.0` (2026-12-26, `VD-1112`; bản trước): kiến trúc & hiệu năng refactor `stream_pull`, `API-STD = 665/35` không đổi; không breaking. |
| [`nang-cap-0.42-len-0.43.md`](vi/nang-cap-0.42-len-0.43.md) | Hướng dẫn nâng cấp 0.42 → `v0.43.0` (2026-12-26, `VD-1110`; bản trước): `bytes.chunks_exact`/`bytes.rchunks` nhị phân, `API-STD = 665/35`; additive, không breaking. |
| [`nang-cap-0.41-len-0.42.md`](vi/nang-cap-0.41-len-0.42.md) | Hướng dẫn nâng cấp 0.41 → `v0.42.0` (2026-12-26, `VD-1108`; bản trước): `bytes.chunks`/`bytes.windows` nhị phân, `API-STD = 663/35`; additive, không breaking. |
| [`nang-cap-0.40-len-0.41.md`](vi/nang-cap-0.40-len-0.41.md) | Hướng dẫn nâng cấp 0.40 → `v0.41.0` (2026-12-26, `VD-1106`; bản trước): `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix` nhị phân, `API-STD = 661/35`; additive, không breaking. |
| [`nang-cap-0.39-len-0.40.md`](vi/nang-cap-0.39-len-0.40.md) | Hướng dẫn nâng cấp 0.39 → `v0.40.0` (2026-12-26, `VD-1104`; bản trước): `bytes.is_empty`/`repeat`/`reverse` nhị phân, `API-STD = 657/35`; additive, không breaking. |
| [`nang-cap-0.38-len-0.39.md`](vi/nang-cap-0.38-len-0.39.md) | Hướng dẫn nâng cấp 0.38 → `v0.39.0` (2026-12-25, `VD-1102`; bản trước): `bytes.is_ascii_*` lớp phân loại nhị phân, `API-STD = 654/35`; additive, không breaking. |
| [`nang-cap-0.37-len-0.38.md`](vi/nang-cap-0.37-len-0.38.md) | Hướng dẫn nâng cấp 0.37 → `v0.38.0` (2026-12-25, `VD-1100`; bản trước): `bytes.is_ascii*` nhị phân, `API-STD = 648/35`; additive, không breaking. |
| [`nang-cap-0.36-len-0.37.md`](vi/nang-cap-0.36-len-0.37.md) | Hướng dẫn nâng cấp 0.36 → `v0.37.0` (2026-12-25, `VD-1098`; bản trước): `bytes.split_terminator` nhị phân, `API-STD = 643/35`; additive, không breaking. |
| [`nang-cap-0.35-len-0.36.md`](vi/nang-cap-0.35-len-0.36.md) | Hướng dẫn nâng cấp 0.35 → `v0.36.0` (2026-12-25, `VD-1096`; bản trước): `bytes.split_inclusive` nhị phân, `API-STD = 642/35`; additive, không breaking. |
| [`nang-cap-0.34-len-0.35.md`](vi/nang-cap-0.34-len-0.35.md) | Hướng dẫn nâng cấp 0.34 → `v0.35.0` (2026-12-25, `VD-1094`; bản trước): `bytes.rsplitn` nhị phân, `API-STD = 641/35`; additive, không breaking. |
| [`nang-cap-0.33-len-0.34.md`](vi/nang-cap-0.33-len-0.34.md) | Hướng dẫn nâng cấp 0.33 → `v0.34.0` (2026-12-25, `VD-1092`; bản trước): `bytes.count_ignore_ascii_case` nhị phân, `API-STD = 640/35`; additive, không breaking. |
| [`nang-cap-0.32-len-0.33.md`](vi/nang-cap-0.32-len-0.33.md) | Hướng dẫn nâng cấp 0.32 → `v0.33.0` (2026-12-25, `VD-1090`; bản trước): `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` nhị phân, `API-STD = 639/35`; additive, không breaking. |
| [`nang-cap-0.31-len-0.32.md`](vi/nang-cap-0.31-len-0.32.md) | Hướng dẫn nâng cấp 0.31 → `v0.32.0` (2026-12-25, `VD-1088`; bản trước): `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` nhị phân, `API-STD = 637/35`; additive, không breaking. |
| [`nang-cap-0.30-len-0.31.md`](vi/nang-cap-0.30-len-0.31.md) | Hướng dẫn nâng cấp 0.30 → `v0.31.0` (2026-12-25, `VD-1086`; bản trước): `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` nhị phân, `API-STD = 635/35`; additive, không breaking. |
| [`nang-cap-0.29-len-0.30.md`](vi/nang-cap-0.29-len-0.30.md) | Hướng dẫn nâng cấp 0.29 → `v0.30.0` (2026-12-25, `VD-1084`; bản trước): `bytes.splitn`/`bytes.replace_n` nhị phân, `API-STD = 632/35`; additive, không breaking. |
| [`nang-cap-0.28-len-0.29.md`](vi/nang-cap-0.28-len-0.29.md) | Hướng dẫn nâng cấp 0.28 → `v0.29.0` (2026-12-25, `VD-1082`; bản trước): `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` nhị phân, `API-STD = 630/35`; additive, không breaking. |
| [`nang-cap-0.27-len-0.28.md`](vi/nang-cap-0.27-len-0.28.md) | Hướng dẫn nâng cấp 0.27 → `v0.28.0` (2026-12-25, `VD-1080`; bản trước): `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` nhị phân, `API-STD = 627/35`; additive, không breaking. |
| [`nang-cap-0.26-len-0.27.md`](vi/nang-cap-0.26-len-0.27.md) | Hướng dẫn nâng cấp 0.26 → `v0.27.0` (2026-12-25, `VD-1078`; bản trước): `bytes.last_index_of`/`contains`/`count` nhị phân, `API-STD = 624/35`; additive, không breaking. |
| [`nang-cap-0.25-len-0.26.md`](vi/nang-cap-0.25-len-0.26.md) | Hướng dẫn nâng cấp 0.25 → `v0.26.0` (2026-12-25, `VD-1076`; bản trước): `bytes.trim`/`trim_start`/`trim_end` nhị phân, `API-STD = 621/35`; additive, không breaking. |
| [`nang-cap-0.24-len-0.25.md`](vi/nang-cap-0.24-len-0.25.md) | Hướng dẫn nâng cấp 0.24 → `v0.25.0` (2026-12-25, `VD-1074`; bản trước): `bytes.rsplit`/`replace_first`/`replace_last` nhị phân, `API-STD = 618/35`; additive, không breaking. |
| [`nang-cap-0.23-len-0.24.md`](vi/nang-cap-0.23-len-0.24.md) | Hướng dẫn nâng cấp 0.23 → `v0.24.0` (2026-12-25, `VD-1072`; bản trước): `bytes.join`/`split_once`/`rsplit_once` nhị phân, `API-STD = 615/35`; additive, không breaking. |
| [`nang-cap-0.22-len-0.23.md`](vi/nang-cap-0.22-len-0.23.md) | Hướng dẫn nâng cấp 0.22 → `v0.23.0` (2026-12-25, `VD-1070`; bản trước): `bytes.split`/`bytes.replace` nhị phân, `API-STD = 612/35`; additive, không breaking. |
| [`nang-cap-0.21-len-0.22.md`](vi/nang-cap-0.21-len-0.22.md) | Hướng dẫn nâng cấp 0.21 → `v0.22.0` (2026-12-25, `VD-1068`; bản trước): `base64.encode_url_str`/`decode_url_str` (URL-safe không padding cho `str`, UTF-8 nghiêm ngặt), `API-STD = 610/35`; additive, không breaking. |
| [`nang-cap-0.20-len-0.21.md`](vi/nang-cap-0.20-len-0.21.md) | Hướng dẫn nâng cấp 0.20 → `v0.21.0` (2026-12-25, `VD-1066`; bản trước): `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` (mức 0..=9, ngoài khoảng ⇒ `Err`), `API-STD = 608/35`; additive, không breaking. |
| [`nang-cap-0.19-len-0.20.md`](vi/nang-cap-0.19-len-0.20.md) | Hướng dẫn nâng cấp 0.19 → `v0.20.0` (2026-12-25, `VD-1064`; bản trước): `compress.deflate_encode`/`deflate_decode` (DEFLATE thô RFC 1951, trần 64 MiB), `API-STD = 605/35`; additive, không breaking. |
| [`nang-cap-0.18-len-0.19.md`](vi/nang-cap-0.18-len-0.19.md) | Hướng dẫn nâng cấp 0.18 → `v0.19.0` (2026-12-25, `VD-1062`; bản trước): `base64.encode_url_bytes`/`decode_url_bytes` (URL-safe không padding cho `bytes`), tối ưu mã hoá `base64`/`hex` (A/B ~−35%/−20%); `API-STD = 603/35`; additive, không breaking. |
| [`nang-cap-0.17-len-0.18.md`](vi/nang-cap-0.17-len-0.18.md) | Hướng dẫn nâng cấp 0.17 → `v0.18.0` (2026-12-25, `VD-1060`; bản trước): `http.get_resp_bytes`/`http.get_resp_bytes_timeout` (GET nhị phân trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mọi mã, không redirect, H1/H2 sync + async reactor, cap fail-closed); tối ưu giải mã `base64` bằng bảng tra 256 byte; `API-STD = 601/35`; additive, không breaking. |
| [`nang-cap-0.16-len-0.17.md`](vi/nang-cap-0.16-len-0.17.md) | Hướng dẫn nâng cấp 0.16 → `v0.17.0` (2026-12-25, `VD-1058`; bản trước): `http.request_bytes`/`http.request_bytes_timeout` (thân request `bytes`, trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho mọi mã, không redirect, H1/H2 sync + async reactor, cap fail-closed); `API-STD = 599/35`; additive, không breaking. |
| [`nang-cap-0.15-len-0.16.md`](vi/nang-cap-0.15-len-0.16.md) | Hướng dẫn nâng cấp 0.15 → `v0.16.0` (bản trước, 2026-12-25): `http.get_bytes*` sync+async reactor, `http.parse_multipart` (`filename*` RFC 5987 + obs-fold + chặn CTL), tối ưu `json.get_path*`/`toml.decode`/`toml.encode`/`stream.fold`, sửa lỗi `std/ini`, `vis lint --fix` L003, ổn định test, fuzz dài 0-LLM, khoá hằng đóng băng trong `vis-state-check`, non-goal còn lại. |
| [`nang-cap-0.14-len-0.15.md`](vi/nang-cap-0.14-len-0.15.md) | Hướng dẫn nâng cấp 0.14 → `v0.15.0` (bản trước, 2026-12-21): `select:` kênh/task/timer/else/guard, `Error.kind`/`code`/context, `std/sync` 26 hàm, `defer` trap, Drop lặp/CycleTracker `ref`, stream `zip`/`try_*`/`flat_map`, SSRF guard, HTTP SSE/drain/poll thích nghi/tín hiệu, plugin fuel/memory + stress, tooling/REPL/wasm giảm dung lượng, non-goal trung thực. |
| [`nang-cap-0.13-len-0.14.md`](vi/nang-cap-0.13-len-0.14.md) | Hướng dẫn nâng cấp từ 0.13 lên `v0.14.0` (phát hành 2026-12-19; bổ sung, không breaking, không `vis migrate`; 7 kiểu thời gian hạng nhất `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`, 63 hàm `std/time` mới (`API-STD = 565/34`), DST gap/fold `reject`/`earlier`/`later`/`compatible`, provider tzdb IANA + fallback 33 múi giờ native (WASM không nhúng), method sugar `time_method_alias`, `std/toml` local date/time/local date-time; bản tiếng Việt). |
| [`nang-cap-0.12-len-0.13.md`](vi/nang-cap-0.12-len-0.13.md) | Lịch sử: hướng dẫn nâng cấp từ 0.12 lên `v0.13.0` (phát hành 2026-12-19; breaking có kiểm soát, không `vis migrate`; `ref[T]`/`weak[T]` thật bỏ identity cũ, `defer`, `API-STD = 502/34` với `std/text`/`std/compress`/`std/coll`/`std/testing`/`std/shell`/`time` RFC 3339 + IANA/DST (`zone_offset`/`format_rfc3339_zone`)/`net` UDP-DNS/`crypto.blake3*`/`toml` offset date-time, adapter lười `stream[T]` (20 phương thức), derives `Default`/`Ord`/`Hash`, `vis run --profile <tệp>`, `vis lint`, `vis check --format`, JUnit/snapshot `.snap`, REPL, LSP auto-import, plugin ABI v3, cưỡng chế `cap[Env]`/`cap[Term]`; bản tiếng Việt). |
| [`nang-cap-0.10-len-0.11.md`](vi/nang-cap-0.10-len-0.11.md) | Hướng dẫn nâng cấp từ 0.10.x lên 0.11.0 (lịch sử: dọn tài liệu ưu tiên tiếng Việt, guide web render động từ `docs/`). |
| [`nang-cap-0.9-len-0.10.md`](archive/upgrades/nang-cap-0.9-len-0.10.md) | Hướng dẫn nâng cấp từ 0.9.x lên 0.10.0 (lịch sử). |
| [`nang-cap-0.8-len-0.9.md`](archive/upgrades/nang-cap-0.8-len-0.9.md) | Hướng dẫn nâng cấp từ 0.8.x lên 0.9.0 (lịch sử). |
| [`nang-cap-0.7-len-0.8.md`](archive/upgrades/nang-cap-0.7-len-0.8.md) | Hướng dẫn nâng cấp từ 0.7.x lên 0.8.0 (lịch sử). |
| [`VISUP.md`](VISUP.md) | Hướng dẫn `visup`: cài đặt, kênh/toolchain, xác thực, cập nhật. |
| [`ViScript-thiet-ke.md`](ViScript-thiet-ke.md) | Tài liệu thiết kế ngôn ngữ (tham chiếu lịch sử/định hướng). |
| [`chan-doan-da-ngu.md`](vi/chan-doan-da-ngu.md) | Chẩn đoán đa ngữ: phạm vi `explain`/diagnostic và quy ước bản địa hoá. |
| [`lsp-jsonrpc.md`](vi/lsp-jsonrpc.md) | Giao thức JSON-RPC/LSP của `vis lsp --stdio`: khung truyền tải, vòng đời phiên, method/params/result, chẩn đoán và giới hạn. |
| [`han-che-ngon-ngu.md`](vi/han-che-ngon-ngu.md) | Các hạn chế hiện hành và cách diễn đạt thay thế. |
| [`phuong-thuc-loi.md`](vi/phuong-thuc-loi.md) | Phương thức lõi của list/str/map/set/stream/chan/Span/Error. |
| [`adr/`](adr/) | Hồ sơ quyết định kiến trúc (ADR). |

## 4. Thư viện chuẩn và hướng dẫn theo tác vụ

| Tài liệu | Nội dung |
|---|---|
| [`thu-vien-chuan.md`](vi/thu-vien-chuan.md) | Tổng quan 35 module thư viện chuẩn: 665 hàm / 35 module tại `v0.90.0` (2026-12-26; không đổi API; lịch sử v0.89.0 665/35; lịch sử v0.88.0 665/35; lịch sử v0.87.0 665/35; lịch sử v0.86.0 665/35; lịch sử v0.85.0 665/35; lịch sử v0.84.0 665/35; lịch sử v0.83.0 665/35; lịch sử v0.82.0 665/35; lịch sử v0.81.0 665/35; lịch sử v0.80.0 665/35; lịch sử v0.79.0 665/35; lịch sử v0.78.0 665/35; lịch sử v0.77.0 665/35; lịch sử v0.76.0 665/35; lịch sử v0.75.0 665/35; lịch sử v0.74.0 665/35; lịch sử v0.73.0 665/35; lịch sử v0.72.0 665/35; lịch sử v0.71.0 665/35; lịch sử v0.70.0 665/35; lịch sử v0.69.0 665/35; lịch sử v0.68.0 665/35; lịch sử v0.67.0 665/35; lịch sử v0.66.0 665/35; lịch sử v0.65.0 665/35; lịch sử v0.64.0 665/35; lịch sử v0.63.0 665/35; lịch sử v0.62.0 665/35; lịch sử v0.61.0 665/35; lịch sử v0.60.0 665/35; lịch sử v0.59.0 665/35; lịch sử v0.58.0 665/35; lịch sử v0.57.0 665/35; lịch sử v0.56.0 665/35; lịch sử v0.55.0 665/35; lịch sử v0.54.0 665/35; lịch sử v0.53.0 665/35; lịch sử v0.52.0 665/35; lịch sử v0.51.0 665/35; lịch sử v0.50.0 665/35; lịch sử v0.49.0 665/35; lịch sử v0.48.0 665/35; lịch sử v0.47.0 665/35; lịch sử v0.46.0 665/35; lịch sử v0.45.0 665/35; lịch sử v0.44.0 665/35; lịch sử v0.43.0 665/35; lịch sử v0.42.0 663/35; lịch sử v0.41.0 661/35; lịch sử v0.40.0 657/35; lịch sử v0.39.0 654/35; lịch sử v0.38.0 648/35; lịch sử v0.37.0 643/35; lịch sử v0.36.0 642/35; lịch sử v0.35.0 641/35; lịch sử v0.34.0 640/35; lịch sử v0.33.0 639/35; lịch sử v0.32.0 637/35; lịch sử v0.31.0 635/35; lịch sử v0.30.0 632/35; lịch sử v0.29.0 630/35; lịch sử v0.28.0 627/35; lịch sử v0.27.0 624/35; lịch sử v0.26.0 621/35; lịch sử v0.25.0 618/35; lịch sử v0.24.0 615/35; lịch sử v0.23.0 612/35; lịch sử v0.22.0 610/35; lịch sử v0.21.0 608/35, v0.20.0 605/35, v0.19.0 603/35, v0.18.0 601/35; lịch sử v0.17.0 599/35, v0.16.0 597/35, v0.15.0 594/35, v0.14.0 565/34, v0.13.0 502/34, v0.12.0 461/29) theo nhóm tác vụ. |
| [`xu-ly-json.md`](vi/xu-ly-json.md) | JSON: decode/encode, dot-path, JSON Pointer, merge patch, NDJSON. |
| [`xu-ly-csv.md`](vi/xu-ly-csv.md) | CSV: parse/encode, header/record, chọn cột, tổng hợp, ghi theo schema. |
| [`xu-ly-thoi-gian.md`](vi/xu-ly-thoi-gian.md) | Thời gian: 7 kiểu hạng nhất `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`, IANA/DST gap-fold, RFC 3339/ISO-8601, epoch UTC, duration, monotonic. |
| [`xu-ly-chuoi.md`](vi/xu-ly-chuoi.md) | Chuỗi Unicode: scalar/byte, cắt, tìm/thay, parse, định dạng. |
| [`xu-ly-loi.md`](vi/xu-ly-loi.md) | Xử lý lỗi: `Option`/`Result`, `?`, `??`/`?.`, trap và `Err`. |
| [`xu-ly-tep.md`](vi/xu-ly-tep.md) | Tệp/đường dẫn: `path.*`, đọc/ghi, JSON/bytes, thao tác hệ tệp, `cap`. |
| [`xu-ly-http.md`](vi/xu-ly-http.md) | HTTP client/server: request/response, timeout, quyền truy cập. |
| [`xu-ly-sqlite.md`](vi/xu-ly-sqlite.md) | SQLite: truy vấn tham số hoá, transaction, RowSet/SqlValue. |
| [`xu-ly-regex.md`](vi/xu-ly-regex.md) | Regex: tìm/nhóm/thay thế/tách, cờ inline, giới hạn. |
| [`xu-ly-rand-va-bam.md`](vi/xu-ly-rand-va-bam.md) | Ngẫu nhiên và băm/mã hoá: PRNG/CSPRNG, SHA/HMAC, base64. |
| [`xu-ly-cli-va-moi-truong.md`](vi/xu-ly-cli-va-moi-truong.md) | CLI/môi trường: `argv`, `args`, `env`, `io`, `proc`. |
| [`xu-ly-so-va-tien.md`](vi/xu-ly-so-va-tien.md) | Số và biểu diễn tiền: `int/float/size/percent`, làm tròn, parse. |
| [`xu-ly-danh-sach.md`](vi/xu-ly-danh-sach.md) | `list`: biến đổi, lọc, sắp xếp, gom nhóm, COW. |
| [`xu-ly-map-va-set.md`](vi/xu-ly-map-va-set.md) | `map`/`set`: thao tác, thứ tự chèn, toán tử tập hợp. |
| [`xu-ly-kieu-va-match.md`](vi/xu-ly-kieu-va-match.md) | Kiểu dữ liệu, `match`, `Option`/`Result`, `derives`. |
| [`xu-ly-ham.md`](vi/xu-ly-ham.md) | Hàm/closure, tham số mặc định/named/variadic, HOF, pipe. |
| [`xu-ly-vong-lap.md`](vi/xu-ly-vong-lap.md) | Vòng lặp `for/while/loop`, `break/continue`, snapshot. |
| [`xu-ly-generic.md`](vi/xu-ly-generic.md) | Generic: hàm/kiểu generic, giới hạn và quy ước. |
| [`xu-ly-trait.md`](vi/xu-ly-trait.md) | Trait/impl/`dyn Trait`. |
| [`xu-ly-bat-dong-bo.md`](vi/xu-ly-bat-dong-bo.md) | Bất đồng bộ: `async/await`, `spawn`, channel, stream. |
| [`xu-ly-cau-hinh.md`](vi/xu-ly-cau-hinh.md) | Cấu hình: TOML/INI/dotenv, hợp nhất và ưu tiên nguồn. |
| [`xu-ly-url-va-tcp.md`](vi/xu-ly-url-va-tcp.md) | URL/query và TCP (loopback/client/server theo quyền). |
| [`xu-ly-unicode.md`](vi/xu-ly-unicode.md) | Unicode và tiếng Việt: byte/scalar/grapheme, chuẩn hoá. |
| [`xu-ly-bytes-va-ma-hoa.md`](vi/xu-ly-bytes-va-ma-hoa.md) | Bytes và mã hoá: hex/base64/bytes/endian. |
| [`xu-ly-bao-mat.md`](vi/xu-ly-bao-mat.md) | Bảo mật ứng dụng: `cap`, đường dẫn, SQL, secret, TLS. |
| [`xu-ly-du-lieu-lon.md`](vi/xu-ly-du-lieu-lon.md) | Xử lý dữ liệu lớn: dòng/chunk/stream/transaction. |
| [`xu-ly-du-an.md`](vi/xu-ly-du-an.md) | Tổ chức dự án: module, test, `vis.toml`, gói. |
| [`xu-ly-du-an-mau.md`](vi/xu-ly-du-an-mau.md) | Dự án mẫu end-to-end (CSV→JSON CLI). |
| [`xu-ly-kiem-thu.md`](vi/xu-ly-kiem-thu.md) | Kiểm thử: `test fn`, fixture, CI. |
| [`xu-ly-hieu-nang.md`](vi/xu-ly-hieu-nang.md) | Hiệu năng: bẫy chi phí, đo lường, tối ưu thận trọng. |
| [`xu-ly-cong-thuc.md`](vi/xu-ly-cong-thuc.md) | Cookbook công thức ngắn theo tác vụ. |

## 5. Hướng dẫn đầu-cuối (end-to-end)

| Tài liệu | Nội dung |
|---|---|
| [`huong-dan-cli-todo.md`](vi/huong-dan-cli-todo.md) | CLI quản lý việc (JSON, `proc.exit`, kiểm thử shell). |
| [`huong-dan-etl.md`](vi/huong-dan-etl.md) | ETL CSV → JSON. |
| [`huong-dan-csv-sqlite.md`](vi/huong-dan-csv-sqlite.md) | Nhập CSV vào SQLite (upsert, transaction). |
| [`huong-dan-sqlite-migration.md`](vi/huong-dan-sqlite-migration.md) | Migration SQLite theo phiên bản. |
| [`huong-dan-api-sqlite.md`](vi/huong-dan-api-sqlite.md) | API JSON + SQLite CRUD. |
| [`huong-dan-api-validate.md`](vi/huong-dan-api-validate.md) | Validate JSON đầu vào cho API. |
| [`huong-dan-http-router.md`](vi/huong-dan-http-router.md) | HTTP router nhiều tuyến/middleware. |
| [`huong-dan-http-cache.md`](vi/huong-dan-http-cache.md) | HTTP cache (`ETag`, `304`). |
| [`huong-dan-webhook.md`](vi/huong-dan-webhook.md) | Webhook JSON đầu-cuối. |
| [`huong-dan-webhook-hmac.md`](vi/huong-dan-webhook-hmac.md) | Xác thực webhook bằng HMAC-SHA256. |
| [`huong-dan-webhook-idempotency.md`](vi/huong-dan-webhook-idempotency.md) | Webhook idempotent với SQLite. |
| [`huong-dan-log-cau-truc.md`](vi/huong-dan-log-cau-truc.md) | Log có cấu trúc (JSON/text, trường ngữ cảnh). |
| [`huong-dan-chay-dinh-ky.md`](vi/huong-dan-chay-dinh-ky.md) | Chạy việc định kỳ an toàn. |
| [`huong-dan-phan-trang-api.md`](vi/huong-dan-phan-trang-api.md) | Gọi API phân trang (cursor/next). |

## 6. Chuyển ngữ từ ngôn ngữ khác

| Tài liệu | Nội dung |
|---|---|
| [`xu-ly-tu-python.md`](vi/xu-ly-tu-python.md) | Python → ViScript. |
| [`xu-ly-tu-javascript.md`](vi/xu-ly-tu-javascript.md) | JavaScript/TypeScript → ViScript. |
| [`xu-ly-tu-rust.md`](vi/xu-ly-tu-rust.md) | Rust → ViScript. |
| [`xu-ly-tu-java.md`](vi/xu-ly-tu-java.md) | Java → ViScript. |
| [`xu-ly-tu-go.md`](vi/xu-ly-tu-go.md) | Go → ViScript. |
| [`xu-ly-tu-c.md`](vi/xu-ly-tu-c.md) | C/C++ → ViScript. |
| [`xu-ly-tu-kotlin.md`](vi/xu-ly-tu-kotlin.md) | Kotlin → ViScript. |
| [`xu-ly-tu-csharp.md`](vi/xu-ly-tu-csharp.md) | C# → ViScript. |
| [`xu-ly-tu-swift.md`](vi/xu-ly-tu-swift.md) | Swift → ViScript. |

## 7. Gỡ lỗi, benchmark và vận hành

| Tài liệu | Nội dung |
|---|---|
| [`xu-ly-loi-thuong-gap.md`](vi/xu-ly-loi-thuong-gap.md) | Tra cứu lỗi theo mã `VSxxxx` và cách xử lý. |
| [`go-loi-viscript.md`](vi/go-loi-viscript.md) | Quy trình gỡ lỗi có hệ thống. |
| [`BENCHMARKS.md`](BENCHMARKS.md) | Kết quả benchmark (cần đọc kèm điều kiện đo). |
| [`phat-hanh-v0.5.0.md`](archive/phat-hanh-v0.5.0.md) | Runbook phát hành lịch sử v0.5.0 (tham chiếu quy trình). |
| [`hoc-tap/README.md`](vi/hoc-tap/README.md) | Tài liệu học theo ví dụ (bổ trợ, không thay SPEC). |
| [`launch/BAI-DANG-FACEBOOK.md`](archive/launch/BAI-DANG-FACEBOOK.md) | Bản nháp truyền thông (không phải tài liệu kỹ thuật chuẩn tắc). |

## 8. Quy ước và tài liệu điều khiển

- Mọi khối mã `vis` trong tài liệu thiết kế phải chạy được (kiểm bằng `./vis-dev doc-examples`), trừ các khối liệt kê trong [`doc-examples-allow.txt`](doc-examples-allow.txt).
- Tài liệu điều khiển dự án (QUEUE, DECISIONS, báo cáo) nằm trong [`../agent/`](../agent/).
- Website dùng chung nguồn Markdown `docs/` cho các trang guide (`/guide/<slug>`) và toàn bộ tài liệu (`/docs[/<rel>]`, 5 ngữ + fallback `vi`); HTML chỉ còn cho layout/ứng dụng (`playground`, `mini-game`, `reference`, `search`, trang chủ).
- Trang tìm kiếm tài liệu `/search` (5 ngữ `/en/search`, `/ja/search`, `/zh/search`, `/ko/search`) dùng chỉ mục tĩnh `web/dist/search-index.json` do `bin/vis-web-build` sinh từ toàn bộ `docs/**/*.md`; tìm client-side theo tiêu đề/nội dung, lọc theo ngôn ngữ trang + fallback `vi`, đánh dấu tài liệu `archive/`, không tạo HTML nội dung docs tĩnh.
- Khi có mâu thuẫn, ưu tiên theo thứ tự: mã + test → `SPEC-lex.md`/`SPEC.md` → `agent/DECISIONS.md` (và tài liệu tương thích) → tài liệu hướng dẫn.
