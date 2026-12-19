<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Chẩn đoán đa ngữ — hiện trạng và lộ trình

> Trả lời câu hỏi: *“Mã lỗi có thể cấu hình để ra ngôn ngữ lỗi không?”*
> Kết luận ngắn (hiện hành): sổ mã **59 mã × 5 ngữ** (`vi/en/ja/zh/ko`), `MsgId` có **45 mẫu**
> cấu trúc + **catalog 631 mẫu chi tiết** (`MsgId::Catalog(u16)`) cho các chặng Tier-1
> (syntax/types/loader → trap runtime → stdlib; renderer CLI/LSP/`vis fmt` dùng chung qua `msg_id`);
> phần chưa có mẫu catalog (hiện là chẩn đoán từ vựng `VS01xx`) ở ngôn ngữ khác `vi` dùng câu ngắn
> sổ mã bản địa, còn ở `vi` giữ nguyên câu tiếng Việt gốc; không trộn hai ngôn ngữ trong cùng một câu.
>
> **Cập nhật 2026-12-14 (`ST-825`, mốc lịch sử — số hiện hành ở §1)**: đã triển khai Pha 1 + Pha 3 ở mức (a) —
> `Diagnostic.msg_id/args`, renderer `vis-diag::msg` cho **7 + 5 mẫu** (VS0412/0401/0402/
> 0403/0405/0301/0303 + `BranchMismatch`/`CompareMismatch`/`TraitBoundMissing`/
> `MatchUndetermined`/`MatchGenericUndetermined`), `ctx_en` 15 ngữ cảnh; `--lang`/
> `VIS_LANG`/`[diagnostics] lang` áp cho `check` (TAP + JSON) và `run` (kể cả vis.toml).
> Mặc định `vi` **byte-identical**. Chưa làm: biến thể emitter còn lại fallback tiếng Việt
> và trap runtime `VS05xx` chưa phủ. A0 đã chốt (`VD-858`): fallback **im lặng** — giữ
> nguyên câu tiếng Việt gốc, **không** gắn marker `[chưa dịch: vi]` cho `v0.5.0`. Các mục
> dưới giữ làm lịch sử/lộ trình.

## 1. Hiện trạng trong 4 dòng

- **59 mã** `VSxxxx` (`API-CODES = 59`) đã có **năm ngôn ngữ** vi/en/ja/zh/ko cho câu mô tả ngắn
  trong `crates/vis-diag/src/books.rs` (và `long_help` cũng đủ 5 ngữ).
- `vis explain VS0412 --lang en` và `--list --lang ja` đã chạy; đây là **tra cứu sổ mã**,
  không phải chẩn đoán của một chương trình cụ thể.
- Từ `ST-825`, `Diagnostic` có `msg_id`/`args` (`MsgId` **45 mẫu**); `ST-1242` thêm `MsgId::Catalog(u16)`
  + bảng **631 mẫu** chi tiết đủ 5 ngữ cho các chặng Tier-1: chẩn đoán biên dịch
  `vis-types`/`vis-syntax`/`vis-loader` (di trú `.diag`/`.err_code`/`.err_here`/`bao` sang
  `diag_mau`/`err_code_mau`/`bao_mau`), trap runtime `vis-core`/`vis-runtime`/`vis-interp`/`vis-vm`
  (`Trap::mau`/`trap_mau`), stdlib; audit raw-string Tier-1 = 0 trên các crate này. Renderer phủ
  `check`/`run` (TAP + JSON), `vis repl` (ST-1216), `vis bundle` (ST-1217), `vis doc` (ST-1218),
  `vis fmt` (ST-1294: `FmtError` mang `msg_id`/`args` từ chẩn đoán parser) và LSP; các lỗi derive dùng mẫu
  `t0628` (`Ord`), `t0629` (`Hash`), `t0630` (`Default` trường), `t0631` (`Default` enum) từ `v0.13.0`
  (`ST-1388`; `t0627` là thông điệp `cap[Env] @` của `ST-1387`, không dùng cho derive); chẩn đoán từ vựng
  (`VS01xx`, chưa có mẫu catalog) dùng câu ngắn sổ mã bản địa. Emitter raw-string CLI/LSP chưa nằm
  trong audit test. Biến thể chưa có mẫu ở ngôn ngữ khác Vi dùng câu ngắn của mã theo ngôn ngữ,
  khi `vi` giữ nguyên câu tiếng Việt gốc.
- Tiêu đề gợi ý sửa (`check --json` `suggestion.title`, `--fix --dry-run`), quick-fix LSP (`use std`, `cap`, `match`, gợi ý thay tên) và tiêu đề `source.fixAll` cũng dịch theo `--lang`/locale 5 ngữ (ST-1254); nhãn hover/codeLens LSP (trường/phương thức/biến thể/từ khoá/phương thức lõi và `Chạy test …`) cũng theo locale khởi tạo (ST-1261); mặc định `vi` giữ nguyên.
- `vis check --json --with-help` dùng cùng quy tắc trên cho `message`; `cause`/`fix` dịch đủ 5 ngữ cho cả 59 mã. Không trộn hai ngôn ngữ trong cùng một câu; riêng `vi` giữ nguyên câu nguồn như mọi chế độ.

## 2. Bằng chứng tái lập

Chạy tại repo (HEAD bất kỳ sau `ST-518a`):

```sh
# 59 mã, mỗi mã có message_vi/message_en/message_ja/message_zh/message_ko
grep -c 'message_vi:' crates/vis-diag/src/books.rs

# audit ST-1242: 0 điểm phát raw-string Tier-1 (types/syntax/loader/runtime) + catalog đủ 5 ngữ
cargo test -p vis-diag --test messages st1242_

# đếm literal `Diagnostic {` còn lại toàn workspace
grep -rn 'Diagnostic {' crates --include='*.rs' | wc -l

# đếm chỗ nhắc mã VS trong ba tầng biên dịch
grep -rn 'VS0[0-9][0-9][0-9]' crates/vis-syntax/src crates/vis-types/src \
  crates/vis-loader/src --include='*.rs' | wc -l

# Sổ mã năm ngôn ngữ đã có
vis explain VS0412 --lang en
vis explain --list --lang ja | head
```

Ví dụ câu chẩn đoán Tier-1 nay render từ mẫu catalog 5 ngữ; câu ghép `format!`/raw-string còn ở nhánh ngoài catalog/fallback:

```text
x.vis:3:9: lỗi VS0412: kiểu không khớp: `int` ≠ `str`
x.vis:7:5: lỗi VS0301: tên `foo` không tồn tại trong phạm vi
x.vis:9:1: lỗi VS0402: `match` thiếu nhánh: B
```

## 3. Vì sao không làm nhanh bằng `VIS_LANG`

Ba cách “nhanh” đều có hại:

| Cách | Vấn đề |
|---|---|
| Dịch chuỗi tiếng Việt bằng bảng thay thế | Câu có tham số (`int ≠ str`, tên biến, số dòng) không dịch máy móc được; dễ sai ngữ pháp/ngữ nghĩa |
| Thêm `VIS_LANG` cho **chẩn đoán runtime** (chỉ đổi nhãn `lỗi/error` + câu sổ mã) | *(Trước ST-825)* Người dùng thấy `error VS0412: kiểu không khớp…` — nửa Anh nửa Việt, tệ hơn để nguyên. Từ ST-680, `VIS_LANG` chỉ đặt mặc định cho `vis explain`; từ ST-825 mở cho mẫu có `MsgId` |
| Dịch tay 290 điểm `self.diag` | 290 câu × 2 ngôn ngữ, phân tán khắp 20 tệp; test đang khoá nguyên văn tiếng Việt sẽ vỡ; khó giữ đồng bộ khi thêm mã mới |

Nguyên tắc: **không dịch chuỗi đã ghép; dịch mẫu có tham số**. Mã lỗi ổn định, câu chữ
mới là thứ đổi theo ngôn ngữ.

## 4. Kiến trúc đề xuất (3 pha)

### Pha 1 — Chẩn đoán có cấu trúc, giữ nguyên đầu ra

- Thêm `MsgId` (hoặc `&'static str` key) + tham số (`Vec<MsgArg>`) vào `Diagnostic`;
  `message: String` cũ giữ làm **fallback** để không phá test/golden hiện tại.
- Renderer tiếng Việt đọc `MsgId` + tham số, in ra **đúng byte** như hiện nay.
- Chỉ cần chạm `vis-syntax`, `vis-types`, `vis-loader`, `vis-diag`, `vis-cli`; không đổi
  `VBC1`, `Value`, `API-STD`, `API-CODES`.
- Tiêu chí nghiệm thu: toàn bộ `test/sem`, `test/std`, `diag_cmp`, `--json` giữ byte-y-hệt;
  thêm test “mã + tham số” cho 10 câu mẫu.
- **Đã làm một phần (ST-741/VD-775)**: `Diagnostic.suggestion` (B5c) nay được `vis check --json`
  phát ra thành `suggestion` có cấu trúc (`title`, `replacement`, `line/col/end_line/end_col`);
  khoá **tuỳ chọn** nên chẩn đoán không có gợi ý giữ nguyên byte. **`ST-825` đã thêm
  `msg_id` + `args`** và renderer 5 ngữ; xem cập nhật đầu tệp.

### Pha 2 — Dịch theo nhóm mã

Thứ tự ưu tiên (theo tần suất người dùng gặp):

1. `VS04xx` kiểu (`VS0412` mismatch, `VS0401` arity, `VS0405` thiếu trường…).
2. `VS03xx` tên (`VS0301` không tồn tại, `VS0302` trùng, `VS0303` không suy được).
3. `VS02xx` cú pháp (`VS0201` token, `VS0203` từ khoá bỏ, `VS0204` thiếu kiểu).
4. `VS05xx` runtime/trap và `VS06xx` quyền, `VS07xx` gói — sau cùng.

Mỗi nhóm: mẫu 5 ngữ + test năm ngôn ngữ + test fallback. Không dịch mã chưa có mẫu;
hiện hành non-Vi dùng câu ngắn sổ mã theo ngôn ngữ, còn `vi` giữ câu nguồn (`VD-858`,
không marker `[chưa dịch: vi]`).

### Pha 3 — Cấu hình ngôn ngữ

- `VIS_LANG=vi|en|ja|zh|ko` (env) và `[diagnostics] lang = "en"` trong `vis.toml`; cờ
  `--lang` của `vis check`/`vis run` thắng env/tệp.
- Mã còn thiếu ở non-Vi dùng câu ngắn sổ mã theo ngôn ngữ; `vi` giữ câu nguồn theo `VD-858`
  (không marker `[chưa dịch: vi]`).
- `vis explain` giữ `--lang` như hiện tại; có thể dùng chung bảng mẫu.
- **Đã làm một phần (ST-680/VD-730, ST-785/VD-819, ST-792/VD-826)**: `VIS_LANG=vi|en|ja|zh|ko`
  đặt mặc định cho `vis explain` và `cause`/`fix` của `check --with-help`; `[diagnostics] lang`
  trong `vis.toml` là mặc định cấp dự án (sau env); `--lang` thắng cả hai, giá trị lạ bỏ qua.
  **`ST-825`**: `message` của các mẫu đã có `MsgId` (nay 45 mẫu cấu trúc + 631 mẫu catalog) được dịch; `vis run` đọc cả `[diagnostics] lang`;
  `vis fmt` dùng cùng đường qua `FmtError` mang `msg_id`/`args` (ST-1294); biến thể chưa có mẫu
  (ngoài Tier-1) ở non-Vi dùng câu ngắn sổ mã theo ngôn ngữ; trap runtime Tier-1 đã có catalog 5 ngữ (ST-1242).

## 5. Ước lượng và rủi ro

| Pha | Việc | Ước lượng | Rủi ro chính |
|---|---|---|---|
| 1 | Kiểu `MsgId` + tham số + renderer tương thích | 2–3 ngày | Vỡ byte output nếu tham số đổi thứ tự; cần golden trước |
| 2 | Dịch nhóm `VS04xx` + `VS03xx` trước | 3–5 ngày | Câu tiếng Nhật cần người soát; thuật ngữ kiểu |
| 3 | `VIS_LANG` + `vis.toml`, fallback | 1–2 ngày | Người dùng tưởng đã dịch 100% |

Tổng thể **6–10 ngày** cho một bản dùng được, chưa kể soát ngôn ngữ. Vì vậy sóng ST-518 **không** mở code i18n; chỉ chốt hướng và giữ `vis explain` làm
đường tra cứu. *(Từ `ST-825`, `MsgId` runtime đã mở một phần — xem đầu tệp.)*

## 6. Trả lời trực tiếp

- **Có ổn không?** Ổn về mục tiêu: đặc tả đã hứa đa ngữ (nay 5 ngữ), người dùng quốc tế cần.
- **Có nên làm ngay bằng cách thêm biến môi trường?** Trước `ST-825` thì không — cần
  Pha 1 trước, nếu không sẽ tạo “bản dịch giả” chỉ ở nhãn mức. Từ `ST-825` đã mở một
  phần: `--lang`/`VIS_LANG`/`[diagnostics] lang` cho `check`/`run`/`repl`/`bundle`/`doc`/`fmt` (và LSP theo locale)
  ở 45 mẫu `MsgId` cấu trúc + 631 mẫu catalog Tier-1 (ST-1242); `vis fmt` mang `msg_id`/`args` qua `FmtError` (ST-1294), chẩn đoán từ vựng dùng câu ngắn sổ mã.
- **Bây giờ dùng gì?** `vis explain <mã> --lang vi|en|ja|zh|ko`, hoặc đặt một lần
  `VIS_LANG=en` cho cả phiên; `--json` cho công cụ. Câu chẩn đoán của chương trình ở các
  mẫu có `MsgId`/catalog dịch theo ngôn ngữ đã chọn; biến thể chưa có mẫu/thiếu args: ở non-Vi
  dùng câu ngắn sổ mã theo ngôn ngữ (mất chi tiết), còn `vi` giữ nguyên câu gốc (không trộn trong cùng một câu).
- **Khi nào mở rộng tiếp?** Khi phần chưa có mẫu được cấp `MsgId` kèm golden byte
  trước/sau và tiêu chí phủ mã rõ ràng (A0 chốt ở `VD-858`: fallback im lặng, phủ đủ 100% ở `v0.6.0`).

> **Cập nhật 2026-12-12 (ST-552/VD-634) — *mốc lịch sử*:** phase 1 đã có trong sản phẩm — catalog 57 mã ×
> `vi/en/ja` (Rust const, 0 dep), `vis explain <mã> --lang vi|en|ja`, `--list`, `--json`,
> fail-closed exit 2; test vét cạn 57×3 ở `cli_it/explain_moi.rs`. *(Tại thời điểm đó)*
> **không mở `VIS_LANG`** và không dịch thông điệp runtime cho tới khi có sóng i18n riêng —
> nay đã thay đổi một phần từ `ST-825` (xem đầu tệp).

> **Cập nhật 2026-12-12 (ST-680/VD-730) — *mốc lịch sử*:** `VIS_LANG=vi|en|ja` nay là **mặc định của
> `vis explain`** (env → mặc định; `--lang` thắng; giá trị lạ fallback `vi`, không lỗi).
> Phạm vi **lúc đó chỉ sổ mã** — `vis check`/`vis run` vẫn in câu chi tiết tiếng Việt; từ
> `ST-825`, `MsgId` cho runtime đã triển khai một phần (xem đầu tệp). Test: `cli_it/explain.rs::vis_lang_lam_mac_dinh_cho_explain`.

> **Cập nhật 2026-12-12 (ST-631/VD-697) — *mốc lịch sử*:** thêm `vis explain <mã> --lang all` (và
> `--list --lang all`) in **cùng lúc vi/en/ja** để người soát bản dịch/người đọc quốc tế
> tra một lượt; mặc định và `--lang vi|en` giữ nguyên từng byte, `--json` vẫn một dòng.
> *Trước `ST-825`* chưa mở `VIS_LANG` cho chẩn đoán runtime vì câu ghép tại chỗ chưa có
> `MsgId` + tham số. Từ `ST-825`, các mẫu đã có `MsgId` được dịch; biến thể chưa mẫu vẫn
> tiếng Việt (xem §1).

> **Cập nhật 2026-12-13 (ST-785/VD-819) — *mốc lịch sử*:** `VIS_LANG=vi|en|ja` cũng là **mặc định** cho
> `cause`/`fix` của `vis check --json --with-help` (cùng nội dung `vis explain --long`);
> `--lang` thắng env, env lạ fallback `vi`; khi đó `message` vẫn tiếng Việt (trước ST-825),
> `vis run` không đổi.

> **Cập nhật 2026-12-13 (ST-792/VD-826, ST-796/VD-830) — *mốc lịch sử*:** `[diagnostics] lang = "vi"|"en"|"ja"`
> trong `vis.toml` là mặc định **cấp dự án** cho `cause`/`fix` của `check --json --with-help`
> và cho `explain`; thứ tự `--lang` > `VIS_LANG` > `vis.toml` > `vi`. Giai đoạn đó `message`
> vẫn tiếng Việt; `vis run` chỉ đọc `--lang`/`VIS_LANG` từ `ST-825`.

### Cấu hình theo dự án (ví dụ)

```toml
# vis.toml
[package]
name = "demo"
version = "0.1.0"

[diagnostics]
lang = "en"
```

```sh
vis check --json --with-help src/main.vis   # cause/fix tiếng Anh
vis explain --long VS0204                   # cùng ngôn ngữ dự án
VIS_LANG=ja vis explain VS0204              # env thắng vis.toml
vis explain --lang vi VS0204                # cờ thắng tất cả
```

`lang` chỉ nhận `vi`/`en`/`ja`/`zh`/`ko`; giá trị khác là lỗi parse `vis.toml` (khi dùng gói),
còn `vis check`/`vis explain` **bỏ qua** tệp hỏng và rơi về `vi` để không chặn CI.

## 7. Lỗi **ứng dụng** của bạn: mẫu đa ngữ (khác chẩn đoán biên dịch)

Câu hỏi “mã lỗi cấu hình được ngôn ngữ” thường áp cho **lỗi do ứng dụng của bạn sinh ra**
(`Error`/`Result`), không chỉ chẩn đoán của trình biên dịch. Mẫu an toàn: giữ **mã ổn định**
(`E_AUTH`, `E_CFG`) trong log/CI, chỉ dịch **câu thông điệp** theo ngôn ngữ; không dịch chuỗi đã
ghép. Ví dụ chạy được:

```python
use std/env
use std/io
use std/map
use std/proc
use std/str

fn thong_diep(ma: str, lang: str) -> str:
    let vi = match ma:
        "E_CFG": "cấu hình không hợp lệ"
        "E_AUTH": "cần đăng nhập"
        _: "lỗi không xác định: " + ma
    let en = match ma:
        "E_CFG": "invalid configuration"
        "E_AUTH": "authentication required"
        _: "unknown error: " + ma
    let ja = match ma:
        "E_CFG": "設定が不正です"
        "E_AUTH": "認証が必要です"
        _: "不明なエラー: " + ma
    if lang == "en": en
    elif lang == "ja": ja
    else: vi

fn main():
    for lang in ["vi", "en", "ja", "fr"]:
        print(thong_diep("E_AUTH", lang))
```

```text
cần đăng nhập
authentication required
認証が必要です
cần đăng nhập
```

Quy tắc:

- **Mã không đổi theo ngôn ngữ**: log/alert/script so `E_AUTH`, không so câu tiếng Việt.
- **Dịch mẫu, không dịch chuỗi đã ghép**: câu có tham số nên là
  `"thiếu trường {ten}"` được chọn theo `lang`, rồi mới nội suy; đừng ghép trước rồi tìm cách dịch.
- **Một nguồn**: catalog trên (hoặc `map[str, map[str, str]]`) là nơi duy nhất; đừng rải chuỗi
  trong handler.
- **Fallback rõ**: ngôn ngữ lạ ⇒ `vi` (như ví dụ), không lỗi — cùng chính sách `vis explain`.
- **Không dùng mẫu này cho chẩn đoán biên dịch**: `vis check`/`vis run` dịch các mẫu đã có
  `MsgId` + catalog Tier-1 (ST-825/ST-1242); phần ngoài catalog ở non-Vi dùng câu ngắn sổ mã,
  `vi` giữ câu gốc (`VD-858`) — đừng hứa “đổi `VIS_LANG` là đổi hết”.

> **Cập nhật 2026-12-13 (ST-770/VD-804, mở rộng ST-775/VD-809, ST-779/VD-813 và ST-781/VD-815 — mốc lịch sử):** khi đó `vis explain --long <mã>` in
> thêm **Nguyên nhân** + **Cách sửa** cho 40 mã hay gặp (> `VS0101`, `VS0103`, `VS0104`, `VS0108`, `VS0109`, `VS0201`, `VS0202`, `VS0203`,
> `VS0204`, `VS0206`, `VS0207`, `VS0301`, `VS0302`, `VS0303`, `VS0304`, `VS0401`,
> `VS0402`, `VS0403`, `VS0405`, `VS0412`, `VS0413`, `VS0414`, `VS0415`, `VS0416`,
> `VS0501`, `VS0502`, `VS0503`, `VS0504`, `VS0505`, `VS0506`, `VS0507`, `VS0508`,
> `VS0510`, `VS0601`, `VS0602`, `VS0603`, `VS0604`, `VS0605`, `VS0701`, `VS0702`) theo
> `--lang` vi/en/ja; `--json` thêm `cause`/`fix`; `--lang all` in cả ba khối. Mặc định **không đổi**
> byte, và đây vẫn là sổ mã — kể từ ST-825, `check`/`run` dịch các mẫu đã có `MsgId`
> (khi đó fallback im lặng phần còn lại theo `VD-858`; trap `VS05xx` chưa phủ — từ ST-1242 Tier-1 đã có catalog 5 ngữ).

> **Cập nhật 2026-12-13 (ST-787/VD-821, mốc lịch sử):** khi đó `--long` phủ **cả 57 mã** đủ
> **vi/en/ja**; hiện hành `long_help` đã phủ **cả 59 mã × 5 ngữ** (`ST-870` thêm `zh`/`ko`), unit test
> `long_help_phu_du_moi_ma_nam_ngon_ngu` đếm động theo sổ. Mã ngoài sổ vẫn là lỗi dùng (exit 2, fail-closed).
