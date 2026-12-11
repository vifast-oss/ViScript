<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# R131 — Báo cáo ViScript (Sóng ST-513/ST-514: dynlit→B′, siết dyn, cổng kiểu-cuối và vá tiền-hợp-nhất)

- **Round:** R131
- **HEAD:** `9069de3a` ([ST-00] đóng sóng Đợt 1 — head của báo cáo này; `42791b8b` [ST-514n] là mốc mã/cổng cuối Đợt 1, không phải head)
- **Ngày:** 2026-12-11
- **Phạm vi:** `ST-513a–i` (dynlit→B′/Show, đã hợp nhất `main` tại `c7061936`) +
  `ST-514a–n` (trait_methods→flatten→VS0302→B′ return→#222/#224P/#223/lambda-expect/#217→
  vá l/m/n theo luật dừng Đợt 1 của Agent 0) + đợt docs Đợt 1 (`[ST-00]`, VD-599/VD-600).
- API-STD **318**/26, `API-CODES` giữ **57** (giữ nguyên từ R130). Từ v0.2.0 tăng +60 hàm/+6 module.

## 1. Tóm tắt

- **Quy mô hai đợt**: ST-514a–n tính từ mốc hợp nhất ST-513 `c7061936..42791b8b` là
  **30 commit / 99 tệp / +3721/−193**; dải đo gộp `5343e9c2..42791b8b` phủ ST-513b–i + ST-514a–n là
  **42 commit / 129 tệp / +5870/−319** (ST-513b–i riêng: 56 tệp +2197/−177; ST-513a `5f3c87e8`
  riêng: 21 tệp +231/−38, đứng trước mốc `5343e9c2` nên không nằm trong dải gộp).
- **ST-513a–i (dynlit→B′/Show, VD-598)**: record literal có annot kiểu tên ép `dyn` không còn trap
  `VS0501`; hậu kiểm giữ tên theo `expect`, chuẩn hoá dispatch dyn, trait mặc định qua dyn
  (`self` mang `dyn Trait`, wrapper impl từ thân mặc định kể cả trên kiểu nguyên thuỷ);
  đóng lỗ hổng trường bản ghi ẩn danh (ST-513f, nhãn `vd241`); Show nhất quán (`Error.show()`
  qua đường động, kiểm arity ở tyck); B′ thay lát B — tyck ghi ngược id đích theo span cho literal
  ẩn danh ép thành công, codegen/interp dựng bản ghi theo bảng xuyên qua loader và `HirImage`.
  Đợt này đóng #220 (ST-513e), #216/#219 (ST-513h), #218 (ST-513i) và chuyển #221 sang
  không-làm-có-lý-do (thay bởi B′); đã hợp nhất vào `main` tại `c7061936`.
- **ST-514a–k (VD-597 Q1–Q8)**: a `trait_methods` mang kiểu tham số + `origin`, nhánh dyn kiểm arity
  cứng rồi ép từng đối số (sai kiểu `VS0412` thay vì lọt lặng); b mở int→float runtime thật tại điểm
  ép theo quyết định đảo Q2 có điều kiện (lát duy nhất bump nhãn cache `intfloat`, đóng #233);
  c dọn builtin `$dyn` chết (`SIGS` 31→30); d flatten siêu-trait #228 bằng BFS vào `trait_methods`;
  e mở rộng `VS0302` ở ba điểm phát (wrapper mặc định, `collect_impl` xuyên module, derives);
  f nối B′ vào return ở ba call-site; g đóng #222 phương án B (match trên subject `{error}` bắt buộc
  nhánh bắt-tất-cả); h #224(P) cờ provenance `gen_sym` song song env, 0 đổi phân loại; i đóng #223
  cổng kiểu-cuối (`empty_sym`/`coerce_cuoi` ở 23 biên); j lambda-expect điền tham số/trả về từ
  `Fn`-expect; k đóng #217 bằng vị từ khoá đệ quy `la_kieu_khoa_hop_le` cho set/map.
- **Vá tiền-hợp-nhất l/m/n**: l vá F1/F2 từ rà soát rủi ro (phantom đệ quy qua container và đếm nhánh
  if-match cho `Ok`/`Err`/`None`/`Some`, khử trùng `VS0302` ở điểm A xuyên module);
  m vá gốc cổng #223 bằng thay-phantom đệ quy theo đích trong tệp mới `hop_phantom.rs`
  (xoá `moi_ctor`/`co_tao_hinh_ctor`/`than_ctor_hinh`, hết chu trình hàm mũ);
  n vá săn-phá trên m theo luật dừng Đợt 1 (`ao_ctor` chỉ hoà-hợp ô ảo Result/Opt, trường record theo
  kiểu thật kèm sentinel `Ten[{error}]`, `kieu_nut` cho `await` async-call và `None`/container rỗng,
  cổng mở cho lá `Var` + wrapper ép cổng tại điểm cập nhật `With`). Ba lát không chạm `cache.rs`.
- **Corpus — ghi rõ trục, không cộng/trộn**: trục runnable `sem` đi **526 → 532 (ST-514g, +6 `match-error-*`) → 537 (ST-514i, +5 `prov-*`) → 549 (ST-514j, +12 lambda-expect)**, tức **549 ca runnable = 499 `.vis` + 50 `.vish`** (`SO_CA = 549`, `crates/vis-cli/tests/lang_it/sem.rs:135`; lõi core 511). Trục `diag_cmp` là thước khác trên cùng corpus: **447 xanh / 69 lỗi biên dịch / 33 lỗi chạy = 549** (core 409/69/33 = 511). Trục conformance/coverage cũng riêng: **`fixtures=577`** ca `.vis` giữ nguyên theo sim-xcheck (không ghi 549 vào `fixtures`).
- **Nhãn cache `PHIEN_BAN`**: chuỗi cuối `…-bprime-intfloat-2026-12-11`, khoá ghim
  `6ff4ad088205f68c590b64852ab199f68f37d12112f5a668dff6b7d23059bb64` (`6ff4ad08…`,
  `crates/vis-loader/src/cache.rs:439`); trong ST-514 chỉ ST-514b bump (`intfloat`), ST-514a giữ hậu tố
  ngắn `…-show-bprime`, ST-514c..n giữ nguyên chuỗi dài.
- **Sổ nợ cuối đợt docs Đợt 1**: **243 = 17 mở / 221 đóng / 0 VS3 / 4 không làm / 1 điều hướng**
  (từ 236 = 11/220/0/4/1: đóng #227 → 10/221, cộng thêm #237–#243 → 17/221; 17+221+0+4+1 = 243).
  Mục mới: #237 P-C1 kiểm xét-hết tại instantiation, #238 upcast `dyn Sub → dyn Base`,
  #239 literal `-1` vào ô float, #240 literal `float?`, #241 dọn `VisDyn`,
  #242 destructure `{error}` trần, #243 `await`-lồng chối oan.
- **Phát hành: giữ PAUSED — đợt này không tag mới, không tạo release mới (VD-600, quyết định Agent 0 ngày 2026-12-11).** Trạng thái GitHub thật đã kiểm bằng `gh release list` tại thời điểm làm Đợt 1 (2026-12-11): `v0.4.0` là **Latest** (2026-12-10); trước đó `v0.3.0`, `v0.2.0`, `v0.1.1`, `v0.1.0` đều là Release chính thức — năm release giữ nguyên, không xoá/không dời. Đoạn này chỉ ghi nhận hai phương án đang cân nhắc (phát hành `v0.5` sau Đợt 1 hay chờ sau Đợt 2 kiến trúc kiểu); quyết định thuộc Agent 0, **không khẳng định `v0.5` đã được duyệt** (chi tiết ở mục 6).
- **Đợt 2 khởi động theo quyết định Agent 0: kiến trúc kiểu — chỉ recon + VD thiết kế, không sửa code trong đợt này** (bảy câu hỏi recon ở mục 6). Trên cây chốt `42791b8b`, `gate --fast` PASS ở `ps`+`psvn`, `vis-diff` 100000 tại `42791b8b` `lech=0` (seed `3523158054`, 68,6s).

## 2. Kiểm chứng

| Hạng mục | Kết quả |
|---|---|
| Cổng `gate --fast` trên `ps` (lát n, `42791b8b` — mốc đo cổng ST-514n) | **PASS** ở lượt chốt `ps6` (clippy OK, luật R1..R10 OK, vi-du-smoke 94/94, `lang_it` 585 passed; `dyn_ret_bprime` đủ **13/13** test `ok`). Lượt PASS tạm `ps4` không phải lượt chốt (xem mục 5). |
| Cổng `gate --fast` trên `psvn` (lát n) | **PASS** (`vis-remote-exit=0`, vi-du-smoke 94/94, 13 dòng `PASS … dyn_ret_bprime::*`) |
| `clippy` workspace `-D warnings` | **PASS** ở lượt chốt (các lượt đỏ trung gian ở mục 5) |
| `vis-diff` 100000 tại `42791b8b` (mốc đo ST-514n) | `lech=0`, seed `3523158054`, 68,6 giây |
| Head của báo cáo (tip gộp Đợt 1 trước khi đưa bộ ba R131 vào `main`) | `9069de3a` ([ST-00] đóng sóng Đợt 1 — head của báo cáo này; commit đưa R131 vào là con trực tiếp của nó, chỉ thêm bộ ba báo cáo) |
| Corpus trục runnable `sem` | 526 → 532 (ST-514g) → 537 (ST-514i) → **549** (ST-514j) = 499 `.vis` + 50 `.vish`; lõi core 511 |
| Corpus trục `diag_cmp` | **447 xanh / 69 lỗi biên dịch / 33 lỗi chạy = 549** (core 409/69/33 = 511) — trục đối chiếu chẩn đoán `check`/`run`/`run-vm`, không trộn với trục runnable ở trên |
| Coverage/conformance | `fixtures=577` ca `.vis` giữ nguyên theo sim-xcheck (danh sách tệp conformance không đổi giữa hai mốc; 577/577 xanh khi `gate --fast` PASS trên cây chốt ST-514n `42791b8b`) |
| Quy mô thay đổi | ST-514a–n (`c7061936..42791b8b`): 99 tệp +3721/−193; dải gộp (`5343e9c2..42791b8b`): 129 tệp +5870/−319; ST-513b–i: 56 tệp +2197/−177; ST-513a riêng: 21 tệp +231/−38 |
| Nhãn cache | `PHIEN_BAN` chốt ở hậu tố `intfloat`, khoá ghim `6ff4ad08…` tại `crates/vis-loader/src/cache.rs:439` (chỉ ST-514b bump trong ST-514; l/m/n không bump) |
| Test tích hợp mới chính | `dyn_v20.rs` (ST-513 + ST-514a/e), `dyn_ret_bprime.rs` mới ở ST-514f và được nối tiếp ở các lát l/m/n (chốt 13/13 ở lát n) |
| Phát hành trong đợt này | **Không tag mới, không tạo release mới** — tag/release giữ PAUSED (VD-600, Agent 0, 2026-12-11); `v0.5` chưa quyết, chưa duyệt |
| GitHub Releases (`gh release list`, kiểm 2026-12-11) | `v0.4.0` **Latest** (2026-12-10); `v0.3.0`/`v0.2.0`/`v0.1.1`/`v0.1.0` đều là Release chính thức; số liệu tại thời điểm kiểm |

## 3. Thay đổi

Đợt ST-513 (đã trên `main`) và ST-514a–n sửa chủ yếu vùng `dyn Trait`, ép kiểu và chẩn đoán: nhiều chương trình trước đây trap lúc chạy (`VS0501`, exit 101) hoặc lọt lặng sai kiểu nay chạy đúng hoặc bị chối tĩnh sớm với gợi ý sửa. Các thay đổi cụ thể:

- **Bản ghi literal vào `dyn` không còn trap; literal đưa thẳng vào đích `dyn` cũng chạy** (ST-513a/b/i). Literal có chú thích kiểu tên mang đúng tên kiểu lúc chạy nên ép `dyn`, để trong `list[dyn …]` hay đứng ở vị trí trả về đều dispatch đúng, và kiểu đích truyền qua `with`/`try`/lambda:

  ```vis
  let hs: HocSinh = {ten: "An", diem: 9}
  print(nhan(hs))              // nhan(x: dyn Hien) — trước đây trap VS0501
  print(nhan({ten: "An", diem: 9}))  // literal thẳng vào dyn: chạy (ứng viên duy nhất khớp cấu trúc)
  let b: CoList = a with xs: []     // expect lan qua `with`, rồi ép dyn vẫn đúng
  ```

  Giới hạn còn lại: biến ẩn danh đã tạo trước không có chú thích (`let r = {ten: "An", diem: 9}` rồi `nhan(r)`) vẫn bị chối **`VS0412`** — cần chú thích `let r: HocSinh = …` hoặc dùng constructor `HocSinh(ten: …, diem: …)`.

- **`Show` nhất quán: `derives Show` in có tên kiểu như `print`, và `Error.show()` chạy được** (ST-513h):

  ```vis
  type P derives Show:
      x: int
      ten: str
  print(p)          // P(x: 1, ten: a)
  print(p.show())   // P(x: 1, ten: a) — trước đây in {x: 1, ten: a}
  print(e.show())   // Error: như print(e), kể cả qua dyn/đường động
  ```

  Gọi thừa đối số bị chối tĩnh: `e.show(1)` → **`VS0401`**.

- **Đối số của lời gọi qua `dyn` nay được kiểm kiểu và số lượng, thay vì lọt lặng** (ST-514a): sai kiểu bị **`VS0412`**, sai số đối số bị **`VS0401`** (trước đây nhánh `dyn` chỉ kiểm số lượng rồi để sai kiểu lọt qua exit 0):

  ```vis
  fn qua(v: dyn F, s: str) -> int:
      v.lay(s)      // lay cần int -> VS0412
  fn qua2(v: dyn F) -> int:
      v.lay()       // thiếu đối số -> VS0401
  ```

- **Số nguyên literal vào `float` là `float` thật ở runtime, ở mọi biên ép** (ST-513i thống nhất biên `let`; ST-514b mở return/container/enum/`Some` và qua `dyn`): `json.encode` in `1.0` thay vì `1`, `math.abs` chạy trên giá trị này, kể cả trong list/map, trường bản ghi, `Some(…)` và đối số qua `dyn`. Vẫn bị chối như trước: **biến** `int` (không phải literal) vào `float` — `let n = 1; let x: float = n` → **`VS0412`**; và `let x: float? = 1` (literal trần vào `float?`, không qua `Some`) → **`VS0412`** (phần sót này đã ghi sổ #239/#240).

  ```vis
  use std.json
  let a: float = 1
  print(json.encode(a))                 // Ok(1.0)
  print(json.encode([1.0, 1]))          // Ok([1.0,1.0])
  let x: float? = Some(1)               // Ok(1.0)
  fn f() -> float: return 1             // Ok(1.0)
  ```

- **`dyn Sub` gọi được method thừa hưởng từ siêu-trait** (ST-514d): kể cả `show()` qua `dyn Hien: Show`; method thừa hưởng có tham số `float` cũng nhận literal đúng:

  ```vis
  trait Sub: Base: …
  fn qua_sub(v: dyn Sub) -> str:
      v.b()          // method của Base — trước đây VS0412 kể cả đúng kiểu
  fn qua_hien(v: dyn Hien: Show) -> str:
      v.show()       // thừa hưởng từ Show
  ```

  Chưa làm (giữ nguyên hiện trạng): upcast `dyn Sub` → `dyn Base` vẫn bị chối **`VS0412`** (“cần `dyn Base`, được `dyn Sub`”, đã ghi sổ #238) — phải giữ kiểu `dyn Sub` hoặc truyền thẳng giá trị cụ thể.

- **Phương thức mặc định của trait dùng được qua `dyn`, nhưng hai nguồn cùng cấp một method bị `VS0302`** (ST-513e/g; ST-514e/l): `impl` thiếu method có thân mặc định vẫn hợp lệ và gọi tĩnh lẫn qua `dyn` đều dùng thân mặc định (ghi đè trong `impl` thắng). Ngược lại, trộn thân mặc định của trait này với ghi-đè của trait kia cùng tên, hoặc hai thân mặc định cùng tên trên cùng kiểu, hoặc `derives Show` gặp trait thứ hai ghi đè `show` đều bị chối **`VS0302`** nêu rõ hai tên trait — kể cả khi `derives` nằm ở module khác, và chỉ phát đúng một lỗi:

  ```vis
  trait A:
      fn m(self) -> str: "A-default"
  trait B:
      fn m(self) -> str        // impl B ghi đè m + A cấp mặc định m -> VS0302
  ```

- **Giới hạn B′ ở `return` của hàm generic (neo #224)** (ST-513i; ST-514f): literal/`Var`/`Call` vào `Hop[T]` rồi ép `dyn` dispatch đúng ở cả hai engine, và lỗi kiểu ở `return` giờ chỉ đúng vị trí biểu thức; nhưng field là phép toán chạm `T` vào `dyn` vẫn trap, không bị chối tĩnh:

  ```vis
  fn tao() -> Hop[int]: return {v: 2}          // qua(tao()) -> "Hop 2"
  fn tao_gen[T](x: T) -> Hop[T]: return {v: x} // qua(tao_gen(3)) -> "Hop 3"
  fn tao_genbin[T](x: T) -> Hop[T]: return {v: x + 1}  // ép dyn vẫn trap VS0501, exit 101
  ```

- **`match` trên giá trị chưa xác định kiểu bắt buộc nhánh bắt-tất-cả; lambda chưa chú thích nhận kiểu từ `Fn`-expect** (ST-514g/j): thiếu nhánh `_`/tên trần không guard bị **`VS0402`** kèm gợi ý “thêm nhánh `_` hoặc chú thích kiểu của biểu thức bị thử” (miễn trừ gốc `self` theo VD-262); lambda viết thiếu chú thích tham số/trả về được điền từ kiểu `Fn` đích, gồm cả lambda là đối số của `list.map/filter/each/any/all/find` (tham số nhận đúng kiểu phần tử). Thân lambda sai kiểu bị bắt ngay tại lambda: `[1, 2, 3].map(x => x + "a")` → **`VS0414`**; `filter` mà thân không trả `bool` → **`VS0412`**. (Lambda vào hàm generic như `ap[T]` giữ nguyên như cũ.)

  ```vis
  fn chon[T](x: T):
      match x:
          true: print("dung")
          _: print("khac")     // bắt buộc khi subject là {error}
  let f: fn(int) -> int = (x) => x + 1
  print([1, 2, 3].map(x => x + 1))
  ```

- **Khoá của `set`/`map`: `float`/`NaN` được nhận; khoá chứa `fn`/`chan`/`task`/`cap`/`dyn`/`stream` bị chối ở mọi độ sâu** (ST-514k): phần tử `set` và khoá `map` phải so sánh bằng được theo cấu trúc — bản ghi (kể cả chứa `list`) vào được và khử trùng theo cấu trúc; `float` trước đây bị chối nay được nhận, với ngữ nghĩa `NaN` đã khoá bằng test (`NaN == NaN` là false nên mỗi lần chèn `NaN` là một phần tử riêng, tra lại không được). Bị chối **`VS0412`** ở literal lẫn đường chú thích, kể cả nằm sâu trong bản ghi: `set{g}` với `g` là `fn`, `map[fn(int) -> int, int]`, `map[chan[int], int]`, record có trường `fn` làm khoá…

  ```vis
  let s = set{1.5, 1.5, 2.5}          // được nhận, len = 2
  let nan = 0.0 / 0.0
  print(set{nan, nan}.len())         // 2
  print(set{P(x: 1), P(x: 1), P(x: 2)}.len())  // 2
  ```

- **Cổng `{error}` cuối: phần tử chưa suy được kiểu bị `VS0412` kèm gợi ý chú thích tại điểm khai báo** (ST-514i, vá gốc ST-514m/n): giá trị/lambda mà kiểu còn chứa phần tử chưa suy (`{error}`) không nguồn generic tới kiểu cuối bị chối tĩnh ở đúng điểm khai báo — kể cả khi đi qua biến (`let v = h("s")` rồi mới gán vào kiểu có chú thích) và trường `with`; một phần tử hỏng làm hỏng cả container chứa nó. Nhánh `Ok`/`Err`/`None`/`Some` thật (kể cả trộn với biến đã có kiểu cụ thể) vẫn qua bình thường:

  ```vis
  let h = fn(x): Ok(x)
  let v = h("s")
  let w: Result[int, str] = v        // VS0412: "chú thích kiểu tường minh tại điểm khai báo hoặc điền phần tử cụ thể"
  let r2: R = r with v: h("s")       // VS0412 tại điểm cập nhật `with`
  let v2 = Err("e")                  // vẫn qua:
  let xs: list[Result[int, str]] = [v2]
  ```

- **Thay đổi thuần nội bộ, không có bề mặt người dùng riêng** (ghi để đối chiếu, không thành tính năng): gỡ builtin `$dyn` chết (ST-514c), cờ provenance `gen_sym` chỉ-đọc không đổi phân loại (ST-514h), chuẩn hoá tên dispatch dyn nội bộ (ST-513c/d) và các bump nhãn cache/tách `hop_phantom.rs`. Phần nhìn thấy của ST-514l/m/n nằm ở `VS0302`/cổng `{error}` ở trên.

Kỹ thuật từng lát (đọc kèm mục 1): ST-513a–i (`5f3c87e8` → `fe041953`, hợp nhất `main` tại `c7061936`) — a dynlit, b lát A hậu kiểm theo `expect`, c `Span.to_str` đi đường động, d chuẩn hoá tên dispatch dyn, e trait mặc định qua dyn (đóng #220), f trường bản ghi ẩn danh (VD-241), g trait mặc định trên kiểu nguyên thuỷ, h Show nhất quán (đóng #216/#219), i B′ thay lát B (đóng #218, #221 không-làm-có-lý-do). ST-514a–k (`2d031ef3` → `0ee59448`, VD-597) như mục 1. ST-514l/m/n (`290a5929` 4 tệp +114/−4; `9d5a5406` 5 tệp +695/−210 gồm tệp mới `crates/vis-types/src/tyck/hop_phantom.rs` +451; `42791b8b` 4 tệp +279/−28): vá tiền-hợp-nhất và săn-phá cổng #223 như mục 5; không bump nhãn cache. Docs-only: hồi tố QUEUE ST-513a–i + ST-514a–k (`46f95ba0`, 965→985 hàng) và VD-598; các `[ST-00]` đóng mục nợ #222/#223/#217/#228; đợt docs này đóng #227, cấp #237–#243, ghi hàng QUEUE l/m/n và VD-599/VD-600.

## 4. Cổng

Bất biến giữ nguyên: `API-CODES` **57**, `VBC1 VERSION = 2`, `Value` **32B**, **0 `unsafe`**; tag/release giữ **PAUSED** theo VD-600, **không tag mới** (tag mới nhất vẫn `v0.4.0`). Chế độ Phát triển Kiến trúc (VD-289): `./vis-dev gate --fast` mỗi lát, kèm `VIS_DIFF_N=100000 ./bin/vis-diff` (`lech=0`) khi chạm compiler/runtime/VM; không soak dài, không fuzz dài, không lặp 3× full gate trong đợt này.

Chốt lượt cuối của lát n (mốc đo `42791b8b` [ST-514n]): `gate --fast` PASS trên `ps` (lượt chốt `ps6`) và `psvn`; `vis-diff` 100000 tại `42791b8b` `lech=0` (seed `3523158054`) — mốc cổng này không tự nó khẳng định cổng đã chạy lại trên head `9069de3a`. Chi tiết ở bảng mục 2, chuỗi đỏ→xanh ở mục 5.

## 5. Kiểm chứng subagent

Fleet đo và đối chiếu độc lập: thống kê từng lát ST-514a–m bằng `git show --stat` (hai bản đối chiếu độc lập khớp nhau và khớp tự đo lại ở mục 2), rà soát rủi ro tiền-hợp-nhất đa góc trên cây `7c5c3eb9`, và các vòng săn phá chỉ-đọc trên `hop_phantom.rs` (đối chiếu interp ≡ VM).

- **Tiền-hợp-nhất bắt F1/F2 → vá l**: F1 cổng #223 bắn oan ca hợp lệ khi `Ok`/`Err`/`Some`/`None` nằm trong container ở nhánh if/match; F2 `VS0302` nhân đôi ở ca xuyên module điểm B. Cả hai vá ở lát l.
- **Lát m vá gốc** theo rà soát đa góc: thay-phantom đệ quy theo đích thay cho cơ chế `moi_ctor` cũ.
- **Chuỗi đỏ→xanh của lát n** (`42791b8b`, trên máy `ps`): bốn bước lifetime → R1 → `diag_cmp` opt-list → `lat255` thuộc **nền lát m** (`9d5a5406`), không gộp vào n; chuỗi thật của n tách riêng như bảng dưới.
- **Săn phá trên m bắt F-1/F-2/F-3 → vá n**: F-1 hoà-hợp `Var` mù cả hai ô `Result` (lọt qua mọi vị trí container/record/return/đối số); F-2 trường `With` chứa lời gọi chưa-suy lọt qua `record_co_error_long`; F-3 `await` lời-gọi async hợp lệ trong bản ghi bị chối oan. Ba họ vá ở lát n và khoá bằng test var-bẩn/chuỗi-`With`/`await`-lồng trong `dyn_ret_bprime.rs`.

### Kiểm chứng — chuỗi đỏ→xanh lát ST-514n (`42791b8b`) trên máy `ps`

| Lượt | Đỏ gặp (bằng chứng trong log) | Nguyên nhân và sửa | Xanh ở lượt nào |
|---|---|---|---|
| `[nền m]` clippy | `needless_lifetimes` tại `hop.rs:10,21` (`ten_ctor_call`/`ctor_result_arg`) | Lifetime tường minh thừa. Sửa: bỏ `'x` tường minh ở cả hai hàm. | Lượt m sau qua tầng clippy |
| `[nền m]` luật R1 | `hop.rs: 1736 dòng > 1500` | `hop.rs` phình sau phantom đệ quy. Sửa: tách `hop_phantom.rs` (+451 dòng) + `pub(crate)` cho `chua_error_*`. | Mọi lượt m sau: R1..R10 OK |
| `[nền m]` `diag_cmp` + `lat255` | `derive-eq-opt-list-float` thừa `VS0412 {xs: {error}}`; `lat255` `await` trong record `{v: await a}` bị `VS0412` | Trường record chưa xét kiểu nút thật; `kieu_nut` thiếu `Await`/`Spawn`/`ChanNew`. Sửa: xét trường theo kiểu nút thật (nhánh `Some(at)`/`Some(Type::Error)`/`None` trong `record_co_error_long`, `hop_phantom.rs:177–218`), bổ sung `Await`/`Spawn`/`ChanNew` cho `kieu_nut`. | M chốt xanh ở `st514m-gate-ps5.log` |
| `[n]` N1 — `ps` | 3 FAIL/585 passed ở `cli_it`: dogfood `bao-cao-lop.vis:84` trường `diem: None` bị `VS0412 SinhVien[{error}]`; `diag_cmp` `derive-eq-map-float.vis:5` `run-vm` thừa `VS0412 P[{error}]` so với `check` (chỉ `VS0403`) | Trường record chưa xét kiểu thật của biểu thức trường và chưa có sentinel `Ten[{error}]`. Sửa: trường xét theo `kieu_nut` của biểu thức trường, ô ảo constructor được `ao_ctor` hoá-hợp theo đích, record bẩn toàn cục in sentinel `Ten[{error}]`. | Hai họ ca này qua từ `ps2` |
| `[n]` N2 — `ps2` | `dyn_record_literal_expect_va_duong_gia_tri` đỏ: biến cục bộ mang `{error}` trần ở đuôi `return` bị `VS0412 HocSinh[{error}]` (`main.vis:39:5`) | Env đã khôi phục snapshot. Sửa: lá thuần có nút trần `Some(Type::Error)` hoặc không suy được (`None`) thì rơi về phantom theo ô nguồn `from` (`hop_phantom.rs`). | Ca này `ok` từ `ps4` trở đi |
| `[n]` N3 — `ps3` | Clippy `redundant_guards` tại `hop_phantom.rs:196`: `Some(at) if matches!(at, Type::Error)` | Guard trùng pattern. Sửa: viết gọn `Some(Type::Error)`. | `ps4`: clippy OK |
| `[n]` N4 — `ps4` | **PASS tạm:** `gate --fast: PASS`, smoke 94/94; `dyn_ret_bprime` 12 tên `ok` | Chốt ở mã trung gian trước đợt mở rộng lá — không phải mốc cuối. | Bị N5 phủ định ngay sau |
| `[n]` N5 — `ps5` | **Đỏ 8 ca** (580 passed/8 failed): `span_tep` get-select và `vish_cmd_body` body-multi bị `list[{error}]`, `vis_test` lệch thứ tự/exit, `diag_cmp` ca xanh `hoi-cham-lo/ok` (`check` xanh nhưng có chẩn đoán, `run` ≠ `run-vm`) | Mở cổng kiểu-cuối cho mọi lá quá tay. Sửa: thu hẹp `truc_tiep_mo_rong` chỉ còn lá `Var` (Call/Field/Try/pipeline giữ miễn trừ ST-514i), wrapper `With` ép cổng đệ quy vào trường của chính `with`, lá nút trần/không suy được rơi về ô nguồn `from`. | Cả 8 ca qua ở N6 |
| `[n]` N6 — chốt `ps6` + `psvn` | Không còn FAIL: clippy OK, R1..R10 OK, smoke 94/94, `gate --fast: PASS` trên cả hai máy | — | `dyn_ret_bprime` đủ **13/13** tên `ok` (lượt `ps4` tạm chỉ có 12, thiếu `ret_bare_var_va_with_tail`) |

- **Săn phá chốt trên `42791b8b`**: các lỗ cũ của m/n đã kín, các đối chứng hợp lệ (`await` mọi vị trí trực tiếp, `None`/container rỗng, nhánh trộn, generic qua biến) đều qua. Theo luật dừng Đợt 1 còn **2 họ ghi nợ**: (i) **#242 destructure `{error}` trần** — biến sinh từ destructure/match-bind mang `{error}` trần lọt qua lá `Var`, xác nhận ở dạng hợp lệ `if let`/`let-else` (`let w: int = x` in `s` cả hai engine) — dạng bare không `else` bị VD-260 chặn trước bằng `VS0412`, không ghi exit 0; (ii) **#243 `await`-lồng FP** — `await tao()` trong record-literal lồng qua container bên trong record-literal ngoài bị chối `VS0412` oan (biên lỗi: outer-record + container + record + await; đối chứng record→record và không-`await` cùng hình dạng đều qua). Hai họ này được **khoá test hiện trạng** (kỳ vọng lật khi vá) và **gắn Đợt 2** — không vá phantom tiếp trong ST-514.

## 6. Việc tiếp theo

### Quyết định của Agent 0 + lộ trình

Căn cứ: báo cáo tổng trạng thái `agent/BAN-GIAO-A0-2026-12-11.md` (§8: Q-A..Q-I; §9 là đề xuất của Agent 2, tự ghi rõ là [ĐỀ XUẤT]). Chỗ ghi “Agent 0 phê duyệt” là giữ khuyến nghị của Agent 2; chỗ ghi “chỉnh sửa/không phê duyệt” là Agent 0 đổi hướng so với §9.

- **Q-F — Agent 0 chỉnh sửa, không phê duyệt khuyến nghị khoá bộ ba ở Q-A/§9 Đợt 2 của Agent 2:** Luật đích chính thức là cấm trùng tên phương thức giữa các trait trên cùng một kiểu; mức mở rộng VS0302 ở ST-514e là luật đích, không phải chỗ chối tạm chờ nới bằng khoá bộ ba. Đây là câu chốt nền trước mọi thiết kế dispatch tiếp theo.
- **Q-A — Không làm khoá bộ ba + `Trait.m(x)` trong lộ trình gần:** Đóng ca A3/#236 bằng mở rộng VS0302 xuyên module cho cặp inherent-vs-mặc-định ở Đợt 3. #235 (`lower_fn` tra sym bằng `.find()` đầu tiên): sửa nếu rẻ, không rẻ thì giữ sổ chờ đợt thích hợp. #225 (dispatch thiếu chiều trait): giữ mở ở mức phòng thủ, ưu tiên thấp — bề mặt đã được luật Q-F/VS0302 che ở CLI. Ghi chú tương lai: nếu khi nào cần chiều trait thì lấy tĩnh tại điểm gọi, không bọc `VisDyn`.
- **Q-H upcast — Agent 0 phê duyệt hướng có sổ nhưng chỉnh sửa cách gắn đợt:** Ghi sổ ngay #238 (`dyn Sub → dyn Base` hiện vẫn `VS0412` ở tham số/annot), làm ở Đợt 3 sau một lượt recon xác nhận phạm vi chỉ đổi tyck; không còn gắn kèm gói khoá bộ ba như khuyến nghị (a) cũ ở §8.
- **Q-B P-C1 — Agent 0 phê duyệt cấp số ngay:** Mở sổ #237 cho kiểm xét-hết tại instantiation (thay `T` bằng kiểu thật tại điểm gọi rồi xét-hết lại, gỡ chặn-oan của phương án B ở #222), xét lại trong Đợt 2 kiến trúc kiểu thay vì chờ có ca chặn-oan thật mới cấp số.
- **Q-C/Q-D builtin — Agent 0 phê duyệt thứ tự bảng-trước-show:** Q-D làm một bảng đăng ký builtin dùng chung (lower/tyck/runtime) trước; Q-C mở `show()` tĩnh cho nguyên thủy chỉ sau/sau khi có bảng đó, để không sinh đặc cách cứng thứ ba. Trong lúc chờ: cấm đặc cách builtin lẻ tẻ.
- **Q-E dispatch — Agent 0 phê duyệt, mở rộng sang tài liệu:** Ra VD chốt dispatch tra theo tên chuỗi (không có quyết định “vtable số” nào trước đây), sửa chữ “vtable” trong SPEC/ADR/COMPATIBILITY cho khớp mã, và mở sổ #241 dọn `VisDyn` (hiện không còn điểm tạo trong sản phẩm, chỉ còn ở test).
- **Q-G float — Agent 0 phê duyệt đóng #227, tách phần sót:** Phần chính int→float runtime thật đã đóng ở ST-514b; đóng sổ #227 ở đợt này, phần sót tách thành #239 (literal `-1` vào ô float chưa ép runtime thật) và #240 (literal vào `float?` trần / generic suy-`T` giữ chối); các biên ngoài literal trần còn lại giữ ngoại lệ thiết kế literal-trần-only đã ghi ở #233, không mở rộng thêm trong Q-G.
- **Q-I tài liệu — Agent 0 phê duyệt:** Thêm một câu tường minh “`dyn Eq` ⇒ `VS0301`” vào SPEC (quyết định đã có ở VD-597 Q4 nhưng SPEC chưa có câu này).
- **Lộ trình đổi hướng so với §9 của Agent 2:** Đợt 1 đóng sóng ST-514 sạch sổ (giữ nguyên). Đợt 2 đổi từ “khoá bộ ba” sang **kiến trúc kiểu** — generic/#224 + gốc `{error}` (sinh/chấp nhận `{error}` làm wildcard ở `erase_gen`/`same`), recon + VD trước, không sửa code ngay. Đợt 3 nguyên thủy/builtin (gồm đóng #236 bằng VS0302 xuyên module và upcast #238 sau recon). Đợt 4 hiệu năng (khoá phức tạp #232 + số đo dyn). Đợt 5 SPEC §12 (15 hạng mục chưa đặc tả + các lệch mốc ở §6.3 của BAN-GIAO).

### Known issues / nợ mở cuối sóng

Sổ nợ sau đợt docs này: **243 = 17 mở / 221 đóng / 0 chuyển VS3 / 4 không làm / 1 điều hướng** (đóng #227; thêm mới #237–#243).

| Số | Tiêu đề | Mức | Đợt đích |
|---|---|---|---|
| #224 | Thân generic bị xoá kiểu (`erase_gen` → `{error}`) | sai lặng (nhánh khác trap `VS0501`) | Đợt 2 — kiến trúc kiểu |
| #237 | P-C1: kiểm xét-hết tại instantiation | chối oan (gỡ chặn-oan có chủ đích của #222) | Đợt 2 — kiến trúc kiểu |
| #242 | Destructure `{error}` trần (dạng if-let/let-else hợp lệ lọt; bare let bị VD-260 chặn trước) | sai lặng | Đợt 2 — kiến trúc kiểu |
| #243 | Await lồng bị chối oan | chối oan | Đợt 2 — kiến trúc kiểu |
| #226 | Đặc cách phương thức builtin viết tay rải rác | tổ chức | Đợt 3 — nguyên thủy/builtin |
| #229 | `str` cài trait người dùng gọi qua `dyn` trap `VS0501` | trap | Đợt 3 — nguyên thủy/builtin |
| #230 | Gọi tĩnh phương thức trait trên kiểu nguyên thủy bị `VS0403` | chối oan | Đợt 3 — nguyên thủy/builtin |
| #231 | Thân mặc định gọi phương thức trait khác không được kiểm tĩnh | trap | Đợt 3 — nguyên thủy/builtin |
| #235 | `lower_fn` tra sym bằng `.find()` đầu tiên (điểm 14) | sai lặng (tiềm ẩn; hiện bị `VS0302`/`VS0403` che ở CLI) | Đợt 3 — nguyên thủy/builtin (nếu rẻ) |
| #236 | Derives gộp chung một `HImpl{trait_name: None}` (điểm 15b; mặt xuyên module còn lặng) | tổ chức | Đợt 3 — nguyên thủy/builtin (mặt xuyên module) |
| #238 | Upcast `dyn Sub → dyn Base` bị `VS0412` | chối oan | Đợt 3 — nguyên thủy/builtin |
| #225 | Dispatch dyn khoá `(type, method)` thiếu chiều trait | sai lặng | Phòng thủ ưu tiên thấp theo VD-600 |
| #232 | Map key bản ghi dùng quét tuyến tính | hiệu năng | Đợt 4 — hiệu năng |
| #234 | Variadic trait cần cờ riêng khi gỡ impl-match variadic | tổ chức | Nhỏ/chờ chốt (variadic, cùng lát gỡ impl-match) |
| #239 | “-1” literal (biên int→float còn chối) | chối oan (chờ chốt) | Nhỏ/chờ chốt |
| #240 | `float?` literal (plain vào `float?` còn chối) | chối oan (chờ chốt) | Nhỏ/chờ chốt |
| #241 | Dọn `VisDyn`/`Value::Dyn` | tổ chức | Nhỏ/chờ chốt |

- Hợp nhất tip (Đợt 1 đã xong): đã merge `--ff-only` về `main` tới `9069de3a`, head của báo cáo này đã ghi ở dòng đầu — `42791b8b` [ST-514n] chỉ là mốc mã/cổng cuối, không cập nhật HEAD của R131 sang tip sau này; xoá nhánh theo VD-288 sau khi cổng xanh.
- **Đợt 2 — kiến trúc kiểu: chỉ recon + VD thiết kế, không sửa code trong đợt này.** Mốc nền về mã là `42791b8b` ([ST-514n] — mốc mã cuối Đợt 1, không phải tip `main`): cổng kiểu-cuối (#223), phantom theo đích (`hop_phantom.rs`), `gen_sym`/`empty_sym` đã vào cây ở Đợt 1 — Đợt 2 không vá tiếp các lớp này, chỉ trả lời bảy câu hỏi và chốt thành VD để Agent 0 duyệt trước mọi lát code:
  - **(1) Tham số kiểu cứng (E) trong thân generic:** `T` chỉ khớp `T` (và bound), thay `erase_gen` → `{error}`. Recon chốt điểm sửa tại 6 điểm `erase_gen` vào thân (`tyck/mod.rs:496,592`, `tyck/hop.rs:1259`, `tyck/truong.rs:211`, `tyck/phuong_thuc.rs:123,135`), env hai lớp có cần không bên cạnh `gen_sym`/`empty_sym` (`tyck/mod.rs:217-220`), `same()`/`coerce` hiểu `TypeRef T` chưa giải thế nào (nhánh `TypeRef` ở `hop.rs:389-393` hiện so tên + đối số), và phần nào của phantom/provenance/cổng kiểu-cuối rút bỏ được sau E (`ao_ctor`/`hop_theo_dich`/`kieu_nut` ở `hop_phantom.rs:59,119,259`, `gen_sym`, `empty_sym` — mỗi ứng viên nêu rút hẳn / giữ thu hẹp / giữ nguyên kèm lý do).
  - **(2) Tách `{error}` “phục hồi sau lỗi” khỏi “chưa suy”:** một `Type::Error` hiện gánh hai nghĩa (lỗi đã báo lan truyền im lặng để khỏi lỗi dây chuyền, và “chưa suy được” bị wildcard `({error},_)=>true` trong `same()` tại `hop.rs:374` chấp nhận mọi kiểu — gốc các ca xanh oan). Recon đề xuất kiểu riêng/cờ đi kèm và lộ trình bỏ wildcard theo lát nhỏ, mỗi lát giữ nguyên hành vi phục hồi sau lỗi.
  - **(3) Đo thực nghiệm (không commit):** bật thử `same()` chặt trên cây tạm rồi đếm trên corpus trục runnable 549 (499 `.vis` + 50 `.vish`) + `lang_it`: bao nhiêu ca đổi phân loại, phân nhóm nguyên nhân. Đây là việc của recon Đợt 2 — Đợt 1 chưa đo, không ghi số đoán vào sổ; kết quả đo là đầu vào bắt buộc của VD thiết kế.
  - **(4) Kế hoạch chia lát và ngân sách corpus:** mỗi lát một commit độc lập qua cổng riêng (`./vis-dev gate --fast`, kèm `VIS_DIFF_N=100000 ./bin/vis-diff` khi chạm compiler/runtime/VM). VD mở lát phải khai số ca đổi phân loại cho phép theo nhóm nguyên nhân; chạm ngân sách thì dừng để Agent 0 quyết, không tự nới. Thứ tự lát do rủi ro quyết định: lát rẻ đo được trước, lát E sau cùng.
  - **(5) Quan hệ mục 5.1 (lower tự suy kiểu):** `first_known`/`type_of`/`static_ty`, `elem`/`key`/`value` chốt ở lower, `If`/`Match.ty = {error}` — phần nào dồn về tyck trong Đợt 2, phần nào để sau (đặc biệt `If`/`Match.ty` vì nuôi trực tiếp wildcard ở mục (2)); recon chỉ nêu hiện trạng + lựa chọn + chi phí, quyết định thuộc VD.
  - **(6) P-C1 (#237):** kiểm xét-hết tại instantiation có còn cần riêng sau E (khi thân generic giữ `T` thật) hay gộp vào kiểm bound/instantiation chung — recon trả lời kèm một ca đo cụ thể (match thiếu nhánh trên `T`).
  - **(7) Nợ #242 + #243:** xử lý trong Đợt 2 theo thiết kế mới, không vá phantom tiếp; recon chốt mỗi họ thuộc lát nào và điều kiện mở lát; họ nào phải hoãn thì VD ghi rõ điều kiện mở lại.
  - Ngoài phạm vi Đợt 2: không thêm đặc cách builtin lẻ, không đo hiệu năng dyn trên cơ chế sắp thay, không sửa code ở bất kỳ lát nào trước khi VD thiết kế được chốt.
- Đợt 3: nguyên thủy/builtin theo mục 6 (bảng builtin trước, `show()` tĩnh sau; đóng #236 bằng VS0302 xuyên module; upcast #238 sau recon chỉ-tyck; #229/#230/#231/#226, #235 nếu rẻ).
- Đợt 4: hiệu năng (khoá phức tạp #232 + số đo dyn). Đợt 5: SPEC §12.
- **Phát hành: chờ Agent 0 quyết giữa phương án (1) `v0.5` sau Đợt 1 và phương án (2) chờ sau Đợt 2 kiến trúc kiểu; trước khi bỏ PAUSED phải đạt đủ điều kiện tối thiểu:** Đợt 1 xong; không còn sai lặng P0/P1 ngoài các neo có chủ đích đã ghi; macOS có bằng chứng máy thật; SPEC §12 neo phiên bản + các lệch ở mục 6.3 được sửa; một chu kỳ cổng hai máy trên tip phát hành. Phương án (1) ưu là tiến bộ so với `v0.4.0`, không hồi quy; nhược là phát hành khi còn lỗ hệ kiểu đã biết #224 (thân generic bị xoá kiểu → sai lặng/trap, sổ mở), đồng thời ở dạng đang cân nhắc thay “bằng chứng máy thật macOS” bằng công khai “chưa kiểm máy thật” — điểm căng này chưa được chốt, nằm trong phần Agent 0 cần quyết cùng lựa chọn (1)/(2). Phương án (2) ưu là hệ kiểu sạch hơn; nhược là Đợt 2 lớn nhiều lát nên mốc phát hành lùi xa. Tag/release giữ PAUSED tới khi đủ điều kiện; không tag mới trong đợt này.
