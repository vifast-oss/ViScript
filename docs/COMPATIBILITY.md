<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hợp đồng ổn định & tương thích — ViScript `v0.91.0` (2026-12-30; SemVer `0.x`)


> **Trạng thái**: bản **chuẩn bị phát hành** `v0.91.0` (2026-12-30, `VD-1207`..`VD-1210`, `ADR-122`..`ADR-125`); bản phát hành công khai trước là `v0.90.0` (2026-12-26, `VD-1204`/`ADR-121`), trước đó `v0.89.0` (2026-12-26, `VD-1202`/`VD-1203`), `v0.88.0` (2026-12-26, `VD-1200`/`VD-1201`).
>
> **Dòng phát hành**: dòng `0.x` tiếp tục; `v0.42.0` (2026-12-26, `VD-1108`) là bản **`bytes.chunks`/`bytes.windows`** additive (không phá vỡ tương thích), bổ sung 2 hàm chia khối/cửa sổ trượt vào `bytes`: `chunks(data, size)` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; khối liên tiếp dài `size`, khối cuối có thể ngắn hơn; đúng `slice::chunks`), `windows(data, size)` (`size <= 0` trap `VS0501`; `size > len` ⇒ `[]`; cửa sổ trượt chồng nhau trái→phải; đúng `slice::windows`); vượt `MAX_LIST_ELEMS` trap; byte, nhị phân thật, không kênh lỗi, không trần mới ngoài `MAX_LIST_ELEMS`; **chỉ tag `v0.42.0`**, **không tag `1.0.0`** cho tới chu kỳ dùng thử + ổn định dài. Lịch sử: `v0.41.0` (`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`), `v0.40.0` (`is_empty`/`repeat`/`reverse`), `v0.39.0` (`bytes.is_ascii_*` lớp phân loại), `v0.38.0` (`bytes.is_ascii*`), `v0.37.0` (`bytes.split_terminator`), `v0.36.0` (`bytes.split_inclusive`), `v0.35.0` (`bytes.rsplitn`), `v0.34.0` (`bytes.count_ignore_ascii_case`), `v0.33.0` (`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`), `v0.32.0` (`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`), `v0.31.0` (`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`), `v0.30.0` (`bytes.splitn`/`replace_n`), `v0.29.0` (`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`), `v0.28.0` (`bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`), `v0.27.0` (`bytes.last_index_of`/`contains`/`count`), `v0.26.0` (`bytes.trim`/`trim_start`/`trim_end`), `v0.25.0` (`bytes.rsplit`/`replace_first`/`replace_last`), `v0.24.0` (`bytes.join`/`split_once`/`rsplit_once`), `v0.23.0` (`bytes.split`/`replace`), `v0.22.0` (Base64 URL-safe cho `str`), `v0.21.0` (mức nén `std/compress`), `v0.20.0` (DEFLATE thô RFC 1951), `v0.19.0` (base64 URL-safe bytes & tối ưu mã hoá), `v0.18.0` (HTTP response bytes & base64 decode), `v0.17.0` (HTTP request bytes), `v0.16.0` (HTTP nhị phân/multipart), `v0.15.0` (hardening & production readiness), `v0.14.0` (bộ kiểu thời gian hạng nhất).
> **Nguyên tắc nguồn sự thật**: code + test là nguồn số 1; `SPEC-lex`/`SPEC` là nguồn số 2; `agent/DECISIONS.md` là nguồn số 3. Tệp này ghi rõ hợp đồng công khai của `v0.42.0`; `0.x` có thể tiến hoá giữa các mốc nhỏ nhưng mọi thay đổi phá vỡ phải được ghi rõ trong `CHANGELOG.md`.
>
> **Nâng cấp `0.90` → `0.91` (chuẩn bị phát hành 2026-12-30)**: xem [`vi/nang-cap-0.90-tinh-nang-0.91.md`](vi/nang-cap-0.90-tinh-nang-0.91.md) (tiếng Việt) cho `std/decimal` 16 hàm, HTTP multipart nhị phân, GET bytes theo redirect, nhãn vòng lặp `break`/`continue`; `API-STD = 665/35` → `685/36` (20 hàm mới, additive); không breaking.
>
> **Nâng cấp `0.89` → `0.90` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.89-baffix-0.90.md`](vi/nang-cap-0.89-baffix-0.90.md) (tiếng Việt) cho mở rộng đường nhanh `bytes` (`eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*`); `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.88` → `0.89` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.88-replace-0.89.md`](vi/nang-cap-0.88-replace-0.89.md) (tiếng Việt) cho đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.87` → `0.88` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.87-coll-0.88.md`](vi/nang-cap-0.87-coll-0.88.md) (tiếng Việt) cho đường nhanh không đối số `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.86` → `0.87` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.86-misc-0.87.md`](vi/nang-cap-0.86-misc-0.87.md) (tiếng Việt) cho gom đường nhanh `str` vào `goi_ham_str.rs` + `split`/`trim*_matches`/`lines`/`split_whitespace`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.85` → `0.86` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.85-split-0.86.md`](vi/nang-cap-0.85-split-0.86.md) (tiếng Việt) cho mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.84` → `0.85` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.84-str-0.85.md`](vi/nang-cap-0.84-str-0.85.md) (tiếng Việt) cho mở rộng đường nhanh `str` một đối số (`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`); `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.83` → `0.84` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.83-lookup-0.84.md`](vi/nang-cap-0.83-lookup-0.84.md) (tiếng Việt) cho đường nhanh tra cứu một đối số `list`/`map`/`bytes` (`list.contains`/`index_of`/`last_index_of`, `map.contains_key`, `bytes.get`); `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.82` → `0.83` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.82-bidx-0.83.md`](vi/nang-cap-0.82-bidx-0.83.md) (tiếng Việt) cho mở rộng đường nhanh `bytes` (`index_of`/`count`/`find_ignore_ascii_case`/`count_ignore_ascii_case`); `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.81` → `0.82` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.81-bytes-0.82.md`](vi/nang-cap-0.81-bytes-0.82.md) (tiếng Việt) cho đường nhanh vị từ `bytes` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.80` → `0.81` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.80-parse-0.81.md`](vi/nang-cap-0.80-parse-0.81.md) (tiếng Việt) cho đường nhanh `str.parse_int`/`parse_float`/`parse_bool`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.79` → `0.80` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.79-meta-0.80.md`](vi/nang-cap-0.79-meta-0.80.md) (tiếng Việt) cho đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.78` → `0.79` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.78-upper-0.79.md`](vi/nang-cap-0.78-upper-0.79.md) (tiếng Việt) cho đường nhanh `str.upper`/`str.lower` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.77` → `0.78` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.77-trim-0.78.md`](vi/nang-cap-0.77-trim-0.78.md) (tiếng Việt) cho đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.76` → `0.77` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.76-pred-0.77.md`](vi/nang-cap-0.76-pred-0.77.md) (tiếng Việt) cho đường nhanh họ vị từ `str` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.75` → `0.76` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.75-isascii-0.76.md`](vi/nang-cap-0.75-isascii-0.76.md) (tiếng Việt) cho đường nhanh `str.is_ascii()` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.74` → `0.75` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.74-prefix-0.75.md`](vi/nang-cap-0.74-prefix-0.75.md) (tiếng Việt) cho đường nhanh `str.starts_with`/`ends_with` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.73` → `0.74` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.73-contains-0.74.md`](vi/nang-cap-0.73-contains-0.74.md) (tiếng Việt) cho đường nhanh `str.contains(sub)` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.72` → `0.73` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.72-std-lookup-0.73.md`](vi/nang-cap-0.72-std-lookup-0.73.md) (tiếng Việt) cho tra `sig_of(std/*)` O(1); `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.71` → `0.72` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.71-set-add-0.72.md`](vi/nang-cap-0.71-set-add-0.72.md) (tiếng Việt) cho đường nhanh `set.add(v)`/`set.remove(v)` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.70` → `0.71` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.70-push-0.71.md`](vi/nang-cap-0.70-push-0.71.md) (tiếng Việt) cho đường nhanh `list.push(v)` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.69` → `0.70` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.69-pool-0.70.md`](vi/nang-cap-0.69-pool-0.70.md) (tiếng Việt) cho pool `Vec` tạm `call_hfn_than`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.68` → `0.69` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.68-set-0.69.md`](vi/nang-cap-0.68-set-0.69.md) (tiếng Việt) cho đường nhanh `set.union/intersect/diff` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.67` → `0.68` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.67-len-0.68.md`](vi/nang-cap-0.67-len-0.68.md) (tiếng Việt) cho đường nhanh `set.has(k)` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.66` → `0.67` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.66-len-0.67.md`](vi/nang-cap-0.66-len-0.67.md) (tiếng Việt) cho đường nhanh `.is_empty()` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.65` → `0.66` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.65-len-0.66.md`](vi/nang-cap-0.65-len-0.66.md) (tiếng Việt) cho `.len()` chuỗi ASCII nhanh; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.64` → `0.65` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.64-len-0.65.md`](vi/nang-cap-0.64-len-0.65.md) (tiếng Việt) cho đường nhanh `map.get`/`has` một đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.63` → `0.64` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.63-len-0.64.md`](vi/nang-cap-0.63-len-0.64.md) (tiếng Việt) cho đường nhanh `.len()` không đối số; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.62` → `0.63` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.62-len-0.63.md`](vi/nang-cap-0.62-len-0.63.md) (tiếng Việt) cho đường nhanh gán ghép `x += rhs` biến đơn; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.61` → `0.62` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.61-len-0.62.md`](vi/nang-cap-0.61-len-0.62.md) (tiếng Việt) cho đường nhanh literal nguyên thập phân + bỏ cấp phát float không `_`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.60` → `0.61` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.60-len-0.61.md`](vi/nang-cap-0.60-len-0.61.md) (tiếng Việt) cho ghi trực tiếp ô env `xs[i]=v` (`list`/`map`); `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.59` → `0.60` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.59-len-0.60.md`](vi/nang-cap-0.59-len-0.60.md) (tiếng Việt) cho ước lượng sức chứa O(1) `HExpr::Interp`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.58` → `0.59` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.58-len-0.59.md`](vi/nang-cap-0.58-len-0.59.md) (tiếng Việt) cho fast path so sánh `int op int` + `%` không âm; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.57` → `0.58` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.57-len-0.58.md`](vi/nang-cap-0.57-len-0.58.md) (tiếng Việt) cho cấp phát sẵn bộ đệm `HExpr::Interp`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.56` → `0.57` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.56-len-0.57.md`](vi/nang-cap-0.56-len-0.57.md) (tiếng Việt) cho guard `worker_tick` inline + `worker_tick_cham`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.55` → `0.56` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.55-len-0.56.md`](vi/nang-cap-0.55-len-0.56.md) (tiếng Việt) cho tách `charge` fast path inline + `charge_cham`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.54` → `0.55` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.54-len-0.55.md`](vi/nang-cap-0.54-len-0.55.md) (tiếng Việt) cho bỏ `charge` khi ngân sách tắt; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.53` → `0.54` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.53-len-0.54.md`](vi/nang-cap-0.53-len-0.54.md) (tiếng Việt) cho đường nhanh `x = x + rhs`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.52` → `0.53` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.52-len-0.53.md`](vi/nang-cap-0.52-len-0.53.md) (tiếng Việt) cho assign-var fast path + inline value-ops; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.51` → `0.52` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.51-len-0.52.md`](vi/nang-cap-0.51-len-0.52.md) (tiếng Việt) cho kiến trúc & hiệu năng đường nhanh `int op int` trong `HExpr::Bin`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.50` → `0.51` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.50-len-0.51.md`](vi/nang-cap-0.50-len-0.51.md) (tiếng Việt) cho kiến trúc & hiệu năng đường nhanh `assign_depth`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.49` → `0.50` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.49-len-0.50.md`](vi/nang-cap-0.49-len-0.50.md) (tiếng Việt) cho kiến trúc & hiệu năng băm FNV bảng ký hiệu nội bộ interpreter; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.48` → `0.49` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.48-len-0.49.md`](vi/nang-cap-0.48-len-0.49.md) (tiếng Việt) cho kiến trúc & hiệu năng đường nóng interpreter; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.47` → `0.48` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.47-len-0.48.md`](vi/nang-cap-0.47-len-0.48.md) (tiếng Việt) cho kiến trúc & hiệu năng fast-path ngân sách tắt; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.46` → `0.47` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.46-len-0.47.md`](vi/nang-cap-0.46-len-0.47.md) (tiếng Việt) cho kiến trúc & hiệu năng băm FNV cho `EnvMap` interpreter; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.45` → `0.46` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.45-len-0.46.md`](vi/nang-cap-0.45-len-0.46.md) (tiếng Việt) cho kiến trúc & hiệu năng định dạng `Show`/JSON không cấp phát tạm; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.44` → `0.45` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.44-len-0.45.md`](vi/nang-cap-0.44-len-0.45.md) (tiếng Việt) cho kiến trúc & hiệu năng nội suy `show_into`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.43` → `0.44` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.43-len-0.44.md`](vi/nang-cap-0.43-len-0.44.md) (tiếng Việt) cho kiến trúc & hiệu năng refactor `stream_pull`; `API-STD = 665/35` không đổi; không breaking.
>
> **Nâng cấp `0.42` → `0.43` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.42-len-0.43.md`](vi/nang-cap-0.42-len-0.43.md) (tiếng Việt) cho `bytes.chunks_exact`/`bytes.rchunks`; `API-STD = 665/35`; additive, không breaking.
>
> **Nâng cấp `0.41` → `0.42` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.41-len-0.42.md`](vi/nang-cap-0.41-len-0.42.md) (tiếng Việt) cho `bytes.chunks`/`bytes.windows`; `API-STD = 663/35`; additive, không breaking.
>
> **Nâng cấp `0.40` → `0.41` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.40-len-0.41.md`](vi/nang-cap-0.40-len-0.41.md) (tiếng Việt) cho 4 hàm tiền tố/hậu tố `bytes`; `API-STD = 661/35`; additive, không breaking.
>
> **Nâng cấp `0.39` → `0.40` (bản trước, phát hành 2026-12-26)**: xem [`vi/nang-cap-0.39-len-0.40.md`](vi/nang-cap-0.39-len-0.40.md) (tiếng Việt) cho `bytes.is_empty`/`repeat`/`reverse`; `API-STD = 657/35`; additive, không breaking.
>
> **Nâng cấp `0.38` → `0.39` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.38-len-0.39.md`](vi/nang-cap-0.38-len-0.39.md) (tiếng Việt) cho `bytes.is_ascii_*` lớp phân loại 6 vị từ (khớp Rust `u8::is_ascii_*`); `API-STD = 654/35`; additive, không breaking.
>
> **Nâng cấp `0.37` → `0.38` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.37-len-0.38.md`](vi/nang-cap-0.37-len-0.38.md) (tiếng Việt) cho `bytes.is_ascii*` 5 vị từ (khớp `str.is_ascii*`/Rust `u8::is_ascii*`); `API-STD = 648/35`; additive, không breaking.
>
> **Nâng cấp `0.36` → `0.37` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.36-len-0.37.md`](vi/nang-cap-0.36-len-0.37.md) (tiếng Việt) cho `bytes.split_terminator` (tách trái→phải bỏ dấu phân cách cuối, theo bảng Rust `str::split_terminator`); `API-STD = 643/35`; additive, không breaking.
>
> **Nâng cấp `0.35` → `0.36` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.35-len-0.36.md`](vi/nang-cap-0.35-len-0.36.md) (tiếng Việt) cho `bytes.split_inclusive` (tách trái→phải giữ dấu phân cách, theo bảng Rust `str::split_inclusive`); `API-STD = 642/35`; additive, không breaking.
>
> **Nâng cấp `0.34` → `0.35` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.34-len-0.35.md`](vi/nang-cap-0.34-len-0.35.md) (tiếng Việt) cho `bytes.rsplitn` (tách phải→trái tối đa `n` phần theo bảng Rust `str::rsplitn`, không cấp phát thừa); `API-STD = 641/35`; additive, không breaking.
>
> **Nâng cấp `0.33` → `0.34` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.33-len-0.34.md`](vi/nang-cap-0.33-len-0.34.md) (tiếng Việt) cho `bytes.count_ignore_ascii_case` (đếm không chồng trái→phải không phân biệt hoa-thường ASCII, không cấp phát); `API-STD = 640/35`; additive, không breaking.
>
> **Nâng cấp `0.32` → `0.33` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.32-len-0.33.md`](vi/nang-cap-0.32-len-0.33.md) (tiếng Việt) cho `bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case` (tìm vị trí/kiểm dãy con không phân biệt hoa-thường ASCII, không cấp phát); `API-STD = 639/35`; additive, không breaking.
>
> **Nâng cấp `0.31` → `0.32` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.31-len-0.32.md`](vi/nang-cap-0.31-len-0.32.md) (tiếng Việt) cho `bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (so khớp đầu/cuối không phân biệt hoa-thường ASCII, không cấp phát); `API-STD = 637/35`; additive, không breaking.
>
> **Nâng cấp `0.30` → `0.31` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.30-len-0.31.md`](vi/nang-cap-0.30-len-0.31.md) (tiếng Việt) cho `bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` (chỉ chữ cái ASCII `A-Z`/`a-z`, byte khác giữ nguyên); `API-STD = 635/35`; additive, không breaking.
>
> **Nâng cấp `0.29` → `0.30` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.29-len-0.30.md`](vi/nang-cap-0.29-len-0.30.md) (tiếng Việt) cho `bytes.splitn`/`bytes.replace_n` (tách tối đa `n` phần, thay tối đa `n` lần khớp không chồng; `sep`/`old` rỗng theo bảng Rust trên byte; `n < 0` trap `VS0501`); `API-STD = 632/35`; additive, không breaking.
>
> **Nâng cấp `0.28` → `0.29` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.28-len-0.29.md`](vi/nang-cap-0.28-len-0.29.md) (tiếng Việt) cho `bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end` (khoảng trắng ASCII đúng tập Rust `u8::is_ascii_whitespace`); `API-STD = 630/35`; additive, không breaking.
>
> **Nâng cấp `0.27` → `0.28` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.27-len-0.28.md`](vi/nang-cap-0.27-len-0.28.md) (tiếng Việt) cho `bytes.trim_matches`/`trim_start_matches`/`trim_end_matches` (cắt lặp mẫu dãy byte ở đầu/cuối); `API-STD = 627/35`; additive, không breaking.
>
> **Nâng cấp `0.26` → `0.27` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.26-len-0.27.md`](vi/nang-cap-0.26-len-0.27.md) (tiếng Việt) cho `bytes.last_index_of`/`contains`/`count` (tìm cuối, dãy con, đếm không chồng); `API-STD = 624/35`; additive, không breaking.
>
> **Nâng cấp `0.25` → `0.26` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.25-len-0.26.md`](vi/nang-cap-0.25-len-0.26.md) (tiếng Việt) cho `bytes.trim`/`trim_start`/`trim_end` (bỏ tập byte ở đầu/cuối, bảng tra 256 byte); `API-STD = 621/35`; additive, không breaking.
>
> **Nâng cấp `0.24` → `0.25` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.24-len-0.25.md`](vi/nang-cap-0.24-len-0.25.md) (tiếng Việt) cho `bytes.rsplit`/`replace_first`/`replace_last` (tách phải→trái thứ tự ngược, thay lần khớp đầu/cuối); `API-STD = 618/35`; additive, không breaking.
>
> **Nâng cấp `0.23` → `0.24` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.23-len-0.24.md`](vi/nang-cap-0.23-len-0.24.md) (tiếng Việt) cho `bytes.join`/`split_once`/`rsplit_once` (nối list[bytes], tách một lần đầu/cuối theo nghĩa Rust); `API-STD = 615/35`; additive, không breaking.
>
> **Nâng cấp `0.22` → `0.23` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.22-len-0.23.md`](vi/nang-cap-0.22-len-0.23.md) (tiếng Việt) cho `bytes.split`/`bytes.replace` (tách/thay nhị phân trên `bytes`, giữ phần rỗng, `sep`/`old` rỗng theo quy ước `str`); `API-STD = 612/35`; additive, không breaking.
>
> **Nâng cấp `0.21` → `0.22` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.21-len-0.22.md`](vi/nang-cap-0.21-len-0.22.md) (tiếng Việt) cho `base64.encode_url_str`/`decode_url_str` (URL-safe không padding cho `str`, UTF-8 nghiêm ngặt); `API-STD = 610/35`; additive, không breaking.
>
> **Nâng cấp `0.20` → `0.21` (bản trước, phát hành 2026-12-25)**:
>
> **Nâng cấp `0.19` → `0.20` (bản trước, phát hành 2026-12-25)**:
>
> **Nâng cấp `0.18` → `0.19` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.18-len-0.19.md`](vi/nang-cap-0.18-len-0.19.md) (tiếng Việt) cho `base64.encode_url_bytes`/`decode_url_bytes`, tối ưu mã hoá `base64`/`hex` (~−35%/−39%, ~−20%/−9%); `API-STD = 603/35`; additive, không breaking.
>
> **Nâng cấp `0.17` → `0.18` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.17-len-0.18.md`](vi/nang-cap-0.17-len-0.18.md) (tiếng Việt) cho `http.get_resp_bytes`/`http.get_resp_bytes_timeout` (GET nhị phân, map `{status, headers, body: bytes}` mọi mã, không redirect, H1/H2 sync + async reactor, cap fail-closed) và tối ưu giải mã `base64` bằng bảng tra 256 byte (~−76% A/B); `API-STD = 601/35`; additive, không breaking.
>
> **Nâng cấp `0.16` → `0.17` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.16-len-0.17.md`](vi/nang-cap-0.16-len-0.17.md) (tiếng Việt) cho `http.request_bytes`/`http.request_bytes_timeout` (binary request body, map `{status, headers, body: bytes}` mọi mã, không redirect, H1/H2 sync + async reactor, cap fail-closed), `API-STD = 599/35`; additive, không breaking.
>
> **Nâng cấp `0.15` → `0.16` (bản trước, phát hành 2026-12-25)**: xem [`vi/nang-cap-0.15-len-0.16.md`](vi/nang-cap-0.15-len-0.16.md) (tiếng Việt) cho `http.get_bytes*` sync+async reactor, `http.parse_multipart` (`filename*`/obs-fold/CTL), tối ưu `json.get_path*`/`toml.decode`/`toml.encode`/`stream.fold`, sửa INI, `vis lint --fix` L003, khoá hằng đóng băng, fuzz/soak. Bản này additive, không breaking.
>
> **Nâng cấp `0.14` → `0.15` (bản trước, 2026-12-21)**: xem [`vi/nang-cap-0.14-len-0.15.md`](vi/nang-cap-0.14-len-0.15.md) (tiếng Việt) cho `select:` kênh/task/timer/else/guard, `Error.kind`/`code`/context, `std/sync` 26 hàm closure-scoped, `defer` trap, Drop lặp/CycleTracker `ref`, stream `zip`/`try_*`/`flat_map`, `VIS_SSRF_GUARD`, HTTP SSE/drain/poll thích nghi/tín hiệu + huỷ, plugin runtime fuel/memory + stress, tooling/REPL/wasm.
## 1. Bất biến phát hành `v0.42.0`

| Hạng mục | Giá trị |
|---|---|
| API thư viện chuẩn (`agent/API-STD.txt`) | `main` hiện hành 685/36 (`ST-1706` thêm `std/decimal` 16 hàm; `ST-1707` thêm `http.parse_multipart_bytes`/`http.multipart_encode`; `ST-1708` thêm `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout`); `v0.91.0`: `API-STD = 685` hàm, **36 module** (`685 = 286 Result + 70 Option + 329 không kênh`); lịch sử `v0.90.0`: `API-STD = 665` hàm, **35 module** (`665 = 273 Result + 70 Option + 322 không kênh`): `API-STD = 663` hàm, **35 module** (`663 = 273 Result + 70 Option + 320 không kênh`; `ST-1559` thêm `bytes.chunks`/`bytes.windows`); lịch sử `v0.42.0`: `API-STD = 663` hàm, **35 module** (`663 = 273 Result + 70 Option + 320 không kênh`; `ST-1559` thêm `bytes.chunks`/`bytes.windows`); lịch sử `v0.41.0`: `API-STD = 661` hàm, **35 module** (`661 = 273 Result + 70 Option + 318 không kênh`; `ST-1556` thêm `bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`); lịch sử `v0.40.0`: `API-STD = 657` hàm, **35 module** (`657 = 273 Result + 68 Option + 316 không kênh`; `ST-1553` thêm `bytes.is_empty`/`repeat`/`reverse`); lịch sử `v0.39.0`: `API-STD = 654` hàm, **35 module** (`654 = 273 Result + 68 Option + 313 không kênh`; `ST-1550` thêm 6 vị từ `bytes.is_ascii_*` lớp phân loại); lịch sử `v0.38.0`: `API-STD = 648` hàm, **35 module** (`648 = 273 Result + 68 Option + 307 không kênh`; `ST-1547` thêm `bytes.is_ascii*` 5 vị từ); lịch sử `v0.37.0`: `API-STD = 643` hàm, **35 module** (`643 = 273 Result + 68 Option + 302 không kênh`; `ST-1544` thêm `bytes.split_terminator`); lịch sử `v0.36.0`: `API-STD = 642` hàm, **35 module** (`642 = 273 Result + 68 Option + 301 không kênh`; `ST-1541` thêm `bytes.split_inclusive`); lịch sử `v0.35.0`: `API-STD = 641` hàm, **35 module** (`641 = 273 Result + 68 Option + 300 không kênh`; `ST-1538` thêm `bytes.rsplitn`); lịch sử `v0.34.0`: `API-STD = 640` hàm, **35 module** (`640 = 273 Result + 68 Option + 299 không kênh`; `ST-1535` thêm `bytes.count_ignore_ascii_case`); lịch sử `v0.33.0`: `API-STD = 639` hàm, **35 module** (`639 = 273 Result + 68 Option + 298 không kênh`; `ST-1532` thêm `bytes.find_ignore_ascii_case`/`bytes.contains_ignore_ascii_case`); lịch sử `v0.32.0`: `API-STD = 637` hàm, **35 module** (`637 = 273 Result + 67 Option + 297 không kênh`; `ST-1529` thêm `bytes.starts_with_ignore_ascii_case`/`bytes.ends_with_ignore_ascii_case`); lịch sử `v0.31.0`: `API-STD = 635` hàm, **35 module** (`635 = 273 Result + 67 Option + 295 không kênh`; `ST-1526` thêm `bytes.eq_ignore_ascii_case`/`bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase`); lịch sử `v0.30.0`: `API-STD = 632` hàm, **35 module** (`632 = 273 Result + 67 Option + 292 không kênh`; `ST-1523` thêm `bytes.splitn`/`bytes.replace_n`); lịch sử `v0.29.0`: `API-STD = 630` hàm, **35 module** (`630 = 273 Result + 67 Option + 290 không kênh`; `ST-1520` thêm `bytes.trim_ascii`/`bytes.trim_ascii_start`/`bytes.trim_ascii_end`); lịch sử `v0.28.0`: `API-STD = 627` hàm, **35 module** (`627 = 273 Result + 67 Option + 287 không kênh`; `ST-1517` thêm `bytes.trim_matches`/`bytes.trim_start_matches`/`bytes.trim_end_matches`); lịch sử `v0.27.0`: `API-STD = 624` hàm, **35 module** (`624 = 273 Result + 67 Option + 284 không kênh`; `ST-1514` thêm `bytes.last_index_of`/`bytes.contains`/`bytes.count`); lịch sử `v0.26.0`: `API-STD = 621` hàm, **35 module** (`621 = 273 Result + 66 Option + 282 không kênh`; `ST-1511` thêm `bytes.trim`/`bytes.trim_start`/`bytes.trim_end`); lịch sử `v0.25.0`: `API-STD = 618` hàm, **35 module** (`618 = 273 Result + 66 Option + 279 không kênh`; `ST-1508` thêm `bytes.rsplit`/`bytes.replace_first`/`bytes.replace_last`); lịch sử `v0.24.0`: `API-STD = 615` hàm, **35 module** (`615 = 273 Result + 66 Option + 276 không kênh`; `ST-1505` thêm `bytes.join`/`bytes.split_once`/`bytes.rsplit_once`); lịch sử `v0.23.0`: `API-STD = 612` hàm, **35 module** (`612 = 273 Result + 64 Option + 275 không kênh`; `ST-1502` thêm `bytes.split`/`bytes.replace`); lịch sử `v0.22.0`: `API-STD = 610/35` (`610 = 273 Result + 64 Option + 273 không kênh`; `ST-1499` thêm `base64.encode_url_str`/`base64.decode_url_str`); lịch sử `v0.21.0`: `API-STD = 608/35` (`608 = 272 Result + 64 Option + 272 không kênh`; `ST-1496` thêm `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`); lịch sử `v0.20.0`: `API-STD = 605/35` (`605 = 269 Result + 64 Option + 272 không kênh`; `ST-1493` thêm `compress.deflate_encode`/`compress.deflate_decode`); lịch sử `v0.19.0`: `API-STD = 603` hàm, **35 module** (`603 = 267 Result + 64 Option + 272 không kênh`; `ST-1489` thêm `base64.encode_url_bytes`/`base64.decode_url_bytes`); lịch sử `v0.18.0`: `API-STD = 601/35` (`601 = 266 Result + 64 Option + 271 không kênh`; `ST-1485` thêm `http.get_resp_bytes`/`http.get_resp_bytes_timeout`; `ST-1482` thêm `http.request_bytes`/`http.request_bytes_timeout`); lịch sử `v0.17.0`: `API-STD = 599/35` (`599 = 264 Result + 64 Option + 271 không kênh`); lịch sử `v0.16.0`: 597/35, lịch sử `v0.15.0`: 594/35, `v0.14.0`: 565/34, `v0.13.0`: 502/34, `v0.12.0`: 461/29, `v0.11.0`/`v0.9.0`/`v0.8.0`: 461/29, `v0.7.0` đóng băng 457. dependency bắc cầu `signal-hook-registry` qua `tokio/signal` theo `ADR-043`/`VD-1032`. Gồm 27 module của `v0.6.0` (`std/fs`, `std/path`, `std/str`, `std/list`, `std/map`, `std/json`, `std/time`, `std/crypto`, `std/net`, `std/http`, `std/sqlite`, `std/math`, `std/base64`, `std/env`, `std/io`, `std/rand`, `std/url`, `std/csv`, `std/regex`, `std/proc`, `std/hash`, `std/bytes`, `std/toml`, `std/args`, `std/log`, `std/ini`, `std/semver`), hai module `std/bit`, `std/term`, năm module mới của `v0.13.0` `std/text`, `std/compress`, `std/coll`, `std/testing`, `std/shell`, và `std/sync` của `v0.15.0` (26 hàm). `std/fs` có `read_raw`/`write_raw`, `read_lines_stream`, `remove_dir`/`remove_all`, `temp_dir`/`temp_file`, `copy_all`, `write_lines`; `std/proc` có `run`/`run_with`, `run_out`/`run_with_out` trả `ProcOut`, `spawn`, `spawn_with`, `pid`/`exit`; `std/bytes` có 12 hàm đọc/ghi endian, `split`/`replace` (từ `v0.23.0`), `join`/`split_once`/`rsplit_once` (từ `v0.24.0`), `rsplit`/`replace_first`/`replace_last` (từ `v0.25.0`), `trim`/`trim_start`/`trim_end` (từ `v0.26.0`) và `last_index_of`/`contains`/`count` (từ `v0.27.0`) và `trim_matches`/`trim_start_matches`/`trim_end_matches` (từ `v0.28.0`) và `trim_ascii`/`trim_ascii_start`/`trim_ascii_end` (từ `v0.29.0`) và `splitn`/`replace_n` (từ `v0.30.0`) và `eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase` (từ `v0.31.0`) và `starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case` (từ `v0.32.0`) và `find_ignore_ascii_case`/`contains_ignore_ascii_case` (từ `v0.33.0`) và `count_ignore_ascii_case` (từ `v0.34.0`) và `rsplitn` (từ `v0.35.0`) và `split_inclusive` (từ `v0.36.0`) và `split_terminator` (từ `v0.37.0`) và `chunks`/`windows` (từ `v0.42.0`) và `chunks_exact`/`rchunks` (từ `v0.43.0`); `std/sqlite` có `transaction`, `as_bool`, `row_map`; `std/time` có 85 hàm gồm 7 kiểu thời gian hạng nhất; `std/http` có thêm `sse`, `parse_multipart`, `get_bytes`/`get_bytes_timeout`, `request_bytes`/`request_bytes_timeout`, `get_resp_bytes`/`get_resp_bytes_timeout`; `std/base64` thêm `encode_url_bytes`/`decode_url_bytes` và `encode_url_str`/`decode_url_str`; `std/compress` thêm `deflate_encode`/`deflate_decode`; `std/compress` thêm `gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` |
| Mã chẩn đoán (`agent/API-CODES.txt` ↔ `docs/SPEC.md` §7.2) | `API-CODES = 59` |
| Mô hình lỗi stdlib (`main` sau `ST-1706`; lịch sử `v0.90.0`/`v0.42.0`) | `685 = 286 Result[_, Error] + 70 Option/T? + 329 không kênh lỗi` (`ST-1706` thêm 16 Result decimal; `ST-1707`/`ST-1708` thêm 4 Result HTTP; lịch sử `v0.90.0`: `665 = 273 Result + 70 Option + 322 không kênh`; `ST-1562` thêm 2 không kênh (`bytes.chunks_exact`/`rchunks`); lịch sử `v0.42.0`: `663 = 273 Result[_, Error] + 70 Option/T? + 320 không kênh lỗi` (`ST-1559` thêm 2 không kênh (`bytes.chunks`/`windows`); lịch sử `v0.41.0`: `661 = 273 Result[_, Error] + 70 Option/T? + 318 không kênh lỗi` (`ST-1556` thêm 2 `Option` (`bytes.strip_prefix`/`strip_suffix`) + 2 không kênh (`bytes.remove_prefix`/`remove_suffix`); lịch sử `v0.40.0`: `657 = 273 Result[_, Error] + 68 Option/T? + 316 không kênh lỗi` (`ST-1553` thêm 3 không kênh (`bytes.is_empty`/`repeat`/`reverse`); lịch sử `v0.39.0`: `654 = 273 Result[_, Error] + 68 Option/T? + 313 không kênh lỗi` (`ST-1550` thêm 6 không kênh (`bytes.is_ascii_*`); lịch sử `v0.38.0`: `648 = 273 Result[_, Error] + 68 Option/T? + 307 không kênh lỗi` (`ST-1547` thêm 5 không kênh (`bytes.is_ascii*`); lịch sử `v0.37.0`: `643 = 273 Result[_, Error] + 68 Option/T? + 302 không kênh lỗi` (`ST-1544` thêm 1 không kênh (`bytes.split_terminator`); lịch sử `v0.36.0`: `642 = 273 Result[_, Error] + 68 Option/T? + 301 không kênh lỗi` (`ST-1541` thêm 1 không kênh (`bytes.split_inclusive`); lịch sử `v0.35.0`: `641 = 273 Result[_, Error] + 68 Option/T? + 300 không kênh lỗi` (`ST-1538` thêm 1 không kênh (`bytes.rsplitn`); lịch sử `v0.34.0`: `640 = 273 Result[_, Error] + 68 Option/T? + 299 không kênh lỗi` (`ST-1535` thêm 1 không kênh (`bytes.count_ignore_ascii_case`); lịch sử `v0.33.0`: `639 = 273 Result[_, Error] + 68 Option/T? + 298 không kênh lỗi` (`ST-1532` thêm 1 `Option` (`bytes.find_ignore_ascii_case`) + 1 không kênh (`bytes.contains_ignore_ascii_case`); lịch sử `v0.32.0`: `637 = 273 Result[_, Error] + 67 Option/T? + 297 không kênh lỗi` (`ST-1529` thêm 2 không kênh (`bytes.starts_with_ignore_ascii_case`/`bytes.ends_with_ignore_ascii_case`); lịch sử `v0.31.0`: `635 = 273 Result[_, Error] + 67 Option/T? + 295 không kênh lỗi` (`ST-1526` thêm 3 không kênh (`bytes.eq_ignore_ascii_case`/`bytes.to_ascii_lowercase`/`bytes.to_ascii_uppercase`); lịch sử `v0.30.0`: `632 = 273 Result[_, Error] + 67 Option/T? + 292 không kênh lỗi` (`ST-1523` thêm 2 không kênh (`bytes.splitn`/`bytes.replace_n`); lịch sử `v0.29.0`: `630 = 273 Result[_, Error] + 67 Option/T? + 290 không kênh lỗi` (`ST-1520` thêm 3 không kênh (`bytes.trim_ascii`/`bytes.trim_ascii_start`/`bytes.trim_ascii_end`); lịch sử `v0.28.0`: `627 = 273 Result + 67 Option + 287 không kênh` (`ST-1517` thêm 3 không kênh (`bytes.trim_matches`/`bytes.trim_start_matches`/`bytes.trim_end_matches`); lịch sử `v0.27.0`: `624 = 273 Result + 67 Option + 284 không kênh` (`ST-1514` thêm 1 `Option` (`bytes.last_index_of`) + 2 không kênh (`bytes.contains`/`bytes.count`); lịch sử `v0.26.0`: `621 = 273 Result + 66 Option + 282 không kênh` (`ST-1511` thêm 3 không kênh (`bytes.trim`/`bytes.trim_start`/`bytes.trim_end`); lịch sử `v0.25.0`: `618 = 273 Result + 66 Option + 279 không kênh` (`ST-1508` thêm 3 không kênh (`bytes.rsplit`/`bytes.replace_first`/`bytes.replace_last`); lịch sử `v0.24.0`: `615 = 273 Result + 66 Option + 276 không kênh` (`ST-1505` thêm 2 `Option` (`bytes.split_once`/`bytes.rsplit_once`) + 1 không kênh (`bytes.join`); lịch sử `v0.23.0`: `612 = 273 Result + 64 Option + 275 không kênh` (`ST-1502` thêm 2 không kênh (`bytes.split`/`bytes.replace`)); lịch sử `v0.22.0`: `610 = 273 Result + 64 Option + 273 không kênh` (`ST-1499` thêm 1 `Result` (`base64.decode_url_str`) + 1 không kênh (`base64.encode_url_str`)); lịch sử `v0.21.0`: `608 = 272 Result + 64 Option + 272 không kênh` (`ST-1496` thêm 3 `Result` (`compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level`)); `v0.20.0`: `605 = 269 Result + 64 Option + 272 không kênh` (`ST-1493` thêm 2 `Result` (`compress.deflate_encode`/`deflate_decode`)); `v0.19.0`: `603 = 267 Result + 64 Option + 272 không kênh` (`ST-1489` thêm 1 `Result` (`base64.decode_url_bytes`) + 1 không kênh (`base64.encode_url_bytes`)); `v0.18.0`: `601 = 266 Result + 64 Option + 271 không kênh`, `ST-1485` thêm 2 `Result` (`http.get_resp_bytes*`); lịch sử `v0.17.0`: `599 = 264 Result + 64 Option + 271 không kênh`, `ST-1482` thêm 2 `Result` (`http.request_bytes*`); lịch sử `v0.16.0`: `597 = 262 Result + 64 Option + 271 không kênh`, `ST-1452` thêm 2 `Result` (`http.get_bytes*`); `ST-1449` thêm 1 `Result` (`http.parse_multipart`); lịch sử `v0.15.0`: `594 = 259 Result + 64 Option + 271 không kênh`; `v0.14.0`: `565 = 248 + 64 + 253`; `v0.13.0`: `502 = 216 + 64 + 222`; `v0.12.0`: `461 = 181 + 64 + 216`); **56** hàm không `Result` + **6** hàm `Option` vẫn trap `VS0501`/`VS0507` ở tiền điều kiện/trần/tràn/`NaN`/callback sai kiểu theo tài liệu từng hàm; lỗi giữa luồng khi kéo `stream` vẫn trap tại điểm kéo |
| Chẩn đoán đa ngữ | `MsgId::Catalog(u16)` 631 mẫu 5 ngữ (`vi/en/ja/zh/ko`) cho Tier-1 + 59 mã `API-CODES` đủ 5 ngữ; `vi` mặc định nguyên văn (mới `t0628`..`t0631` cho derive) |
| Bytecode VBC1 (`agent/API-VBC1.txt`) | `VERSION = 2`, 55 thẻ (`0..54`), `TEN_THE`/`SO_THE = 55` |
| ABI plugin (`crates/vis-plugin-abi`) | `v0.37.0`: `VIS_PLUGIN_ABI_V3 = 3`, tương thích ngược `V2 = 2`/`V1 = 1` (lịch sử `v0.15.0`/`v0.13.0`/`v0.12.0`: V3 từ `v0.13.0`; `v0.12.0`: `VIS_PLUGIN_ABI_V2 = 2`) |
| Khoá gói `vis.lock` (`crates/vis-loader/src/lock_meta.rs`) | `LOCK_PHIEN_BAN = 4` (TOML gọn, **không có `files[]`**; `[root]`, `deps = ["alias = name@ver"]`, `entry`, `archive_sha256`, `tree_sha256`, `sig`) |
| Giá trị lõi | `size_of::<Value>() == 32` |
| Mã thoát CLI | `0` (thành công) / `1` (lỗi chẩn đoán/thất bại) / `2` (dùng sai) / `3`/`4` (sandbox không cưỡng chế/đọc được) / `101` (panic) / `130` (ngắt) |

### 1.1 Phạm vi `v0.91.0` (2026-12-30, chuẩn bị phát hành)

**Trên `main` sau `ST-1709` (hướng `v0.91.0`, chưa phát hành; `VD-1207`..`VD-1210`, `ADR-122`..`ADR-125`)**: **tính năng lớn, additive** (`API-STD = 685/36`, `685 = 286 Result + 70 Option + 329 không kênh`):
- `std/decimal` (`ST-1706`, `ADR-122`): 16 hàm thập phân chính xác trên `Decimal { mantissa: int, scale: int }` (`scale 0..=18`), chuẩn hoá, làm tròn nửa ra xa 0, `Err(Error)` khi tràn/chia 0/sai dữ liệu; chưa literal/operator hạng nhất.
- `http.parse_multipart_bytes`/`http.multipart_encode` (`ST-1707`, `ADR-123`): multipart nhị phân với bản ghi `MultipartPart { name, filename, content_type, body: bytes }`; parser/encoder giữ nguyên byte, trần 8 MiB/1024 phần.
- `http.get_resp_bytes_redirect`/`http.get_resp_bytes_redirect_timeout` (`ST-1708`, `ADR-124`): GET bytes theo tối đa 5 redirect, trả mã cuối kể cả 4xx/5xx/304, gzip 2xx, thiếu `Location` trả mã gốc, quá 5 ⇒ `Err`, H1/H2 sync + async.
- Nhãn vòng lặp (`ST-1709`, `ADR-125`): `ten: for/while/loop` cùng `break ten`/`continue ten`, kiểm tĩnh nhãn, parity interp ≡ VM, giữ `defer`/`scope`.
- Không breaking, không `vis migrate`, `API-CODES = 59`, `MsgId` 631, `VBC1 = 2`, plugin ABI v3, lock v4, `Value` 32B, 0 `unsafe`, ghim `rusqlite =0.37.0`; chi tiết [`vi/nang-cap-0.90-tinh-nang-0.91.md`](vi/nang-cap-0.90-tinh-nang-0.91.md).

### 1.1.1 Phạm vi `v0.90.0` đã phát hành (lịch sử, 2026-12-26)

**Trên `main` sau `ST-1703` (hướng `v0.90.0`, chưa phát hành; `VD-1204`, `ADR-121`)**: **không đổi API** (`API-STD = 665/35`), mở rộng đường nhanh `bytes` cho `eq_ignore_ascii_case`/`strip_*`/`remove_*`/`to_ascii_*` (bỏ hai `format!` R5c); A/B bytesaffix 293→148 ms (−49,49%, 145 ms), strreplace −3,57% (2 ms), collops +4,55% (3 ms), strmisc +2,11% (2 ms), strsplit −1,68% (3 ms), strlookup +1,35% (3 ms), listmap +1,17% (2 ms), bytesidx +0,89% (1 ms), bytesops 0,00%, strparse −1,32% (2 ms), strmeta 0,00%, strupplow −1,89% (1 ms), strtrims −2,17% (1 ms), strpreds/strascii/strstarts 0,00%, strends −1,82% (1 ms), strcontains 0,00%, listbench47 −0,93% (1 ms), showbench46 −1,11% (4 ms layout), pushbench +1,28% (1 ms), setaddbench 0,00%, mapinsbench +2,99% (2 ms), opt-bench −4,17% (1 ms), mapbench 0,00%, stdout khớp; chi tiết [`vi/nang-cap-0.89-baffix-0.90.md`](vi/nang-cap-0.89-baffix-0.90.md).

Bản phát hành trước là **`v0.89.0`** (2026-12-26, `VD-1202`/`VD-1203`; `API-STD = 665/35` **không đổi API** so với `v0.88.0`). `v0.89.0` là bản **đường nhanh `str.replace`/`replace_first`/`replace_last` hai đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strreplace` −54,47% (123→56 ms), `collops` −2,94% (2 ms), `strmisc` −1,04% (1 ms), `strsplit` +1,13% (2 ms), `strlookup` −0,89% (2 ms), `listmap` −1,14% (2 ms), `bytesidx` 0,00%, `bytesops` −1,35% (1 ms), `strparse` +2,01% (3 ms), `strmeta` 0,00%, `strupplow` −1,89% (1 ms), `strtrims` +2,22% (1 ms), `strpreds`/`strascii` 0,00%, `strstarts` −1,82% (1 ms), `strends`/`strcontains` 0,00%, `listbench47` +0,93% (1 ms), `showbench46` +0,82% (3 ms layout), `pushbench` −1,27% (1 ms), `setaddbench` −2,50% (1 ms), `mapinsbench` −4,29% (3 ms), `opt-bench`/`mapbench` 0,00% (`ST-1700`, `ADR-120`). Chi tiết/non-goal: [`vi/nang-cap-0.88-replace-0.89.md`](vi/nang-cap-0.88-replace-0.89.md).

Bản phát hành trước là **`v0.88.0`** (2026-12-26, `VD-1200`/`VD-1201`; `API-STD = 665/35` **không đổi API** so với `v0.87.0`). `v0.88.0` là bản **đường nhanh không đối số `map.keys`/`values`, `list.reverse`, `bytes.hex`/`list`/`reverse`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `collops` −50,36% (137→68 ms), `strmisc` +1,04% (1 ms), `strsplit` −1,13% (2 ms), `strlookup` +1,36% (3 ms), `listmap` −1,70% (3 ms), `bytesidx` +2,80% (3 ms), `bytesops` +1,37% (1 ms), `strparse` +1,38% (2 ms), `strmeta` +2,33% (1 ms), `strupplow` +1,92% (1 ms), `strtrims` −2,17% (1 ms), `strpreds`/`strascii` 0,00%, `strstarts` −1,82% (1 ms), `strends` −1,79% (1 ms), `strcontains` −3,09% (3 ms), `listbench47` −0,93% (1 ms), `showbench46` −2,20% (8 ms layout), `pushbench` +3,95% (3 ms), `setaddbench` +2,56% (1 ms), `mapinsbench` +2,99% (2 ms), `opt-bench`/`mapbench` 0,00% (`ST-1697`, `ADR-119`). Chi tiết/non-goal: [`vi/nang-cap-0.87-coll-0.88.md`](vi/nang-cap-0.87-coll-0.88.md).

Bản phát hành trước là **`v0.87.0`** (2026-12-26, `VD-1198`/`VD-1199`; `API-STD = 665/35` **không đổi API** so với `v0.86.0`). `v0.87.0` là bản **gom đường nhanh `str` vào `goi_ham_str.rs` + `split`/`trim*_matches`/`lines`/`split_whitespace`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strmisc` −52,45% (204→97 ms), `strsplit` +2,91% (5 ms), `strlookup` +2,14% (5 ms), `listmap` +2,38% (4 ms), `bytesidx` +0,94% (1 ms), `bytesops` −1,35% (1 ms), `strparse` +2,10% (3 ms), `strmeta` −2,22% (1 ms), `strupplow`/`strtrims`/`strpreds`/`strascii`/`strstarts`/`strends` 0,00%, `strcontains` +1,09% (1 ms), `listbench47` 0,00%, `showbench46` −1,11% (4 ms layout), `pushbench` +1,23% (1 ms), `setaddbench`/`mapinsbench`/`mapbench` 0,00%, `opt-bench` −4,17% (1 ms) (`ST-1694`, `ADR-118`). Chi tiết/non-goal: [`vi/nang-cap-0.86-misc-0.87.md`](vi/nang-cap-0.86-misc-0.87.md).

Bản phát hành trước là **`v0.86.0`** (2026-12-26, `VD-1196`/`VD-1197`; `API-STD = 665/35` **không đổi API** so với `v0.85.0`). `v0.86.0` là bản **mở rộng đường nhanh `str` cho `remove_prefix`/`remove_suffix`/`split_once`/`rsplit_once`/`matches`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strsplit` −38,08% (281→174 ms), `strlookup` 0,00%, `listmap` −1,75% (3 ms), `bytesidx` −0,93% (1 ms), `bytesops` +1,37% (1 ms), `strparse` −2,05% (3 ms), `strmeta` −2,33% (1 ms), `strupplow`/`strtrims`/`strpreds` 0,00%, `strascii` +2,17% (1 ms), `strstarts` 0,00%, `strends` +5,26% (3 ms), `strcontains` 0,00%, `listbench47` −0,93% (1 ms), `showbench46` +0,57% (2 ms layout), `pushbench` +1,28% (1 ms), `setaddbench` 0,00%, `mapinsbench` +1,54% (1 ms), `opt-bench`/`mapbench` 0,00% (`ST-1691`, `ADR-117`). Chi tiết/non-goal: [`vi/nang-cap-0.85-split-0.86.md`](vi/nang-cap-0.85-split-0.86.md).

Bản phát hành trước là **`v0.85.0`** (2026-12-26, `VD-1194`/`VD-1195`; `API-STD = 665/35` **không đổi API** so với `v0.84.0`). `v0.85.0` là bản **mở rộng đường nhanh `str` một đối số (`find`/`rfind`/`count`/`strip_prefix`/`strip_suffix`)** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strlookup` −34,55% (330→216 ms), `listmap` −1,62% (3 ms), `bytesidx` −0,86% (1 ms), `bytesops` 0,00%, `strparse` 0,00%, `strmeta` −4,17% (2 ms), `strupplow` −1,96% (1 ms), `strtrims` −2,22% (1 ms), `strpreds`/`strascii` 0,00%, `strstarts` +1,85% (1 ms), `strends` 0,00%, `strcontains` +1,10% (1 ms), `listbench47` −0,93% (1 ms), `showbench46` −1,67% (6 ms layout), `pushbench`/`setaddbench` 0,00%, `mapinsbench` −1,49% (1 ms), `opt-bench` −3,85% (1 ms), `mapbench` 0,00% (`ST-1688`, `ADR-116`). Chi tiết/non-goal: [`vi/nang-cap-0.84-str-0.85.md`](vi/nang-cap-0.84-str-0.85.md).

Bản phát hành trước là **`v0.84.0`** (2026-12-26, `VD-1192`/`VD-1193`; `API-STD = 665/35` **không đổi API** so với `v0.83.0`). `v0.84.0` là bản **đường nhanh tra cứu một đối số `list`/`map`/`bytes`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `listmap` −37,32% (276→173 ms), `bytesidx` −0,93% (1 ms), `bytesops` 0,00%, `strparse` −0,68% (1 ms), `strmeta` 0,00%, `strupplow` +2,00% (1 ms), `strtrims` −2,17% (1 ms), `strpreds`/`strascii`/`strstarts`/`strends`/`strcontains` 0,00%, `listbench47` −0,93% (1 ms), `showbench46` +1,63% (6 ms layout), `pushbench` −1,32% (1 ms), `setaddbench`/`mapinsbench`/`opt-bench`/`mapbench` 0,00% (`ST-1685`, `ADR-115`). Chi tiết/non-goal: [`vi/nang-cap-0.83-lookup-0.84.md`](vi/nang-cap-0.83-lookup-0.84.md).

Bản phát hành trước là **`v0.83.0`** (2026-12-26, `VD-1190`/`VD-1191`; `API-STD = 665/35` **không đổi API** so với `v0.82.0`). `v0.83.0` là bản **mở rộng đường nhanh `bytes` (`index_of`/`count`/`find_ignore_ascii_case`/`count_ignore_ascii_case`)** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `bytesidx` −42,25% (187→108 ms), `bytesops` +1,35% (1 ms), `strparse` +1,35% (1 ms), `strmeta`/`strupplow`/`strtrims`/`strpreds`/`strascii`/`strstarts`/`strends`/`push`/`setadd`/`mapins` 0,00%, `strcontains` +1,10% (1 ms), `listbench47` +0,94% (1 ms), `showbench46` +1,39% (5 ms layout), `opt-bench` +4,17% (1 ms), `mapbench` −5,00% (1 ms) (`ST-1682`, `ADR-114`). Chi tiết/non-goal: [`vi/nang-cap-0.82-bidx-0.83.md`](vi/nang-cap-0.82-bidx-0.83.md).

Bản phát hành trước là **`v0.82.0`** (2026-12-26, `VD-1188`/`VD-1189`; `API-STD = 665/35` **không đổi API** so với `v0.81.0`). `v0.82.0` là bản **đường nhanh vị từ `bytes` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `bytesops` −61,34% (194→75 ms), `strparse` +0,68% (1 ms), `strmeta` +2,27% (1 ms), `strupplow` +1,92% (1 ms), `strtrims` −2,13% (1 ms), `strpreds`/`strascii`/`strstarts`/`strcontains`/`push`/`setadd`/`map` 0,00%, `strends` +5,36% (3 ms), `listbench47` −0,93% (1 ms), `showbench46` +1,08% (4 ms layout), `mapinsbench` +1,43% (1 ms), `opt-bench` +4,00% (1 ms) (`ST-1679`, `ADR-113`). Chi tiết/non-goal: [`vi/nang-cap-0.81-bytes-0.82.md`](vi/nang-cap-0.81-bytes-0.82.md).

Bản phát hành trước là **`v0.81.0`** (2026-12-26, `VD-1186`/`VD-1187`; `API-STD = 665/35` **không đổi API** so với `v0.80.0`). `v0.81.0` là bản **đường nhanh `str.parse_int`/`str.parse_float`/`str.parse_bool` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strparse` −30,00% (220→154 ms), `strmeta` −2,33% (1 ms), `strupplow` +2,00% (1 ms), `strtrims`/`strpreds`/`strstarts`/`list`/`setadd`/`opt`/`map` 0,00%, `strascii` +2,22% (1 ms), `strends` −1,79% (1 ms), `strcontains` +4,21% (bimodal; rerun 0,00%), `showbench46` +1,65% (6 ms layout), `pushbench` −1,30% (1 ms), `mapinsbench` −2,94% (2 ms) (`ST-1676`, `ADR-112`). Chi tiết/non-goal: [`vi/nang-cap-0.80-parse-0.81.md`](vi/nang-cap-0.80-parse-0.81.md).

Bản phát hành trước là **`v0.80.0`** (2026-12-26, `VD-1184`/`VD-1185`; `API-STD = 665/35` **không đổi API** so với `v0.79.0`). `v0.80.0` là bản **đường nhanh `str.byte_len`/`str.char_count`/`str.reverse` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strmeta` −66,92% (130→43 ms), `strupplow` +2,00% (1 ms), `strtrims` +2,08% (1 ms), `strpreds` −2,13% (1 ms), `strascii`/`strstarts`/`strends`/`strcontains` 0,00%, `listbench47` −1,80% (2 ms), `showbench46` −1,57% (6 ms layout), `pushbench` 0,00%, `setaddbench` −2,44% (1 ms), `mapinsbench` −1,39% (1 ms), `opt-bench`/`mapbench` 0,00% (`ST-1673`, `ADR-111`). Chi tiết/non-goal: [`vi/nang-cap-0.79-meta-0.80.md`](vi/nang-cap-0.79-meta-0.80.md).

Bản phát hành trước là **`v0.79.0`** (2026-12-26, `VD-1182`/`VD-1183`; `API-STD = 665/35` **không đổi API** so với `v0.78.0`). `v0.79.0` là bản **đường nhanh `str.upper`/`str.lower` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strupplow` −10,71% (56→50 ms), `strtrims` −2,13% (1 ms), `strpreds`/`strascii`/`strends` 0,00%, `strstarts` +1,85% (1 ms), `strcontains` −1,05% (1 ms), `listbench47` 0,00%, `showbench46` −1,64% (6 ms layout), `pushbench`/`setaddbench`/`mapbench` 0,00%, `mapinsbench` +3,03% (2 ms), `opt-bench` +4,35% (1 ms) (`ST-1670`, `ADR-110`). Chi tiết/non-goal: [`vi/nang-cap-0.78-upper-0.79.md`](vi/nang-cap-0.78-upper-0.79.md).

Bản phát hành trước là **`v0.78.0`** (2026-12-26, `VD-1180`/`VD-1181`; `API-STD = 665/35` **không đổi API** so với `v0.77.0`). `v0.78.0` là bản **đường nhanh `str.trim`/`trim_start`/`trim_end` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strtrims` −53,27% (107→50 ms; rerun 99→47 ms −52,53%), `strpreds` +2,27% (1 ms), `strascii` 0,00%, `strstarts`/`strends` +1,85% (1 ms), `strcontains` +1,05% (1 ms), `listbench47` −1,80% (2 ms), `showbench46` +1,08% (4 ms layout — báo cáo thật), `pushbench`/`setaddbench`/`opt-bench`/`mapbench` 0,00%, `mapinsbench` +1,49% (1 ms) (`ST-1667`, `ADR-109`). Chi tiết/non-goal: [`vi/nang-cap-0.77-trim-0.78.md`](vi/nang-cap-0.77-trim-0.78.md).

Bản phát hành trước là **`v0.77.0`** (2026-12-26, `VD-1178`/`VD-1179`; `API-STD = 665/35` **không đổi API** so với `v0.76.0`). `v0.77.0` là bản **đường nhanh họ vị từ `str` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strpreds` −64,46%, `strascii`/`strstarts`/`strends` 0,00%, `strcontains` bimodal lần đầu +5,32% (rerun +1,10% 1 ms, rerun3 0,00%), `listbench47` 0,00%, `showbench46` +1,10% (4 ms layout — báo cáo thật), `pushbench` −1,32% (1 ms), `setaddbench` 0,00%, `mapinsbench` −1,47% (1 ms), `opt-bench`/`mapbench` 0,00% (`ST-1664`, `ADR-108`). Chi tiết/non-goal: [`vi/nang-cap-0.76-pred-0.77.md`](vi/nang-cap-0.76-pred-0.77.md).

Bản phát hành trước là **`v0.76.0`** (2026-12-26, `VD-1176`/`VD-1177`; `API-STD = 665/35` **không đổi API** so với `v0.75.0`). `v0.76.0` là bản **đường nhanh `str.is_ascii()` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strascii` −53,61%, `strstarts`/`strends` 0,00%, `strcontains` −1,09% (1 ms), `listbench47` +0,91% (1 ms), `showbench46` +1,38% (5 ms layout — báo cáo thật), `pushbench`/`mapinsbench`/`opt-bench`/`mapbench` 0,00%, `setaddbench` −2,63% (1 ms) (`ST-1661`, `ADR-107`). Chi tiết/non-goal: [`vi/nang-cap-0.75-isascii-0.76.md`](vi/nang-cap-0.75-isascii-0.76.md).

Bản phát hành trước là **`v0.75.0`** (2026-12-26, `VD-1174`/`VD-1175`; `API-STD = 665/35` **không đổi API** so với `v0.74.0`). `v0.75.0` là bản **đường nhanh `str.starts_with`/`str.ends_with` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strstarts` −50,00%, `strends` −50,91%, `strcontains`/`listbench47`/`setaddbench`/`mapinsbench`/`opt-bench`/`mapbench` 0,00%, `showbench46` +1,41% (5 ms layout — báo cáo thật), `pushbench` +1,33% (1 ms) (`ST-1658`, `ADR-106`). Chi tiết/non-goal: [`vi/nang-cap-0.74-prefix-0.75.md`](vi/nang-cap-0.74-prefix-0.75.md).

Bản phát hành trước là **`v0.74.0`** (2026-12-26, `VD-1172`/`VD-1173`; `API-STD = 665/35` **không đổi API** so với `v0.73.0`). `v0.74.0` là bản **đường nhanh `str.contains(sub)` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `strcontains` −14,02%, strupper +1,69% (1 ms), list/push/setadd/setrm/map 0,00%, show rerun 0,00% (lần đầu +6,41% layout/bimodal — báo cáo thật), mapins −10,47% layout, opt +3,70% (1 ms nhiễu) (`ST-1655`, `ADR-105`). Chi tiết/non-goal: [`vi/nang-cap-0.73-contains-0.74.md`](vi/nang-cap-0.73-contains-0.74.md).

Bản phát hành trước là **`v0.73.0`** (2026-12-26, `VD-1170`/`VD-1171`; `API-STD = 665/35` **không đổi API** so với `v0.72.0`). `v0.73.0` là bản **tra `sig_of(std/*)` O(1) qua `StdId::from_name`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `mapinsbench` −50,76%, `maprmbench` −51,23%, setadd −9,52% (4 ms), setrm −14,00% (7 ms), list −0,93% (1 ms), show −1,64% (6 ms), push/opt/map 0,00% (`ST-1652`, `ADR-104`). Chi tiết/non-goal: [`vi/nang-cap-0.72-std-lookup-0.73.md`](vi/nang-cap-0.72-std-lookup-0.73.md).

Bản phát hành trước là **`v0.72.0`** (2026-12-26, `VD-1168`/`VD-1169`; `API-STD = 665/35` **không đổi API** so với `v0.71.0`). `v0.72.0` là bản **đường nhanh `set.add(v)`/`set.remove(v)` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `setaddbench` −9,76%, `setrmbench` −17,02%, push 0,00%, list −0,90% (1 ms), show +1,40% (5 ms layout — báo cáo thật), opt/map 0,00% (`ST-1649`, `ADR-103`). Chi tiết/non-goal: [`vi/nang-cap-0.71-set-add-0.72.md`](vi/nang-cap-0.71-set-add-0.72.md).

Bản phát hành trước là **`v0.71.0`** (2026-12-26, `VD-1166`/`VD-1167`; `API-STD = 665/35` **không đổi API** so với `v0.70.0`). `v0.71.0` là bản **đường nhanh `list.push(v)` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `pushbench` −18,09%, list −1,85% (2 ms), show −0,83% (3 ms), opt/map 0,00%, callbench +3,49% (11 ms layout/bimodal — báo cáo thật; rerun +0,33%) (`ST-1646`, `ADR-102`). Chi tiết/non-goal: [`vi/nang-cap-0.70-push-0.71.md`](vi/nang-cap-0.70-push-0.71.md).

Bản phát hành trước là **`v0.70.0`** (2026-12-26, `VD-1164`/`VD-1165`; `API-STD = 665/35` **không đổi API** so với `v0.69.0`). `v0.70.0` là bản **pool `Vec` tạm cho `call_hfn_than`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `callbench` −23,63%, list/opt/map 0,00%, show +1,40% (5 ms layout — báo cáo thật) (`ST-1643`, `ADR-101`). Chi tiết/non-goal: [`vi/nang-cap-0.69-pool-0.70.md`](vi/nang-cap-0.69-pool-0.70.md).

Bản phát hành trước là **`v0.69.0`** (2026-12-26, `VD-1162`/`VD-1163`; `API-STD = 665/35` **không đổi API** so với `v0.68.0`). `v0.69.0` là bản **đường nhanh `set.union/intersect/diff` một đối số + gộp helper họ `set`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `setopsbench` −5,88%, list −0,86% (1 ms), show +0,85% (3 ms — báo cáo thật), opt 24→23 (1 ms nhiễu), map 0,00% (`ST-1640`, `ADR-100`). Chi tiết/non-goal: [`vi/nang-cap-0.68-set-0.69.md`](vi/nang-cap-0.68-set-0.69.md).

Bản phát hành trước là **`v0.68.0`** (2026-12-26, `VD-1160`/`VD-1161`; `API-STD = 665/35` **không đổi API** so với `v0.67.0`). `v0.68.0` là bản **đường nhanh `set.has(k)` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp `sethasbench` −3,92%, list/opt/map 0,00%, show −1,37% (nhiễu/layout) (`ST-1637`, `ADR-099`). Chi tiết/non-goal: [`vi/nang-cap-0.67-len-0.68.md`](vi/nang-cap-0.67-len-0.68.md).

Bản phát hành trước là **`v0.67.0`** (2026-12-26, `VD-1158`/`VD-1159`; `API-STD = 665/35` **không đổi API** so với `v0.66.0`). `v0.67.0` là bản **đường nhanh `.is_empty()` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp isemptybench −26,23%, list +0,94% (1 ms), show +0,56% (2 ms — báo cáo thật), opt/map 0,00% (`ST-1634`, `ADR-098`). Chi tiết/non-goal: [`vi/nang-cap-0.66-len-0.67.md`](vi/nang-cap-0.66-len-0.67.md).

Bản phát hành trước là **`v0.66.0`** (2026-12-26, `VD-1156`/`VD-1157`; `API-STD = 665/35` **không đổi API** so với `v0.65.0`). `v0.66.0` là bản **`.len()` chuỗi ASCII nhanh trong interpreter** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp showbench46 −1,64%, list +0,91% (1 ms), map 0,00%, opt 24→23 (1 ms nhiễu — báo cáo thật) (`ST-1631`, `ADR-097`). Chi tiết/non-goal: [`vi/nang-cap-0.65-len-0.66.md`](vi/nang-cap-0.65-len-0.66.md).

Bản phát hành trước là **`v0.65.0`** (2026-12-26, `VD-1154`/`VD-1155`; `API-STD = 665/35` **không đổi API** so với `v0.64.0`). `v0.65.0` là bản **đường nhanh `map.get`/`has` một đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp opt-bench −4,17%, list/map 0,00%, showbench46 +0,82% (3 ms, báo cáo thật) (`ST-1628`, `ADR-096`). Chi tiết/non-goal: [`vi/nang-cap-0.64-len-0.65.md`](vi/nang-cap-0.64-len-0.65.md).

Bản phát hành trước là **`v0.64.0`** (2026-12-26, `VD-1152`/`VD-1153`; `API-STD = 665/35` **không đổi API** so với `v0.63.0`). `v0.64.0` là bản **đường nhanh `.len()` không đối số** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp showbench46 −8,44%, list/opt/map 0,00% (`ST-1625`, `ADR-095`). Chi tiết/non-goal: [`vi/nang-cap-0.63-len-0.64.md`](vi/nang-cap-0.63-len-0.64.md).

Bản phát hành trước là **`v0.63.0`** (2026-12-26, `VD-1150`/`VD-1151`; `API-STD = 665/35` **không đổi API** so với `v0.62.0`). `v0.63.0` là bản **đường nhanh gán ghép `x += rhs` trên biến đơn** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp showbench46 −4,57%, mapbench −13,64%, opt-bench 0,00%, listbench47 +0,93% (1 ms) (`ST-1622`, `ADR-094`). Chi tiết/non-goal: [`vi/nang-cap-0.62-len-0.63.md`](vi/nang-cap-0.62-len-0.63.md).

Bản phát hành trước là **`v0.62.0`** (2026-12-26, `VD-1148`/`VD-1149`; `API-STD = 665/35` **không đổi API** so với `v0.61.0`). `v0.62.0` là bản **đường nhanh đọc literal nguyên thập phân + bỏ cấp phát float không `_`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp opt-bench −4,17%, mapbench −8,33%, listbench47 −0,93%, showbench46 −0,47% (`ST-1619`, `ADR-093`). Chi tiết/non-goal: [`vi/nang-cap-0.61-len-0.62.md`](vi/nang-cap-0.61-len-0.62.md).

Bản phát hành trước là **`v0.61.0`** (2026-12-26, `VD-1146`/`VD-1147`; `API-STD = 665/35` **không đổi API** so với `v0.60.0`). `v0.61.0` là bản **ghi trực tiếp ô env cho `xs[i]=v` (`list`/`map`)** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −6,40%, showbench46 −5,38%, opt-bench/mapbench 23→24 ms (+4,35%, 1 ms) (`ST-1616`, `ADR-092`). Chi tiết/non-goal: [`vi/nang-cap-0.60-len-0.61.md`](vi/nang-cap-0.60-len-0.61.md).

Bản phát hành trước là **`v0.60.0`** (2026-12-26, `VD-1144`; `API-STD = 665/35` **không đổi API** so với `v0.59.0`). `v0.60.0` là bản **ước lượng sức chứa O(1) `HExpr::Interp`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp showbench46 −9,32%, listbench47 +0,86% nhiễu (`ST-1613`, `ADR-091`). Chi tiết/non-goal: [`vi/nang-cap-0.59-len-0.60.md`](vi/nang-cap-0.59-len-0.60.md). (2026-12-26, `VD-1142`; `API-STD = 665/35` **không đổi API** so với `v0.58.0`). `v0.59.0` là bản **fast path so sánh `int op int` + `%` không âm** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp opt-bench −4,00%, mapbench −8,00%, listbench 0,00%, showbench −0,22% (`ST-1610`, `ADR-090`). Chi tiết/non-goal: [`vi/nang-cap-0.58-len-0.59.md`](vi/nang-cap-0.58-len-0.59.md). (2026-12-26, `VD-1140`; `API-STD = 665/35` **không đổi API** so với `v0.57.0`). `v0.58.0` là bản **cấp phát sẵn bộ đệm `HExpr::Interp`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −1,71%, showbench46 −2,33%, opt-bench/mapbench 0,00% (`ST-1607`, `ADR-089`). Chi tiết/non-goal: [`vi/nang-cap-0.57-len-0.58.md`](vi/nang-cap-0.57-len-0.58.md). (2026-12-26, `VD-1138`; `API-STD = 665/35` **không đổi API** so với `v0.56.0`). `v0.57.0` là bản **guard `worker_tick` inline + `worker_tick_cham`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −1,54%, showbench46 −4,79%, opt-bench −3,70%, mapbench 0,00% (`ST-1604`, `ADR-088`). Chi tiết/non-goal: [`vi/nang-cap-0.56-len-0.57.md`](vi/nang-cap-0.56-len-0.57.md). (2026-12-26, `VD-1136`; `API-STD = 665/35` **không đổi API** so với `v0.55.0`). `v0.56.0` là bản **tách `charge` thành fast path inline + `charge_cham`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −4,76%, showbench46 −6,41%, opt-bench −6,45%, mapbench −7,41% (`ST-1601`, `ADR-087`). Chi tiết/non-goal: [`vi/nang-cap-0.55-len-0.56.md`](vi/nang-cap-0.55-len-0.56.md).

Bản phát hành trước nữa là **`v0.55.0`** (2026-12-26, `VD-1134`; `API-STD = 665/35` **không đổi API** so với `v0.54.0`). `v0.55.0` là bản **bỏ `charge` khi ngân sách tắt** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −2,33%, showbench46 −2,63%, opt-bench/mapbench 0,00% (`ST-1598`, `ADR-086`). Chi tiết/non-goal: [`vi/nang-cap-0.54-len-0.55.md`](vi/nang-cap-0.54-len-0.55.md).

Bản phát hành trước là **`v0.54.0`** (2026-12-26, `VD-1132`; `API-STD = 665/35` **không đổi API** so với `v0.53.0`). `v0.54.0` là bản **đường nhanh `x = x + rhs`** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −4,48%, opt-bench −3,45%, showbench46/mapbench 0,00% (`ST-1595`, `ADR-085`). Chi tiết/non-goal: [`vi/nang-cap-0.53-len-0.54.md`](vi/nang-cap-0.53-len-0.54.md).

Bản phát hành trước là **`v0.53.0`** (2026-12-26, `VD-1130`; `API-STD = 665/35` **không đổi API** so với `v0.52.0`). `v0.53.0` là bản **assign-var fast path + `#[inline]` value-ops** (không đổi API/ABI/format, không `vis migrate`); đo A/B interp listbench47 −5,67%, opt-bench −3,23%, showbench46 −3,31% (không tuyên bố), mapbench 0,00% (`ST-1592`, `ADR-084`). Chi tiết/non-goal: [`vi/nang-cap-0.52-len-0.53.md`](vi/nang-cap-0.52-len-0.53.md).

Bản phát hành trước là **`v0.52.0`** (2026-12-26, `VD-1128`; `API-STD = 665/35` **không đổi API** so với `v0.51.0`). `v0.52.0` là bản **kiến trúc & hiệu năng đường nhanh `int op int` cho `+`/`-`/`*` trong `HExpr::Bin`** (không đổi API/ABI/format, không `vis migrate`): nhánh `_` trả thẳng `Value::Int` cho `(Int, Int)` qua `checked_*`, tràn/khác rơi về `builtin::bin`; VM không đổi; đo A/B interp listbench47 −7,33%, opt-bench −3,23%, showbench46 −0,92% (không tuyên bố), mapbench 0,00% (`ST-1589`, `ADR-083`). Chi tiết/non-goal: [`vi/nang-cap-0.51-len-0.52.md`](vi/nang-cap-0.51-len-0.52.md).

Bản phát hành trước là **`v0.51.0`** (2026-12-26, `VD-1126`; `API-STD = 665/35` **không đổi API** so với `v0.50.0`). `v0.51.0` là bản **kiến trúc & hiệu năng đường nhanh `assign_depth` cho gán `xs[i] = v`** (không đổi API/ABI/format, không `vis migrate`): nhánh `HExpr::Index` gốc `Var(id)` trong `exec_stmt` lấy `dep = opt_depth_ty` trực tiếp nếu `sym_ty[id]` là `List(el)`/`Map(_, v)`, còn lại giữ `assign_depth`; VM không đổi; đo A/B interp listbench47 −8,98%, showbench46 −0,19% (nhiễu), opt-bench/mapbench 0,00% (`ST-1586`, `ADR-082`). Chi tiết/non-goal: [`vi/nang-cap-0.50-len-0.51.md`](vi/nang-cap-0.50-len-0.51.md).

Bản phát hành trước là **`v0.50.0`** (2026-12-26, `VD-1124`; `API-STD = 665/35` **không đổi API** so với `v0.49.0`). `v0.50.0` là bản **kiến trúc & hiệu năng băm FNV cho bảng ký hiệu nội bộ interpreter** (không đổi API/ABI/format, không `vis migrate`): `FnvMap`/`FnvSet` dùng `vis_core::value::Fnv`; `fns`/`lam_params`/`consts`/`const_dang`/`tags`/`sym_ty`/`fn_rets`/`mutable`/`enum_tags`/`rec_ghi` + `mutable` frame sang FNV; VM không đổi; đo A/B interp listbench47 −6,67%, opt-bench −3,12%, mapbench −3,57% (`ST-1583`, `ADR-081`). Chi tiết/non-goal: [`vi/nang-cap-0.49-len-0.50.md`](vi/nang-cap-0.49-len-0.50.md).

Bản phát hành trước là **`v0.49.0`** (2026-12-26, `VD-1122`; `API-STD = 665/35` **không đổi API** so với `v0.48.0`). `v0.49.0` là bản **kiến trúc & hiệu năng đường nóng interpreter** (không đổi API/ABI/format, không `vis migrate`): `vao_expr` chỉ gọi `worker_tick` khi `steps & 1023 == 0`; `HExpr::Index` đường nhanh `List`/`Bytes`/`Map` trong biên, còn lại rơi về `index_of`; đo A/B interp listbench47 −5,18%, showbench46 −6,68%, opt-bench −8,57% (`ST-1580`, `ADR-080`). Chi tiết/non-goal: [`vi/nang-cap-0.48-len-0.49.md`](vi/nang-cap-0.48-len-0.49.md).

Bản phát hành trước là **`v0.48.0`** (2026-12-26, `VD-1120`; `API-STD = 665/35` **không đổi API** so với `v0.47.0`). `v0.48.0` là bản **kiến trúc & hiệu năng fast-path ngân sách tắt** (không đổi API/ABI/format, không `vis migrate`): `thread_local! BUDGET_ON: Cell<bool>` đồng bộ `Budget.enabled`; `fee::charge` trả `None` không `borrow_mut` khi tắt; `#[inline]` `fee::charge`/`Interp::charge`; đường bật/quota/trace giữ nguyên; đo A/B interp `--unlimited-budget` listbench47 −14,09%, showbench46 −13,26%, opt-bench −12,82% (`ST-1577`, `ADR-079`). Chi tiết/non-goal: [`vi/nang-cap-0.47-len-0.48.md`](vi/nang-cap-0.47-len-0.48.md).

Bản phát hành trước là **`v0.47.0`** (2026-12-26, `VD-1118`; `API-STD = 665/35` **không đổi API** so với `v0.46.0`). `v0.47.0` là bản **kiến trúc & hiệu năng băm FNV cho `EnvMap` interpreter** (không đổi API/ABI/format, không `vis migrate`): `EnvMap = HashMap<u32, Value, BuildHasherDefault<Fnv>>`, `Env = Rc<RefCell<EnvMap>>`, cập nhật dựng `Env`/GC/tests; semantics giữ nguyên, VM không đổi; đo A/B interp listbench47 −12,35%, listbench_orig −12,50%, showbench46 −8,63%, jsonfloatbench46 −2,60%, opt-bench −4,76% (`ST-1574`, `ADR-078`). Chi tiết/non-goal: [`vi/nang-cap-0.46-len-0.47.md`](vi/nang-cap-0.46-len-0.47.md).

Bản phát hành trước là **`v0.46.0`** (2026-12-26, `VD-1116`; `API-STD = 665/35` **không đổi API** so với `v0.45.0`). `v0.46.0` là bản **kiến trúc & hiệu năng định dạng `Show`/JSON** (không đổi API/ABI/format, không `vis migrate`): `Value::show_into` dùng các hàm `show_*_into` ghi trực tiếp buffer cho char/float/size/duration/percent/bytes; thêm `json::float_json_into` + `Enc::so_float`; VM `fast_interp` dùng `show_char_into`/`show_into`; Show/JSON byte-identical; đo A/B showbench VM −20,30%/interp −10,48%, jsonfloatbench VM −15,03%/interp −14,07% (`ST-1571`, `ADR-077`). Chi tiết/non-goal: [`vi/nang-cap-0.45-len-0.46.md`](vi/nang-cap-0.45-len-0.46.md).

Bản phát hành trước là **`v0.45.0`** (2026-12-26, `VD-1114`; `API-STD = 665/35` **không đổi API** so với `v0.44.0`). `v0.45.0` là bản **kiến trúc & hiệu năng nội suy** (không đổi API/ABI/format, không `vis migrate`): công khai `Value::show_into`, interpreter frame/sync nối trực tiếp buffer (`push_str`/`show_into`) thay `format!` mỗi mảnh/`v.show()` tạm; Show byte-identical, VM `fast_interp` không đổi; đo A/B interp 567 → 530 ms (−6,53%) (`ST-1568`, `ADR-076`). Chi tiết/non-goal: [`vi/nang-cap-0.44-len-0.45.md`](vi/nang-cap-0.44-len-0.45.md).

Bản phát hành trước là **`v0.44.0`** (2026-12-26, `VD-1112`; `API-STD = 665/35` **không đổi API** so với `v0.43.0`). `v0.44.0` là bản **kiến trúc & hiệu năng** refactor `stream_pull` (không đổi API/ABI/format, không `vis migrate`): tách `pull_ops(host, src, ops, span)` dùng `split_last_mut`, bỏ `enum Buoc` và clone callback/`Rc` mỗi phần tử; giữ nguyên ngữ nghĩa lười/`ST-1409`/trap/reentry; đo A/B streambench VM −3,31%, interp −2,85% (`ST-1565`, `ADR-075`). Chi tiết/non-goal: [`vi/nang-cap-0.43-len-0.44.md`](vi/nang-cap-0.43-len-0.44.md).

Bản phát hành trước là **`v0.43.0`** (2026-12-26, `VD-1110`; `API-STD = 665/35`; lịch sử `v0.42.0`: `663/35`). `v0.43.0` là bản **`bytes.chunks_exact`/`bytes.rchunks`** additive (không phá vỡ tương thích, không `vis migrate`): 2 hàm chia khối trên `bytes` — `chunks_exact(data, size) -> list[bytes]` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size > len` ⇒ `[]`; `floor(len/size)` khối liên tiếp dài đúng `size`, bỏ dư cuối; đúng `slice::chunks_exact`), `rchunks(data, size) -> list[bytes]` (`size <= 0` trap `VS0501`; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; chia phải→trái, khối đầu bên trái có thể ngắn hơn; đúng `slice::rchunks`); vượt `MAX_LIST_ELEMS` trap; byte nhị phân thật, không kênh lỗi, không trần mới (`ST-1562`, `ADR-074`). Chi tiết/non-goal: [`vi/nang-cap-0.42-len-0.43.md`](vi/nang-cap-0.42-len-0.43.md).

Bản phát hành trước là **`v0.42.0`** (2026-12-26, `VD-1108`; `API-STD = 663/35`; lịch sử `v0.41.0`: `661/35`). `v0.42.0` là bản **`bytes.chunks`/`bytes.windows`** additive (không phá vỡ tương thích, không `vis migrate`): 2 hàm chia khối/cửa sổ trượt trên `bytes` — `chunks(data, size) -> list[bytes]` (`size <= 0` trap `VS0501` nêu tên hàm; rỗng ⇒ `[]`; `size >= len` ⇒ `[data]`; khối liên tiếp dài `size`, khối cuối ngắn hơn; đúng `slice::chunks`), `windows(data, size) -> list[bytes]` (`size <= 0` trap `VS0501`; `size > len` ⇒ `[]`; cửa sổ trượt chồng nhau trái→phải; đúng `slice::windows`); vượt `MAX_LIST_ELEMS` trap; byte nhị phân thật, không kênh lỗi, không trần mới (`ST-1559`, `ADR-073`). Chi tiết/non-goal: [`vi/nang-cap-0.41-len-0.42.md`](vi/nang-cap-0.41-len-0.42.md).

Bản phát hành trước là **`v0.41.0`** (2026-12-26, `VD-1106`; `API-STD = 661/35`; lịch sử `v0.40.0`: `657/35`). `v0.41.0` là bản **`bytes.remove_prefix`/`remove_suffix`/`strip_prefix`/`strip_suffix`** additive (không phá vỡ tương thích, không `vis migrate`): 4 hàm tiền tố/hậu tố trên `bytes` — `remove_prefix`/`remove_suffix` (khớp ⇒ còn lại; không khớp/rỗng ⇒ nguyên; không lỗi), `strip_prefix`/`strip_suffix` (`bytes?`: `Some(phần còn lại)`/`None`; rỗng ⇒ `Some(data)`); đơn vị byte, nhị phân thật, không trần mới (`ST-1556`, `ADR-072`). Chi tiết/non-goal: [`vi/nang-cap-0.40-len-0.41.md`](vi/nang-cap-0.40-len-0.41.md).

Bản phát hành trước là **`v0.40.0`** (2026-12-26, `VD-1104`; `API-STD = 657/35`; lịch sử `v0.39.0`: `654/35`). `v0.40.0` là bản **`bytes.is_empty`/`repeat`/`reverse`** additive (không phá vỡ tương thích, không `vis migrate`): `is_empty` (rỗng ⇔ true), `repeat(bytes, n)` (`n < 0` trap `VS0501`; rỗng ⇒ `b""` mọi `n >= 0`; vượt `MAX_BYTES` trap; quy ước `str.repeat`), `reverse` (đảo thứ tự byte, nhị phân thật); không kênh lỗi, không trần mới (`ST-1553`, `ADR-071`). Chi tiết/non-goal: [`vi/nang-cap-0.39-len-0.40.md`](vi/nang-cap-0.39-len-0.40.md).

Bản phát hành trước là **`v0.39.0`** (2026-12-25, `VD-1102`; `API-STD = 654/35`; lịch sử `v0.38.0`: `648/35`). `v0.39.0` là bản **`bytes.is_ascii_*` lớp phân loại** additive (không phá vỡ tương thích, không `vis migrate`): thêm 6 vị từ phân loại ASCII trên `bytes` — `is_ascii_hexdigit`, `is_ascii_lowercase`, `is_ascii_uppercase`, `is_ascii_control`, `is_ascii_graphic`, `is_ascii_punctuation` (không rỗng, mọi byte thuộc nhóm; Rust `u8::is_ascii_*`); nhị phân thật, không kênh lỗi, không trần mới (`ST-1550`, `ADR-070`). Chi tiết/non-goal: [`vi/nang-cap-0.38-len-0.39.md`](vi/nang-cap-0.38-len-0.39.md).

Bản phát hành trước là **`v0.38.0`** (2026-12-25, `VD-1100`; `API-STD = 648/35`; lịch sử `v0.37.0`: `643/35`). `v0.38.0` là bản **`bytes.is_ascii*`** additive (không phá vỡ tương thích, không `vis migrate`): 5 vị từ ASCII trên `bytes` — `is_ascii` (mọi byte `< 0x80`; rỗng ⇒ `true`), `is_ascii_digit`/`is_ascii_alphabetic`/`is_ascii_alphanumeric`/`is_ascii_whitespace` (không rỗng, mọi byte thuộc nhóm; Rust `u8::is_ascii_*`, whitespace không gồm VT 0x0B; khớp `str.is_ascii*`); nhị phân thật, không kênh lỗi, không trần mới (`ST-1547`, `ADR-069`). Chi tiết/non-goal: [`vi/nang-cap-0.37-len-0.38.md`](vi/nang-cap-0.37-len-0.38.md).

Bản phát hành trước là **`v0.37.0`** (2026-12-25, `VD-1098`; `API-STD = 643/35`; lịch sử `v0.36.0`: `642/35`). `v0.37.0` là bản **`bytes.split_terminator`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.split_terminator(data, sep) -> list[bytes]` (tách trái→phải theo khớp không chồng, bỏ phần rỗng cuối khi `data` kết thúc bằng `sep`; Rust `str::split_terminator` trên byte; `sep` rỗng theo bảng Rust; vượt `MAX_LIST_ELEMS` trap); nhị phân thật, không kênh lỗi, không trần mới (`ST-1544`, `ADR-068`). Chi tiết/non-goal: [`vi/nang-cap-0.36-len-0.37.md`](vi/nang-cap-0.36-len-0.37.md).

Bản phát hành trước là **`v0.36.0`** (2026-12-25, `VD-1096`; `API-STD = 642/35`; lịch sử `v0.35.0`: `641/35`). `v0.36.0` là bản **`bytes.split_inclusive`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.split_inclusive(data, sep) -> list[bytes]` (tách trái→phải theo khớp không chồng, giữ `sep` cuối mỗi phần trừ phần cuối; giống Rust `str::split_inclusive` trên byte; `sep` rỗng theo bảng Rust; vượt `MAX_LIST_ELEMS` trap); nhị phân thật, không kênh lỗi, không trần mới (`ST-1541`, `ADR-067`). Chi tiết/non-goal: [`vi/nang-cap-0.35-len-0.36.md`](vi/nang-cap-0.35-len-0.36.md).

Bản phát hành trước là **`v0.35.0`** (2026-12-25, `VD-1094`; `API-STD = 641/35`; lịch sử `v0.34.0`: `640/35`). `v0.35.0` là bản **`bytes.rsplitn`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.rsplitn(data, sep, n) -> list[bytes]` (tách phải→trái tối đa `n` phần, trả thứ tự phải→trái theo Rust `str::rsplitn` trên byte; `sep` rỗng theo bảng Rust; `n < 0` trap `VS0501` nêu tên hàm; `n=0` ⇒ `[]`; `n=1` ⇒ `[data]`; vượt `MAX_LIST_ELEMS` trap); không cấp phát thừa, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1538`, `ADR-066`). Chi tiết/non-goal: [`vi/nang-cap-0.34-len-0.35.md`](vi/nang-cap-0.34-len-0.35.md).

Bản phát hành trước là **`v0.34.0`** (2026-12-25, `VD-1092`; `API-STD = 640/35`; lịch sử `v0.33.0`: `639/35`). `v0.34.0` là bản **`bytes.count_ignore_ascii_case`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.count_ignore_ascii_case(data, needle) -> int` (số lần xuất hiện không chồng trái→phải theo `eq_ignore_ascii_case`; `needle` rỗng ⇒ `len(data)+1`, `b""` ⇒ `1`; không khớp/dài hơn ⇒ `0`); không cấp phát, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1535`, `ADR-065`). Chi tiết/non-goal: [`vi/nang-cap-0.33-len-0.34.md`](vi/nang-cap-0.33-len-0.34.md).

Bản phát hành trước là **`v0.33.0`** (2026-12-25, `VD-1090`; `API-STD = 639/35`; lịch sử `v0.32.0`: `637/35`). `v0.33.0` là bản **`bytes.find_ignore_ascii_case`/`contains_ignore_ascii_case`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.find_ignore_ascii_case(data, needle) -> int?` (vị trí byte đầu tiên theo `eq_ignore_ascii_case`; `needle` rỗng ⇒ `Some(0)`; dài hơn/không khớp ⇒ `None`) và `bytes.contains_ignore_ascii_case(data, needle) -> bool` (`needle` rỗng ⇒ `true`); không cấp phát, không kênh lỗi, không trần mới, nhị phân thật kể cả `0x00`/`0x80..=0xFF` (`ST-1532`, `ADR-064`). Chi tiết/non-goal: [`vi/nang-cap-0.32-len-0.33.md`](vi/nang-cap-0.32-len-0.33.md).

Bản phát hành trước là **`v0.32.0`** (2026-12-25, `VD-1088`; `API-STD = 637/35`; lịch sử `v0.31.0`: `635/35`). `v0.32.0` là bản **`bytes.starts_with_ignore_ascii_case`/`ends_with_ignore_ascii_case`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.starts_with_ignore_ascii_case(data, prefix) -> bool` và `bytes.ends_with_ignore_ascii_case(data, suffix) -> bool` (so khớp đầu/cuối theo `eq_ignore_ascii_case`, hạ `A-Z`/`a-z`; byte khác giống hệt kể cả `0x00`/`0x80..=0xFF`; prefix/suffix rỗng ⇒ `true`; tuyến tính, không cấp phát, không kênh lỗi, không trần mới; `ST-1529`, `ADR-063`). Chi tiết/non-goal: [`vi/nang-cap-0.31-len-0.32.md`](vi/nang-cap-0.31-len-0.32.md).

Bản phát hành trước là **`v0.31.0`** (2026-12-25, `VD-1086`; `API-STD = 635/35`; lịch sử `v0.30.0`: `632/35`). `v0.31.0` là bản **`bytes.eq_ignore_ascii_case`/`to_ascii_lowercase`/`to_ascii_uppercase`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.eq_ignore_ascii_case(a, b) -> bool` (cùng độ dài, hạ ASCII `A-Z`/`a-z` rồi so khớp; byte khác phải giống hệt kể cả `0x00`/`0x80..=0xFF`), `bytes.to_ascii_lowercase(data) -> bytes` (`A-Z` → `a-z`), `bytes.to_ascii_uppercase(data) -> bytes` (`a-z` → `A-Z`); chỉ chữ cái ASCII đổi, tuyến tính, không kênh lỗi, không trần mới (`ST-1526`, `ADR-062`). Chi tiết/non-goal: [`vi/nang-cap-0.30-len-0.31.md`](vi/nang-cap-0.30-len-0.31.md).

Bản phát hành trước là **`v0.30.0`** (2026-12-25, `VD-1084`; `API-STD = 632/35`; lịch sử `v0.29.0`: `630/35`). `v0.30.0` là bản **`bytes.splitn`/`bytes.replace_n`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.splitn(data, sep, n) -> list[bytes]` (tối đa `n` phần, phần cuối giữ nguyên kể cả sep chưa dùng; `sep` rỗng theo bảng Rust `str::splitn` trên byte; `n < 0` trap `VS0501`; trần `MAX_LIST_ELEMS`) và `bytes.replace_n(data, old, new, n) -> bytes` (thay tối đa `n` lần khớp không chồng; `old` rỗng theo bảng Rust `replacen` trên byte; `n < 0` trap `VS0501`; trần `MAX_BYTES`); tuyến tính, nhị phân thật kể cả `0x00`/`0xFF` (`ST-1523`, `ADR-061`). Chi tiết/non-goal: [`vi/nang-cap-0.29-len-0.30.md`](vi/nang-cap-0.29-len-0.30.md).

Bản phát hành trước là **`v0.29.0`** (2026-12-25, `VD-1082`; `API-STD = 630/35`; lịch sử `v0.28.0`: `627/35`). `v0.29.0` là bản **`bytes.trim_ascii`/`trim_ascii_start`/`trim_ascii_end`** additive (không phá vỡ tương thích, không `vis migrate`): bỏ khoảng trắng ASCII đúng tập Rust `u8::is_ascii_whitespace` (space/TAB/LF/FF/CR; không gồm `0x0B`/`0x00`/`0x85`/`0xA0`/≥`0x80`) ở đầu+cuối/đầu/cuối; tuyến tính, nhị phân thật, không kênh lỗi, không trần mới (`ST-1520`, `ADR-060`). Chi tiết/non-goal: [`vi/nang-cap-0.28-len-0.29.md`](vi/nang-cap-0.28-len-0.29.md).

Bản phát hành trước là **`v0.28.0`** (2026-12-25, `VD-1080`; `API-STD = 627/35`; lịch sử `v0.27.0`: `624/35`). `v0.28.0` là bản **`bytes.trim_matches`/`trim_start_matches`/`trim_end_matches`** additive (không phá vỡ tương thích, không `vis migrate`): cắt lặp `pattern` dãy byte ở đầu/cuối (`pattern` rỗng ⇒ nguyên `data`; không khớp/pattern dài hơn ⇒ nguyên `data`; `trim_matches` bỏ đầu trước rồi cuối phần còn lại, không cắt chồng `b"aaa"`/`b"aa"` ⇒ `b"a"`, `b"ababa"`/`b"aba"` ⇒ `b"ba"`); tuyến tính, nhị phân thật kể cả `0x00`/`0xFF` (`ST-1517`, `ADR-059`). Chi tiết/non-goal: [`vi/nang-cap-0.27-len-0.28.md`](vi/nang-cap-0.27-len-0.28.md).

Bản phát hành trước là **`v0.27.0`** (2026-12-25, `VD-1078`; `API-STD = 624/35`; lịch sử `v0.26.0`: `621/35`). `v0.27.0` là bản **`bytes.last_index_of`/`contains`/`count`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.last_index_of` (vị trí byte cuối; `needle` rỗng ⇒ `Some(len)`; chồng lấn cho phép), `bytes.contains` (dãy con; `needle` rỗng ⇒ `true`), `bytes.count` (không chồng trái→phải; `needle` rỗng ⇒ `len+1`, `b""` ⇒ `1`); không cấp phát, nhị phân thật kể cả `0x00`/`0xFF` (`ST-1514`, `ADR-058`). Chi tiết/non-goal: [`vi/nang-cap-0.26-len-0.27.md`](vi/nang-cap-0.26-len-0.27.md).

Bản phát hành trước là **`v0.26.0`** (2026-12-25, `VD-1076`; `API-STD = 621/35`; lịch sử `v0.25.0`: `618/35`). `v0.26.0` là bản **`bytes.trim`/`trim_start`/`trim_end`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.trim` (bỏ mọi byte ở đầu/cuối có trong tập byte `cutset`), `bytes.trim_start`/`trim_end` (chỉ đầu/cuối; `cutset` rỗng ⇒ nguyên `data`; bảng tra 256 byte, nhị phân thật kể cả `0x00`/`0xFF`; ba hàm không kênh lỗi, không cần trần tài nguyên mới) (`ST-1511`, `ADR-057`). Chi tiết/non-goal: [`vi/nang-cap-0.25-len-0.26.md`](vi/nang-cap-0.25-len-0.26.md).

Bản phát hành trước là **`v0.25.0`** (2026-12-25, `VD-1074`; `API-STD = 618/35`; lịch sử `v0.24.0`: `615/35`). `v0.25.0` là bản **`bytes.rsplit`/`replace_first`/`replace_last`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.rsplit` (phải→trái thứ tự ngược), `bytes.replace_first`/`replace_last` (thay lần khớp đầu/cuối; `old` rỗng chèn đầu/nối cuối) (`ST-1508`, `ADR-056`). Chi tiết/non-goal: [`vi/nang-cap-0.24-len-0.25.md`](vi/nang-cap-0.24-len-0.25.md).

Bản phát hành trước là **`v0.24.0`** (2026-12-25, `VD-1072`; `API-STD = 615/35`; lịch sử `v0.23.0`: `612/35`). `v0.24.0` là bản **`bytes.join`/`split_once`/`rsplit_once`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.join(list[bytes], bytes) -> bytes`, `bytes.split_once(bytes, bytes) -> list[bytes]?`, `bytes.rsplit_once(bytes, bytes) -> list[bytes]?` (`ST-1505`, `ADR-055`; nối rỗng ⇒ `b""`, vượt `MAX_BYTES` ⇒ trap; tách một lần đầu/cuối theo nghĩa Rust). Chi tiết/non-goal: [`vi/nang-cap-0.23-len-0.24.md`](vi/nang-cap-0.23-len-0.24.md).

Bản phát hành trước là **`v0.23.0`** (2026-12-25, `VD-1070`; `API-STD = 612/35`; lịch sử `v0.22.0`: `610/35`). `v0.23.0` là bản **`bytes.split`/`bytes.replace`** additive (không phá vỡ tương thích, không `vis migrate`): `bytes.split`/`bytes.replace` (`ST-1502`, `ADR-054`) tách/thay nhị phân không chồng, giữ phần rỗng; `sep`/`old` rỗng theo quy ước `str`; vượt `MAX_LIST_ELEMS`/`MAX_BYTES` ⇒ trap tài nguyên. Chi tiết/non-goal: [`vi/nang-cap-0.22-len-0.23.md`](vi/nang-cap-0.22-len-0.23.md).

Bản phát hành trước là **`v0.22.0`** (2026-12-25, `VD-1068`; `API-STD = 610/35`; lịch sử `v0.21.0`: `608/35`). `v0.22.0` là bản **Base64 URL-safe cho `str`** additive (không phá vỡ tương thích, không `vis migrate`): `base64.encode_url_str`/`decode_url_str` (`ST-1499`, `ADR-053`) URL-safe không padding cho UTF-8 bytes của `str`, `decode_url_str` cùng lỗi `decode_url` rồi kiểm UTF-8 nghiêm ngặt (byte không phải UTF-8 ⇒ `Err(Error)` dữ liệu). Chi tiết/non-goal: [`vi/nang-cap-0.21-len-0.22.md`](vi/nang-cap-0.21-len-0.22.md).

Bản phát hành trước là **`v0.21.0`** (2026-12-25, `VD-1056`/`VD-1066`/`VD-1067`; `API-STD = 608/35`; lịch sử `v0.20.0`: `605/35`), bản **Mức nén `std/compress`** additive: `compress.gzip_encode_level`/`zlib_encode_level`/`deflate_encode_level` (`ST-1496`, `ADR-052`) mức `0..=9` (`6` khớp `*_encode`, ngoài khoảng ⇒ `Err(Error)` dữ liệu). Chi tiết/non-goal: [`vi/nang-cap-0.20-len-0.21.md`](vi/nang-cap-0.20-len-0.21.md).

Bản phát hành trước là **`v0.20.0`** (2026-12-25, `VD-1056`/`VD-1064`/`VD-1065`; `API-STD = 605/35`; lịch sử `v0.19.0`: `603/35`), bản **DEFLATE thô RFC 1951** additive: `compress.deflate_encode`/`deflate_decode` (`ST-1493`, `ADR-051`) DEFLATE thô không header/checksum, trần giải nén 64 MiB chống zip-bomb, dữ liệu hỏng/vượt trần ⇒ `Err(Error)` dữ liệu; thêm mẫu deflate vào fuzz decoder runtime. Chi tiết/non-goal: [`vi/nang-cap-0.19-len-0.20.md`](vi/nang-cap-0.19-len-0.20.md).

Bản phát hành trước là **`v0.19.0`** (2026-12-25, `VD-1056`/`VD-1062`/`VD-1063`; `API-STD = 603/35`; lịch sử `v0.18.0`: `601/35`), bản **Base64 URL-safe bytes & tối ưu mã hoá** additive: `base64.encode_url_bytes`/`decode_url_bytes` (`ST-1489`, `ADR-050`) URL-safe không padding cho `bytes`; tối ưu mã hoá `base64`/`hex` (`ST-1490`) giữ nguyên output/lỗi/vị trí. Chi tiết/non-goal: [`vi/nang-cap-0.18-len-0.19.md`](vi/nang-cap-0.18-len-0.19.md).

Bản phát hành trước là **`v0.18.0`** (2026-12-25, `VD-1056`/`VD-1060`/`VD-1061`; `API-STD = 601/35`; lịch sử `v0.17.0`: `599/35`), bản **HTTP response bytes & tối ưu base64** additive: `http.get_resp_bytes`/`http.get_resp_bytes_timeout` (`ST-1485`, `ADR-049`) GET nhị phân trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho **mọi mã HTTP**, không tự theo redirect, gzip 2xx, cookie jar; HTTP/1.1 + HTTP/2 sync và frame async reactor (`HinhDang::DayDuBytes`, cap fail-closed, không fallback blocking); giải mã `std/base64` dùng bảng tra 256 byte (`ST-1486`, A/B ~−76%). Chi tiết/non-goal: [`vi/nang-cap-0.17-len-0.18.md`](vi/nang-cap-0.17-len-0.18.md).

Bản phát hành trước là **`v0.17.0`** (2026-12-25, `VD-1056`/`VD-1058`/`VD-1059`; `API-STD = 599/35`; lịch sử `v0.16.0`: `597/35`), bản **HTTP request bytes** additive: `http.request_bytes`/`http.request_bytes_timeout` nhận thân request nhị phân `bytes` (trần 8 MiB), trả `Result[HttpRespBytes, Error]` map `{status, headers, body: bytes}` cho **mọi mã HTTP**, không tự theo redirect; HTTP/1.1 + HTTP/2 sync (`NetHost::http2_request`) và frame async reactor (`HinhDang::DayDuBytes`, cap fail-closed, không fallback blocking); lỗi `Err(Error)` `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`; cookie jar; gzip 2xx. Chi tiết/non-goal: [`vi/nang-cap-0.16-len-0.17.md`](vi/nang-cap-0.16-len-0.17.md).

Bản phát hành trước là **`v0.16.0`** (2026-12-25, `VD-1056`/`VD-1057`; `API-STD = 597/35`; lịch sử `v0.15.0`: `594/35`), bản **HTTP nhị phân/multipart, hiệu năng & hardening** additive: `http.get_bytes`/`http.get_bytes_timeout` (GET nhị phân giữ nguyên byte, sync + frame async reactor, redirect ≤5, cookie jar, gzip, trần 8 MiB, lỗi sync≡async); `http.parse_multipart` văn bản UTF-8 (`filename*` RFC 5987, obs-fold, chặn CTL header); tối ưu `stream.fold` VM (`Host::call_2` + `TinyLambda`), `json.get_path*`, `toml.decode`, `toml.encode`; sửa 2 lỗi INI (NUL, quote `'`); `vis lint --fix` xoá `L003 unused-import` đơn dòng; `vis-state-check` khoá hằng đóng băng `VBC1`/plugin ABI/lock. Chi tiết/non-goal: [`vi/nang-cap-0.15-len-0.16.md`](vi/nang-cap-0.15-len-0.16.md).

Bản phát hành trước nữa là **`v0.15.0`** (2026-12-21, `VD-1040`/`VD-1041`; `API-STD = 594/35`; lịch sử `v0.14.0`: `565/34`), bản **hardening & production readiness** additive: `select:` kênh/task/timer/else/guard, `Error.kind`/`code`/context, `std/sync` 26 hàm closure-scoped, `defer` LIFO khi trap, Drop lặp + `CycleTracker` `ref`, stream `zip`/`try_*`/`flat_map`, `VIS_SSRF_GUARD`, HTTP SSE/drain/poll thích nghi/tín hiệu + huỷ hợp tác, plugin ABI v3 cưỡng chế runtime `fuel`/`memory_max` + stress 100 plugin, profile/REPL/bench/fmt/lint/test fixture/wasm. Chi tiết/non-goal: [`vi/nang-cap-0.14-len-0.15.md`](vi/nang-cap-0.14-len-0.15.md).

Bản phát hành **`v0.14.0`** (lịch sử) (2026-12-19, `VD-1010`/`VD-1011`; `API-STD = 565/34`; lịch sử `v0.13.0`: `502/34`), bổ sung bộ kiểu thời gian hạng nhất:

- **7 kiểu dựng sẵn** (`Value::Time(Rc<TimeValue>)`, `size_of::<Value>() == 32`): `Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`; độ chính xác mili-giây, lịch proleptic Gregorian năm `0000..=9999`, offset cố định `±23:59`; so sánh `==`/`!=`, `cmp`/`hash`, `show`/`str`, gửi được sang worker (`SendValue::Time`); gán sai kiểu ⇒ `VS0412`.
- **`std/time` thêm 63 hàm** (tổng 85): nhóm `Instant` 6, `DateTime` 10, `TimeZone` 6, `ZonedDateTime` 13, `PlainDate` 9, `PlainTime` 8, `PlainDateTime` 11 — dựng/parse/format/đổi kiểu/số học; method sugar `time_method_alias` (ví dụ `d.format()`, `i.epoch_ms()`, `p.in_zone(z, "reject")`), tyck ≡ runtime.
- **DST gap/fold tường minh**: `zoned_from_plain(pdt, zone, policy)` nhận `reject|earlier|later|compatible`; gap `earlier` = mốc sớm nhất, `later`/`compatible` = mốc muộn nhất; fold `earlier`/`compatible` = mốc sớm nhất, `later` = mốc muộn nhất; `reject` ⇒ `Err`; `zoned_start_of_day` dùng `compatible`.
- **tzdb IANA**: provider hệ thống (`/usr/share/zoneinfo`, `VIS_TZDIR`/`TZDIR` tuyệt đối, TZif v1–v4) + **fallback nhúng 33 múi giờ phổ biến** trên target native; WASM không nhúng bảng tzdb (ngân sách gzip 1,90 MiB, cảnh báo 1,80 MiB; `ST-1403` hiện 1.335.798 B), dùng UTC/offset cố định/`VIS_TZDIR`.
- **TOML local date/time/local date-time**: decode/encode thành chuỗi canonical trong `Json.Str`, giữ phân số tới 9 chữ số; encode không quote nếu hợp lệ.

**Giới hạn/non-goal `v0.14.0`:** chỉ 7 kiểu trên (không phải toàn bộ Temporal), mili-giây (không nano), năm `0000..=9999`, chỉ lịch Gregorian, chưa có format tuỳ biến cho kiểu mới; `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `DateTime` không lưu dấu `-00:00`; parser TZif vẫn subset (footer POSIX TZ cơ bản); bảng nhúng chỉ 33 múi giờ (native), WASM thiếu tzdb ⇒ `Err`; `sleep_ms` vẫn đồng bộ. Các hạng mục hardening/đồng thời/HTTP/plugin runtime trong kế hoạch `0.14.0` rộng hơn (`KE-HOACH-0.14.0.md`) **chưa làm** trong bản này; soak 24h/fuzz 8h chưa chạy trên bản phát hành. Không tuyên bố hoàn tất đóng băng dài hạn hay tag `1.0.0`. Chi tiết: [`vi/nang-cap-0.13-len-0.14.md`](vi/nang-cap-0.13-len-0.14.md).

### 1.2 Lịch sử phạm vi `v0.13.0` đã phát hành (2026-12-19)

Bản `v0.13.0` (2026-12-19, `VD-1008`; `API-STD = 502/34`; lịch sử `v0.12.0`: `461/29`) đã phát hành: `ref[T]`/`weak[T]` thật (`ST-1369`), `defer` (`ST-1370`), `vis lint` (`ST-1371`), REPL trạng thái/`:load`/top-level `await` (`ST-1372`), `std/text`+`std/compress` (`ST-1373`), LSP auto-import (`ST-1374`), `time` RFC 3339 + `toml` offset date-time (`ST-1375`), `std/coll`+`std/testing` (`ST-1376`), `vis test` JUnit (`ST-1377`), `vis check --format text|json|sarif` (`ST-1378`), `net` UDP/DNS (`ST-1379`), `std/shell` (`ST-1380`), `crypto.blake3*` (`ST-1382`), snapshot `.snap` (`ST-1383`), plugin ABI v3 (`ST-1384`), `time.zone_offset`/`time.format_rfc3339_zone` (`ST-1385`), adapter lười `stream[T]` (`ST-1386`, 20 phương thức), cưỡng chế `cap[Env]`/`cap[Term]` (`ST-1387`), derives `Default`/`Ord`/`Hash` (`ST-1388`), `vis run --profile` (`ST-1390`); breaking có kiểm soát (`ref(expr)` bỏ identity cũ), không `vis migrate`. Non-goal của `v0.13.0` gồm `Future[T]`/`Iterator[T]`/`select {}`/`std/sync`, HTTP server sản xuất, named args std, `@cfg`, `Decimal`, DAP/coverage; các kiểu thời gian hạng nhất nay đã có trong `v0.14.0`.

> **Trong `v0.7.0` (2026-12-15)**: gom trọn Pha 4A/4B/5 (`ST-868..880d`, đóng `R175..R181`):
> Module v2.1 dùng `/` thống nhất (`std/fs`, `pkg/...`, `./...`, `../...`), hệ 3 mức tầm nhìn
> `private`/`pub(pkg)`/`pub` thay `pub(test)` (**bỏ `pub(test)`** — `VS0201`), facade `pub use`/`pub from`,
> **khoá cổng `entry`** cho `use pkg/<alias>/<đường-dẫn>` (Phương án A), thư viện chuẩn 420/27 → **457/29**
> (+37 hàm: `fs.*_raw`/stream/`temp_*`, `proc.run_out`/`spawn`, `std/bit`, `std/term`, `bytes` endian,
> `sqlite.transaction`/`as_bool`/`row_map`, `time.monotonic_ns`, `assert_eq`/`assert_ne`/`assert_err`,
> `bench fn`/`vis bench`), mã chẩn đoán 57 → **59**, hệ sinh thái gói `vis.toml` đơn nhất + `vis.lock` v4
> + `$VIS_HOME` Atomic Store + `visup` v2 kênh `visup-channel2`. Chi tiết từng đợt ở `CHANGELOG.md`.
>
> **Trong `v0.6.0` (2026-12-14)**: `API-STD = 420/27` (thêm `http.resp_bytes`), `API-CODES = 57`,
> Async v2 (HTTP server đa kết nối, HTTP async đủ method, timer hợp tác, `scope:` có cấu trúc,
> `spawn` closure, `async trait`, `spawn d.m()` trên `dyn Trait`), Pha 7 hiệu năng VM/Runtime
> (`ST-857..861`, 7/12 bài benchmark thắng Python runtime) và `vis.lock`/`manifest.json` cũ.
> **Trong `v0.5.1`/`v0.5.0` (2026-12-14/2026-12-13)**: `API-STD = 419/27` (`list.min_max`,
> `map.values_sorted`, `list.dedup`, `fs.replace`, `str.escape_html`, `http.json`, `time.parse_with`,
> `http.serve`/`serve_once`/`resp`, `crypto.random_*`, `proc.pid`/`exit`, `map.from_entries`, …).

## 2. Hợp đồng ngôn ngữ & an toàn

- **Kiểu/cú pháp lõi**: `int`/`float`/`bool`/`str`/`()`/`list[T]`/`map[K,V]`/`set[T]`/`Option`/`Result`/`Error`/`Span`/`chan[T]`/`stream[T]`/`dyn Trait` theo `SPEC.md`/`SPEC-lex.md`.
- **`set[T]`**: literal `set{...}`, 13 phương thức lõi (`len`, `is_empty`, `has`, `add`, `remove`, `union`, `intersect`, `diff`, `symmetric_diff`, `is_subset`, `is_superset`, `to_list`, `stream`).
- **`std/sync` (`ST-1418`..`ST-1424`, `0.15-2B`)**: 26 hàm — `AtomicInt`/`AtomicBool` (12 hàm `new/load/store/add/sub/swap/cas` với `Ordering::SeqCst`, `store` trả giá trị cũ) + closure-scoped `Mutex` (`mutex_new`/`mutex_with`), `RwLock` (`rwlock_new`/`rwlock_read`/`rwlock_write`), `Once` (`once_new`/`once_with`, lỗi reset để thử lại, `Result[bool, Error]`), `WaitGroup` (`waitgroup_new`/`add`/`done`/`wait(timeout_ms)`, đếm không âm, trả `Result[int/bool, Error]`, không treo vô hạn), `Semaphore` (`semaphore_new(n) -> Result[Semaphore, Error]`, `semaphore_available(s) -> int`, `semaphore_with(s, timeout_ms, f) -> Result[T, Error]`, permit RAII, timeout không treo vô hạn, tái nhập cùng thread ⇒ `Err(Error{kind:"sync"})`); RAII nhả khi trap, không poison, tái nhập cùng thread ⇒ `Err(Error{kind:"sync"})`, callback `Pending` ⇒ trap; handle `Value::Sync(Arc<SyncHandle>)` 32B, `SendValue::Sync` xuyên worker; chưa có `Mutex[T]`/`try_with`.
- **`stream[T]`**: 22 phương thức lõi — 8 gốc (`map`, `filter_map`, `filter`, `take`, `skip`, `collect`, `count`, `first`) + 12 adapter/tiêu thụ (`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`, `fold`, `any`, `all`, `find`, `last`, `nth`) + 2 tiêu thụ lỗi (`try_collect`, `try_for_each`, `ST-1415`: `stream[Result[T, E]]` dừng sớm ở `Err`, giữ payload, không kéo tiếp), kiểu giá trị kéo lười (không có `std.stream.*` trong `API-STD`); `flat_map` callback trả `list[U]` hoặc `stream[U]` (`ST-1423`: bung lười từng phần tử, stream con dùng chung tiêu thụ một lần), `zip` không kéo thừa khi ước lượng được độ dài (`ST-1409`).
- **Derives `Default`/`Ord`/`Hash`** (`ST-1388`, `ADR-038`): `type`/`enum` concrete + generic nhận `derives Default, Ord, Hash`; `Default` sinh `T.default()`/`T.default[int]()` (primitive 0/false/""/…, container rỗng, `None`, `Result` ưu tiên `Ok(default T)`, record đủ trường, enum chọn biến thể đầu tiên dựng được; chưa có `#[default]`, generic lồng chưa dò sâu); `Ord` sinh `cmp(self, other) -> int` (-1/0/1 lexicographic theo thứ tự trường/variant, lồng list/set/map/Option/Result/record/enum); `Hash` sinh `hash(self) -> int` FNV-1a 64-bit trả int 63-bit không âm, set/map không phụ thuộc thứ tự chèn; thêm `x.cmp(y)`/`x.hash()` phổ quát và bound `[T: Ord]`/`[T: Hash]`, impl người dùng thắng derives; `float`/`fn`/không so-băm được ⇒ `VS0403` `t0628`/`t0629`, `Default` lỗi `t0630`/`t0631` (derive lạ vẫn từ chối).
- **Kiểu thời gian hạng nhất (`v0.14.0`, `ST-1393`)**: `Instant`, `DateTime`, `TimeZone`, `ZonedDateTime`, `PlainDate`, `PlainTime`, `PlainDateTime`; độ chính xác mili-giây, năm `0000..=9999`, offset `±23:59`, lịch Gregorian; `DateTime` = instant + offset cố định (không phân biệt `-00:00`/`+00:00`), `ZonedDateTime` = instant + `TimeZone` + offset tính từ tzdb; `PlainDateTime.epoch_ms()`/`from_ms()` là giờ dân sự giả định UTC; `==`/`!=` theo giá trị, `cmp`/`hash`, `show`/`str`; method sugar qua `time_method_alias`; DST gap/fold policy `reject|earlier|later|compatible` tường minh; giá trị bất biến, gửi worker qua `SendValue::Time`.
- **`dyn Trait`**: dispatch tra theo tên kiểu runtime + tên method, 0 `unsafe`; chỉ phương thức đối tượng an toàn.
- **`Error`** (`ST-1417`): bản ghi dựng sẵn `{message: str, source: Error?, span: Span?, kind: str, code: str}`; `kind`/`code` máy đọc được (mặc định `"error"`/`""` khi viết dạng 3 trường hoặc literal có annot; explicit/`with` được; JSON encode có hai trường); `Result.context` kế thừa `kind`/`code` của `Error` gốc (nguồn không phải `Error` ⇒ `kind="context"`, `code=""`) và giữ chuỗi `.source` (`ST-1411`); mọi lỗi `std/*` đã gắn `kind`/`code` qua `hop_nhat_fs_ten`/`err_std` (`ST-1419`, `ST-1422`, `ST-1427`, gồm helper `crypto`/`shell`/`testing`/`time_json`/`coll` và `fs_net/dispatch.rs`), trừ lỗi do người dùng tự tạo. `Error.span` là `Span?` (Option), `AnyError` là alias của bản ghi `Error`.
- **`chan(0)`**: rendezvous; `chan(n>0)`: đệm hữu hạn. Mô hình chạy M:N `StealPool` (biến `VIS_WORKERS`), `CycleTracker` thu hồi chu trình cục bộ cho `Env`/`Chan`/`Ref` (0 `unsafe`, trial-deletion).
- **An ninh mặc định**: `--strict-caps` bật mặc định (cờ tắt tường minh `--no-strict-caps`); `NamePolicy::Strict` mặc định cho định danh.
- **Quyền `cap[...]` trong `v0.14.0`** (`ST-1387`, `ADR-039`, từ `v0.13.0`): `cap[Dir]`/`cap[File]` (root + `(write)`),
  `cap[Net]` (host + `(write)`), `cap[Proc]` (allowlist lệnh), `cap[Env]` (trần/`@ "*"` = mọi biến,
  `@ "NAME"` = đúng tên, nhiều tham số hợp allowlist; `@` chỉ nhận **str literal**, `@ p"…"` ⇒ `VS0412`),
  `cap[Term]` (không nhận `@`; `@` ⇒ `VS0412`). `env.get`/`has`/`get_or`/`require` kiểm theo tên; thiếu ⇒
  trap `VS0604` (exit 2) chỉ nêu tên biến, **không in giá trị**; `env.vars` cần ít nhất một `cap[Env]` và
  lọc theo allowlist; `env.os`/`arch` cần cap bất kỳ; `env.home_dir`/`temp_dir` cần toàn quyền hoặc
  allowlist khớp `HOME`/`USERPROFILE`/`TMPDIR`/`TMP`/`TEMP`; `env.parse` thuần không cần cap. `cap[Term]`
  cưỡng chế toàn bộ `std/term.*` và `io.is_tty`/`io.read_line`/`io.read_stdin`; `io.eprint`/`eprintln`,
  `print`/stdout, `std/log` **không** cần `cap[Term]`; `std/log`/`std/term` đọc 6 biến cấu hình nội bộ
  (`VIS_LOG_LEVEL`, `VIS_LOG_FORMAT`, `NO_COLOR`, `CLICOLOR`, `TERM`, `COLORTERM`) qua `EnvHost::get_cau_hinh`
  mà không phá hành vi; chương trình gọi `env.get("TERM")` vẫn cần `cap[Env]`. `bat=true` (mặc định
  `--strict-caps` hoặc chương trình khai ít nhất một `cap`) fail-closed kể cả khi `--no-strict-caps` đặt
  `siet=false`; `bat=false` (không khai cap nào + `--no-strict-caps`/`--audit-caps`) giữ hành vi cũ;
  `--audit-caps` chỉ ghi `[audit-caps] thiếu cap[Env]`/`cap[Term]` ra stderr, không chặn; `--grant` với
  `cap[Env]` thay allowlist/root đã khai, tên không khai ⇒ exit 2.
- **`unsafe`**: 0 trong mã nguồn sản phẩm workspace.
- **Ba mức tầm nhìn** (`ADR-033`/`VD-909`): **private** (mặc định, chỉ trong tệp), **`pub(pkg)`**
  (mọi tệp cùng gói theo `ChuSoHuu` — `Goc` của gói hiện tại hoặc `Goi`/`ThanhVien` khớp owner ổn định;
  ẩn tuyệt đối xuyên gói và qua facade), **`pub`** (mọi nơi). `pub(test)` và mọi `pub(...)` khác `pub(pkg)`
  bị từ chối bằng `VS0201` (dùng `test fn`/`bench fn` cùng tệp hoặc `pub(pkg)`). Truy cập mục không
  hiển thị ⇒ `VS0301`.
- **Đường dẫn module v2.1** (`ADR-024`/`VD-896`): `/` thống nhất (`use std/fs`, `use pkg/web/router`,
  `use ./lib/db`, `use ../lib/auth`); cú pháp cũ dùng `.` (`use std.fs`, `use pkg.foo`, `from std/math` cũ) ⇒ `VS0201`. `pub use ...`
  công khai sub-namespace chỉ chứa mục `pub` (mục private/`pub(pkg)` ⇒ `VS0301`); `pub from ... use x`
  chỉ re-export mục `pub`; `pub(pkg) use/from` mở facade nội bộ gói, mang tầm nhìn `Package`.
- **Khoá cổng `entry` cho gói phụ thuộc** (`ADR-033` Phương án A): `use pkg/<alias>` nạp thẳng `entry`
  của gói; `use pkg/<alias>/<đường-dẫn>` chỉ đi theo chuỗi binding `pub use ... as ...` mức `Public`
  khai từ `entry` (chống chu trình tối đa 16 bước ⇒ `VS0702`), không dò tệp nội bộ trên đĩa. Trượt cổng
  ⇒ `VS0301`: *“module `<đường-dẫn>` là nội bộ của gói `<alias>` — chỉ nhập qua cổng công khai `entry`
  hoặc khai `pub use` ở entry”*. Thành viên workspace chỉ dùng `../` trong chính thư mục thành viên
  (ra ngoài ⇒ `VS0701`).
- **Dev-dependencies**: `[dev-dependencies]` của `vis.toml` mở trong `vis test`/`vis bench` và tệp có
  `test fn`/`bench fn`; trong sản phẩm hoặc `vis run`/`vis check` bị chặn `VS0301`. Gói phantom (không
  khai trong `vis.toml`) bị chặn `VS0706`.

## 3. Hợp đồng gói & phân phối

- **Manifest duy nhất**: `vis.toml` (`[package] name/version/entry/license/description/include/exclude`,
  `[toolchain] vis`, `[dependencies]`/`[dev-dependencies]` với nguồn `path`/`url`/`github:`/`version`,
  `[caps]`, `[trust]`, `[diagnostics]`, `[workspace]` + `[workspace.dependencies]`); parser thuần Rust,
  0 dep ngoài mới, SemVer chặt 3 thành phần. Không còn `manifest.json`.
- **Khoá `vis.lock` v4** (`LOCK_PHIEN_BAN = 4`): TOML gọn không `files[]`, `[root]` + `deps = ["alias = name@ver"]`,
  `entry`, `archive_sha256`, `tree_sha256`, `sig`; giải **MVS Multi-Major** (cùng compat chọn bản nhỏ nhất
  không yanked, khác major cùng tồn tại); từ chối lock v1/v2/v3/JSON; ghi 2 lần byte-identical;
  xác minh Ed25519 + Checksum DB (`sumdb.rs`) fail-closed (`VS0708`).
- **Bốn nguồn gói**: `path` (đọc live, 0 copy), `url` `.tar.gz`, `github:owner/repo@tag` (tự strip một
  thư mục gốc, ghim `archive_sha256`/`tree_sha256`), **Sparse Index** `vispkg-sparse2` (HTTPS hoặc cục bộ,
  `ETag`/304, cache `$VIS_HOME/cache/index`, archive `.tar.gz` cache bộ nhớ đệm).
- **`$VIS_HOME` Atomic Store**: gốc duy nhất `$VIS_HOME` (mặc định `~/.vis`, bỏ `VISUP_HOME`/`~/.visup`),
  Global Store bất biến ghi nguyên tử (`tmp/ -> rename` + `.vis-tree.sha256` + read-only).
- **CLI gói cấp 1**: `vis add`, `vis remove`, `vis sync`, `vis update`; entry-point trùng
  `vis install` và `vis pkg add|remove|install|sync|update` **đã gỡ ở 0.8** (báo lỗi rõ, exit 2);
  `vis add/remove` cập nhật nguyên tử `vis.toml` +
  `vis.lock` (rollback `vis.toml` khi lỗi); `add`/`remove`/`update` từ chối `--locked`/`--frozen` (dùng
  `vis sync`); `vis run`/`test`/`check`/`bench` **auto-sync minh bạch** (fail-closed với
  `--offline`/`--frozen`/`--locked`). Thêm `vis pkg pack|publish|vendor|outdated|verify|keygen|gc`.
- **Gói một tệp**: `vis bundle [<entry>] [-o ra.visb]` tạo bundle v2 (header `VISB` v1 `PHIEN_BAN=1`,
  payload `kind = 1` gom đồ thị nguồn cùng `vis.toml`/`vis.lock`/`vendor/<name>@<ver>/…`); `vis run <gói>.visb` chạy lại không tham số, ngoại tuyến, không
  cần `$VIS_HOME`; `--verify`/`--list` để CI kiểm/liệt kê mà không chạy.
- **Toolchain `visup` v2**: quản lý toolchain thuần `$VIS_HOME`; phân giải 5 bậc (`+spec` >
  `VIS_TOOLCHAIN` > `override` > `vis.toml [toolchain].vis` parent-walk 8 bậc dừng `.git`/HOME/gốc/symlink
  > `default`); `visup install <ver|channel>` (alias `toolchain install`), `visup update` idempotent,
  `visup check`, `visup doctor [--json]`, `visup self update`, `auto_install`/`default_registry` trong
  `settings.toml`; kênh phát hành **`visup-channel2`** gồm cả `vis` lẫn `visup` (từ chối channel1).
- **Plugin**: WASI/WASM, `v0.14.0` hỗ trợ ABI v3 (từ `v0.13.0`) (`VIS_PLUGIN_ABI_V3 = 3`) tương thích V2/V1 (lịch sử `v0.12.0`: V2
  tương thích V1); kiểm ABI bắt buộc ba lớp export/handshake/manifest, lệch/đa/thiếu/ABI lạ ⇒ `VS0501`;
  manifest v3 chỉ hợp lệ với `abi=3`, thêm `timeout_ms` (1..=120000 ms, thực thi thật trong runner),
  `memory_max` (1..=4294967296 byte, kiểm tĩnh section 5 wasm + **cưỡng chế động**: wasmtime
  `-W max-memory-size`, Python `Store.set_limits`, Node `--wasm-max-mem-pages`), `fuel` (1..=1000000000000,
  cưỡng chế động ở wasmtime/Python; **fail-closed** `VS0501` ở Node nơi không enforce được — `ST-1401`);
  cap manifest chỉ nhận `Dir|File|Net|Proc|Env|Term`; **bytes streaming chưa làm**; sandbox WASI vẫn chỉ
  trao `cap[Dir]`.
- **Thư viện chuẩn**: xem bảng §1; `v0.2.0` từng thêm `std/math`/`base64`/`env`/`io`/`rand`/`url`/`csv`/
  `regex`/`proc`/`bytes`/`toml`/`args`/`log`/`ini`/`semver` cùng helpers `json`/`list`/`str`/`fs`/`map`;
  bản `v0.7.0` giữ toàn bộ các hàm đó và bổ sung 37 hàm liệt kê ở §1, kèm `assert_eq`/`assert_ne`/`assert_err`
  (diff cấu trúc), `bench fn` + lệnh `vis bench`, và CSPRNG Windows `ring` bật mặc định ở `vis-cli`.

### 3.1 CLI (`v0.42.0`)

- `vis run`/`vis test`/`vis check`/`vis fmt`/`vis bench`/`vis doc` chạy không tham số trong dự án có
  `vis.toml` (kèm `-p <member>` cho `[workspace]`); `vis init`/`vis new` sinh `vis.toml`.
- `vis run`/`vis test` mặc định chạy **VM (+cache)**; `--interp` chọn engine thông dịch HIR
  (tham chiếu/debug). Cờ legacy `--vm` đã gỡ ở `v0.7.0` (không còn trong hợp đồng CLI).
- `vis run -e '<mã>'` chạy mã nguồn inline (không dùng cache bytecode).
- `vis run --profile <tệp>` / `--profile=<tệp>` (`ST-1390`, `ADR-040`) ghi báo cáo JSON **một dòng**
  (`schema_version:1`, `engine` = `vm`/`interp`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`,
  `stderr_bytes`, `functions[{name,calls}]` sắp byte tên; lambda `<lambda>`, bỏ tiền tố module/`$async`)
  sau khi runtime chạy; không đi với `--dry`/`--dump-bytecode`/`--dump-deps` (exit 2); cho phép
  `--interp`/`--stdin`/`-e`/`--tap`/`--time`/`--sandbox`; lặp/rỗng/thiếu ⇒ exit 2; lỗi trước runtime
  không ghi; lỗi ghi ⇒ stderr + exit 2; không đổi stdout/stderr/exit. Từ `ST-1398`: đếm đủ worker
  (`--workers > 1`) và entry async (`async fn main`).
- Công cụ phát triển trong `v0.14.0` (từ `v0.13.0`): `vis lint` L001–L005 (`--json`/`--format sarif`, `--allow`/`--deny`, `--fix` an toàn L004, cấu hình `[lint]` trong `vis.toml`); `vis check --format text|json|sarif`; `vis test --reporter tap|json|junit` (alias `--junit`, `--junit-out <tệp>`) và snapshot `.snap`/`--update-snapshots`; REPL giữ trạng thái qua `if`/`for`/biểu thức, `:load` nguyên tử, không tự chạy `fn main`, top-level `await`; LSP tách `goi_y` + code action auto-import `use std/<module>`.
- Tự định tuyến `vis <tệp.vis|.vish|.visb> [-- args…]` tương đương `vis run <tệp> [-- args…]`.
- Dòng đầu `#!...` trong script mode là chú thích `#` (shebang được bỏ qua).
- `vis repl` giữ engine interp; `:doc <receiver>.` liệt kê thành viên std/method/phiên (`ST-1327`); `:doc Type.field`/`:doc Enum.Variant` tra trường/biến thể trong phiên (`ST-1330`), và Tab hoàn thành chúng sau `:doc` (`ST-1331`).
- `vis fmt` chuẩn hoá `pub ( pkg )` → `pub(pkg)`; `--normalize-use` gom/sắp/khử trùng `use`/`from` giữ
  đúng ranh giới ba mức tầm nhìn.
- `vis bench --filter <từ khoá>`: lọc tên bench/đường dẫn không phân biệt hoa/thường; nhiều từ khoảng
  trắng là AND (`ST-1332`).
- `vis test --filter <từ khoá>`: lọc tên `test fn`/đường dẫn hiển thị không phân biệt hoa/thường; nhiều
  từ khoảng trắng là AND (`ST-1337`; trước đây phân biệt hoa/thường và một chuỗi con).
- `vis doc --public-only` ẩn hoàn toàn `pub(pkg)` (kể cả cách viết có khoảng trắng `pub (pkg)`) và
  `pub(pkg) use/from`.
- REPL `:doc <receiver>.` liệt kê thêm biến thể enum trong phiên (`Enum.Variant`, kèm chữ ký trường nếu
  có; `ST-1350`); `:doc std.` liệt kê 29 module chuẩn kèm số hàm (`ST-1353`); `:doc std.<module>[.<fn>]`
  là bí danh của `:doc <module>[.<fn>]` (`ST-1360`); `:doc <extern cmd>` giữ
  `--tên`/`...rest: T` (`ST-1351`).
- `vis lsp` hỗ trợ Module v2.1, lọc `pub(pkg)` theo owner gói, giải `pkg/<alias>/…` theo cổng `entry`,
  semantic token `pkg`, `textDocument/documentLink` cho module địa phương trong `use`/`from` (`ST-1307`),
  `textDocument/semanticTokens/range` (`ST-1310`), `codeAction` `source.organizeImports` (`ST-1311`),
  `documentLink` URL trong chú thích/chuỗi (`ST-1314`), `signatureHelp` cho phương thức `impl`/trait
  (`ST-1313`), completion đường dẫn module trong `use`/`from` (`std/` và tương đối, `ST-1320`),
  tên hàm sau `from std/<module> use ` (`ST-1338`) / item sau `from <module-địa-phương> use `
  (`ST-1339`) / biến thể enum sau `TenEnum.` (`kind=20`, `ST-1348`) / trường bản ghi trong literal
  `Ten { ...` (`kind=5`, `ST-1354`), hover trường trong literal xác định đúng chủ bản ghi (`ST-1355`),
  `definition` trên nhãn trường literal nhảy đúng trường của chủ bản ghi (`ST-1356`) / biến thể enum
  nhảy đúng chủ dù trùng tên (`ST-1359`), hover biến thể enum có trường hiện chữ ký đầy đủ (`ST-1358`),
  `workspace/symbol` lọc query không phân biệt hoa/thường và nhiều từ AND (`ST-1323`), trả cả ký
  hiệu lồng (trường/variant/phương thức trait, `ST-1342`),
  `foldingRange` gộp cụm chú thích liên tiếp (`kind: "comment"`, `ST-1324`) và khối điều khiển
  nhiều dòng (`if`/`for`/`while`/`loop`/`scope`/`match`, `ST-1336`; thêm nhánh
  `elif`/`else`/`match arm`, `ST-1343`),
  `signatureHelp` hỗ trợ hàm `std/<module>`, phương thức lõi/sugar trên biến có kiểu (`ST-1325`),
  hàm nhập từ module (`from`/namespace alias, `ST-1335`), `cmd`/`async fn` (`ST-1346`),
  tham số `--tên`/`...rest: T` (`ST-1352`), hàm dựng biến thể enum có trường (`ST-1357`),
  `extern cmd` (`ST-1349`) và builtin có chữ ký `panic`
  (`ST-1340`, kèm hover `panic`),
  `hover` hàm `std/<module>` gọi qua module (`ST-1326`), tên module chuẩn trong `use std/<module>`/
  receiver `.hàm` (`ST-1333`), tên module địa phương trong `use`/`from` (`ST-1341`), thành viên
  namespace module đã `use` (`u.tinh`, `ST-1334`), item nhập `from` (`ST-1344`) và namespace alias
  `use … as` (`ST-1345`),
  `definition` trên đường dẫn module địa phương trong `use`/`from` (`ST-1328`); bộ ngữ pháp VS Code
  nhận `pub(pkg)` và từ chối `pub(test)`.
- `vis completion <bash|zsh|fish|powershell>` (`ST-1244`): PowerShell dùng
  `Register-ArgumentCompleter -Native -CommandName vis`.
- `vis doc --std [--module <tên> | --methods] [--search <từ khoá>] [--format md|json|html] [--out <dir>] [--lang vi|en|ja|zh|ko]`:
  tiêu đề/nhãn `md`/`html` theo `--lang`/`VIS_LANG`/`vi`; JSON trung lập ngôn ngữ (`ST-1245`);
  `--search` lọc theo tên đầy đủ/chữ ký, không phân biệt hoa/thường, kết hợp được `--module`
  (`ST-1308`); nhiều từ cách nhau bởi khoảng trắng là AND (`ST-1317`). `vis explain --search` cũng
  AND nhiều từ (`ST-1316`) và tìm cả `cause`/`fix` của `--long` (`ST-1318`). `--methods` xuất 99
  phương thức lõi từ `builtin_method::METHODS` + `SHOW_UNIVERSAL` (`ST-1321`, `ST-1386`); với `--methods`, `--module <receiver>`
  lọc một nhóm receiver không phân biệt hoa/thường (`*` là `show` phổ quát, `ST-1322`). Với `<path>`,
  `--search <từ khoá>` lọc item tài liệu nguồn (CI; nhiều từ khoảng trắng AND trên đường dẫn + chữ ký
  + chú thích `##`; thư mục bỏ tệp không khớp, `ST-1347`).

## 4. Thay đổi phá vỡ tương thích trong `v0.7.0` (0-legacy)

`v0.7.0` là mốc dọn sạch 0-legacy trước `v1.0.0`; các điểm sau **không tương thích ngược** với `v0.6.0`:

1. **Bỏ `pub(test)`** — thay bằng ba mức `private`/`pub(pkg)`/`pub`; mọi `pub(test)` cũ báo `VS0201`.
   LSP bỏ nhánh chỉ-test; `vis doc --public-only` ẩn `pub(pkg)`.
2. **Khoá cổng `entry`** — `use pkg/<alias>/<đường-dẫn>` không còn dò tệp nội bộ trên đĩa; phải công khai
   qua `entry` bằng `pub use ...` (hoặc nhập thẳng `use pkg/<alias>`). `pub(pkg)` không thấy xuyên gói.
3. **Module v2.1 dùng `/`** — cú pháp cũ dùng dấu chấm (`use std.fs`/`use pkg.x`) báo `VS0201`; `use ../` của thành viên
   workspace ra ngoài thư mục thành viên báo `VS0701`.
4. **Hệ sinh thái gói v2** — bỏ `manifest.json`, `vis.lock` v1/v2/v3/JSON, `migrate`; một `vis.toml`
   duy nhất; `$VIS_HOME` (`~/.vis`) là gốc duy nhất, bỏ `VISUP_HOME`/`~/.visup`, `vis-toolchain.toml`,
   `.vis-version`; `vis.lock` v4 không `files[]`; kênh `visup-channel2` thay channel1.
5. **CLI** — `vis add`/`remove`/`sync`/`update` lên cấp 1; gỡ cờ runtime legacy `--vm`; `vis bundle` v2.

### 4.1 Thay đổi phá vỡ/đáng chú ý trong `v0.8.0` (so với `v0.7.0`)

Chi tiết và cách sửa: [`nang-cap-0.7-len-0.8.md`](archive/upgrades/nang-cap-0.7-len-0.8.md).

1. **`vis.toml`** — bỏ `[dependencies].source` (dùng `url`/`registry`), bỏ `[package].edition`, bỏ `[package].vis` (dùng `[toolchain].vis`); API loader bỏ `VisToml.dep_sources`.
2. **CLI** — gỡ `vis install` và `vis pkg add|remove|install|sync|update` (dùng lệnh cấp 1 `vis add|remove|sync|update`).
3. **Stdlib** — bỏ `path.is_abs` (dùng `path.is_absolute`); thêm `proc.spawn_with` và 4 hàm ST-975/VD-922 (`bytes.get`, `list.get_or`, `base64.encode_bytes`/`decode_bytes`) ⇒ `API-STD = 461/29`.
4. **HTTP server** — keep-alive/chunked/pipelining có trần; `serve_once` ép đóng; ngữ nghĩa connection/HEAD/204/304 rõ ràng hơn.
5. **visup/cập nhật** — manifest kênh mặc định fail-closed Ed25519; `--allow-unsigned` chỉ tường minh; `self update` có quy tắc `--sha256`/`.sig`; `update`/`self update` mặc định chặn hạ cấp (`--allow-downgrade`).
6. **Phát hành** — `bin/vis-release-assets` hỗ trợ `--require-sign --sign` (fail-closed khi ceremony yêu cầu ký).

### 4.2 Thay đổi hành vi đáng chú ý trong `v0.9.0` (so với `v0.8.0`)

Chi tiết và cách xử lý: [`nang-cap-0.8-len-0.9.md`](archive/upgrades/nang-cap-0.8-len-0.9.md).

1. **Error model stdlib** — 13 hàm `Result` (`args.parse`, `csv.column`/`encode_with`, `http.request`/`request_timeout`, `log.with_fields`, `proc.run`/`run_out`/`run_with`/`run_with_out`/`spawn`/`spawn_with`, `str.from_chars`) trả `Err(Error)` dữ liệu khi phần tử/khoá/giá trị sai kiểu thay vì trap `VS0501`; `kiem_sig` hoãn kiểm phần tử cho hàm `Result` (mở đường `Err` cho `base64.encode*`, `sqlite.execute/query/query_one/explain`); `sqlite.transaction` rollback + `Err` khi callback trả không phải `Result`; `list.repeat([], n)` rỗng trả ngay. **56** hàm không `Result` và **6** hàm `Option` vẫn trap `VS0501`/`VS0507` ở tiền điều kiện/trần/tràn/`NaN`/callback sai kiểu (theo tài liệu từng hàm); lỗi giữa luồng khi kéo `stream` vẫn trap tại điểm kéo.
2. **Runtime/tiến trình** — `proc.spawn_with` có tag ổn định `[proc.spawn.bad-arg/timeout/idle-timeout/output-limit]`; Unix dùng `/bin/kill` trực tiếp (không shell); hỗ trợ macOS/Linux/Windows giữ nguyên API.
3. **Chẩn đoán & docs** — `MsgId::Catalog(u16)` 625 mẫu 5 ngữ cho Tier-1 (giữ câu Vi mặc định); `vis doc --std --lang` 5 ngữ (JSON trung lập); `vis completion powershell`; web reference 5 ngữ kiểm khớp 461 hàm qua `test/web-sync-check.py`.
4. **Gói/bảo mật** — `vis-pkg` sparse HTTPS mặc định Ed25519 fail-closed; `--allow-unsigned-local` chỉ local/loopback; test xoay khoá `active_key`→`next_key` cho `vis-pkg`/`vis-up`.
5. **Nội bộ** — gom `fsio`/`limits`/`parse`/TOML, tách tệp >850 dòng; không đổi API/ABI/VBC1/lock/Value; cache bytecode tự vô hiệu qua nhãn `PHIEN_BAN` mới.

### 4.3 Thay đổi hành vi đáng chú ý trong `v0.10.0` (so với `v0.9.0`)

Chi tiết và cách xử lý: [`nang-cap-0.9-len-0.10.md`](archive/upgrades/nang-cap-0.9-len-0.10.md).

1. **Ổn định & đa ngữ** — LSP rename/references/highlight bỏ trường sau `.`, prepareRename chỉ nhận token Ident; hover/codeLens/quickfix theo locale 5 ngữ; REPL không nuốt dòng sau chuỗi một dòng hở; CLI `--lang=<mã>` đồng nhất; `vis doc`/`vis bundle`/`vis check --fix` scaffold theo `lang` (mặc định `vi` byte-identical).
2. **Gói & cập nhật** — registry thư mục cũng kiểm chữ ký theo `--require-sig`/khoá tin cậy; `kiem_path` chặn `:` Windows; path dep kiểm `entry` khớp `vis.toml`; `pkg publish` fail-closed khi index cũ hỏng; `pkg keygen` không theo symlink/dọn secret khi lỗi; `visup` khớp SHA256SUMS đúng binary, SemVer prerelease số, cache/channel atomic chống symlink; `vis-release-assets` dùng marker nhúng compile-time + self-test; closure VSIX chặn package lồng `node_modules`.
3. **Runtime & HTTP** — `str.repeat`/`csv.encode_records`/`proc.spawn_with`/`sqlite.transaction` vá lỗi biên; method `list.join`/`str.upper/lower` cùng cap `MAX_STR_BYTES`; `fs.read_lines` khớp `str::lines()`/stream với `
` đơn; `doc_http_date` kiểm IMF-fixdate chặt; HTTP header chỉ trim SP/HTAB (không Unicode), request-target/absolute-form/trailer CTL chặt; `AsyncNet::accept` timeout 0 chặn đúng hợp đồng; Windows atomic-write backup/restore.
4. **Công cụ/installer** — `install.sh`/`install.ps1 --from-dir` chọn đúng target; `vis-gc-targets` validate sống từng tham số; `vis-bench-compare --self-test` tôn trọng `--bin`; deploy web fail-closed khi healthcheck lỗi; `--help` script không lộ code.

### 4.4 Thay đổi hành vi đáng chú ý trong `v0.11.0` (so với `v0.10.0`)

Chi tiết và cách xử lý: [`nang-cap-0.10-len-0.11.md`](vi/nang-cap-0.10-len-0.11.md).

1. **Tài liệu ưu tiên tiếng Việt, giữ 5 ngữ** — tiếng Việt là ngôn ngữ gốc/chuẩn (`README.md`, `docs/README.md`, `docs/vi/`), toàn bộ hướng dẫn Việt được gom vào `docs/vi/`; bộ lõi tiếng Anh ở `docs/en/` (`README.en.md`), tiếng Nhật/Trung/Hàn vẫn duy trì tại `docs/ja/`, `docs/zh/`, `docs/ko/`; tài liệu lịch sử chuyển vào `docs/archive/`.
2. **Website mặc định tiếng Việt, giữ 5 ngữ** — `/` phục vụ tiếng Việt, `/en/`, `/ja/`, `/zh/`, `/ko/` phục vụ bản dịch; thứ tự đoán ngôn ngữ giữ nguyên (cookie > IP > trình duyệt), mặc định cuối `vi`; deploy kiểm magic wasm nhị phân `0061736d` + HTTP 200.
3. **Tài liệu web một nguồn** — nội dung guide là Markdown `docs/<lang>/guide/*.md` (dùng chung GitHub + web); server render động qua `lib/{content,markdown,ssr}.vis` và shell `static/templates/guide.html`; đã xoá 15 tệp HTML nội dung tĩnh trùng lặp, giữ HTML cho trang chủ/playground/mini-game/reference; manifest ngôn ngữ `i18n/languages.json`, fallback `vi` khi thiếu bản dịch; admin dashboard tự dùng múi giờ trình duyệt qua cookie `vis-tz` (fallback `ADMIN_TZ_OFFSET`).
4. **Không đổi API/ABI/format** — giữ nguyên `API-STD 461/29`, `API-CODES 59`, `VBC1 VERSION = 2`, `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `Value` 32B; không có `vis migrate`.

### 4.5 Thay đổi hành vi đáng chú ý trong `v0.12.0` (so với `v0.11.0`)

Chi tiết và cách xử lý: [`nang-cap-0.11-len-0.12.md`](vi/nang-cap-0.11-len-0.12.md).

1. **Đường dẫn & stdlib** — thêm kiểu `path`, `path(x)`; `PathLike = str | path` cho `std/fs`/`std/path`/`sqlite.open`/`proc.*` (`cmd`/`cwd`/`csv.stream`/`json.decode_lines_stream`); method sugar `std/path.*` trên `path` (`p.basename()`, `p.join(...)`…); kiểu khác bị chối `VS0412`, không thêm/xoá hàm `std/<module>` (`461/29`).
2. **An toàn & runtime** — vá TOCTOU đọc `fsio`; reset fuel VM an toàn theo từng request HTTP; tối ưu fast-path nối chuỗi/format và các điểm nóng benchmark có đo A/B (`docs/BENCHMARKS.md`).
3. **Web & tra cứu** — website render toàn bộ `docs/` động 5 ngữ + fallback `vi`, canonical/hreflang/sitemap SSR, tìm kiếm tĩnh 5 ngữ (`/search`); `vis doc --std --search` AND, `vis doc --std --methods [--module]`, `vis doc <path> --search`; `vis explain --search` gồm mô tả dài `--long`; bộ lọc `vis test`/`vis bench`/`workspace/symbol` CI + AND.
4. **LSP & REPL** — mở rộng hover/completion/signatureHelp/definition/documentLink/foldingRange/semanticTokens/range/codeAction/workspace symbol (module, item nhập, namespace/alias, biến thể enum, trường literal, `extern cmd`, tham số `--tên`/`...rest`); REPL `:doc` tra phiên, liệt kê `receiver.`/`Enum.`/`std.`, bí danh `std.<module>[.<fn>]`, Tab hoàn thành; không đổi API/ABI/format, không có `vis migrate`.

### 4.6 Thay đổi hành vi đáng chú ý trong `v0.13.0` (so với `v0.12.0`)

Chi tiết và cách xử lý: [`nang-cap-0.12-len-0.13.md`](vi/nang-cap-0.12-len-0.13.md). `v0.13.0` phát hành 2026-12-19 (chỉ tag `v0.13.0`, không tag `1.0.0`); **không có `vis migrate`**.

1. **`ref(expr)` và `ref[T]`/`weak[T]`** (`ST-1369`) — `ref(expr)` không còn là identity mà tạo ô nhớ heap
   thật (`get`/`set`/`replace`/`weak`/`is_alive`, `weak.upgrade`/`is_alive`); `ref[T]`/`weak[T]` hợp lệ (không
   còn `VS0303`); so sánh theo danh tính, `Show` in `<ref>`/`<weak>`; mượn xung đột ⇒ trap `VS0501` (`t0626`);
   `ref`/`weak` không `Sendable` ⇒ `VS0508`; `weak` phá vòng chu trình; từ `ST-1425` `CycleTracker` theo dõi cả ô `ref` nên vòng `ref` thuần/qua container được thu khi không còn gốc ngoài.
2. **`defer <expr>`** (`ST-1370`, cập nhật `ST-1416`) — từ khoá mềm đầu câu lệnh (chỗ khác vẫn là định
   danh), snapshot biến lúc gặp, LIFO khi rời phạm vi lexical trên khối/`return`/`break`/`continue`/`?`
   (`Err`/`None`); `return`/`break`/`continue`/`?` trong biểu thức `defer` bị từ chối tĩnh `VS0412`; từ
   `ST-1416` trap/`panic` cũng chạy defer LIFO xuyên khối/hàm, trap gốc thắng (defer lỗi vẫn chạy tiếp
   defer còn lại; thoát thường thì defer trap đầu tiên thắng); `Pending` là treo nên không chạy defer;
   huỷ tác vụ ở frame purge sâu chưa gỡ defer.
3. **Stdlib `API-STD = 502/34`** (`ST-1373`..`ST-1385`) — thêm `std/text`, `std/compress`, `std/coll`,
   `std/testing`, `std/shell`; `time` RFC 3339 và IANA/DST `time.zone_offset`/`time.format_rfc3339_zone`
   (đọc TZif v1–v4, `VIS_TZDIR`/`TZDIR` tuyệt đối, chặn traversal/symlink/>1 MiB, thiếu tzdb/Windows/WASI ⇒
   `Err`, `UTC`/`utc` = 0; chưa có kiểu hạng nhất `instant`/`datetime`/`timezone`), `net` UDP/DNS,
   `crypto.blake3*`, `toml` offset date-time (local date/time chưa hỗ trợ). Mô hình lỗi
   `502 = 216 Result + 64 Option + 222 không kênh`.
4. **Stream adapter lười** (`ST-1386`, `ADR-036`) — `stream[T]` thêm 12 phương thức (tổng 20):
   `flat_map` (callback trả `list[U]` hoặc `stream[U]`, `ST-1423`), `take_while`, `drop_while`, `enumerate` (cặp giống
   `list.enumerate`), `chain`, `zip` (nhận stream hoặc list), `fold`, `any`, `all`, `find`, `last`, `nth`;
   tyck kiểm callback/arity/kiểu (`VS0412`/`VS0401`), parity interp≡VM, GC xử lý op mới, `Value` 32B.
   Từ `ST-1415`, `stream[Result[T,E]]` có `try_collect`/`try_for_each` dừng sớm ở `Err`; giới hạn:
   chưa có trait `Iterator[T]`/`Iterable`, `.lazy()`, `for await`; `zip` không kéo thừa khi ước lượng
   được (`ST-1409`), còn một phần tử khi nguồn không ước lượng được.
5. **Derives `Default`/`Ord`/`Hash`** (`ST-1388`, `ADR-038`) — `type`/`enum` concrete + generic hỗ trợ
   `derives Default, Ord, Hash`; `T.default()`/`T.default[int]()` (record/enum/container/Option/Result lồng
   nhau; enum chọn biến thể đầu tiên dựng được; chưa có `#[default]`, generic lồng chưa dò sâu);
   `Ord` sinh `cmp(self, other) -> int` (-1/0/1 lexicographic theo thứ tự trường/variant, hỗ trợ lồng);
   `Hash` sinh `hash(self) -> int` FNV-1a 64-bit trả int 63-bit không âm, set/map không phụ thuộc thứ tự
   chèn; thêm `x.cmp(y)`/`x.hash()` phổ quát và bound `[T: Ord]`/`[T: Hash]`; impl người dùng ưu tiên.
   `float`/`fn`/không so-băm được ⇒ `VS0403` (`t0628`/`t0629`), `Default` dùng `t0630`/`t0631`;
   `t0627` là thông điệp `cap[Env] @` của ST-1387 không dùng cho derive.
6. **Cưỡng chế `cap[Env]`/`cap[Term]`** (`ST-1387`, `ADR-039`) — dưới chế độ quyền (`--strict-caps` mặc
   định hoặc chương trình có cap), `env.get`/`has`/`get_or`/`require` cần `cap[Env]` khớp đúng tên (trần/
   `@ "*"` = mọi biến; nhiều `cap[Env] @ "NAME"` hợp allowlist), `env.vars` lọc theo allowlist,
   `env.os`/`arch` cần cap bất kỳ, `env.home_dir`/`temp_dir` cần toàn quyền hoặc allowlist khớp
   `HOME`/`USERPROFILE`/`TMPDIR`/`TMP`/`TEMP`; `env.parse` thuần không cần cap. `cap[Term]` cưỡng chế
   `std/term.*` + `io.is_tty`/`read_line`/`read_stdin`; `io.eprint`/`eprintln`, `print`/stdout, `std/log`
   không cần `cap[Term]`. Thiếu ⇒ trap `VS0604` (exit 2) chỉ nêu tên biến, không lộ giá trị. Chương trình
   cũ chưa khai cap có thể chạy tạm bằng `--no-strict-caps` (khi **không** có cap nào khác) hoặc rà bằng
   `--audit-caps`; `--no-strict-caps` có cap loại khác vẫn fail-closed. Hướng dẫn nâng cấp chi tiết ở
   [`vi/nang-cap-0.12-len-0.13.md`](vi/nang-cap-0.12-len-0.13.md).
7. **Plugin ABI v3** (`ST-1384`, `ADR-040`) — `VIS_PLUGIN_ABI_V3 = 3` (vẫn nhận v1/v2); export marker đúng
   một trong `vis_plugin_abi_v{1,2,3}`, handshake `VIS_PLUGIN_ABI_V{1,2,3}=<n>`, manifest `abi=<1|2|3>` phải
   khớp nhau, lệch/đa/thiếu/ABI lạ ⇒ `VS0501`; manifest v3 thêm `timeout_ms` (1..=120000, mặc định 20000,
   thực thi thật), `memory_max` (1..=4294967296 byte, kiểm tĩnh + cưỡng chế động theo runtime),
   `fuel` (1..=1000000000000, cưỡng chế động ở wasmtime/Python; Node fail-closed `VS0501` — `ST-1401`),
   chỉ hợp lệ với `abi=3`; cap manifest chỉ nhận
   `Dir|File|Net|Proc|Env|Term`; `vis plugin check` in thêm `timeout_ms:`/`memory_max:`/`fuel:`; bytes
   streaming chưa làm; WASI vẫn chỉ trao `cap[Dir]`.
8. **Profiler subset `vis run --profile <tệp>`** (`ST-1390`, `ADR-040`) — ghi JSON một dòng
   (`schema_version`, `engine`, `steps`, `elapsed_us`, `exit_code`, `stdout_bytes`, `stderr_bytes`,
   `functions[{name,calls}]` sắp byte tên; lambda `<lambda>`, bỏ tiền tố module/`$async`); không đi với
   `--dry`/`--dump-bytecode`/`--dump-deps`; lặp/rỗng/thiếu ⇒ exit 2; cho phép `--interp`/`--stdin`/`-e`/
   `--tap`/`--time`/`--sandbox`; lỗi trước runtime không ghi; lỗi ghi ⇒ stderr + exit 2; không đổi
   stdout/stderr/exit; bộ đếm toàn cục (`ST-1398`) đếm đủ worker/async entry, không đổi VBC1/cache;
   debugger DAP/coverage lcov vẫn non-goal.
9. **Công cụ & DX** (`ST-1371`, `ST-1372`, `ST-1374`, `ST-1377`, `ST-1378`, `ST-1383`) — `vis lint` L001–L005 (allow/deny, JSON/SARIF, fix an toàn L004, `[lint]` trong `vis.toml`); `vis check --format text|json|sarif`; `vis test` JUnit XML (`--reporter junit`/`--junit`/`--junit-out`) và snapshot `.snap`/`--update-snapshots`; REPL giữ trạng thái qua khối/biểu thức, `:load` nguyên tử, không tự chạy `fn main`, top-level `await`; LSP tách `goi_y` + auto-import `use std/<module>`. Không đổi stdout/stderr/exit mặc định của chế độ cũ.
10. **Non-goal trong `v0.13.0` (không phải tính năng đã có)** — `Future[T]` lười/`Task[T]` redesign,
   `Iterator[T]`/`Iterable`/`.lazy()`/`for await`, `select {}`/`std/sync`, kiểu hạng nhất
   `instant`/`datetime`/`timezone`/`PlainDate`/`ZonedDateTime`, TOML local date/time/local date-time, async
   I/O/blocking pool, HTTP server sản xuất/SSE/graceful/TLS, named args/default cho std, `@cfg`, `Decimal`,
   ViShell job control (`&`, `jobs`/`fg`/`bg`/`kill`), debugger DAP/coverage lcov; soak 24h/fuzz 8h chưa
   chạy trên bản này.
11. **Lịch sử `v0.12.0` giữ nguyên** — `461/29`, `API-CODES = 59`, `VBC1 VERSION = 2`,
    `VIS_PLUGIN_ABI_V2 = 2`, `vis.lock` v4, `Value` 32B. `v0.13.0` đã phát hành 2026-12-19 (chỉ tag `v0.13.0`, không tag `1.0.0`), không có `vis migrate`.

### 4.7 Thay đổi hành vi đáng chú ý trong `v0.14.0` (so với `v0.13.0`)

Chi tiết và cách xử lý: [`nang-cap-0.13-len-0.14.md`](vi/nang-cap-0.13-len-0.14.md). `v0.14.0` phát hành 2026-12-19, **chỉ tag `v0.14.0`**, additive, **không có `vis migrate`**.

1. **Kiểu thời gian hạng nhất + 63 hàm `std/time`** (`ST-1393`) — bảy kiểu `Instant`/`DateTime`/`TimeZone`/`ZonedDateTime`/`PlainDate`/`PlainTime`/`PlainDateTime`, `Value::Time` vẫn 32B; `API-STD` lên **565/34** (`565 = 248 Result + 64 Option + 253 không kênh`), `API-CODES` giữ 59; method sugar `time_method_alias`; `==`/`!=`/`cmp`/`hash`/`show`; gửi worker.
2. **DST gap/fold tường minh** — `zoned_from_plain(pdt, zone, policy)` / `pdt.in_zone(zone, policy)` với `reject|earlier|later|compatible`; gap: `earlier` mốc sớm nhất, `later`/`compatible` mốc muộn nhất, `reject` `Err`; fold: `earlier`/`compatible` mốc sớm nhất, `later` mốc muộn nhất, `reject` `Err`.
3. **tzdb IANA + fallback** — provider hệ thống `/usr/share/zoneinfo` hoặc `VIS_TZDIR`/`TZDIR` (tuyệt đối), TZif v1–v4; fallback nhúng 33 múi giờ phổ biến cho target native khi thiếu/lỗi; WASM không nhúng bảng tzdb; `zone(name)` kiểm tên tại thời điểm parse.
4. **TOML local date/time/local date-time** — `toml.decode`/`toml.encode` nhận/ghi chuỗi canonical `YYYY-MM-DD`, `HH:MM:SS[.f]`, `YYYY-MM-DDTHH:MM:SS[.f]` (dấu cách ⇒ `T`; giữ tới 9 chữ số phân số); trước đây (`v0.13.0`) các dạng này bị từ chối.
5. **Không phá vỡ API cũ** — 22 hàm `time.*` cũ giữ nguyên chữ ký/hành vi; cache bytecode cũ tự vô hiệu bằng nhãn `0.14.0+v014-2026-12-19-0.14-time-types-tz-dst-toml` (ghim khoá `60e2ec5e…`).
6. **Non-goal `v0.14.0`** — không phải toàn bộ Temporal, mili-giây (không nano), năm `0000..=9999`, chỉ lịch Gregorian, chưa có format tuỳ biến/các calendar khác; `PlainDateTime.epoch_ms()` là giờ dân sự giả định UTC; `DateTime` không lưu `-00:00`; parser TZif subset; bảng nhúng 33 múi giờ native-only; WASM thiếu tzdb ⇒ `Err`; `sleep_ms` vẫn đồng bộ; các hạng mục hardening/đồng thời/HTTP/plugin runtime của kế hoạch `0.14.0` rộng hơn chưa làm; soak 24h/fuzz 8h chưa chạy.

## 5. Không thuộc hợp đồng ổn định (có thể đổi trong `0.x`)

- Chuỗi thông điệp chẩn đoán (chỉ mã `VSxxyy`/mức là hợp đồng).
- Nhãn khoá cache bytecode `PHIEN_BAN` và định dạng cache nội bộ (chỉ bất biến vô hiệu cache cũ là hợp đồng).
- Định dạng bundle `.visb` v2 (header `VISB` v1 `PHIEN_BAN=1`) và các trường của nó; chỉ hành vi `vis bundle`/`vis run <gói>` là hợp đồng.
- Định dạng văn bản con người của `vis fmt`/`vis doc` (trừ khi được ghi là hợp đồng).
- Chi tiết hiệu năng/chiến lược lập lịch, miễn là bất biến ngữ nghĩa và giới hạn an toàn giữ nguyên.
- API nội bộ crate (chỉ CLI/hành vi ngôn ngữ/bất biến trên là hợp đồng công khai).

## 6. Nguồn kiểm chứng

- Kiểm bất biến: `./vis-dev rules`, `./bin/vis-dag-check`, `./bin/vis-vscode-check`.
- Cổng nhanh: `./vis-dev gate --fast` (gồm doc-examples `BLOCK_COUNT = 31`, `ALLOW_COUNT = 5`,
  `vis-diff` ngắn, WASI sem/suite/conformance).
- Bằng chứng đa nền: `./bin/vis-gate-windows`, `./bin/vis-gate-macos`, `./bin/vis-targets --wasm`
  (sem **390/390** eligible, suite **30**, conformance **404×2**), `VIS_DIFF_N=100000 ./bin/vis-diff`
  (`lech=0`).
- Windows: `crypto.random_bytes/random_token/uuid_v4` dùng `ring::rand::SystemRandom` (feature
  `windows-csprng` bật mặc định ở `vis-cli`) từ `v0.7.0`; WASI runtime chưa được đo trên Windows trong
  bằng chứng 3-OS hiện hành.
- Runbook phát hành gần nhất: `agent/JOURNAL/2026-12-19-v0.14.0-release.md` và báo cáo `R204` tại `agent/reports/` (phiên chính tạo/hoàn thiện; trước đó `v0.13.0`: `agent/JOURNAL/2026-12-19-v0.13.0-release.md` + `R203`, `v0.12.0`: `agent/JOURNAL/2026-12-19-v0.12.0-release.md` + `R202`, cùng `R201`/`R199`, `v0.11.0`, `v0.10.0`/`R197`, `v0.9.0`/`R188`, `v0.7.0`/`v0.8.0`).
