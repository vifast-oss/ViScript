<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# ST-355b — Repro-first `#81`: cache LSP global + `pkg` luôn nạp lại + `didClose` + hover tên duy nhất — **đúng thiết kế / hết hạn**, đề xuất A0 đóng (kèm caveat)

- **Nhánh** `plan/st355b`, worktree `/home/ps/viswt/st355b`, HEAD
  `f2f7d6f186be20addc9511000a6142541b589d65` (`[ST-00] VD-370: chot Song 43 … + VD-371 mo Song 44`).
  Nền giao `main` `f9710a4a…` (= HEAD + 1 commit `[ST-00] QUEUE: them 4 hang ST-355a..d`),
  `git merge-base main HEAD` = HEAD ⇒ `git diff main...HEAD` = 0 tệp. **Không** đụng repo chính,
  **không** merge/push/tag.
- **Lane**: journal này + driver/log **ngoài repo** (R7): `/home/ps/vislogs/st355b-build.log`,
  `/home/ps/vislogs/st355b-repro-81-driver.py`, `/home/ps/vislogs/st355b-repro-81.log`,
  `/home/ps/vislogs/st355b-gate-20261128T205547Z.log`; nguồn repro
  `/home/ps/vistmp/st355b/repro/proj/{main.vis,other.vis,amb.vis,vis.lock,.vis/pkg/util/0.1.0/…}`,
  `TMPDIR` build/gate `/home/ps/vistmp/st355b/{build-tmp,gate-tmp}`.
  **0 dòng mã sản phẩm**, **0 tệp `crates/`**, **0 fixture trong repo**, **không** đụng
  `agent/SO-NO.md` (`#81` giữ nguyên `mở` để A0 đóng — VD-279/VD-289), **không** cập nhật
  `agent/DECISIONS.md`/`QUEUE.md`/`SPEC*`, **không** diff `vis-diff` (không đổi mã).
- **Môi trường**: `rustc 1.100.0 (0ef1bc386)` / `cargo 1.100.0 (3acc79c0c)` từ
  `/home/ps/.cargo/bin` (`/usr/bin/cargo` 1.93.1 ⇒ **không** dùng); `CARGO_BUILD_JOBS=2`,
  `CARGO_PROFILE_DEV_DEBUG=0`, `TMPDIR` **đĩa** (không tmpfs). Đĩa **15 G → 8,9 G** sau build+repro+gate
  (> ngưỡng dừng 5 G ⇒ **không** HOLD vì disk). `ST-309` vẫn `BLOCKED`.

## 1. Repro (binary debug dựng trong worktree)

`cargo build --offline --jobs 2 -p vis-cli --bin vis` → `BUILD_EXIT=0` (46,35 s; log
`/home/ps/vislogs/st355b-build.log`, sha256
`fd465af89748f48eb7aec0df4a6ae84e865cf430f2c0343be88912ca384448ec`). Binary
`/home/ps/viswt/st355b/target/debug/vis`, sha256
`9793fe48dc6bda22524c03fd447bde0e184b96d8ebf6db6b1c747fbc723ba4c6` (trùng hệt baseline
ST-354b ⇒ cùng nguồn, build tái lập được), `vis --version` ⇒ `vis 0.6.0`.
Driver Python (`/home/ps/vislogs/st355b-repro-81-driver.py`, sha256
`09b65cf536953dc9ab109eb8676f4af5b9ec93d8bde0c408bfe9d9377d3d504b`) bơm **frame LSP thật**
qua stdin/stdout của `vis lsp --stdio`, đọc từng frame theo `Content-Length`, đo thời gian
`perf_counter` **ngoài** stdout (stdout server vẫn sạch). Log
`/home/ps/vislogs/st355b-repro-81.log` sha256
`84ac7f19c996e12f9e314c718ac85926668fd51d2e1719817b1d863cea8c9ed8`, `DRIVER_EXIT=0`.

 Thiết lập: `vis pkg add util@0.1.0 --registry <fixture test/pkg/registry>` trong thư mục tạm
ngoài repo ⇒ `exit=0`, `vis.lock` `{"lock":2,"roots":{"util":"=0.1.0"},…}`, tệp gói
`.vis/pkg/util/0.1.0/src/main.vis` có. `main.vis` = `use pkg.util` + `print(util_version())`;
`other.vis` = `print(1)`; `amb.vis` = 2 `impl` trùng tên `lay` (theo ca VD-270).

| Sự kiện / ca | Kết quả (từ log) | Đọc |
|---|---|---|
| `didOpen A` (dùng `pkg`) | publishDiagnostics `diagnostics=0`, exit server 0, stderr rỗng | nạp module `pkg/util/0.1.0` thành công |
| hover `util_version` ×3 | contents `pkg/util/0.1.0/src/main: fn util_version() -> int`; **4,804 → 0,534 → 0,531 ms** | cache hit sau lần đầu (~9×) |
| completion `util_` ×3 | `items=1` `['util_version']`; **2,195 → 0,626 → 0,571 ms** | cache hit (~3,5×) |
| `didChange A` (full sync) rồi hover ×2 | diag 0; **7,466 → 0,499 ms** | đổi văn bản ⇒ invalidate đúng, rồi ấm lại |
| `didOpen B` + hover ×2 | `<builtin print>`; **3,101 → 0,549 ms** | cache riêng của B ấm |
| `didClose A` rồi hover B ×2 | vẫn `<builtin print>`; **10,261 → 0,620 ms** | `didClose` dọn **cả cache host** (B nguội lại), nhưng **không đóng/xoá buffer B** |
| `didOpen A` lại + hover | **3,798 ms** | nguội đúng sau invalidate |
| `shutdown` / `exit` | `result:null`, **LSP_EXIT=0**, stderr `''` | hợp đồng test/CI (EOF/exit) giữ nguyên |
| Ca phụ: hover `lay` trùng tên, chủ không suy được | **AMBIGUOUS_HOVER_RESULT=null** | VD-270: không đoán khi trùng tên (`AMB_LSP_EXIT=1` đúng hợp đồng `exit` không `shutdown`) |

## 2. Kết luận: **đúng thiết kế / hết hạn** ⇒ KHÔNG sửa mã

`#81` (`agent/SO-NO.md:168`, nguồn `R17 §5 · ST-100`, còn `mở`) gộp **4 vế**. Mỗi vế đã được
xử lý hoặc là lựa chọn thiết kế có chủ đích — phép đo §1 và mã hiện hành khớp nhau:

1. **“Cache LSP global (`thread_local`)” — HẾT HẠN bởi ST-317c/VD-294.** `1c814dd9` tách trạng
   thái phiên sang `AnalysisHost` tiêm được. `crates/vis-lsp/src/lib.rs:38-40,83` public
   `AnalysisHost`/`ThongKeCache`; `src/server/run.rs:38-40` giữ **một** host cho toàn phiên LSP;
   `src/analysis/host.rs:38-46` sở hữu buffer + `kq_cache` + `mod_cache` + `LoadState` + `rootUri`.
   `grep -rn thread_local crates/vis-lsp/` chỉ còn **comment** lịch sử (4 chỗ), không còn định
   nghĩa/`with` nào trong LSP. `thread_local!` còn lại ở `vis-loader/src/modules/state.rs:32-35`
   là **trạng thái mặc định cho CLI/API cũ** (`load_full*` giữ chữ ký) — LSP dùng đường
   `load_full_voi_text_trang_thai` với `LoadState` riêng (`modules/mod.rs:56-66`), nên **không rò**
   giữa hai phiên. Khoá hồi quy `tests/lsp_it/lsp_host.rs` + unit `host.rs:173-230` (2 host cùng
   URI/overlay khác nhau, 2 thread song song) chứng minh; ST-317c `DONE`/`APPROVED` ở
   `DECISIONS.md:4140,4152`, `lsp_it` 158/158.

2. **“Tệp dùng `pkg` luôn nạp lại / không hưởng cache” — HẾT HẠN ở tầng LSP.** Repro §1 cho thấy
   hover/completion lặp trên cùng `(uri,text)` dùng cache: **4,804 → 0,534 ms** (hover) và
   **2,195 → 0,571 ms** (completion) — không còn “luôn nạp lại” như R17 §5 đo thời ST-100.
   Cơ chế: `AnalysisHost::phan_tich` (`host.rs:119-136`) cache `Rc<KetQua>` theo `(uri, text)`;
   `phan_tich_module` (`module.rs:124-146`) cache item module theo `(use_dp, mtime,size)`.
   Đ phần “đọc lại” còn lại nằm ở `vis-loader/src/modules/nap.rs:141-154`: `use pkg.*` đi qua
   `doc_tep_goi` **đọc + so `file_sha` mỗi lần nạm nguội** — đó là hàng rào **toàn vẹn ST-71**
   (tamper ⇒ `VS0707`, đã kiểm ở #32/ST-336b), **không** phải cache LSP thiếu; bỏ kiểm SHA để
   “có cache” là đổi thiết kế bảo mật. `didChange` invalidate (7,466 ms) rồi ấm lại (0,499 ms)
   ⇒ cache vẫn đúng khi nguồn đổi.

3. **“`didClose` xoá toàn bộ cache” — ĐÚNG THIẾT KẾ (phạm vi = host).** `host.rs:72-78,138-143`
   `dong()` bỏ buffer + overlay của URI và `xoa_cache()` **toàn bộ cache của host đó**;
   `run.rs:164-172` gọi đúng đường này rồi publish `diagnostics:[]` + publish lại tài liệu liên
   quan (VS3-7). Repro §1 đo trực tiếp: B ấm 0,549 ms → sau `didClose A` **10,261 ms** (nguội),
   nhưng buffer B vẫn mở và hover B vẫn đúng — tức **xoá sạch để tránh overlay/module stale**,
   không phải xoá nhầm tài liệu khác. Chỉ **một host/phiên** bị ảnh hưởng; host khác (hoặc tiến
   trình LSP khác) giữ cache riêng (`host.rs:214-227`, `lsp_host.rs:39-56`). Đổi thành invalidate
   theo từng document là tối ưu hiệu năng có nguy cơ stale overlay khi module phụ phụ thuộc tài
   liệu vừa đóng ⇒ cần VD riêng, nằm ngoài thẩm quyền Builder.

4. **“Hover chỉ khi tên duy nhất” — ĐÚNG THIẾT KẾ VD-270.** `goi_y.rs:386-405` (`hover_truong`)
   và `:407-437` (`hover_phuong`) chỉ trả khi sau khi lọc theo chủ còn **đúng 1** ứng viên;
   `:439-445` (`hover_phuong_loi`) cần kiểu tĩnh rõ; `DECISIONS.md:3265` chốt *“không rõ chủ thì
   chỉ trả khi tên duy nhất; trùng tên ⇒ `None`, không đoán”*. Ca khoá
   `tests/lsp_it/lsp_hover_method.rs:226-246` `hover_phuong_thuc_trung_ten_tra_null` và repro §1
   (`AMBIGUOUS_HOVER_RESULT=null`) khớp nguyên văn.

Blast radius của lát này = **0** (0 dòng mã, 0 fixture/sổ nợ/API/SPEC đổi, gate xanh §4) ⇒
**không** vào diện DỪNG HOLD, không có gap bảo mật/ngữ nghĩa cần A0 vá gấp. Theo lệnh giao,
Builder **giữ `#81` nguyên trạng `mở`** và chỉ đề xuất A0 đóng.

**Caveat bắt buộc khi A0 đóng** (ghi nguyên vào sổ để không tái tranh cãi):

- Đóng `#81` nghĩa là công nhận **bốn vế đã hết hạn/đúng thiết kế**, **không** phải tuyên bố
  “LSP không còn đọc tệp `pkg`”: nạm nguội vẫn đọc + so `file_sha` (`VS0707` khi tamper); cái
  được cache là **kết quả phân tích theo `(uri,text)`** và **item module**, đo được 4,804→0,534 ms.
- `thread_local!` **vẫn còn** trong `vis-loader` cho CLI/API cũ; chỉ LSP dùng `AnalysisHost`.
  Không tuyên bố “đã xoá mọi `thread_local!` trong workspace”.
- `didClose` dọn **toàn bộ cache của host**, kể cả tài liệu khác đang mở (đo 0,549→10,261 ms).
  Đây là lựa chọn an toàn chống stale overlay; nếu muốn cache mịn theo document là **đổi thiết
  kế** cần VD mới (kèm đánh giá module phụ phụ thuộc), không phải fix trong lát này.
- Hover trả `null` khi **không suy được chủ mà tên trùng** là cố ý VD-270; không phải “hover hỏng”.
  Vế “biến gộp mọi phạm vi” (#65/#66/#28) vẫn là nợ riêng — **không** nhân đây để đóng #66
  (ST-354a/VD-370 đã giữ #66 mở: gap hiệu năng 68,64× cho completion sau `.`).

**Đề xuất A0** (không tự áp): đóng `#81` dạng **“đúng thiết kế / hết hạn”**. Gợi ý dòng thay thế
trong `SO-NO.md` §4:

```
| 81 | Cache LSP global (`thread_local`) + tệp dùng `pkg` luôn nạp lại; `didClose` xoá toàn bộ cache; hover chỉ khi tên duy nhất | R17 §5 · ST-100 · ST-317c/VD-294 · VD-270 | **đóng ở ST-355b** (`VD-…`, đúng thiết kế/hết hạn kèm caveat — `AnalysisHost` thay `thread_local!` ở LSP, cache `kq_cache` theo `(uri,text)` đo 4,804→0,534 ms / completion 2,195→0,571 ms trên tệp `use pkg.util`, `didClose` dọn sạch cache **của host** (B 0,549→10,261 ms nhưng buffer vẫn mở), hover trùng tên không rõ chủ trả `null` VD-270; nạm nguội vẫn so `file_sha` ST-71; 0 dòng mã) |
```

Nếu A0 chốt, §8 chuyển **17 mở / 178 đóng → 16 mở / 179 đóng** (tổng 215 giữ nguyên, VD-370).

## 3. Cổng

`./vis-dev gate --fast` chạy với `TMPDIR=/home/ps/vistmp/st355b/gate-tmp`,
`CARGO_BUILD_JOBS=2`, log `/home/ps/vislogs/st355b-gate-20261128T205547Z.log` (sha256
`f55db0b251a9d9f011d5877b6879334d334badc136597906f94612adb4016935`) ⇒ **PASS, GATE_EXIT=0**:
`fmt/clippy/R1..R4/self-test/build/doc-examples: OK`, nextest `Starting 3965 tests across 66
binaries (4 tests skipped)`, `Summary 3965 tests run: 3965 passed, 4 skipped` (60,415 s),
`--- L0 test: OK`, `vis-dev gate --fast: PASS (L1 chưa có tới khi có sim ViScript)`. Đếm tay
R8: `crates/vis-cli/tests` cấp 1 **8/15**, tổng `.rs` cấp 1 trong `crates/*/tests/`
**39/40**. **Không** diff `vis-diff`, **không** clippy riêng (chế độ VD-289); 0 tệp mã đổi
so với HEAD (`git status` chỉ có journal này lúc chạy cổng). Cùng số **3965/3965, 4 skip** với
mốc VD-370 ⇒ không hồi quy.

## 4. Trung thực

Builder **không** sửa mã/products/docs/sổ nợ; chỉ journal + artefact ngoài repo. Repro là phép
đo trên binary worktree này, không phải tuyên bố 3 OS hay phát hành. `ST-309` vẫn `BLOCKED`,
không tag. Mọi kết luận “đúng thiết kế” ở trên có bằng chứng mã + frame LSP tương ứng; phần
nào không đo được (cross-host in-process) dẫn khoá hồi quy có sẵn của ST-317c thay vì suy đoán.
