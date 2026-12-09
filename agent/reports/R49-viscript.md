<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R49 — Báo cáo ViScript (Sóng 115 · `sieve`, `set_ops`, `json`, đối chiếu `str`)

- **Round:** R49
- **HEAD:** `45bf3c0f`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-428c` + `ST-429a..d` trên `plan/perf-v6` — không đổi VBC1,
  `Value` 32 B, 0 `unsafe`, 0 dep Cargo mới.

## 1. Tóm tắt

Sóng 115 nhắm 4 bài còn chậm hơn Python (`set_ops` 2,13×, `str_transform` 1,96×,
`sieve` 1,21×, `json_roundtrip` 1,18×). Mỗi bài có **2 subagent khác loại** (Beam
`#max` + Iceman Free) phân tích độc lập và đối chiếu chéo. Ba patch mã được nhận:
hợp nhất vòng marking `sieve`, băm số `mix64`, và `Rc::make_mut` cho `json`.
`str_transform` được đo lại kỹ và **chốt không vá** vì không có patch an toàn ≥3%.

## 2. Kết quả A/B (10 bài)

Điều kiện: `ps` i5-1235U, `taskset -c 6`, `runs=9`, `warmup=2`, engine `vis-vm`,
base `4525016a` (trước Sóng 115), HEAD `plan/perf-v6`.

| Bài | Baseline (ms) | Sau (ms) | Thay đổi |
|---|---:|---:|---:|
| `sieve` | 3,982 | 2,633 | **−33,9%** |
| `set_ops` | 0,674 | 0,586 | **−13,1%** |
| `json_roundtrip` | 8,186 | 8,118 | −0,8% |
| `str_transform` | 4,388 | 4,389 | +0,02% (không vá; nhiễu) |
| `fib_iter` | 10,870 | 10,551 | −2,9% |
| `fib_rec` | 35,250 | 35,738 | +1,4% (nhiễu layout) |
| `map_lookup` | 32,085 | 31,970 | −0,4% |
| `sha256_hash` | 0,804 | 0,792 | −1,5% |
| `sort_records` | 1,870 | 1,841 | −1,5% |
| `stream_pipeline` | 2,884 | 2,799 | −3,0% |
| **Geomean 10 bài** | **4,268** | **4,003** | **−6,2%** |
| **Geomean 4 bài đích** | — | — | **−13,1%** |

`stdout` sha256 của **10/10** bài không đổi. `json_roundtrip` giao động giữa các
lần đo: −2,3%, −2,4%, −0,8% (3 cặp A/B độc lập); bảng trên dùng cặp 9 vòng cuối.

## 3. Thay đổi

- **`ST-428c` + `ST-429a` (sieve):** thêm `FastOp::SetListStrideConstBool` cho đúng
  14 lệnh `pc53–66`, `preflight`/`commit` từng vòng, `checked_add`, fallback
  `pc_start` khi `p<=0`, chỉ số âm, sai biên/kiểu, `has_loop_ends`, `has_writeback`.
  Matcher đòi 4 ô `list/idx/limit/step` phân biệt để không lệch ngữ nghĩa alias.
  Thân vòng tách hàm `#[inline(never)]`: nhúng thẳng vào `exec_fast_loop` làm
  `fib_rec` **+11,8%** (icache); tách ra đưa về nhiễu và `sieve` còn nhanh hơn.
  Thêm 2 unit test: matcher/exec và fallback `p<=0`.
- **`ST-429b` (set_ops):** `bam_so` băm thẳng bit `f64` qua `mix64` thay FNV 9 byte;
  nhất quán `eq_value` (`Int(1)==Float(1.0)`, `-0.0 → +0.0`, NaN giữ bit).
- **`ST-429d` (json):** `boc` dùng `Rc::make_mut` cho list/map +
  `VisMap::map_values_mut`; `json_strict` 512 → 1024 B.
- **`ST-429c` (str):** không sửa mã. Iceman chứng minh `char` split chậm hơn
  `&str` (memchr), `trim` không thể no-alloc với `Value::Str(String)`, còn
  join/replace đã pre-capacity/fast-path; mọi patch đề xuất đều <3% hoặc đổi ngữ nghĩa.

## 4. Cổng

- `./vis-dev gate --fast`: **PASS** (`EXIT=0`).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lech=0** (95.471 chương trình chạy, 66,3 s,
  seed `3523158054`).
- `cargo test -p vis-vm --lib`: 18/18.
- `cargo test -p vis-core --lib json::`: 12/12; `value::map`: 10/10;
  `vis-core value::`: 45/45.

## 5. Ghi chú

- Hồi quy `fib_rec` +11,8% được phát hiện nhờ chạy A/B toàn bộ 10 bài, không chỉ
  4 bài đích; đây là lý do giữ bộ 10 bài làm sentinel.
- `str_transform` không đáng đào thêm ở tầng stdlib hiện tại; muốn cải thiện cần
  đổi biểu diễn chuỗi (`Rc<str>`/intern) — ngoài phạm vi patch nhỏ.
- KPI Sóng 112 (geomean ≤ 3,8 ms; thắng Python runtime ≥ 4/10) vẫn mở.

## 6. Việc tiếp theo

- Đo official lại trên `ps` yên tĩnh và cập nhật `docs/BENCHMARKS.md` nếu cần.
- Cân nhắc `json` sâu hơn (decode trực tiếp ra `Json`) và biểu diễn chuỗi chia sẻ;
  cả hai cần quyết định kiến trúc riêng, không phải patch vi mô.
