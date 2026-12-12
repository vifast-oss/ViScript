<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# BLOCKED — ViScript

> **Trạng thái hiện hành (`VD-656`, 2026-12-12)**: **0 mục `BLOCKED` đang mở trong tệp này** (`1114` hàng
> `QUEUE`, cuối `ST-585a` DONE; `ST-526b` đã đóng hành chính vì nợ #251 đóng ở `ST-530a`/`VD-625`); sổ `SO-NO.md` `252 = 6 mở / 241 đóng / 0 chuyển VS3 / 4 không làm / 1 điều hướng` — 6 mục mở là nợ sổ, không phải mục bị chặn). Toàn bộ
> các mục §1–§20 bên dưới đều là **hồ sơ lịch sử đã đóng**, được giữ nguyên văn để tra cứu theo `VD-142`.

Người ghi: **Agent 2**. Mỗi mục: task, lý do, chặn bởi ai/cái gì, cần gì để mở.
Quy tắc 2.5: kẹt **hai lần** cùng một ý ⇒ ghi vào đây, **đổi nhánh**, không thử lần ba.

## 1. REVIEW — chờ Agent 0 duyệt

| Task | Trạng thái | Nội dung chờ | Cần gì để mở |
|---|---|---|---|
| ~~ST-02a~~ | **DONE** | Đã duyệt 2026-11-12 (SPEC-lex + Phụ lục A sau errata). Không còn chặn ST-04..ST-09 | — |

**ST-02a đã DONE**; ST-04..ST-09 mở theo phụ thuộc. `ST-02b`, `ST-03`, `ST-10` độc lập.

## 2. BLOCKED theo bảng `review/PATCH-BRIEF.md` §2

| Task | Chặn bởi | Cần gì để mở |
|---|---|---|
| ST-03 | ST-01 | khung `viscript/` + `./vis-dev check` chạy; 3 case âm cho luật cấu trúc |
| ST-04 | — | ST-02a DONE |
| ST-05 | ST-04 | lexer xanh bảng token vàng + fuzz 10 phút + NFC/NFD |
| ST-06 | ST-05 | parser + CST lossless (100 % fixture tài liệu parse) |
| ST-07 | ST-05 | như trên |
| ST-08 | ST-05 | như trên |
| ST-09 | ST-06, ST-07, ST-08 | CmdCST + `vis-fmt` + runner `--check` xanh |

Không có phụ thuộc vòng. Không có task nào bị chặn vì thiếu quyết định: QD §7 đã chốt từ vựng, chế độ lệnh, ngữ nghĩa lõi (xem `DECISIONS.md` VD-11..VD-22).

## 3. Câu hỏi cho Agent 0

Khi phát sinh (SPEC thiếu/mâu thuẫn): ghi ở đây kèm dẫn chứng (`tệp:dòng`), đề xuất + **ví dụ cụ thể**, rồi chuyển task kế.
**Không mục nào dưới đây chặn ST-04** — ST-04 đã chọn cách đọc bám §1/§3/§8 và ghi rõ trong code + `JOURNAL`.

| # | Từ task | Dẫn chứng | Vấn đề | Cách ST-04 đang làm | Đề xuất cho Agent 0 |
|---|---|---|---|---|---|
| **Q1** | ST-04 | `docs/viscript/SPEC-lex.md:176`, `:178` | Hai **ví dụ** §8 lược token trong danh sách kỳ vọng: `\tif => !VS0107 INDENT` (thiếu `KW(if)`) và `(1 +\n 2) => INT + INT` (thiếu `(` `)`). Đọc nguyên văn thì không thể dùng làm golden tự động | `.tok` ghi **danh sách đầy đủ** `!VS0107 INDENT KW(if)` và `( INT(1) + INT(2) )`, kèm dòng `//` chép nguyên văn ví dụ gốc ⇒ **siết**, không nới | ghi rõ ở §8 "danh sách kỳ vọng là đầy đủ" (hoặc đánh dấu `…` cho chỗ lược) để ST-05 khỏi lặp lại tranh luận |
| **Q2** | ST-04 | `SPEC-lex.md:23` + `ViScript-thiet-ke.md` §2.4 (bảng escape) | `char` **không** có escape: escape chỉ định nghĩa cho `"…"`, `"""…"""`, `b"…"`, `p"…"`. Hệ quả: `'\n'` là VS0105 (2 scalar) và **không viết được** literal dấu nháy đơn | lexer theo đúng §1/§3 (đúng 1 scalar, không escape) | quyết định vòng 2: hoặc thêm escape cho `char` (§1 + §3), hoặc ghi rõ "dùng `'` = U+0027 qua `\u{27}` trong chuỗi" |
| **Q3** | ST-04 | `SPEC-lex.md:33` vs `:129-131`, `:169-170` | §1 xếp `.. ..= $ ^ # ##` vào `PUNCT`, nhưng §5/§6/§8 đòi kind riêng (`RANGE`/`RANGE_EQ`, `DOLLAR`, `CARET`, `SET_LBRACE`) | `..`/`..=` là `Kind::Punct` (golden nhận bí danh `RANGE`/`RANGE_EQ`); `$`/`^`/`set{` là kind riêng; `#` **không bao giờ** thành `PUNCT` (chú thích thắng) | ghi một dòng ở §1: "`.. ..=` là PUNCT, golden §8 gọi RANGE/RANGE_EQ; `$ ^` là DOLLAR/CARET ở chế độ lệnh; `#` luôn là chú thích" |
| **Q4** | ST-04 | `SPEC-lex.md:28` + `:54` vs `:57` và `ViScript-thiet-ke.md` §2.4 | Phạm vi escape của `b"…"` **mâu thuẫn nguồn**: bảng §1 ("ASCII + `\xNN`") và §3 dòng 54 ("chỉ `\xNN`") nói chỉ có `\xNN`, còn danh sách escape chung ở §3 dòng 57 và thiết kế §2.4 lại xếp `b"…"` vào nhóm có đủ `\n \t … \u{…}` | ST-04 chọn cách đọc **chặt** (SPEC-lex đứng trước thiết kế): chỉ `\xNN`; `b"\n"`, `b"\\"`, `b"\u{41}"` ⇒ **VS0102**. Hệ quả: muốn một byte `\` phải viết `b"\x5c"` | chốt một câu ở §3: dạng `b"…"` có những escape nào (nếu cho đủ bộ thì sửa `decode_bytes` — một chỗ, có test) |
| **Q5** | ST-04 | `SPEC-lex.md:22` (`INT '.' [0-9]+`) vs `:42` (`_` chỉ giữa hai chữ số) | `_` **trong phần lẻ** của `FLOAT`: §1 viết phần lẻ là `[0-9]+` (không có `_`), nhưng §2 lại phát biểu luật `_` chung cho literal số | ST-04 áp luật chung của §2: `1.2_` / `1.2__3` ⇒ VS0104; `1.2_3` **hợp lệ** (FLOAT `1.2_3`, một `_` giữa hai chữ số). Nếu đọc §1 theo nghĩa hẹp thì `1.2_3` phải là `FLOAT(1.2)` + `IDENT(_3)` | chốt: hoặc cấm hẳn `_` trong phần lẻ (§1), hoặc cho phép theo §2 như hiện tại — sửa một chỗ trong `scan_number` |

**Phụ thuộc ngoài của ST-04 (cần Agent 0 ghi nhận, không phải BLOCKED):** `vis-syntax` thêm
`unicode-normalization` (MIT OR Apache-2.0 AND Unicode-3.0) + `unicode-ident` (như trên) + `tinyvec`
(Zlib OR Apache-2.0 OR MIT) — tất cả trong allowlist QD §9.3. Dùng cho NFC toàn tệp (VD-11) và UAX #31
(`IDENT`). Hệ quả: `reports/R1-viscript.md` (ST-10, DONE) ghi "0 phụ thuộc ngoài" **không còn đúng**;
đề nghị ghi lại ở báo cáo vòng sau.

## 4. Dòng OS **không** bị chặn bởi mục 1–2

`v2/agent/QUEUE.md` còn KT-05/KT-12 READY (đã xong, chờ lật); KT-09 BLOCKED; KT-04d/T26 DONE ⇒ dòng ViScript được chạy (D2-20). Hai dòng độc lập; KT-04d REVIEW không cản dòng ViScript.

Câu hỏi mở của dòng ViScript: **YC-14** trong `v2/agent/BLOCKED.md` §3 (duyệt ST-02a đúng mẫu, xung đột `04xx`, lật ST-02b/ST-03).

## 5. BLOCKED ngoài phạm vi quyết định (đợt 25, 2026-11-17)

| Task | Chặn bởi | Cần gì để mở |
|---|---|---|
| **ST-147** (**BLOCKED phần Windows**, `fd16d7d1`) | Hạ tầng cổng đã xong theo **VD-150** (`bin/vis-dev` + `test/fixtures/run_fixtures.sh` export `PYTHONIOENCODING=utf-8`, `PYTHONUTF8=1`): gate **macOS PASS** `[exit=0]`, **10/10** bước, L0 **1159/0**. Trên `psvn` self-test **11/12** (ST-144: 7/12 — 6 ca lỗi encoding đã xanh) nhưng cổng **dừng ở bước self-test**, chưa qua bước 5. Ca 7 còn đỏ vì **mã sản phẩm**, không phải encoding: `crates/vis-cli/src/cli/check.rs:82` tách basename bằng `path.rsplit('/')` ⇒ trên Windows `phu` luôn khác rỗng ⇒ nhánh `--syntax` (dòng 97) **giữ** chẩn đoán kiểu ⇒ khối `x = 1` trong ca bị coi là đỏ ⇒ câu `ngoại lệ cũ: …` không bao giờ in. VD-150 chỉ cho hạ tầng cổng; VD-146 cấm sửa sản phẩm cho Windows ⇒ **không sửa**. | Agent 0 cấp **VD + task VS3** cho **một dòng** sửa `check.rs` (dùng `Path::file_name`, hoặc tách cả `'/'` và `'\\'`) **kèm ca khoá** cho cả hai dấu phân cách (vì sửa mà không có ca thì có thể tái phát). Sau đó ca 7 xanh ⇒ self-test **12/12** và cổng đi qua bước 5 (dự kiến dừng ở `doc-examples` hoặc L0 — ~100 ca đỏ Windows thuộc VS3). Bằng chứng: `JOURNAL/st147-gate-psvn.log` (sha256 `25e57182828198e8accdc62f8eb003c1a9156869bf42009cf88e07aa7c94fe46`, khớp hai phía), `JOURNAL/st147-chan-doan-psvn.log` (sha256 `5e2123c27083d8951db2255ff4f0a45adf031be10e53d345070604a062dc613c`, khớp hai phía), `JOURNAL/st147-psvn-env.log` (VD-136). |

## 6. BLOCKED-CHO-A0 — chờ Agent 0 quyết định thiết kế (ST-163, nợ **#146**) — **ĐÃ GỠ theo VD-176**

> **ĐÃ GỠ 2026-11-17 (VD-176)**: Agent 0 chọn **(A)** — `quyen.rs:472` `metadata` → **`symlink_metadata`**, chứng minh **tất định** bằng điểm chèn `#[cfg(test)]` (không dựa số vòng); loại (B)/(C). Việc thi hành ở **ST-174**; đóng `#146` khi mục 2 của VD-176 đạt. Nội dung dưới giữ để tra lịch sử.

**Trạng thái**: `#146` đã **phân loại (b) — TOCTOU THẬT, CHỈ macOS, khớp `VD-145`** (không phải lỗi test:
nội dung lọt là `"NGOAI"` thật). Ca **không** bị sửa, kỳ vọng `ro_ri == 0` **không** đổi, `#146` **giữ mở**.

**Cơ chế (đo được, có vết)**. Trên macOS `duong_dan_cua_handle` trả `KhongCo` (`crates/vis-cli/src/ngoai.rs:286-289`),
nên `xac_nhan_handle` rơi về `xac_nhan_sau_mo` (`crates/vis-cli/src/quyen.rs:459-485`) — xác nhận **theo tên**:
`sau = chuan(p)` (canonicalize) rồi **sau đó** đối chiếu `std::fs::metadata(&sau)` (`quyen.rs:472`) với
`(dev, ino)` của handle. `std::fs::metadata` **đi theo symlink**, còn `sau` là **chuỗi lấy từ syscall trước**:
kẻ đổi `root/tep` xen **giữa hai syscall** làm `metadata` trả inode của **tệp ngoài root** trên một **tên vẫn
nằm trong root** ⇒ `kiem_canon(sau)` xanh ⇒ **trả nội dung ngoài**. Vết thật (`JOURNAL/st163-toctou-macos.log`,
vòng 21 627):

```
xac_nhan_sau_mo(truoc=/…/root/tep, sau=/…/root/tep,
                danh_tinh_handle=(16777229,57186948), metadata(sau)=(16777229,57186948))
 | doc(dai=5, danh_tinh_handle=(16777229,57186948), duong_dan=KhongCo)
   sau_doc: symlink_metadata=symlink=true,(16777229,57195256), metadata=(16777229,57186948),
            chuan(p)=/…/ngoai.txt
```

Đo: mac **4 lần đỏ / 8 100 000 vòng** (nội dung `"NGOAI"`, 5 byte); `ps` **0 / 4 100 000** (Linux quyết định
trên `/proc/self/fd`). **`VD-145` đã ghi đúng** ("đo 0/50 000 nhưng **KHÔNG** bảo đảm theo cơ chế") — ST-163 đo
được **cơ chế hỏng** và **cửa sổ cụ thể**, không chỉ "đo được 0".

| # | Phương án | Việc phải làm | Điều kiện / rủi ro | Ước lượng |
|---|---|---|---|---|
| **A** (đề xuất) | **Vá 1 dòng trong tầm VS2**: `quyen.rs:472` `std::fs::metadata(&sau)` → `std::fs::symlink_metadata(&sau)` | Khi tên vừa bị đổi thành symlink, `symlink_metadata` trả inode **của symlink** ≠ inode handle ⇒ **từ chối**; cửa sổ còn lại (giữa `chuan` và `symlink_metadata`) không còn tạo được "tên trong root + vật ngoài root" | Không đổi API/kỳ vọng/ca; phải chứng minh bằng **≥4M vòng** mac + 3 nền gate; vẫn là "kiểm theo tên" nên **không** thay `VD-145` | 0,5 h |
| **B** | **Chờ VS3 `#137`** (fd→path trên macOS: `fcntl(F_GETPATH)`) — bỏ hẳn xác nhận theo tên | Đúng hướng thiết kế VS3 (mục 4 trong `JOURNAL/st155-vs3-dieu-tra.md` §7) | Cần `libc`/ngoại lệ `unsafe` ⇒ **ngoài VS2** (D2-17) | 2–3 task VS3 |
| **C** | Giữ ca + **tách kỳ vọng theo nền** (`cfg(target_os = "macos")` cho phép `ro_ri` nhỏ) | Sửa **kỳ vọng ca cũ** | **Chỉ A0 được duyệt** (AGENTS §4.2); che lỗi thật; **không** đề xuất | 0,25 h |

**Câu hỏi cho Agent 0.** (1) Chọn **A / B / C** (đề xuất **A**, rồi **B** ở VS3). (2) Nếu **A**: có cho phép sửa
`xac_nhan_sau_mo` (đường đọc macOS) **trong VS2** dù `VD-145` đã hoãn fd→path sang VS3 không? (3) `#146` giữ **mở**
tới khi có quyết định; ca **không** đổi, **không** `#[ignore]`, **không** đổi ngưỡng.

## 7. ĐÃ GỠ — ST-171 (tách repo ViScript), 2026-11-17 (gỡ 17/11 21:5x)

Hai mục **ngoài phạm vi tự quyết** của Agent 2 (VD-165(g), VD-179 §4). Cả hai **không** chặn
phần đã làm (repo mới build + gate PASS trên mac/ps); chỉ chặn bước **remote** và chốt **vị trí**
crate host.

### 7.1 Remote của repo `ViScript` — **ĐÃ GỠ**: `https://github.com/vifast-oss/ViScript` (public, tạo + push 17/11)

| | |
|---|---|
| Chặn bởi | (đã gỡ) người điều phối cấp quyền tạo repo |
| Đã làm | Repo local `/Users/mps/dvchd/ViScript`, **459 commit** giữ lịch sử, **không** push (đúng luật "không tự commit/push") |
| Đã mở | `gh repo create vifast-oss/ViScript --public --source=. --remote=origin --push` ⇒ remote `origin` = `https://github.com/vifast-oss/ViScript.git`, nhánh `main` đã đẩy |
| Hệ quả | `psvn` clone được từ URL mới; `ps` đã trỏ `/root/viscript-moi` (cập nhật remote sang GitHub) |

### 7.2 `vis-host-linux` là **path dep trỏ ra ngoài** `viscript/` — **ĐÃ CHỐT**: giữ trong repo `ViScript`; repo cũ đã xoá

| | |
|---|---|
| Bằng chứng | `crates/vis-cli/Cargo.toml:24` — `vis-host-linux = { path = "../../../vis-host-linux" }` (bảng `[target.'cfg(target_os = "linux")'.dependencies]`) |
| Vì sao không tự quyết | VD-179 §4 nói phạm vi tách gồm "mọi đường dẫn khác mà các crate đó phụ thuộc", nhưng luật ST-171 nói path dep ra ngoài `viscript/` ⇒ **BLOCKED-CHO-A0**, không tự quyết |
| Đã làm (tạm) | **Đưa `vis-host-linux/` + `vis-host-wasm/` vào repo mới** (2 workspace riêng, `exclude` trong `Cargo.toml` gốc) và đổi path dep `../../../vis-host-linux` → `../../vis-host-linux`; **không có** tệp nào phải lấy từ repo cũ ⇒ `cargo build --workspace` + gate PASS |
| Đã chốt | (a) **giữ** `vis-host-linux`/`vis-host-wasm` trong repo `ViScript`; (c) repo `ViFastOs` **đã xoá** hai thư mục (`1a6a837c`) ⇒ không còn hai bản |
| Rủi ro nếu A0 chọn (b) | Đổi 1 dòng `Cargo.toml` + 1 dòng `SYNC_DIRS`/`SYNC_FILES` trong `bin/vis-linux` + `sync_list.rs`; không đổi mã sản phẩm |

## 8. BLOCKED-CHO-A0 — enum-hoá `Option`/`Result` **tầng kiểu** (ST-217, VD-204 (1))

**Người ghi**: Agent 2 · **Ngày**: 2026-11-18 · **HEAD khi chặn**: `7c256df` (trước commit ST-217)

**Việc đã làm** (commit ST-217, không cần A0): enum std thật ở **tầng giá trị** (`Value::Opt`/`Value::Res` gộp vào `Value::Enum`; bytecode ISA `UnwrapOpt`/`IndexOpt`/… **không** đổi ⇒ VBC1 nguyên vẹn); mọi đường in xác nhận dùng enum; **0 tệp `.out` đổi** (VD-204 (2)); **ca khoá** (`crates/vis-cli/tests/vd_204.rs`): toàn cục `Option`/`Result`/`Some`/`None`/`Ok`/`Err` ⇒ **VS0302**; match đủ nhánh hồi quy (VS0402); `?` không đổi; cheat-sheet **8 dòng** + luật cổng **R6** (+ca âm 13) + grammar EBNF bỏ token cũ; benchmark (ps): VM **+23 %** · interp **+10 %** ⇒ **nợ #152** (VD-204 (5), không tự tối ưu).

**Việc còn lại (đây là chặn)**: ở **tầng kiểu**, `Option`/`Result` vẫn là kiểu dựng sẵn (`Type::Opt`/`Type::Result`; 82 chỗ `Type::Opt` + 102 chỗ `Value::Opt` tiền-ST-217 trên 12 tệp). Enum-hoá trọn đòi **xoá `Type::Opt`** và dựng `Option`/`Result` thành enum trong bảng kiểu (`EnumDef`), tức:

1. **Checker bất biến** — `tyck::check(hir, symbols, types: &TypeTable)`: mọi instantiation `Option[…]` do **tyck tự dựng tại chỗ** (đường `coerce` tự nâng `T → T?` và đường `erase_gen`/`thay_gen` cho hàm generic) không thể intern khi bảng kiểu là `&` bất biến ⇒ phải đổi Checker sang sở hữu/mutate bảng (`RefCell<TypeTable>` hoặc trả `TypeTable` mới), rà toàn bộ ~50 chỗ `self.types.enum_def/field/rec/find_*`, và cẩn thận phép hợp nhất kiểu (`hop_nhat`) khi hai instantiation "cùng args" nhưng khác id.
2. **`Type::show` giữ `int?`** — VD-204 (2) khoá mọi chẩn đoán in `int?` (82 chỗ) + LSP hover dòng đó; bất kỳ sai sót in ra `Option[int]` là đổi byte hàng loạt golden + hover, xung đột trực tiếp VD-204 (2) ("mỗi tệp chỉ đổi đúng chuỗi này" — tức **không** được đổi).
3. **VD-204 (1) không nói rõ** có muốn xoá `Type::Opt` hay chỉ muốn "tài liệu nói thật". Tài liệu thiết kế hiện hành (A0 soạn) gọi `Option`/`Result` là **kiểu dựng sẵn** của `core` (dòng 818 `docs/ViScript-thiet-ke.md`) — mâu thuẫn văn bản với VD-204 (1) ("khai thật ở R2b"), cần A0 chốt một trong ba:
   - **(A)** Chấp nhận **tầng chạy thật + tầng kiểu dựng sẵn** là đáp án cuối (bảng `core` giữ nguyên; VD-204 (1) thoả ở mức tương đương ngữ nghĩa — không còn "kiểu giả" trong ngữ nghĩa chạy/hiển thị).
   - **(B)** Refactor **tầng kiểu** đầy đủ (bảng kiểu nội hàm + intern lazy); ước lượng **1–2 ngày**, rủi ro **10–20 chẩn đoán/golden** đổi byte, cần **VD + task riêng** (không gộp pha 1), và benchmark trước vì `hop_nhat` tốn thêm.
   - **(C)** Phương án trung: giữ `Type::Opt`, gắn cờ "std-enum" vào `EnumDef` dựng sẵn để hợp nhất logic với enum (giống tầng chạy đã làm); ít rủi ro nhất nhưng không xoá được `Type::Opt` ⇒ vẫn "kiểu dựng sẵn" về mặt loại.

**Không tự quyết** — VD-196 cấm Agent 2 đổi phạm vi VD-204; SPEC/ngữ nghĩa ngôn ngữ thuộc Agent 0 (`AGENTS.md`). **Cần gì để mở**: A0 chọn **A / B / C**; nếu B thì duyệt **VD mới + task mới** (ước lượng, mốc đo, chiến lược golden); nếu A thì sửa 1 dòng `docs/ViScript-thiet-ke.md` §8 (bảng module core) cho khớp VD-204 — A0 duyệt diff đó; nếu C thì cấp VD cho cờ `std-enum`.

**Không chặn việc khác**: pha 1 tiếp theo (R4 / R5b / R5d theo VD-207) **không phụ thuộc** quyết định này; chỉ chặn "R2b-1 hoàn tất 100 %" và tiêu chí đóng pha 1 ở phần nhắc `Option`/`Result` (bảng old→new→mã sẽ ghi rõ theo A / B / C khi ST-210 dựng bảng).

## 9. BLOCKED-CHO-A0 — ST-205 (R4a) `Error` record + `Json` enum: §6.1 cần chốt (2026-11-18)

**Người ghi**: Agent 2 · **Ngày**: 2026-11-18 · **HEAD khi chặn**: `d50ad39` (VD-219 thứ tự §1)

**Việc đã làm**: khảo sát hiện trạng §6.1 — **ViScript traits không có phương thức mang dữ liệu** (`trait Error { message, … }` ⇒ lỗi cú pháp dòng đó, `VS0201`; chỉ tồn tại `fn` items); **`Span` không tồn tại ở tầng ngôn ngữ** (chỉ là tham số Rust nội bộ); **`AnyError` không tồn tại ở cả tầng giá trị lẫn tầng kiểu** (chỉ là `TypeRef` placeholder trong chữ ký `main -> Result[(), AnyError]`); `json.decode` hiện `Result[V, String]`, phá: `null` ⇒ `None`, lỗi ⇒ **chuỗi** và **in thẳng ra `print`**.

**Bị chặn**: §6.1 có **ba** điểm thiết kế VD-187 không đủ để tự quyết (và mỗi điểm đổi ý thì đổi bảng chuyển đổi của hàng chục test treo trên `json.decode`):

1. **`trait Error` thành viên thế nào?** Candidates:
   - **(i)** marker trait `trait Error: Show` **rỗng** + `Error` là **record** với trường `message`/`source`/`span` truy cập trực tiếp (`e.message`) — gần nhật với §6.1 về field syntax nhưng không có trait ĐA PHƯƠNG THỨC nào (message/show riêng);
   - **(ii)** trait `Error: Show` với **ba phương thức** `message(self) -> str`, `source(self) -> …`, `span(self) -> …` (phương thức mặc định hoặc khai báo abstract);
   - **(iii)** space-shifting: A0 duyệt struct-level trait items trong ViScript (**thay đổi ngạo**ngôn ngữ; SPEC) trước khi ST-205 chạy.
   Đề xuất: **(ii)** hiện thựcc thể (không đổi spec, không tiêu chí trait mới, chạy được ngay với traits hiện có).
2. **`source` kiểu gì?** Candidates: **(a)** `Error?` (recursive record thật — compiler chịu được kiểu đệ quy bản ghi); **(b)** `AnyError?` (cần quyết `AnyError` có tồn tại là kiểu không); **(c)** `str?` (một dòng mô tả nguyên nhân lồng). Đề xuất: **(a)** (phù hợp §6.4 "nguyên nhân lồng"; `Error?` recursion tự nhiên).
3. **`span` kiểu gì?** Candidates: **(a)** `str?` (tệp:dòng:cột dưới dạng chuỗi — không cần kiểu Span); **(b)** bỏ field ra khỏi record và giữ trong diagnostics (span không vào user-facing record); **(c)** kiểu `Span?` mới (cần SPEC, không khả thi pha 1). Đề xuất: **(a)**.
4. **`Json` enum chạy năng lượng gì?** Candidates:
   - **(A)** enum thật **làm compile-time + runtime** — EnumDef đăng ký trong bảng kiểu mọi lượt hạ (7 biến thể... 6: `Null Bool Num Str Arr Obj`); `Num` payload `{error}` (bọc int và {float}cùng dòng {error}); `match` trong ngôn ngữ chấp nhận `j: Null:…`; ĐỔI output của `json.decode` và docs; **~40 test Rust treo** migrate.
   - **(B)** `TypeRef Json` tag **không EnumDef** — runtime cây giá trị như hiện tại (map/list/scalars); tyck không kiểm variants; `match j: Null:` **báo lỗi**, không usable cho người dùng; giá như "error path works: `match` works on Result arms (`Ok`/`Err`) chỉ trên vầng Ok — tức là giải pháp nửa vời.
   - **(C)** JSON encode/decode tôn `derives Json` và giữ cây giá trị (status quo) + chỉ đổi chữ ký SIG → `Result[Json, Error]`.
   Đề xuất: **(A)** (đây là mục tiêu thật của VD-187 "json decode được pattern match"): EnumDef `Json` đẩy vào **mọi** bảng kiểu (Builtin như Opt/Result).

**Không tự quyết** — SPEC/biểu diễn ngôn ngữ (VD-196; `AGENTS.md`). **Cần gì để mở**: A0 chọn **(1, 2, 3, 4)** với các câu trả lời số; nếu A0 muốn (4-A), duyệt VD mới + phương án migration ~40 tests + cập nhật docs §3.2 và bảng `core` trong §13 nội dung "dữ liệu động".

**Không chặn việc khác**: **ST-211 (VS3-5-pre, VD-184)** và **ST-212 (VS3-QĐ-1, VD-185)** **không** phụ thuộc quyết định này; **R4b/R4c** phụ thuộc câu trả lời 1; **R4a chỉ**.

## 10. GỠ proxy 2026-11-19 (VD-221..VD-224, uỷ quyền A0-proxy — chờ A0 ratify)

| Hạng mục | Trạng thái | Bằng chứng |
|---|---|---|
| **ST-205 (R4a) — khối §9** | **GỠ (proxy VD-222, A0 ratify)** | trait Error = (ii) ba phương thức mặc định-less; `source: Error?` đệ quy; `span: str?`; `Json` enum dựng sẵn `EnumId(0)`; bản ghi `Error` dựng sẵn `RecId(0)`; `json.decode` → `Result[Json, Error]`; **R4a/b/c merge** (`7471152`/`a6c200e`); `vd_205.rs` 10/10; cả hai đường byte-identical |
| **ST-209 (R5d) — §ASK** | **GỠ (proxy VD-223→VD-224)** | `--b` hợp lệ ở mọi hàm (docs §5.1 — đảo ngược VD-223(i)); **VS0211** (Warning) ở khai báo trùng tên module std đã import; giữ `str(…)` sau bind ⇒ VS0412; std module call giữ tĩnh-std; `vd_223.rs` 5/5 |
| **VD-186 (host patches)** | **CHỜ A0 duyệt diff** | `agent/DU-THAO-VD186/` — 7 tệp nhận diện; VD-221 không mở rộng tới VD-186 (không uỷ quyền patches cá nhân) |
| **ST-210/Pha 1** | **ps-done; mac chờ; A0 rate-limit** | VD-185: 4 dấu kiểm proxy là **proxy**, không phải A0 thật; báo cáo `BAO-CAO-A0-2026-11-19-0900.md` Q1..Q9 |
| **#152** | **giữ "chờ đo chuẩn"** | VM 1,129 / interp 1,109 (VD-220 lượt B); tối ưu ctor-enum chưa xếp lịch; **#147** mac vẫn mở (ps đo xong lượt 2) |

## 11. RESOLVED (impl) — VD-228 (proxy A0, Option B) — cần A0 ratify, không còn BLOCKED

**Người ghi**: Agent 1 (uỷ quyền A0) · **Ngày**: 2026-11-19 (sáng ~01:40) · **Trạng thái**: **IMPLEMENTED** — xem `DECISIONS.md` mục VD-228; chờ A0 ratify/revert

**Cập nhật so với bản 01:00**: đề xuất Option A ("không tự động hoá") đã **bị huỷ** sau khi đo corpus thật: `test/sem` chỉ có **1 ca** `-> T?` (`test/sem/optional/tra-bien.vis`) — thực thi Option B an toàn, byte-identical, không đổi fixture. Commit `1eea7ed`:

- interp: `opt_lift_fn_ret` ở `call_hfn_trong` — `None`/`Some`/`Ok`/`Err` giữ nguyên; còn lại gói `Value::some`.
- VM: `ret_opt: bool` trên `Emit`; `codegen/than.rs::lift_ret_opt` chèn `Instr::MakeSome` ở (a) biên thân hàm (`HBody::Expr`/`HBody::Stmts`), (b) `HStmt::Return` sớm. `MakeSome` đã flat Option (không bọc hai lớp). `codegen/than.rs` tách để giữ **R1 ≤ 1.500** dòng.
- closure-biên & argument-lift: **đã đóng ở VD-229** (`004b145`); xem addendum ngay dưới.
- **Bằng chứng**: `vd_228.rs` **5/5** byte-identical; `vis test` **469/469** hai engine; workspace **147 binary xanh / 0 đỏ**; gate **PASS 10/10**; `codegen.rs` 1492 dòng.



**Cập nhật tiếp (VD-229 @ `004b145`, ~03:55 JST)**: phần **argument** (`fn g(x: int?)` nhận `42` ⇒ `Some(42)`) và **closure-biên** (`fn(x) -> T?` suite) đều **đã áp**, byte-identical interp ↔ VM; corpus **469/469 ×2**; `vd_228.rs` **13/13**. **Closure params** không nâng (lambda params **không** parse annotation — `VS0201 mong `)`, thật `:`). BLOCKED không còn nội dung trên máy — chỉ chờ A0 ratify/revert.
**Đề nghị cho A0** (tương ứng §9-Q10 BAO-CAO-A0): giữ Option B như hiện tại (đề xuất), hoặc revert toàn bộ `1eea7ed` về Option A, hoặc chuyển sang Option C (explicit `Some(…)`).

## 12. CHỜ A0 — ST-237 / nợ #172: số học `percent` bão hoà hay lỗi?

**Người ghi**: Agent 1 (từ kết quả ST-237, luồng D) · **Ngày**: 2026-11-20 · **VD liên quan**: VD-242 (chưa chốt riêng `percent`).

**Đã đo**: 28/28 phát hiện reproduced, trong đó #172 tái hiện với `vis run` trên baseline `31b51d2`:
- `200pct * i64::MAX` ⇒ `9223372036854775807` (bão hoà im lặng);
- `1e300pct` khi `show` ⇒ `9223372036854775807pct`;
- cả hai exit 0, không lỗi.

**Vì sao chặn**: VD-242 §3.5 chốt JSON/sort, nhưng **không chốt riêng** hành vi số học `percent` khi vượt miền. `VS0507` hiện có hợp đồng cho tràn `i64` thường; chưa rõ có áp cho `percent` hay không. Đây là lựa chọn ngữ nghĩa ⇒ Agent 2 phải dừng, không tự sửa (VD-242 §6 guardrail).

**Câu hỏi cho A0** (trả lời một trong hai):
1. **Bão hoà có kiểm soát**: giữ `i64::MAX`/`i64::MIN`, nhưng phải ghi rõ hợp đồng bão hoà + sửa `show` để không in số giả; hoặc
2. **Lỗi**: `VS0507` cho mọi phép tính `percent` vượt miền (nhân/chia/show), exit ≠ 0, không trả giá trị bão hoà.

**Bằng chứng**: `agent/archive/journal-pre-v040/st237-ma-tran-28.md` dòng #172; `agent/archive/journal-pre-v040/st235-audit-std-cli.md` #172; `builtin.rs:419-455`, `value.rs:421-428`.

**Không chặn** các task khác: ST-238/239/240/241/242 vẫn chạy; riêng phần sửa #172 trong ST-240 phải đợi câu trả lời này.

### Gỡ blocker quyết định — VD-243 (A0, 2026-11-20)

A0 đã chốt **phương án 2 — báo lỗi**: `percent` vượt miền ⇒ `VS0507` + exit ≠ 0; **không** bão hoà. Chi tiết hợp đồng, test bắt buộc và hai điểm “không được hiểu sai” ở `DECISIONS.md` **VD-243**.

- **Blocker QUYẾT ĐỊNH cho #172: ĐÃ GỠ.** ST-240 được phép chuẩn bị repro/test/inventory và sửa song song khi không xung đột quyền tệp với ST-238; không gián đoạn ST-238.
- ~~**Blocker TRIỂN KHAI vẫn mở**~~ → **ĐÓNG ở ST-240** (tích hợp `7fa68ba`; review `JOURNAL/st240-review.md`): repro `200pct*i64::MAX` ⇒ `VS0507` exit 101, `1e300pct` chặn tại nơi tạo giá trị, biên hợp lệ giữ nguyên; `st240_std_cli.rs` 11/11, gate xanh. #172 đã **đóng ở ST-240** trong `SO-NO.md`.
- Không đổi biểu diễn/thang đo/quy tắc làm tròn `percent`; chặn tại nơi tạo/chuyển đổi giá trị (không chỉ sửa chuỗi `show`); trung gian lớn mà kết quả cuối hợp lệ thì không được từ chối máy móc.

## 13. BLOCKER — Tương thích bytecode/cache sau ST-245 (VD-244) — ĐÓNG theo báo cáo, có caveat

**Người ghi**: Agent 1 theo A0 2026-11-20 · **Trạng thái**: **đóng ở ST-246** (tích hợp `9824e66`; review `JOURNAL/st246-review.md`) · **VD**: VD-244 · **Task**: ST-246.

**Caveat cho A0**: chiều “runtime cũ từ chối artifact mới” được chứng minh bằng **mô phỏng cùng gate** trong repo (trích `decode.rs:248`/`verify.rs:307` tại `6eda337`, `VERSION=1`), **không phải build crate v1 thật**. Nếu A0 yêu cầu build cũ thật, mở task bổ sung — không coi điều đó là đã làm. Điều kiện chặn “runtime cũ không kiểm VERSION” **không xảy ra**.

**Bối cảnh**: ST-245 chặn được repro `LoadLocal(0xFFFF)`, nhưng xác nhận toán hạng `>= GLOBAL_SLOT_BASE` có **ngữ nghĩa mới** mà `VERSION` và khoá cache vẫn giữ cũ. VM cũ chạy verifier cũ ⇒ có thể chấp nhận bytecode mới rồi diễn giải sai; verifier mới không bảo vệ được đường chạy đó.

**Phải đạt trước khi đóng** (bằng chứng VD-244 §2):
- Runtime mới từ chối artifact phiên bản cũ; runtime cũ từ chối artifact phiên bản mới.
- Cache cũ không tái sử dụng dưới ngữ nghĩa mới; source được biên dịch lại, chạy đúng interp + VM.
- Bytecode cũ không có source bị từ chối rõ (trừ khi có đường tương thích đã kiểm chứng).
- Cập nhật đúng phần hợp đồng VBC1 liên quan; không tái sinh API, không đổi opcode ngoài nhu cầu.

**Điều kiện chặn khác**: nếu runtime cũ hoàn toàn không kiểm `VERSION`, **dừng và báo A0** trước khi coi việc tăng `VERSION` là đủ.

**Không được** gộp với ST-245 (đã DONE trong phạm vi hẹp) hay tuyên bố “global-slot đã khép” — xem §14.

**Đóng blocker (ST-246, `9824e66`)**: `VERSION 1 → 2`; runtime mới từ chối artifact v1 (`BadVersion(1)`, patch đúng 2 byte ⇒ decode OK); cache v1 ≠ v2, artifact v1 in sai `999` trên path cache vẫn bị bỏ ⇒ VM in `42`, source recompile đúng interp+VM; bytecode v1 không source ⇒ `LoadError::Decode(BadVersion(1))`; re-pin 2 test sentinel `2→3` bắt buộc. Kiểm trên commit tích hợp: `check` PASS · `gate --fast` PASS · `cargo test -p vis-bytecode -p vis-cli` xanh · `vis test` 525/525 · `--vm` 525/525. **Xem caveat ở đầu mục** — §14 vẫn mở, không tuyên bố global-slot khép.

## 14. BLOCKER — Global chưa khởi tạo trả `Unit` (ST-247/VD-245) — ĐÓNG ở ST-250

**Cập nhật 2026-11-20**: **ST-250 đóng blocker này** (tích hợp `2551a6c`, review `JOURNAL/st250-review.md`). `vm.rs`: `globals: Vec<Option<Value>>`, `doc_global` là kiểm tra duy nhất, chưa khởi tạo ⇒ trap `VS0501` (mã hiện hành) exit 1, `init_globals()` reset theo vòng đời. 8/8 test nghiệm thu, `cargo test -p vis-vm` xanh, `vis test` 525/525 ×2. Nợ **#188 đóng**. Không được mô tả `verify()` là bảo đảm không đọc global chưa khởi tạo. Finding local/capture chuyển sang **§17**.

> Phần dưới là nội dung ban đầu (giữ lịch sử, VD-142).

**Cập nhật 2026-11-20**: ST-247 đã trả lời 5 câu (`JOURNAL/st247-review.md`); 4 câu đầu ổn, **câu (4) là blocker**: verifier đếm tĩnh mọi lệnh ghi (nhánh không chạy/hàm chưa gọi) ⇒ chấp nhận đọc; runtime `unwrap_or(Unit)` trả `Unit` **thành công**, đã so `show == "()"`. A0 chốt **VD-245**: runtime kiểm tra khởi tạo và trap; cấm dùng `Unit` làm dấu chưa khởi tạo; chưa mở CFG definite-assignment; verifier vẫn giữ miền chỉ số. Task **ST-250**, nợ **#188**, giữ mở tới khi tích hợp + review + kiểm chứng. Không được mô tả `verify()` là bảo đảm “không thể đọc global chưa khởi tạo”.

> Phần dưới là nội dung điều tra ban đầu (giữ lịch sử, VD-142).

**Task**: ST-247 · **VD**: VD-244. Không phải blocker phát hành nếu không phát hiện sai, nhưng **phải có câu trả lời bằng test + mô tả ngắn** trước khi kết luận global-slot ổn.

Năm câu: (1) `StoreLocal` chỉ số rất cao có tự tăng miền chấp nhận không; (2) chặn chỉ số vượt miền mã hóa `u16` không; (3) slot thưa / chưa khởi tạo có bị đọc thành `Unit` thành công không; (4) ghi trong nhánh không chạy / hàm chưa gọi ⇒ đọc-trước-ghi xử lý sao; (5) miền verifier có khớp miền runtime cấp phát/truy cập không.

Phân biệt **hợp lệ về chỉ số** và **hợp lệ về khởi tạo**. `catch_unwind` không panic **chưa đủ**. Nếu phát hiện verifier chấp nhận truy cập ngoài miền hoặc đọc sai thành công ⇒ nâng blocker ngay.

## 15. CẦN XỬ LÝ — Option field/index assignment chưa nâng (ST-248), KHÔNG phải VD mới

**Trạng thái**: mở · **Luật**: đã có trong **VD-242 §3.3** (không cần A0 quyết thêm).

ST-239 xác nhận checker chấp nhận nhưng runtime hai engine lưu giá trị thô: `u.f = 5` (`f: int?`) ⇒ `5` thay vì `Some(5)`; `m["a"] = 7` (`map[str,int?]`) ⇒ `7` thay vì `Some(7)`. Phải chèn `$lift-opt` tại đích field/index trong codegen + mirror interp (ST-248). **Chưa được coi là hợp đồng Option đã khớp** khi xét điều kiện mở pha 2. Không có ngữ nghĩa chưa có luật; không đổi `Unwrap`/bytecode.

## 16. BLOCKER — Cache không vô hiệu khi đổi logic codegen (ST-248) — ĐÓNG ở ST-249

**Người ghi**: Agent 1 (từ `JOURNAL/st248-review.md` §2) · **Trạng thái**: **đóng ở ST-249** · **Nợ**: **#187** (đã đóng) · **Task**: ST-249.

`cache::PHIEN_BAN` là chuỗi cố định `concat!(CARGO_PKG_VERSION, "+vd241-coercion…")`, **không đổi theo logic codegen**. Sau ST-248, `vis run --vm` **không** dùng `--no-cache` có thể nạp module VBC1 cũ (VERSION=2 từ ST-246 nhưng sinh trước field/index lift) và in `5`/`7` thay vì `Some(5)`/`Some(7)`. Test Rust và `vis test --vm` biên dịch mới nên không dính; người dùng có cache thì dính.

**Phải đạt trước fresh-clone/release verification và tag mới:**
- Bump `PHIEN_BAN` trong `crates/vis-cli/src/cache.rs` kèm lý do ST-248/VD-129; re-pin khoá ghim `khoa_cache_ghim` (hash đổi là có chủ ý).
- Test chứng minh cache cũ không tái dùng; source recompile chạy đúng interp + VM (kể cả đường có cache).
- Không đổi `VERSION` lần này (ST-246 đã đổi cho ngữ nghĩa bytecode); chỉ đổi nhãn logic compiler.

**Đóng (ST-249)**: `PHIEN_BAN` += `+st248-field-index-lift-2026-11-20`; khoá ghim re-pin `66c332a9… → ad63ae98…` kèm lý do; test khẳng định khoá cũ **không còn trùng** và nhãn logic hiện diện. `check`/`gate --fast`/`cargo test -p vis-cli cache::tests`/`vis test` 525/525 ×2 đều xanh. **Không** gộp với ST-246 (đã xong); §14 (miền global) vẫn mở.

## 17. FINDING RIÊNG — Capture/local đọc ngoài miền vẫn trả `Unit` (ST-250) — ĐÓNG ở ST-252

**Cập nhật 2026-11-20**: **ST-252 đóng finding này** (tích hợp `c4cee9f`, review `JOURNAL/st252-review.md`). Verifier giữ `ClosureFree` (quan hệ hàm đích/số capture/`MakeClosure`), runtime `doc_local`/`doc_captured`/`ghi_local` trap `VS0501` exit 1, bỏ resize âm thầm; 8/8 ca VD-246, hết thành công giả. **#189 đóng**. Giới hạn verifier (entry không có `MakeClosure`, `captured_used: u16`) đã ghi rõ trong code; runtime là hàng rào cuối. Finding `pop_frame` chuyển sang **§18**.

> Phần dưới là nội dung ban đầu (giữ lịch sử).

**Người ghi**: Agent 1 (từ `JOURNAL/st250-review.md` §4) · **Trạng thái**: **mở** · **Nợ**: **#189** · **VD-246 / ST-252**.

A0 đã duyệt sửa cả verifier và runtime (VD-246): verifier kiểm quan hệ capture trong khả năng metadata hiện có; runtime trap khi capture/local ngoài miền, không trả `Unit` mặc định; giữ `Unit` hợp lệ và khởi tạo local hiện hành. Chặn nghiệm thu cuối tới khi ST-252 tích hợp + review + kiểm chứng.

ST-250 sửa đường **global**, nhưng Agent 2 báo riêng (A0 yêu cầu không tuyên bố an toàn):
- **Trung bình**: `Instr::LoadCaptured(i)` trong `vm.rs` vẫn `get(i).unwrap_or(Unit)` và verifier `verify.rs:449` không kiểm biên capture ⇒ crafted bytecode có thể đọc capture ngoài phạm vi thành `Unit` **thành công** — cùng lớp lỗi với global nhưng là đường local/capture.
- **Thấp**: `LoadLocal` nhánh local cũng `unwrap_or(Unit)`; verifier chặn `s ≥ nlocals` và khung khởi tạo sẵn `Unit` ⇒ defense-in-depth.

**Không tự mở rộng ST-250**, không đổi verifier/format trong đợt này. Chưa có hướng xử lý từ A0; ghi sổ để theo dõi, không tuyên bố đường capture/local đã an toàn chỉ vì global đã sửa.

## 18. FINDING RIÊNG — `pop_frame` writeback silent skip (ST-252) — ĐÓNG Ở ST-311a/ST-296

**Người ghi**: Agent 1 (từ `JOURNAL/st252-review.md` §2) · **Trạng thái**: **đã đóng** · **Nợ**: **#190**.

> **Kết luận (VD-508, 2026-12-09)**: đã đóng trong SO-NO; giữ nguyên hồ sơ để tra cứu — không còn là mục mở.

`vm.rs:686` writeback capture mirror dùng `if let (Some(dst), Some(src)) = (c.get_mut(*i), fr.locals.get(*slot))` ⇒ bỏ qua khi ô mirror ngoài miền. **Khác ngữ nghĩa** (ghi ngược trạng thái closure, không phải đọc trả `Unit`). Đổi `pop_frame` (`Option<Frame>` → `R<…>`) là refactor 3 call-site, vượt phạm vi “không viết lại VM” của VD-246. Ghi sổ để theo dõi; **không tự sửa**, không mở rộng ST-252.

**Bổ sung theo A0 (2026-11-20):**
- **Điều kiện bị bỏ qua**: tại `pop_frame`, hoặc `c.get_mut(*i)` trả `None` (ô closure mirror không tồn tại/không còn trong scope), hoặc `fr.locals.get(*slot)` trả `None` (slot khung đã biến mất). Khi đó vòng writeback `if let` nhảy qua không có chẩn đoán.
- **Bất biến ngăn điều kiện đó**: (1) verifier `ClosureFree(nfree, used)` bắt `nfree ≥ max(LoadCaptured)+1` của hàm đích ⇒ mọi chỉ số capture trong bytecode được chấp nhận đều nằm trong `nfree` đã khai; (2) ST-252 thêm `doc_captured` kiểm với **môi trường capture thực tế** ⇒ mọi `LoadCaptured(i)` ngoài miền trap `VS0501` **trước khi** prologue mirror/writeback tới; (3) khung local do verifier `LocalOverflow` + khởi tạo sẵn `Unit` bảo đảm `fr.locals.get(*slot)` có ô hợp lệ trong suốt thân hàm.
- **Truy nguyên test/lập luận**: `crates/vis-bytecode/tests/verify.rs` (nhóm `closure_thieu_bien_bat_bi_tu_choi`), `crates/vis-vm/tests/st252_capture_local.rs` ca 1/2/3/5 (capture rỗng, chỉ số = độ dài, `u16::MAX`, môi trường không khớp — đều bị chặn hoặc trap trước writeback), và unit `vis_vm::tests::capture_local_barrier`. Riêng ca crafted `encode→decode→load_verified→execute` (ca 8) runtime trap.
- **Phán quyết ghi rõ**: *“Theo phân tích hiện tại, **chưa tìm thấy đường tới** từ bytecode đã verify.”* — **không** ghi thành bảo đảm tuyệt đối chỉ dựa trên kết luận báo cáo. Nếu phát hiện đường tới từ bytecode được chấp nhận, hoặc từ chương trình compiler sinh, **nâng thành blocker ngay** (VD-246 §4). Chưa cần sửa ngữ nghĩa `pop_frame` trong đợt này.


## 19. FINDING RIÊNG — Windows nextest chưa đạt (VD-247/A0) — ĐÓNG Ở ST-311a/ST-296

**Người ghi**: Agent 1 theo A0 (VD-247, 2026-11-20) · **Trạng thái**: **đã đóng** · **Nợ**: **#191**.

> **Kết luận (VD-508, 2026-12-09)**: đã đóng trong SO-NO; nextest không còn là đường nghiệm thu Windows — dùng `cargo test --workspace --no-fail-fast`.

`cargo nextest run --workspace --no-fail-fast` trên `dbae70a` (máy `psvn`, Windows): **1417 ca chạy / 1416 passed / 1 failed** (49,21 s). Ca fail duy nhất: `vis-cli::net tcp_explain_tong`, thông điệp `os error 10053` (`WSAECONNABORTED`). Chạy riêng ca này 3 lần: **1 pass / 2 fail**. Nguyên nhân **chưa được phân lập đầy đủ** — A0 **không chấp nhận** diễn giải “race của test socket, không phải sản phẩm” khi chưa có bằng chứng. Giữ nguyên kết quả đỏ; **không** chạy lại liên tục cho tới xanh rồi xóa.

**Phán quyết A0 (VD-247)**:
- Nextest **không** là đường nghiệm thu Windows tại mốc này. Đường chuẩn đã nghiệm thu là `cargo test --workspace --no-fail-fast` → **1422 passed / 0 failed** trên `dbae70a`.
- Không để việc cài `cargo-nextest` tự động chuyển người dùng sang đường gate đang thất bại mà tài liệu vẫn gọi là đã đạt. Với mốc này, `vis-dev gate --fast` có nextest được xác nhận **chỉ trên Linux**; trên Windows dùng lệnh `cargo test` nêu trên.
- Nâng thành blocker nếu phân lập được lỗi sản phẩm hoặc đường tới từ chương trình hợp lệ.

## 20. Đợt VD-258..VD-270 — câu hỏi thiết kế CHƯA chốt (2026-11-21)

**Người ghi**: Agent 2 (đồng bộ tài liệu) · **Trạng thái**: **chưa chốt** · **Không** cấp YC/nợ mới; theo dõi tại JOURNAL.

> **Trạng thái (VD-508, 2026-12-09)**: đây là **câu hỏi thiết kế chưa chốt**, không phải nợ mở trong `SO-NO.md`; bảng dưới giữ nguyên để tra cứu.

| Chủ đề | Hiện trạng | Cần A0 chốt | Nguồn |
|---|---|---|---|
| **Step-cap parity** | interp đếm **vòng lặp**, VM đếm **lệnh**, cùng ngưỡng 10^7 ⇒ 2M vòng interp exit 0 / VM trap `VS0506`→`VS0501` | hợp đồng tính phí thống nhất (điểm tính, đơn vị, ngân sách chung) **trước** khi bật default | ST-260 · VD-249 · `JOURNAL/vd249-budget-draft.md`, `vd256-budget-report.md` |
| **Budget/fuel/Q** | instrumentation + bảng phụ theo PC + fuel VM đã có; **chưa bật default**; đề xuất BUDGET 40M / FUEL 50M, Q mới thử nghiệm | chốt trọng số / BUDGET / FUEL / Q + VERSION | VD-256/VD-257 · `JOURNAL/vd257-b-budget-report.md`, `vd257-d-fairness-result.md` |
| **Cancellation** | hủy nội bộ tại safe point, gỡ I/O/timer/waiter đúng 1 lần; **chưa có mã lỗi cancellation riêng** và chính sách lỗi task đầu | mã lỗi cancellation + chính sách lỗi task | ST-281 · `JOURNAL/vd257-c-lifecycle-report.md` |
| **Async default** | lát 0–3 + coverage trên **đường test**; runtime mặc định **không đổi** | duyệt lát kế tiếp (đưa vào default hay tiếp tục test-only) | VD-250..VD-257 · `JOURNAL/vd257-integration-plan.md`, `BAO-CAO-CHECKPOINT-LAT3-2026-11-20.md` |
