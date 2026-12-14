<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R171: Pha 7 hiệu năng — `str_transform`, `json_roundtrip`, `map.from_entries`/`set_ops`, `stream_pipeline`/`sort_records`/`fib_rec`

- **Round:** R171 (nối R170)
- **HEAD nghiệm thu:** `2cc27ad6` (code `[ST-857..860]`), `[ST-00]` chốt sổ `02b43e1f`; nhánh `plan/perf-pha7`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-857`, `ST-858`, `ST-859`, `ST-860` **DONE**; `VD-883`/`VD-884` đóng; **6/12 bài thắng Python runtime**

## 1. Kết quả theo lát

| Task | Trạng thái | Nội dung chính & A/B release (`taskset -c 2`, median) |
|---|---|---|
| `ST-857` | **DONE** | `strsplit::goi`: sep là ASCII 1 byte ⇒ đếm trước số phần theo byte (an toàn UTF-8 vì byte ASCII không nằm giữa scalar) rồi `Vec::with_capacity`, bỏ chuỗi realloc `1→4→8→16` của `collect`; sep khác giữ đường cũ. Scaled 200k vòng: 292→273 ms (**−6,5%**); driver 15 lượt: 3,033→2,802 ms (**−7,6%**). Chưa đạt mục tiêu ≥20% do trần clone `Value::Str(String)` ở VM. |
| `ST-858` | **DONE** | `Enc::so_nguyen` ghi số nguyên vào buffer stack cho Int/Size/Duration/Json.Num/Range (bỏ `core::fmt`/`pad_integral`, `i64::MIN/MAX` khớp `Display`); `boc()` dựng sẵn 7 `Name` một lần cho cả cây thay vì 2 `Name::new`/node. `json_roundtrip` 9 lượt: 6,243→5,471 ms (**−12,4%**); test biên `i64` + `boc` giữ nguyên JSON; stdout sha không đổi. |
| `ST-859` | **DONE** | `VisMap::with_capacity_indexed(n≥64)` cấp sẵn entries + HashMap; `map.from_entries` dựng thẳng `VisMap` (bỏ `Vec<(Value,Value)>` trung gian); `HashIndex::tim_hoac_them` một lần dò `HashMap` bằng `entry` cho insert map/set; `MapIndex::dung`/Set khỏi băm map nhỏ. `map.from_entries` steady: 1,909→1,196 ms (**−37,4%**); `set_ops` 0,389→0,378 ms (**−2,8%**, chưa đạt ≥15%); driver `map_build` 2,0→1,0 ms (lượng tử 1 ms). Test bulk `from_pairs` khớp `insert` tuần tự + set một probe qua ngưỡng 8. |
| `ST-860` | **DONE** | `FastOp::IterNextStoreLocal` mở cho stream trong `fast_stream.rs` (giữ `fast_exec.rs` 1123≤1123 dòng), `FastLoopExit::Trap` truyền lỗi callback không chạy lại hiệu ứng phụ, `thu_gon` guard khi Return, `scope_depth` inline + early-return rỗng; `Host::call_1` thử TinyLambda trước kiểm arity + `tiny_w` tính sẵn tổng trọng số; `MakeRecord` bốc cặp trực tiếp từ stack + move chuỗi khoá; `VisRecord.name` chuyển `Name` nội bộ hoá + cache `record_tags`. `stream_pipeline` scaled: 39→35 ms (**−10,3%**), driver 15 lượt −5,0%; `sort_records` 1,298→1,089 ms (**−16,1%**, 0,96× Python); sinh bản ghi −23%; `fib_rec` 23,166→21,255 ms (**−8,2%**). Test `st860_stream_fast_loop_nested_break_trap_parity` (lồng/break/continue/trap parity interp≡VM). |

## 2. Test & cổng

- `./vis-dev gate --fast` tại `2cc27ad6` + hạ trần R1-mềm 1123: **PASS** (fmt, clippy, R1..R11, L0, build, doc-examples, web-lessons 145/145).
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**.
- `cargo test --workspace`: **90 bộ test result: ok**, 0 thất bại.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611 lech=0 giay=79.8 toc_do=1254/s seed=3523158054`.
- WASI: `vis-wasm-sem --build` **390/390** (eligible; coverage 100%), `vis-wasm-suite --build --runtime node` **30/30**, `vis-wasm-conformance` **404 ca × 2 engine, 0 hỏng**.
- `bin/vis-web-build --apply`: **PASS** (wasm gzip-9 1.744.350 B ≤ 2.097.152 B; 5 ngữ × 108 khóa; link/nội bộ sạch).
- Benchmark 12 bài (`--runs 9 --warmup 2`, `taskset -c 2`, base `/tmp/opencode/vis-base`):
  thắng Python runtime **6/12**: `fib_iter` 0,58×, `map_lookup` 0,49×, `sha256_hash` 0,69×,
  `sieve` 0,92×, `str_concat` 0,57×, `sort_records` 0,96×; còn `fib_rec` 1,02×,
  `map_build` 1,07× (lượng tử 1 ms), `stream_pipeline` 1,26×, `json_roundtrip` 1,47×,
  `str_transform` 2,08×, `set_ops` 2,33×. Stdout sha 12/12 không đổi (driver tự kiểm parity).
- Báo cáo subagent (đối chiếu cặp `VD-511`, chỉ đọc): Muse/Iceman cho `ST-857`/`ST-860`/
  `ST-858`/`ST-859` (`/tmp/opencode/perf-*.md`); cả hai nhận định đúng trần mục tiêu:
  `str_transform` ≥20% cần đổi biểu diễn `Value::Str`, `set_ops` ≥15% bị trần vòng VM.

## 3. Bất biến

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `VBC1 VERSION = 2`; `API-CODES = 57`;
`API-STD = 420/27`; `R8 = 37/40`; R1-mềm **1 tệp >1.000**: `crates/vis-vm/src/vm/fast_exec.rs`
**1123** dòng (trần hạ 1127→1123 theo luật; `fast_stream.rs` tách riêng).
`lib.rs`/AGENTS tests mới nằm trong `lang_it/stream_v20.rs` và unit test tại tệp nguồn sẵn có.

## 4. Nợ mở / việc chờ duyệt

- `ST-861` (tách `fast_exec.rs` ≤950 dòng + monomorphic IC `GetField`/`CallMethod`): **chưa mở**
  trong sóng này; là ứng viên tiếp theo (phần `fast_exec` đã giảm 1127→1123).
- `str_transform` ≥20% & `set_ops` ≥15%: cần ADR đổi biểu diễn `Value::Str` (chia sẻ `Rc<str>`)
  hoặc chuyên biệt hoá sâu hơn; chưa làm để giữ `Value` 32 B/0 unsafe ổn định cho phát hành.
- Mục tiêu 9/11 bài thắng Python **chưa đạt** (hiện 6/12).
- Chưa tag/Release `v0.6.0` trong commit nghiệm thu này; bước kế chuẩn bị phát hành theo xác
  nhận chủ dự án (bump version, cổng 3 OS, build/đóng gói 4 host + VSIX, tag/Release).

## 5. Log

- Nhánh `plan/perf-pha7`: `114c3495` (`ST-857`), `b238e912` (`ST-858`), `df6c646f` (`ST-859`),
  `2cc27ad6` (`ST-860`, code nghiệm thu), `02b43e1f` (`[ST-00]` chốt sổ + R171).
- Log cổng: `/tmp/opencode/gate-r171-final.log`, `/tmp/opencode/visdiff-r171-final.log`,
  `/tmp/opencode/wasi-web-r171.log`, `/tmp/opencode/ws-test.log`, `/tmp/opencode/final-{base,new}.json`.
- Benchmark A/B scaled: `str_transform_big.vis` 292→273 ms; `stream_pipeline.vis` 39→35 ms;
  `mapbench.vis` from_entries 1,909→1,196 ms; `sort-gen.vis` 1,189→~900 µs; `set_big.vis` 10,94→10,65 ms.

## 6. Kết luận & chờ duyệt

Sóng Pha 7 hiệu năng đã đóng 4 lát (`ST-857..860`) với A/B release thực tế, test đích và toàn
bộ cổng xanh (`gate --fast`, clippy workspace, 90 bộ test, `vis-diff 100k` lệch 0, WASI 390/390,
web-build). 12 bài benchmark: thắng Python runtime 6/12 (tăng 1 bài so cùng máy), `json_roundtrip`
−12,4%, `map.from_entries` −37,4%, `sort_records` −16,1%, `stream_pipeline` −10,3% scaled,
`fib_rec` −8,2%, `str_transform` −7,6%. Mục tiêu 9/11 và ngưỡng `ST-861` còn mở (xem §4), ghi
rõ trung thực; giữ toàn bộ bất biến. Sẵn sàng cho bước phát hành `v0.6.0` sau cổng 3 OS.
