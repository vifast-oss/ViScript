<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R132 — Báo cáo ViScript (Sóng ST-515/ST-516/ST-517: Unknown/E-lat, builtin, soundness #245/#248/#249/#250)

- **Round:** R132
- **HEAD:** `c357afd9` (`[ST-00]` đóng sổ ST-517h; mã cuối ở `52c2db5e` — báo cáo này không đổi mã)
- **Ngày:** 2026-12-12
- **Phạm vi:** ST-515a–i (Unknown C1–C3, E-a/b/c giữ `TypeRef T`, #242/#243/#244) +
  ST-516a–l (builtin table 3 tầng, #229/#230/#231/#236/#238/#247) +
  ST-517a–h (#232 hash, #245-R1, #248-A/B, #249-A/B, #250).
- API-STD **318**/26, `API-CODES` **57**, `VBC1 VERSION = 2`, `size_of::<Value>() == 32`, 0 `unsafe`.
  Phát hành giữ **PAUSED** (v0.4.0 vẫn Latest, không tag mới).

## 1. Tóm tắt

- **Quy mô ba đợt** (dải commit gộp, gồm cả `[ST-00]` đóng sổ từng lát):
  ST-515 `c157ebe0..c6786268` = **12 commit / 54 tệp / +2258 −202**;
  ST-516 `faf9b429..ce332779` = **15 commit / 43 tệp / +4354 −1201**;
  ST-517 `ad4a6fc3..52c2db5e` = **8 commit / 18 tệp / +884 −44**.
- **ST-515 — Unknown + E-lat**: thêm `Type::Unknown` tách khỏi `{error}` (C1 reader/dispatcher,
  C2 producer + bump `PHIEN_BAN` `unk1`, C3 cổng đếm trần + tha riêng trần-Unknown vào `Opt`);
  giữ `TypeRef T` trong thân hàm/method generic thay `erase_gen` (E-b/E-c) ⇒ return/gán
  `list[T]` vào `list[int]` bị chối tĩnh `VS0412`; đóng #242 lõi, #243, #244; ghi nợ #245/#248/#249.
- **ST-516 — builtin + upcast**: bảng builtin 53 hàng dùng chung HIR/tyck/runtime/LSP
  (S1 xương → S2-1..5 điền bảng và chuyển từng tầng, giữ nguyên văn chẩn đoán/trap);
  #238 upcast `dyn Sub → dyn Base` trong container; #236 `collect_impl` xuyên module;
  #229 host dyn method cho container; #230 `MethodRet` nguyên thuỷ/container + `show` tĩnh;
  #231 kiểm thân mặc định gọi `self.<m>` khác trait ⇒ `VS0403` tĩnh; #247 `task[T]` chữ thường.
- **ST-517 — hiệu năng + soundness**: #232 `bam_khoa` đệ quy nhất quán `eq_value` + `HashIndex.so_none`
  (10k khoá bản ghi ~5,0s → 25ms debug); #249-A self `impl Hop[T]` mang `T` thật (tầng hạ,
  `self.khong_co` generic đổi `VS0501`→`VS0405` tĩnh có chủ đích); #245-R1 cờ `pat_err` arm-local
  qua if/match + p9 lưu-rồi-annot; #248-A/B `Unknown` qua method/Call/container;
  #250 concrete → `dyn` trong Opt/map/Result/tuple/lồng hai lớp.
- **Quyết định kiến trúc**: VD-601..VD-610. VD-608 loại H1/H2 của Iceman vì chặn oan `print(x)`/
  record literal; VD-609 không mở ngoại lệ Opt mà mở `rong` qua phương thức giữ-rỗng;
  VD-610 nhận `N? → dyn Base??` PASS đồng bộ `int? → int??`, hoãn Tier B generic record/enum vì nghịch biến.
- **Corpus — ghi rõ trục, không cộng/trộn**: runnable `sem` giữ **549** ca (499 `.vis` + 50 `.vish`;
  lõi core **511**). `diag_cmp`: **446 xanh / 70 lỗi biên dịch / 33 lỗi chạy** (core **408/70/33**;
  ST-515h lật `generic/prov-list-t-tra-list-int` `.out→.err`). Conformance `fixtures=577` không đổi.
  `lang_it` cuối kỳ **606/606**; nextest toàn workspace **4441 passed / 3 skipped** trên `psvn`.

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| `gate --fast` trên `ps` | **PASS** mọi lát ST-515/516/517 (fmt, clippy, R1..R10, DAG 5 tầng, docs, L0, vi-du-smoke 94/94) |
| `gate --fast` trên `psvn` | **PASS** trên tip mã từng lát; lượt cuối @`52c2db5e`: **4441 test, 0 fail** (2 slow, 3 skip) |
| `vis-diff` 100000 | **lech=0** tại các lát chạm compiler/runtime/VM (seed `3523158054`); bộ nhanh 2000 seed `20261115` cũng `lech=0` |
| `lang_it` / `diag_cmp` / `types_it` | `lang_it` **606 passed**; `diag_cmp` 446/70/33; `types_it` **221 passed** |
| Test đích từng lát | ST-517a hash property; #245 p1–p10; #248 probe 12/12 S2; #250 probe 33 xanh/38 đỏ đúng; ST-516 test khoá chẩn đoán/trap nguyên văn |
| Tài liệu + báo cáo | `vis-docs-check` PASS; `report-check` PASS (130 báo cáo, 1020 hàng QUEUE phủ đủ) |
| Bất biến | 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`; R1 (≤1500 dòng/tệp) và R8 (≤15/40 tệp test) giữ |

## 3. Việc đã xong theo đợt

### 3.1 ST-515 — Unknown và E-lat

- **ST-515a** `b8af32b2`: #243 `await` lồng qua container; lower học `static_ty`/`type_of` cho `Await`,
  phantom đệ quy vào literal container có guard rỗng; lật `ret_await_long_243`.
- **ST-515b** `219c6e7c`: lõi #242 destructure trần — `pat_err_sym` tại lá Bind trong pattern cấu trúc,
  vào `EnvSnap`, cổng kiểu-cuối đọc vế trần có provenance; khoá if-let/ctor/gán.
- **ST-515c/d** `59950fb0`/`66a39fe4`+`45c66ecd`: #244 residual `spawn` của #243; alias plain-bind;
  hết chẩn đoán thừa khi annot `let … else` không giải được.
- **ST-515e** `dfc78ee2`+`eb7152c7`+`1e93c72d`: Unknown C1–C3; bump `PHIEN_BAN` `unk1` + ghim khoá cache;
  vá hồi quy where/lời-gọi-trên-Unknown; test `ret_unknown_tran_c3`.
- **ST-515f–i** `812fb919`/`86275271`/`3278b298`/`40b769d7`: nền `gens_than` + carve thân generic;
  trần Unknown bắt ở mọi biên annot (giữ tha `Opt`); E-b/E-c giữ `TypeRef T` trong thân hàm/method.
  #224 đóng; nợ #248/#249 mở.

### 3.2 ST-516 — builtin và upcast

- **ST-516a** `22982a68`+`c12193bb`: #238 `dyn Sub → dyn Base` lá đơn và trong container
  (chỉ lá `dyn`; `int??` vẫn chối theo VD-241).
- **ST-516b/d/e** `5358cad7`/`df8a1227`/`8353e448`: #236 VS0302 xuyên module; #247 `task[T]`;
  #229 host `call_dyn_method` cho container.
- **ST-516c/f/g/i/j/k**: bảng `builtin_method` 53 hàng, lần lượt dùng ở HIR, tyck (S2-3b),
  runtime (S2-4) và LSP (S2-5); test S2-3a khoá nguyên văn chẩn đoán trước refactor.
- **ST-516h/l** `136838b1`/`5307707d`: #230 `MethodRet` + `show` tĩnh; #231 kiểm thân mặc định
  gọi `self.<m>` khác trait ⇒ `VS0403` tĩnh thay vì xanh rồi trap `VS0501`.

### 3.3 ST-517 — hiệu năng và soundness

- **ST-517a** `ad4a6fc3`: #232 hash đệ quy khoá phức hợp; `so_none` buộc quét tuyến tính khi có entry `None`.
- **ST-517b** `a0fc466f`: container ép `dyn` theo tên trần (list/map/set/stream).
- **ST-517c/d/e** `5bea1631`/`d65d8b35`/`ae7dfc3c`: #248-A dispatcher giữ `Unknown`; #249-B mặc-định
  trường generic kiểm tại khai báo; #249-A self `impl Hop[T]` mang `T` thật.
- **ST-517f** `ceae4d12`: #245-R1 — `arm_pat_ban` capture trước `tra_env`, `ban_pat` siết theo biên giá trị,
  provenance qua `let`/`var` (p9). H1/H2 của Iceman bị bác bỏ vì chặn oan biến sạch.
- **ST-517g** `51556bd2`: #248-B — `chua_unknown_long` xét `from_hieu`, lá `Call` không cứu-hộ,
  `rong` qua `get/map/filter/find/first/last`; 12/12 ca S2 bắt tĩnh, ca rỗng giữ xanh.
- **ST-517h** `52c2db5e`: #250 — `dyn_upcast_ok_n` đệ quy Opt/List/Set/Stream/Map/Result + tuple,
  nâng `Opt` đúng một lớp có `da_nang`+`!same`; 17 ca dương AR lật xanh.

## 4. Sổ nợ

- **Tổng: 250 = 11 mở / 234 đóng / 0 chuyển VS3 / 4 không làm có lý do / 1 điều hướng.**
- **Đã đóng trong ba đợt**: #224, #226, #229, #230, #231, #232, #236, #238, #242 (lõi), #243, #244,
  #246, #247, #249-A, #249-B (khai báo), #245-R1, #248-A/B, #250 (phần chính).
- **Còn mở, đã thu hẹp**:
  - #245: R2 (không-biên `ys[0]` in thẳng) gộp họ container/#248; R3 (false-positive annot let-else) hoãn ngữ nghĩa;
    R4/R5 chưa repro; R6 (double-diag Tuple/List) cần probe riêng.
  - #248: ca 98 `x.upper() + 1` (`kieu_nut(Bin)`); đường `?.` còn gộp `Unknown→Error` gây nhiễu; ca không biên
    annot vẫn trap runtime theo thiết kế.
  - #249: C hoãn (C1 lỗ bind-only lặng — cần C2 obligation hoặc C1b chỉ-`Show`); B-residual dựng-trong-thân-generic;
    nợ cũ `Pair[A,B]` trả `Pair[B,A]` đọc trường `VS0403` (baseline cũng lỗi).
  - #250: Tier B generic record/enum (`Box[N] → Box[dyn]`) không sound vì nghịch biến; map-key `dyn` cần bound
    `Hashable`; set literal chưa probe được do cú pháp `VS0201`.
  - #225, #234, #235, #237, #239, #240, #241 giữ nguyên trạng thái từ R131.

## 5. Bất biến và quy trình

- **Bất biến sản phẩm**: 0 `unsafe`; `VBC1 VERSION = 2`; `size_of::<Value>() == 32`; `API-CODES = 57`;
  không xoá tag nội bộ; tag/release giữ PAUSED.
- **Cổng mỗi lát**: `./vis-dev gate --fast` trên `ps` + `psvn`, `VIS_DIFF_N=100000 ./bin/vis-diff` `lech=0`
  khi chạm compiler/runtime/VM, test đích; đỏ ngoài ngân sách VD-602 = dừng lát.
- **Quy trình**: cặp subagent free (Iceman + Muse/SubQ thay thế) chỉ đọc cho recon/patch-plan; phiên chính
  implement/merge; commit `[ST-00]` docs tách khỏi `[ST-###]` mã; mọi thông điệp tiếng Việt có dấu.
- **Cấu trúc**: R1 (≤1500 dòng/tệp `src/`) và R8 (≤15 test binary `vis-cli`/≤40 tệp test cấp 1 workspace)
  giữ; test mới đặt trong aggregator sẵn có (`dyn_ret_bprime.rs` cuối kỳ 1414 dòng).

## 6. Phát hành và việc tiếp theo

- **Phát hành: PAUSED.** v0.4.0 vẫn là bản Latest trên GitHub; ba đợt này không tạo tag/release mới.
  Điều kiện mở lại Pha Phát hành (`VD-288`) vẫn cần clippy `--all-targets -D warnings` 3 OS + smoke soak
  1 chu kỳ 3 OS trước khi đóng băng mốc.
- **Việc tiếp theo gợi ý**:
  1. Đóng nốt nợ #248 hẹp (binop-98, đường `?.`) và probe R6 của #245.
  2. Thiết kế #249-C2 (obligation kiểm tại instantiation) hoặc chốt C1b chỉ-`Show`.
  3. #250 Tier B nếu có thiết kế nghịch biến an toàn; map-key `dyn` cần bound `Hashable`.
  4. Báo cáo vòng kế và bài học ba đợt (Unknown/E-lat/builtin/soundness) cho Agent 0.
