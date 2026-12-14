<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R174: Pha 7 bổ sung `ST-866..867` — gộp vòng while `set_ops` + guard/self-call `fib_rec`

- **Round:** R174 (nối R173)
- **HEAD nghiệm thu:** `5b78862c` (`[ST-00]` chốt sổ + `VD-890`/`VD-891`); code `48bd71af` (`ST-866`), `2d2bd0b4` (`ST-867`); nhánh `plan/perf-st866`
- **Ngày:** 2026-12-15
- **Trạng thái:** `ST-866`/`ST-867` **DONE**; Pha 7 bổ sung **đóng**; `VD-890`/`VD-891` đóng; **9/12 bài thắng Python runtime**; `v0.6.0` Latest giữ nguyên (không retag)

## 1. Tối ưu `ST-866..867`

| Hạng mục | Nội dung & A/B release (`taskset -c 2`, 15 lượt) |
|---|---|
| `ST-866` `set_ops` | `48bd71af`: 2 FastOp RAM (giữ `VBC1 = 2`, `FastOp` ≤32 B) — `SetAddIncLoop` (13 lệnh `while idx<limit: set=set.add(idx); idx+=1`, limit local/const) và `SetHasIncCountLoop` (18 lệnh `if set.has(idx) count+=1; idx+=1`, `w_hit`/`w_miss` riêng, nhánh miss không đọc `count`, limit sentinel `u16::MAX` + `limit_const: i64`). Matcher `mau_vong_lap.rs` trước mẫu nhỏ, kiểm `in_edges` thủ công cho has (`pc+13==2`); helper `#[inline(never)]` trong `fast_ops.rs` commit từng vòng đúng steps/w (13+4; 18/13/4 hit/miss/exit), bail trước mọi ghi khi sai kiểu/tràn `idx`/`count`/thiếu ngân sách/has_writeback/has_loop_ends. Thử P1 chuyên biệt Int trước (A/B +0,5%) ⇒ **bỏ**; `set_ops` **0,336→0,273 ms (−18,8%, 1,49× Python)**. Test 2 unit matcher/exec + invariant `size_of::<FastOp>() ≤ 32` + parity interp≡VM set lớn. |
| `ST-867` `fib_rec` | `2d2bd0b4`: FastOp `CmpLocalConstRetLocalOrCallSub1` (11 lệnh) cho shape đệ quy `if n < c { return n } else ... f(n - 1) ...`: nhánh true 6 lệnh (`w_true`), nhánh false 8 lệnh (`w_false` = cmp+call sub 1, caller pc = pc+11), matcher kiểm 2 cạnh nội bộ vào pc+7 (JumpIfFalse + Jump chết), `call_a==src==a`, hằng sub == 1; exec giữ nguyên semantics `CallLocalSubConst` (MAX_FRAMES/preflight/checked_sub/nlocals/scope_base_cache/push_frame_goi) và bail trước mọi ghi. Thử A guard+ret (−3,5..4,4%) rồi P2 chaining + P3 truncate nhưng hồi quy do phình `fast_exec` ⇒ **bỏ P2/P3**, chuyển sang B. `fib_rec` **20,456→18,178 ms (−11,1%, 0,90× Python)**; test unit matcher/exec + parity interp≡VM `fib(10)`. |
| Bài học `FastOp` size | `SetHasIncCountLoop` bản đầu dùng `Option<i64>` làm enum phình 32→40 B ⇒ mọi dispatch chậm (`fib_rec` +4,65%, `sieve` +2,4%). Nén bằng sentinel `limit=u16::MAX` + `limit_const: i64` đưa enum về ≤32 B, hồi quy về nhiễu; đã thêm assert khoá trong test. `fast_ops.rs` 994 dòng, `fast_exec.rs` 991 (<995 `goi.rs`). |

## 2. Benchmark 12 bài (R173 → R174, Python cùng máy)

| Bài | Python (ms) | R173 (ms) | R174 (ms) | Δ so R173 | Tỉ lệ R174/Python |
|---|---:|---:|---:|---:|---:|
| `fib_iter` | 10,543 | 5,498 | 5,513 | +0,3% | **0,52×** |
| `fib_rec` | 20,178 | 20,456 | 18,178 | **−11,1%** | **0,90×** |
| `json_roundtrip` | 3,732 | 4,514 | 4,521 | +0,2% | 1,21× |
| `map_build` | 0,933 | 1,000 | 1,000 | 0,0% | 1,07× |
| `map_lookup` | 17,402 | 8,266 | 8,119 | −1,8% | **0,47×** |
| `set_ops` | 0,183 | 0,336 | 0,273 | **−18,8%** | 1,49× |
| `sha256_hash` | 0,833 | 0,524 | 0,515 | −1,7% | **0,62×** |
| `sieve` | 1,986 | 1,830 | 1,786 | −2,4% | **0,90×** |
| `sort_records` | 1,136 | 0,992 | 1,006 | +1,5% | **0,89×** |
| `str_concat` | 1,421 | 0,763 | 0,757 | −0,8% | **0,53×** |
| `str_transform` | 1,357 | 0,669 | 0,649 | −3,1% | **0,48×** |
| `stream_pipeline` | 1,544 | 1,511 | 1,504 | −0,5% | **0,97×** |

- **9/12 bài thắng Python runtime** (thêm `fib_rec` 0,90×); stdout sha **12/12 không đổi**.
- 2 vòng driver đảo chiều base/new (`/tmp/opencode/r174-{b1,b2,n1,n2}.json`); xoay vòng
  25 lượt xác nhận không hồi quy >2% (`sieve` +0,11%, `sort_records` −2,14%,
  `stream_pipeline` −0,52%, `str_concat` −0,59%, `sha256_hash` −1,53%).
- Ghi nợ trung thực: còn chậm Python `json_roundtrip` 1,21×, `map_build` 1,07× (lượng tử
  1 ms), `set_ops` 1,49×; bài đích đạt ngưỡng ≥5% (ST-866 −18,8%, ST-867 −11,1%).

## 3. Cổng & bằng chứng

- `./vis-dev gate --fast`: **PASS** (fmt, clippy, luật R1..R11 allowlist R1-mềm **0 mục**,
  L0, build, doc-examples, web-lessons 145/145); log `/tmp/opencode/st867-gate.log`.
- `cargo clippy --workspace --all-targets -- -D warnings`: **PASS**; log `/tmp/opencode/r174-clippy.log`.
- `VIS_DIFF_N=100000 ./bin/vis-diff`: **lệch 0** — `DIFF tong=100000 loi_tinh=5389 chay=94611
  lech=0 giay=79.5 toc_do=1257/s seed=3523158054`; log `/tmp/opencode/st867-visdiff.log`.
- WASI: `vis-wasm-sem` **390/390**, `vis-wasm-suite` **30/30**, `vis-wasm-conformance`
  **404 ca × 2 engine, 0 hỏng**; `bin/vis-web-build --apply` **PASS** (wasm gzip-9 1.755.945 B
  ≤ 2.097.152 B).
- Benchmark: `/tmp/opencode/r174-{b1,b2,n1,n2}.json`, binary `/tmp/opencode/vis-r173` (base)
  và `/tmp/opencode/vis-st867b` (R174); stdout sha 12/12 không đổi.
- `check_report --n 174`: **PASS** (1401 hàng QUEUE phủ đủ); `vis-docs-check`,
  `vis-state-check`, `gen_decisions_index --check` **OK**.

## 4. Đối chiếu cặp `VD-511` & quyết định

- `ST-866a` (`set_ops`): Muse `ses_d8a2772c5ffeIfD8Pig6CdVITt` + Iceman
  `ses_d8a2772c4ffeLSM9t69ACBHLhn` — `/tmp/opencode/perf-st866a-{muse,iceman}.md`. Muse đề
  xuất P1 chuyên biệt Int + P2a/P2b gộp vòng; Iceman đồng thuận gộp vòng add + Int, NO-GO vòng
  has lúc đầu. Phiên chính tự A/B: bỏ P1 (+0,5%), giữ P2a (`SetAddIncLoop`, −11,9%) + P2b
  (`SetHasIncCountLoop`, tổng −18,8%) sau khi nén enum ≤32 B.
- `ST-867a` (`fib_rec`): Muse `ses_d8a2772c3ffeNq3g792v22c7wv` + Iceman
  `ses_d8a2772c1ffebu64qdC68A1yLh` — `/tmp/opencode/perf-st867a-{muse,iceman}.md`. Cả hai GO
  Patch A rồi B; A chỉ −3,5..4,4%, P2 chaining/P3 truncate hồi quy do phình `fast_exec` nên
  phiên chính chọn B `CmpLocalConstRetLocalOrCallSub1` (−11,1%).

## 5. Bất biến & bước kế

0 `unsafe`; 0 dep Cargo mới; `size_of::<Value>() == 32`; `FastOp` ≤32 B (test khoá);
`VBC1 VERSION = 2`; `API-STD = 420/27`; `API-CODES = 57`; `R8 = 37/40`; R1-mềm allowlist
**0 mục**; max src **995** dòng (`goi.rs`); `fast_ops.rs` 994, `fast_exec.rs` 991.
Bước kế: Pha 4 (`ST-846..856`) tiếp tục chờ chủ dự án duyệt; tag/Release `v0.6.0` giữ
nguyên (không retag/rewrite).

## 6. Kết luận & chờ duyệt

`ST-866..867` DONE: `set_ops` **−18,8%** (1,49× Python), `fib_rec` **−11,1%** (0,90× Python);
**9/12 bài thắng Python runtime**; stdout sha 12/12 không đổi; không hồi quy >2%; toàn bộ cổng
xanh (`gate --fast`, clippy workspace, `vis-diff 100k` lệch 0, WASI 390/390, suite 30/30,
conformance 404×2, web-build). Bất biến giữ nguyên; Pha 4 chờ duyệt A0.
