<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R48 — Báo cáo ViScript (Sóng 114 · tối ưu 4 benchmark)

- **Round:** R48
- **HEAD:** `ce6236f3`
- **Ngày:** 2026-12-09
- **Phạm vi:** `ST-428a..d` trên `plan/perf-v5` — tối ưu `str_transform`,
  `json_roundtrip`, `sieve`, `sort_records`; không đổi VBC1.

## 1. Tóm tắt

Sóng 114 đo lại 4 bài còn chậm hơn Python. Ba lát an toàn đã vào: `str.replace`
một scalar dùng pattern `char`; `json.decode` bọc `Json` tại chỗ qua
`VisMap::map_values`; `sort_by` tách khoá `int`/`str` khỏi `Value`. Lát `sieve`
(hợp nhất vòng FastOp) được giữ `READY` vì cần kiểm `steps`/`budget`/`deadline`
và fallback kỹ hơn.

## 2. Kết quả A/B

Điều kiện: `ps` i5-1235U, `taskset -c 6`, `runs=9`, `warmup=2`, engine `vis-vm`,
base `af450ba5`, HEAD `ce6236f3`.

| Bài | Baseline (ms) | Sau (ms) | Thay đổi |
|---|---:|---:|---:|
| `str_transform` | 4,591 | 4,402 | −4,1% |
| `json_roundtrip` | 8,818 | 8,188 | −7,1% |
| `sieve` | 3,933 | 3,952 | +0,5% (chưa vá; nhiễu) |
| `sort_records` | 1,954 | 1,851 | −5,3% |
| **Geomean 4 bài** | **4,200** | **4,030** | **−4,1%** |

`stdout` sha256 của cả 4 bài không đổi.

## 3. Thay đổi

- **ST-428a:** `strreplace::replace` dùng `char` pattern khi `from` là một scalar;
  giữ `&str` pattern cho `str.split` sau khi A/B chứng minh `char` split chậm hơn.
- **ST-428b:** `VisMap::map_values` + `Rc::try_unwrap` cho `boc`; `json_strict`
  cấp 512 B; thêm test shared-`Rc` và round-trip.
- **ST-428d:** `KhoaVec` giữ `(i64, usize)` / `(String, usize)` / `(Value, usize)`,
  sort ổn định rồi materialize theo index.

## 4. Cổng

- `cargo test -p vis-runtime --lib`: 311/311.
- `cargo test -p vis-core --lib json::`: 12/12; `value::map`: 10/10.
- `cargo test -p vis-cli --test stdlib_it sort`: 7/7; `lang_it sap_xep`: 12/12.
- `./vis-dev gate --fast`: PASS (ghi sau khi chạy).
- `VIS_DIFF_N=100000 ./bin/vis-diff`: cần chạy lại trước khi chốt (runtime/core đổi).

## 5. Ghi chú

- `sieve` (`ST-428c`) chưa vá; thiết kế loop-fusion nằm trong `DECISIONS`/`QUEUE`.
- KPI Sóng 112 (geomean ≤ 3,8 ms; thắng Python runtime ≥ 4/10) vẫn mở.
- Không bump version, không đổi tag/Release `v0.1.0`/`v0.1.1`.

## 6. Việc tiếp theo

- `ST-428c`: chỉ fuse **inner marking loop** (`pc53–66`) thành
  `FastOp::SetListStrideConstBool`, `preflight`/`commit` từng vòng, `checked_add`,
  fallback `pc_start`; chạy `vis-diff 100k` + fuzz + gate 3-OS trước khi ghép.
- Đo official lại trên máy yên tĩnh trước khi tuyên bố KPI Sóng 114.
