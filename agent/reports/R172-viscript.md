<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R172: Đóng Pha 7 hiệu năng — tách `fast_exec`, tối ưu vòng fast/stream (`ST-861`)

- **Round:** R172 (nối R171)
- **HEAD nghiệm thu:** `c4c6fc91` (`[ST-00]` chốt sổ), code `2bac4b6a` (`[ST-861]`); nhánh `plan/perf-st861`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-861` **DONE**; Pha 7 hiệu năng `ST-857..861` **đóng**; `VD-885`/`VD-886` đóng; **7/12 bài thắng Python runtime**

## 1. Tối ưu `ST-861`

| Hạng mục | Nội dung & A/B release (`taskset -c 2`, median 9 lượt) |
|---|---|
| Tách `fast_exec.rs` | Dời 5 khối lạnh sang `fast_ops.rs`: `stride_const_bool`, `IncGlobalListIndexLocalConst`, F5 `AddMapIndexInterpRem`, F6/F7 `MapGetInterp*` — giữ nguyên arm nóng/thứ tự `match`. `fast_exec.rs` **1123 → 885** dòng (≤950), `fast_ops.rs` **667**; allowlist R1-mềm về **0 mục**; max `src/` toàn kho **995** dòng (`crates/vis-types/src/tyck/expr/goi.rs`). A/B riêng không hồi quy >2%. |
| `scratch_khoa` lười | `String::with_capacity(64)` mỗi lần vào `exec_fast_loop` → `String::new()`; tránh cấp+free 64 B vô ích mỗi lần thoát/nối lại vòng fast sau lệnh chậm (~7 `CallBuiltin`/vòng `str_transform`). Đo riêng: `str_transform` −10,1%, `json_roundtrip` −8,3%, `sha256_hash` −11,1%. |
| Cache scope | `scope_base_cache` cho `CallLocalSubConst`, vô hiệu sau nhánh `IterNextStoreLocal` (callback host duy nhất trong vòng fast). `fib_rec` −2,2..−2,8% (đo riêng có lúc 20,485 ms < Python 20,789 ms; driver 12 bài dao động ±2%). |
| Hợp nhất stream | `fast_stream.rs`: đường nhanh `List.filter(Tiny RemEq).map(Tiny Mul).take(k)` — lọc/tính thuần trên biến cục bộ (`idx/steps/budget/dinh`), chỉ ghi trạng thái khi đạt; sai kiểu/số âm/tràn/thiếu fuel-budget/deadline/không budget-fast/op khác trả `Bail` nguyên trạng cho `stream_next_rc` giữ trap/Span byte-exact. Test `st861_stream_fuse_filter_map_take_parity` parity interp ≡ VM (take/lọc hết/số âm/tràn). `stream_pipeline` scaled −40,9% (34,2→20,2 ms), driver 12 bài **−17,2%** (1,529 ms, **thắng Python 0,98×**). |
| Phương án bỏ | IC `Field`/`CallMethod` thuần: Muse bác (<1–2%, nóng đã có FastOp/TinyLambda/try_fast_call_method), Iceman đề xuất nhưng phiên chính không thấy đủ lợi ích; P2a `w1/w2` trong `FastOp` đo +0,4% stream (bỏ, tránh phình enum). Không mở `VBC1 v3`. |

## 2. Benchmark 12 bài (R171 → R172, Python cùng máy)

| Bài | Python (ms) | R171 (ms) | R172 (ms) | Δ so R171 | Tỉ lệ R172/Python |
|---|---:|---:|---:|---:|---:|
| `fib_iter` | 10,857 | 6,099 | 5,465 | **−10,4%** | **0,50×** |
| `fib_rec` | 20,138 | 21,705 | 21,238 | −2,2% | 1,05× |
| `json_roundtrip` | 3,729 | 5,682 | 4,880 | **−14,1%** | 1,31× |
| `map_build` | 0,931 | 1,000 | 1,000 | 0,0% | 1,07× |
| `map_lookup` | 17,373 | 8,623 | 8,166 | −5,3% | **0,47×** |
| `set_ops` | 0,177 | 0,364 | 0,359 | −1,4% | 2,03× |
| `sha256_hash` | 0,829 | 0,581 | 0,518 | **−10,8%** | **0,62×** |
| `sieve` | 1,989 | 1,892 | 1,795 | −5,1% | **0,90×** |
| `sort_records` | 1,136 | 1,050 | 0,998 | −5,0% | **0,88×** |
| `str_concat` | 1,437 | 0,847 | 0,747 | **−11,8%** | **0,52×** |
| `str_transform` | 1,356 | 2,800 | 2,546 | **−9,1%** | 1,88× |
| `stream_pipeline` | 1,557 | 1,846 | 1,529 | **−17,2%** | **0,98×** |

- **7/12 bài thắng Python runtime** (thêm `stream_pipeline` so R171); không bài nào hồi quy >2%.
- `map_build` bị lượng tử 1 ms ở driver; đo steady `map.from_entries` R171 đã −37,4%.
- Ghi nợ trung thực: `json_roundtrip` 1,31×, `str_transform` 1,88×, `set_ops` 2,03×,
  `map_build` 1,07× (lượng tử), `fib_rec` 1,05× (dao động ±2% so Python); mục tiêu 9/11
  thắng Python **chưa đạt**. Hướng tiếp: đổi biểu diễn `Value::Str` (cần ADR riêng), tối ưu
  decode JSON/`set_ops` sâu hơn; IC thuần không đáng.

## 3. Cổng & bằng chứng

- `./vis-dev gate --fast`: **PASS** (fmt, clippy, luật R1..R11 với allowlist R1-mềm **0 mục**,
  L0, build, doc-examples, web-lessons 145/145); log `/tmp/opencode/gate-r172.log`.
- `cargo test --workspace`: **90 bộ test result: ok**, 0 thất bại; log `/tmp/opencode/r172-ws-test.log`.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**; log `/tmp/opencode/r172-clippy.log`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611
  lech=0 giay=79.1 toc_do=1265/s seed=3523158054`; log `/tmp/opencode/r172-visdiff.log`.
- WASI: `vis-wasm-sem --build` **390/390** (coverage 100%), `vis-wasm-suite --build --runtime node`
  **30/30**, `vis-wasm-conformance` **404 ca × 2 engine, 0 hỏng**; `bin/vis-web-build --apply`
  **PASS**; log `/tmp/opencode/r172-wasi-web.log`.
- `check_report --n 172`: **PASS** (1395 hàng QUEUE phủ đủ); `vis-docs-check`,
  `vis-state-check`, `gen_decisions_index` **OK**.
- Benchmark: `/tmp/opencode/r172-base.json` (R171), `/tmp/opencode/r172-new.json` (R172);
  binary release strip `nm | wc -l = 0`; stdout sha 12/12 không đổi (driver tự kiểm parity).

## 4. Đối chiếu cặp `VD-511` & quyết định

- `ST-861a`: Muse (`ses_d8a9db12affeMzAnwcDqeK7dCr`) + Iceman
  (`ses_d8a9db129ffezQAY860BWGv2Ht`) cùng đề xuất tách khối lạnh; phiên chính chọn Tier-1 5 khối
  của Muse (an toàn icache, ít chạm nhánh nóng) thay vì 15 nhánh của Iceman.
- `ST-861b`: Muse (`ses_d8a9db128ffenPcQqszs8cZ2pP`) bác IC thuần và đề xuất P1/P2/P3; Iceman
  (`ses_d8a9db125ffeS1eU63sHf0QCpE`) đề xuất Field IC/CallMethod IC/`scope_active`. Phiên chính
  tự A/B: giữ P1 (thắng lớn), P3 (−2,2..−2,8% `fib_rec`), P2b fusion (−40,9% scaled); bỏ P2a
  (+0,4%); không làm IC. Báo cáo `/tmp/opencode/perf-st861{a,b}-{muse,iceman}.md`.

## 5. Bất biến & bước kế

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-STD = 420/27`;
`API-CODES = 57`; `R8 = 37/40`; R1-mềm allowlist **0 mục**; max src **995** dòng (`goi.rs`).
Bước kế: phát hành `v0.6.0` theo xác nhận chủ dự án (bump version, cổng 3 OS, build/đóng gói
4 host + VSIX, tag/Release) — chưa tag trong commit nghiệm thu này.

## 6. Kết luận & chờ duyệt

`ST-861` DONE, Pha 7 hiệu năng `ST-857..861` đóng: `fast_exec.rs` 1123→885 dòng và allowlist
R1-mềm về **0 mục**; `stream_pipeline` −17,2% (thắng Python 0,98×), `json_roundtrip` −14,1%,
`str_concat` −11,8%, `sha256` −10,8%, `fib_iter` −10,4%, `str_transform` −9,1%, `sort_records`
−5,0%, `fib_rec` −2,2%, `set_ops` −1,4%; **7/12 bài thắng Python runtime**, không hồi quy >2%.
Toàn bộ cổng xanh (`gate --fast`, clippy workspace, 90 bộ test, `vis-diff 100k` lệch 0, WASI
390/390, suite 30/30, conformance 404×2, web-build). Giữ nguyên bất biến 0 `unsafe`, 0 dep mới,
`Value` 32 B, `VBC1 = 2`, API 420/27, API-CODES 57, R8 37/40. Sẵn sàng bước phát hành `v0.6.0`
sau cổng 3 OS; chưa tag trong commit nghiệm thu này.
