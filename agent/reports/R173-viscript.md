<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R173: Pha 7 bổ sung sau `v0.6.0` — `str_transform`, `json_roundtrip`, `set_ops` (`ST-863..865`)

- **Round:** R173 (nối R172)
- **HEAD nghiệm thu:** `01459f30` (`[ST-00]` chốt sổ + `VD-888`/`VD-889`); code `003e9ea1` (`ST-863`), `f5c26000` (`ST-864`), `0c2f6b18` (`ST-865`); nhánh `plan/perf-st863`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-863`/`ST-864`/`ST-865` **DONE**; Pha 7 hiệu năng bổ sung **đóng**; `VD-888`/`VD-889` đóng; **8/12 bài thắng Python runtime**; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tối ưu `ST-863..865`

| Hạng mục | Nội dung & A/B release (`taskset -c 2`, 15 lượt) |
|---|---|
| `ST-863` `str_transform` | `003e9ea1`: 3 FastOp RAM (giữ `VBC1 = 2`) — `StrUnaryLocalAssign` (`trim`/`char_count`), `StrReplaceLocalConstAssign` (`replace` hằng `Str`), `StrSplitJoinLocalConstAssign` (`join(split(s,sep1),sep2) ≡ replace` khi `sep1` khác rỗng; rỗng ⇒ bail; quét ô `parts` chết + chặn `MakeClosure`). Test 3 unit matcher/fallback + 3 ca parity interp≡VM. `str_transform` **2,500 → 0,679 ms (−72,8%, 0,50× Python)**. `fast_exec.rs` 885→903 dòng ≤950. |
| `ST-864` `json_roundtrip` | `f5c26000`: `VisMap::from_flat`/`Value::map_flat` bỏ `Vec<(K,V)>` trung gian (last-wins, `Int`/`Float` cùng miền, `NaN` tách entry, bulk ≥64 dựng chỉ mục sẵn như `from_pairs`); VM `MakeMap` bốc cặp thẳng đỉnh stack bằng `mem::replace`, truncate rồi `Value::map_tu` (chỉ gọi `span_at` khi lỗi), interp `BuildMap` dùng `map_flat`. Đã **bỏ** P2 decode trực tiếp JSON và P3a/P3 encoder vì A/B 15 lượt không cải thiện ngoài nhiễu. `json_roundtrip` **4,894 → 4,512 ms (−7,8%)**; test `from_flat` khớp `from_pairs` + bulk. |
| `ST-865` `set_ops` | `0c2f6b18`: `HashIndex::dung_tu_bam` từ danh sách băm; `VisSet::union_voi` (cấp đúng sức chứa, clone chỉ mục + chỗ sẵn, insert `other`) và `VisSet::loc_giu` (băm mỗi phần tử `self` một lần cho cả tra `other` lẫn dựng chỉ mục kết quả; `NaN`/phần tử không băm rơi quét tuyến tính); `bam_so`/`bam_khoa` băm thẳng `Int` trong `[-2^53, 2^53]` khớp `eq_value(Int, Float)` (biên `±2^53`, `i64::MIN/MAX`, `-0.0`, `Percent` có test); VM `fast_ops` thêm fast-arm `union/intersect/diff` (sai kiểu trả `None` để đường chuẩn giữ trap). Test đối chiếu `union_voi`/`loc_giu` (ngưỡng 7/8, rỗng, alias, NaN, `Builtin`) + parity interp≡VM set lớn. `set_ops` **0,361 → 0,336 ms (−6,9%)**. |
| Phương án bỏ | `ST-865` P3 gộp vòng `while` add/has (Muse đề xuất điều kiện, Iceman khuyến nghị không vì rủi ro matcher/ngân sách) chưa làm; `CallStdSlice` của Iceman loại vì không xử lý `LoadLocal`/`StoreLocal`. `ST-864` decode trực tiếp JSON/encoder bỏ do đo ngoài nhiễu. |

## 2. Benchmark 12 bài (baseline `v0.6.0` → R173, Python cùng máy)

| Bài | Python (ms) | Base (ms) | R173 (ms) | Δ so base | Tỉ lệ R173/Python |
|---|---:|---:|---:|---:|---:|
| `fib_iter` | 10,541 | 5,465 | 5,476 | +0,2% | **0,52×** |
| `fib_rec` | 20,116 | 20,802 | 20,446 | −1,7% | 1,02× |
| `json_roundtrip` | 3,768 | 4,894 | 4,512 | **−7,8%** | 1,20× |
| `map_build` | 0,953 | 1,000 | 1,000 | 0,0% | 1,05× |
| `map_lookup` | 17,955 | 8,451 | 8,329 | −1,4% | **0,46×** |
| `set_ops` | 0,195 | 0,360 | 0,335 | **−6,9%** | 1,72× |
| `sha256_hash` | 0,833 | 0,506 | 0,519 | +2,6% | **0,62×** |
| `sieve` | 1,999 | 1,858 | 1,803 | −3,0% | **0,90×** |
| `sort_records` | 1,136 | 1,018 | 0,991 | −2,7% | **0,87×** |
| `str_concat` | 1,443 | 0,776 | 0,762 | −1,8% | **0,53×** |
| `str_transform` | 1,369 | 2,500 | 0,679 | **−72,8%** | **0,50×** |
| `stream_pipeline` | 1,647 | 1,507 | 1,524 | +1,1% | **0,93×** |

- **8/12 bài thắng Python runtime** (thêm `str_transform` 0,50×); stdout sha **12/12 không đổi**.
- Ghi nợ trung thực: `sha256_hash` +2,6% trong driver (đo xen kẽ 17–25 lượt +2,2..2,4%) là **layout
  drift** ngoài đường nóng sha256, không phải thay đổi logic; `fib_iter` +0,2%, `stream_pipeline`
  +1,1% trong nhiễu. Còn chậm Python: `fib_rec` 1,02×, `map_build` 1,05× (lượng tử 1 ms),
  `json_roundtrip` 1,20×, `set_ops` 1,72×.
- Ghi chú bài đích: `ST-863` −72,8% (đạt xa ≥5%), `ST-864` −7,8% (đạt ≥5%), `ST-865` −6,9%
  (đạt ≥5%; đo 3 vòng 15 mẫu base 0,361 → new 0,336 ms).

## 3. Cổng & bằng chứng

- `./vis-dev gate --fast`: **PASS** (fmt, clippy, luật R1..R11 allowlist R1-mềm **0 mục**, L0,
  build, doc-examples, web-lessons 145/145); log `/tmp/opencode/st865-gate2.log`.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**; log `/tmp/opencode/r173-clippy.log`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611
  lech=0 giay=81.4 toc_do=1228/s seed=3523158054`; log `/tmp/opencode/st865-visdiff.log`.
- WASI: `vis-wasm-sem` **390/390**, `vis-wasm-suite` **30/30**, `vis-wasm-conformance`
  **404 ca × 2 engine, 0 hỏng**; `bin/vis-web-build --apply` **PASS** (wasm gzip-9 1.752.046 B
  ≤ 2.097.152 B); log `/tmp/opencode/r173-*.log`.
- Benchmark: `/tmp/opencode/r173-full-base.json` (baseline `v0.6.0`) và
  `/tmp/opencode/r173-full-new.json` (R173); stdout sha 12/12 không đổi; binary
  `/tmp/opencode/vis-r173` (strip).
- `check_report --n 173`: **PASS** (1399 hàng QUEUE phủ đủ); `vis-docs-check`,
  `vis-state-check`, `gen_decisions_index --check` **OK**.

## 4. Đối chiếu cặp `VD-511` & quyết định

- `ST-863a` (`str_transform`): Muse + Iceman báo cáo `/tmp/opencode/perf-st863a-{muse,iceman}.md`;
  chọn 3 FastOp chuỗi tại chỗ + gộp `join(split(...))`, loại `CallStdSlice` vì không phủ
  `LoadLocal`/`StoreLocal`.
- `ST-864a` (`json_roundtrip`): Muse + Iceman báo cáo `/tmp/opencode/perf-st864a-{muse,iceman}.md`;
  giữ P1 `MakeMap`/`from_flat`, bỏ P2 decode trực tiếp và P3 encode sau A/B không cải thiện.
- `ST-865a` (`set_ops`): Muse (`ses_d8a600299ffeiiWN1g213Lo0NS`) + Iceman
  (`ses_d8a600297ffeCllCa063Cn5SO2`) báo cáo `/tmp/opencode/perf-st865a-{muse,iceman}.md`; cả hai
  đồng thuận P1 lõi `union/intersect/diff` + một lượt băm + P2 fast-arm; phiên chính tự A/B
  thêm P4 băm `Int` thẳng (nguồn chính của −6,9% driver); bỏ P3 gộp vòng theo cảnh báo Iceman.

## 5. Bất biến & bước kế

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-STD = 420/27`;
`API-CODES = 57`; `R8 = 37/40`; R1-mềm allowlist **0 mục**; max src **995** dòng (`goi.rs`);
`fast_exec.rs` 903 dòng ≤950. Bước kế: Pha 4 (`ST-846..856`) tiếp tục chờ chủ dự án duyệt;
tag/Release `v0.6.0` giữ nguyên (không retag/rewrite).

## 6. Kết luận & chờ duyệt

`ST-863..865` DONE và Pha 7 bổ sung sau `v0.6.0` đóng: `str_transform` **−72,8%** (0,50× Python),
`json_roundtrip` **−7,8%**, `set_ops` **−6,9%**; **8/12 bài thắng Python runtime**; 12/12 stdout
sha không đổi; toàn bộ cổng xanh (`gate --fast`, clippy workspace, `vis-diff 100k` lệch 0, WASI
390/390, suite 30/30, conformance 404×2, web-build). Sẵn sàng cho bước tiếp theo sau duyệt A0;
không mở Pha 4 tự ý.
