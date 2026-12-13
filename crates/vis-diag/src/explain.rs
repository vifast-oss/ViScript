// SPDX-License-Identifier: MIT OR Apache-2.0
//! Trợ giúp i18n: [`ExplainHelp`]/[`explain_help`] cho `vis explain` + [`severity_label`].
//! Tách nguyên văn từ `lib.rs` (ST-318d).

use super::books::{all_codes, BLOCKS_RESERVED};
use super::codes::{Lang, Severity};

/// **ST-770a (VD-804)** — mô tả dài cho **mã hay gặp**: nguyên nhân + cách sửa, ba ngôn ngữ.
/// Mã không có trong bảng vẫn dùng câu ngắn; bảng là *bổ sung*, không thay sổ mã.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LongHelp {
    pub cause: &'static str,
    pub fix: &'static str,
}

/// Nhãn `Nguyên nhân`/`Cách sửa` theo ngôn ngữ (một nguồn cho CLI).
pub fn long_labels(lang: Lang) -> (&'static str, &'static str) {
    match lang {
        Lang::Vi => ("Nguyên nhân", "Cách sửa"),
        Lang::En => ("Cause", "Fix"),
        Lang::Ja => ("原因", "修正"),
        Lang::Zh => ("原因", "修复"),
        Lang::Ko => ("원인", "수정"),
    }
}

/// Mô tả dài cho `short` theo `lang`; `None` ⇒ mã chưa có mô tả dài.
pub fn long_help(short: &str, lang: Lang) -> Option<LongHelp> {
    let (cause, fix) = match short {
        "VS0101" => match lang {
            Lang::Vi => (
                "Chuỗi mở bằng `\"` nhưng chưa gặp dấu đóng trước khi hết dòng/tệp; chuỗi thường của ViScript không xuống dòng.",
                "Thêm `\"` đóng đúng chỗ; cần nhiều dòng thì nối chuỗi hoặc dùng escape `\\n`.",
            ),
            Lang::En => (
                "A string opens with `\"` but no closing quote appears before end of line/file; ordinary ViScript strings do not span lines.",
                "Add the closing `\"`; for multi-line text, concatenate strings or use `\\n` escapes.",
            ),
            Lang::Zh | Lang::Ko => (
                "A string opens with `\"` but no closing quote appears before end of line/file; ordinary ViScript strings do not span lines.",
                "Add the closing `\"`; for multi-line text, concatenate strings or use `\\n` escapes.",
            ),
            Lang::Ja => (
                "文字列が `\"` で始まっていますが、行末/ファイル末尾までに閉じる `\"` がありません（通常の ViScript 文字列は改行できません）。",
                "閉じる `\"` を追加します。複数行は文字列連結か `\\n` エスケープを使います。",
            ),
        },
        "VS0204" => match lang {
            Lang::Vi => (
                "`const A = 1` thiếu kiểu; `const` không suy kiểu từ giá trị.",
                "Ghi kiểu tường minh: `const A: int = 1` (tương tự `str`, `bool`, `float`).",
            ),
            Lang::En => (
                "`const A = 1` omits the type; `const` does not infer it from the value.",
                "Write the type explicitly: `const A: int = 1` (same for `str`, `bool`, `float`).",
            ),
            Lang::Zh | Lang::Ko => (
                "`const A = 1` omits the type; `const` does not infer it from the value.",
                "Write the type explicitly: `const A: int = 1` (same for `str`, `bool`, `float`).",
            ),
            Lang::Ja => (
                "`const A = 1` に型がありません。`const` は値から型を推論しません。",
                "`const A: int = 1` のように型を明示します（`str`/`bool`/`float` も同様）。",
            ),
        },
        "VS0301" => match lang {
            Lang::Vi => (
                "Tên không có trong scope: sai chính tả, thiếu `use std.<module>`, hoặc mục không `pub`.",
                "Kiểm chính tả; thêm `use std.<module>` (hoặc `vis check --fix`); đánh dấu `pub` cho mục dùng từ module khác.",
            ),
            Lang::En => (
                "The name is not in scope: typo, missing `use std.<module>`, or the item is not `pub`.",
                "Check spelling; add `use std.<module>` (or run `vis check --fix`); mark the item `pub` when used across modules.",
            ),
            Lang::Zh | Lang::Ko => (
                "The name is not in scope: typo, missing `use std.<module>`, or the item is not `pub`.",
                "Check spelling; add `use std.<module>` (or run `vis check --fix`); mark the item `pub` when used across modules.",
            ),
            Lang::Ja => (
                "名前がスコープにありません。綴り間違い、`use std.<module>` の不足、または `pub` でない項目です。",
                "綴りを確認し、`use std.<module>` を追加します（`vis check --fix` でも可）。別モジュールから使う項目は `pub` にします。",
            ),
        },
        "VS0412" => match lang {
            Lang::Vi => (
                "Giá trị không khớp kiểu mong đợi: annotation, phần tử `list`, hoặc hai nhánh `if`/`match` khác kiểu.",
                "Sửa giá trị hoặc annotation cho khớp; chuyển đổi tường minh (parse số, `str(x)`); hai nhánh phải cùng kiểu.",
            ),
            Lang::En => (
                "A value does not match the expected type: annotation, list element, or two `if`/`match` branches with different types.",
                "Align the value or annotation; convert explicitly (parse numbers, `str(x)`); make both branches the same type.",
            ),
            Lang::Zh | Lang::Ko => (
                "A value does not match the expected type: annotation, list element, or two `if`/`match` branches with different types.",
                "Align the value or annotation; convert explicitly (parse numbers, `str(x)`); make both branches the same type.",
            ),
            Lang::Ja => (
                "値が期待する型と一致しません（注釈、`list` の要素、`if`/`match` の分岐の型違い）。",
                "値か注釈を合わせます。数値は parse、文字列は `str(x)` などで明示的に変換し、分岐は同じ型にします。",
            ),
        },
        "VS0414" => match lang {
            Lang::Vi => (
                "Toán tử nhận hai toán hạng khác kiểu/đơn vị, ví dụ `cap[Dir]` + `str` hoặc `int` + `str`.",
                "Dùng nội suy `\"…{x}\"` hoặc `str(x)`; `cap` là giá trị quyền, không phải chuỗi — truyền nó riêng.",
            ),
            Lang::En => (
                "An operator receives operands of different types/units, e.g. `cap[Dir]` + `str` or `int` + `str`.",
                "Use interpolation `\"…{x}\"` or `str(x)`; a `cap` is a capability value, not a string — pass it separately.",
            ),
            Lang::Zh | Lang::Ko => (
                "An operator receives operands of different types/units, e.g. `cap[Dir]` + `str` or `int` + `str`.",
                "Use interpolation `\"…{x}\"` or `str(x)`; a `cap` is a capability value, not a string — pass it separately.",
            ),
            Lang::Ja => (
                "演算子の左右で型/単位が異なります（例: `cap[Dir]` + `str`、`int` + `str`）。",
                "`\"…{x}\"` の補間か `str(x)` を使います。`cap` は権限値であり文字列ではないため、別に渡します。",
            ),
        },
        "VS0604" => match lang {
            Lang::Vi => (
                "Thiếu `cap[...]` cho đường dẫn/host/tiến trình, hoặc môi trường hiện tại không hỗ trợ tính năng (ví dụ WASI).",
                "Khai cap đúng và truyền vào `main`; chạy trên host native; chỉ dùng `--no-strict-caps` khi thử nghiệm.",
            ),
            Lang::En => (
                "A `cap[...]` is missing for the path/host/process, or the current environment does not support the feature (e.g. WASI).",
                "Declare the right cap and pass it into `main`; run on a native host; use `--no-strict-caps` only for experiments.",
            ),
            Lang::Zh | Lang::Ko => (
                "A `cap[...]` is missing for the path/host/process, or the current environment does not support the feature (e.g. WASI).",
                "Declare the right cap and pass it into `main`; run on a native host; use `--no-strict-caps` only for experiments.",
            ),
            Lang::Ja => (
                "パス/ホスト/プロセスの `cap[...]` が不足しているか、現在の環境が機能をサポートしていません（例: WASI）。",
                "正しい cap を宣言して `main` に渡し、ネイティブホストで実行します。`--no-strict-caps` は実験時のみ使います。",
            ),
        },
        "VS0201" => match lang {
            Lang::Vi => (
                "Token không mong đợi hoặc thiếu vế: thiếu `:`, ngoặc, `else`, hoặc thụt lề sai.",
                "Đọc dòng/cột và khối ngay trước; kiểm cặp ngoặc/thụt lề; `vis fmt --check` chỉ ra chỗ lệch.",
            ),
            Lang::En => (
                "Unexpected token or missing clause: missing `:`, bracket, `else`, or wrong indentation.",
                "Read the line/column and the preceding block; check brackets/indentation; `vis fmt --check` shows the mismatch.",
            ),
            Lang::Zh | Lang::Ko => (
                "Unexpected token or missing clause: missing `:`, bracket, `else`, or wrong indentation.",
                "Read the line/column and the preceding block; check brackets/indentation; `vis fmt --check` shows the mismatch.",
            ),
            Lang::Ja => (
                "予期しないトークン、または節の欠落（`:`、括弧、`else`、インデントの誤り）。",
                "行/列と直前のブロックを確認し、括弧とインデントを合わせます。`vis fmt --check` がずれを示します。",
            ),
        },
        "VS0401" => match lang {
            Lang::Vi => (
                "Gọi hàm/`std.*` sai số lượng hoặc thứ tự đối số.",
                "So chữ ký trong `vis doc --std --module <module>` (hoặc API-STD); kiểm đối số có tên/thứ tự.",
            ),
            Lang::En => (
                "A function/`std.*` call has the wrong number or order of arguments.",
                "Compare the signature in `vis doc --std --module <module>` (or API-STD); check named/positional order.",
            ),
            Lang::Zh | Lang::Ko => (
                "A function/`std.*` call has the wrong number or order of arguments.",
                "Compare the signature in `vis doc --std --module <module>` (or API-STD); check named/positional order.",
            ),
            Lang::Ja => (
                "関数/`std.*` の引数の数または順序が違います。",
                "`vis doc --std --module <module>`（または API-STD）でシグネチャを確認し、引数の順序を見直します。",
            ),
        },
        "VS0402" => match lang {
            Lang::Vi => (
                "`match` không phủ hết biến thể/giá trị của kiểu.",
                "Thêm nhánh cho biến thể còn thiếu; nếu phù hợp, thêm `_` làm nhánh mặc định.",
            ),
            Lang::En => (
                "A `match` does not cover every variant/value of the type.",
                "Add the missing variant arm; use `_` as the default arm when appropriate.",
            ),
            Lang::Zh | Lang::Ko => (
                "A `match` does not cover every variant/value of the type.",
                "Add the missing variant arm; use `_` as the default arm when appropriate.",
            ),
            Lang::Ja => (
                "`match` が型のすべてのバリアント/値を網羅していません。",
                "不足しているバリアントの分岐を追加します。必要なら `_` を既定の分岐にします。",
            ),
        },
        "VS0502" => match lang {
            Lang::Vi => (
                "Chia hoặc lấy dư cho 0 (`int`). Chia `float` cho 0 cho `inf`/`NaN`, không trap.",
                "Kiểm mẫu số trước; trả `Err`/`None` thay vì để trap; dùng float nếu cần inf/NaN có chủ đích.",
            ),
            Lang::En => (
                "Integer division or remainder by zero. Float division by zero yields `inf`/`NaN` instead of trapping.",
                "Check the divisor first; return `Err`/`None` instead of trapping; use float when inf/NaN is intended.",
            ),
            Lang::Zh | Lang::Ko => (
                "Integer division or remainder by zero. Float division by zero yields `inf`/`NaN` instead of trapping.",
                "Check the divisor first; return `Err`/`None` instead of trapping; use float when inf/NaN is intended.",
            ),
            Lang::Ja => (
                "整数の除算または剰余で 0 を使っています。浮動小数点の 0 除算は `inf`/`NaN` になり、trap しません。",
                "除数を先に確認し、trap ではなく `Err`/`None` を返します。意図的に inf/NaN が必要なら浮動小数点を使います。",
            ),
        },
        "VS0104" => match lang {
            Lang::Vi => (
                "Literal số sai cú pháp (dấu `_`, `0x`/`0b`) hoặc vượt `i64`.",
                "Kiểm lại chữ số; vượt `i64` thì dùng `float` hoặc chuỗi và parse tường minh.",
            ),
            Lang::En => (
                "Malformed numeric literal (`_`, `0x`/`0b`) or a value outside `i64`.",
                "Check the digits; for values beyond `i64`, use `float` or a string and parse explicitly.",
            ),
            Lang::Zh | Lang::Ko => (
                "Malformed numeric literal (`_`, `0x`/`0b`) or a value outside `i64`.",
                "Check the digits; for values beyond `i64`, use `float` or a string and parse explicitly.",
            ),
            Lang::Ja => (
                "数値リテラルの書式（`_`、`0x`/`0b`）が不正、または `i64` の範囲外です。",
                "桁を確認します。`i64` を超える場合は `float` か文字列にして明示的に parse します。",
            ),
        },
        "VS0109" => match lang {
            Lang::Vi => (
                "Thụt lề không nhất quán (tab/khoảng trắng) hoặc DEDENT không khớp mức khối trước.",
                "Dùng nhất quán 4 khoảng trắng; chạy `vis fmt --write`; kiểm khối lồng nhau.",
            ),
            Lang::En => (
                "Indentation is inconsistent (tabs/spaces) or a DEDENT does not match an outer block level.",
                "Use a consistent 4 spaces; run `vis fmt --write`; check nested blocks.",
            ),
            Lang::Zh | Lang::Ko => (
                "Indentation is inconsistent (tabs/spaces) or a DEDENT does not match an outer block level.",
                "Use a consistent 4 spaces; run `vis fmt --write`; check nested blocks.",
            ),
            Lang::Ja => (
                "インデント（タブ/空白）が不統一、または DEDENT が外側のブロック階層と一致しません。",
                "4 つの空白で統一し、`vis fmt --write` を実行してから入れ子ブロックを確認します。",
            ),
        },
        "VS0302" => match lang {
            Lang::Vi => (
                "Hai khai báo cùng tên trong một phạm vi (hàm, biến, record, module…).",
                "Đổi tên hoặc gộp; tệp có `main` không được có `test fn` (cũng là trùng phạm vi).",
            ),
            Lang::En => (
                "Two declarations share a name in the same scope (function, variable, record, module…).",
                "Rename or merge them; a file with `main` cannot also contain `test fn` (same scope).",
            ),
            Lang::Zh | Lang::Ko => (
                "Two declarations share a name in the same scope (function, variable, record, module…).",
                "Rename or merge them; a file with `main` cannot also contain `test fn` (same scope).",
            ),
            Lang::Ja => (
                "同じスコープで同名の宣言が重複しています（関数・変数・レコード・モジュールなど）。",
                "名前を変えるか統合します。`main` のあるファイルに `test fn` は置けません（同じスコープ）。",
            ),
        },
        "VS0303" => match lang {
            Lang::Vi => (
                "Tên kiểu không có trong phạm vi: sai chính tả, thiếu `use`, hoặc chưa khai `type`.",
                "Khai `type Ten …` hoặc `use` đúng; kiểu dựng sẵn: `int`/`float`/`str`/`bool`/`bytes`/`list`/`map`/`set`/`Option`/`Result`/`Json`.",
            ),
            Lang::En => (
                "The type name is not in scope: typo, missing `use`, or no `type` declaration.",
                "Declare `type Name …` or add the right `use`; built-ins include `int`/`float`/`str`/`bool`/`bytes`/`list`/`map`/`set`/`Option`/`Result`/`Json`.",
            ),
            Lang::Zh | Lang::Ko => (
                "The type name is not in scope: typo, missing `use`, or no `type` declaration.",
                "Declare `type Name …` or add the right `use`; built-ins include `int`/`float`/`str`/`bool`/`bytes`/`list`/`map`/`set`/`Option`/`Result`/`Json`.",
            ),
            Lang::Ja => (
                "型名がスコープにありません。綴り間違い、`use` の不足、または `type` 宣言なしです。",
                "`type 名前 …` を宣言するか正しい `use` を追加します。組込み型は `int`/`float`/`str`/`bool`/`bytes`/`list`/`map`/`set`/`Option`/`Result`/`Json` です。",
            ),
        },
        "VS0403" => match lang {
            Lang::Vi => (
                "Truy cập trường/phương thức/kiểu không tồn tại trên giá trị.",
                "Kiểm tên; phân biệt `m[\"k\"]` (map) với `r.k` (record); tra `vis doc --std` cho phương thức.",
            ),
            Lang::En => (
                "A field, method or type does not exist on the value.",
                "Check the name; use `m[\"k\"]` for maps and `r.k` for records; see `vis doc --std` for methods.",
            ),
            Lang::Zh | Lang::Ko => (
                "A field, method or type does not exist on the value.",
                "Check the name; use `m[\"k\"]` for maps and `r.k` for records; see `vis doc --std` for methods.",
            ),
            Lang::Ja => (
                "値に存在しないフィールド・メソッド・型を参照しています。",
                "名前を確認します。map は `m[\"k\"]`、record は `r.k` を使い分け、メソッドは `vis doc --std` で調べます。",
            ),
        },
        "VS0413" => match lang {
            Lang::Vi => (
                "Gán lại vào biến khai `let` (bất biến).",
                "Đổi khai báo đầu tiên sang `var x = …` nếu cần gán lại; `let` chỉ gán một lần.",
            ),
            Lang::En => (
                "Assignment to a binding declared with `let` (immutable).",
                "Declare it as `var x = …` when it must change; `let` binds once.",
            ),
            Lang::Zh | Lang::Ko => (
                "Assignment to a binding declared with `let` (immutable).",
                "Declare it as `var x = …` when it must change; `let` binds once.",
            ),
            Lang::Ja => (
                "`let` で宣言した不変束縛への代入です。",
                "再代入が必要なら `var x = …` で宣言します。`let` は一度だけ束縛します。",
            ),
        },
        "VS0501" => match lang {
            Lang::Vi => (
                "Phép toán/tính năng chưa hỗ trợ ở runtime, hoặc lỗi kiểu lọt qua `vis check`.",
                "Đọc câu lỗi; viết cách tương đương; chạy `vis check`; với std, dùng đúng method/đối số.",
            ),
            Lang::En => (
                "An operation or feature is unsupported at runtime, or a type error slipped past `vis check`.",
                "Read the message; rewrite equivalently; run `vis check`; for std calls, use the documented method/arguments.",
            ),
            Lang::Zh | Lang::Ko => (
                "An operation or feature is unsupported at runtime, or a type error slipped past `vis check`.",
                "Read the message; rewrite equivalently; run `vis check`; for std calls, use the documented method/arguments.",
            ),
            Lang::Ja => (
                "実行時に未対応の演算・機能か、`vis check` を通過した型エラーです。",
                "メッセージを読み、同等の書き方に変え、`vis check` を実行します。std は正しいメソッド/引数を使います。",
            ),
        },
        "VS0503" => match lang {
            Lang::Vi => (
                "Chỉ số ngoài phạm vi list/str/bytes (âm hoặc ≥ `len`).",
                "Kiểm `len` trước; dùng `xs.get(i)` (trả `Option`) hoặc `str.slice`; đừng dựa vào chỉ số cuối.",
            ),
            Lang::En => (
                "Index out of range for a list/str/bytes (negative or ≥ `len`).",
                "Check `len` first; use `xs.get(i)` (returns `Option`) or `str.slice`; do not assume the last index.",
            ),
            Lang::Zh | Lang::Ko => (
                "Index out of range for a list/str/bytes (negative or ≥ `len`).",
                "Check `len` first; use `xs.get(i)` (returns `Option`) or `str.slice`; do not assume the last index.",
            ),
            Lang::Ja => (
                "list/str/bytes のインデックスが範囲外です（負数または `len` 以上）。",
                "先に `len` を確認し、`xs.get(i)`（`Option`）や `str.slice` を使います。末尾の添字を仮定しないでください。",
            ),
        },
        "VS0507" => match lang {
            Lang::Vi => (
                "Cộng/nhân/parse vượt `i64`; ViScript không wrap.",
                "Dùng `float` nếu chấp nhận sai số; kiểm trước khi cộng; `list.sum` báo tràn thay vì wrap.",
            ),
            Lang::En => (
                "Addition/multiplication/parse overflowed `i64`; ViScript does not wrap.",
                "Use `float` if precision loss is acceptable; check before adding; `list.sum` reports overflow instead of wrapping.",
            ),
            Lang::Zh | Lang::Ko => (
                "Addition/multiplication/parse overflowed `i64`; ViScript does not wrap.",
                "Use `float` if precision loss is acceptable; check before adding; `list.sum` reports overflow instead of wrapping.",
            ),
            Lang::Ja => (
                "加算・乗算・parse が `i64` を超えました。ViScript はラップしません。",
                "精度損失を許容できるなら `float` を使い、加算前に確認します。`list.sum` はラップせずオーバーフローを報告します。",
            ),
        },
        "VS0601" => match lang {
            Lang::Vi => (
                "Tên lệnh không có trong bảng chữ ký (`cmd`/`builtin`/`extern`).",
                "Khai báo lệnh đúng, `use` module chứa lệnh, hoặc kiểm chính tả; `vis doc` xem chữ ký.",
            ),
            Lang::En => (
                "The command name is not in the signature table (`cmd`/`builtin`/`extern`).",
                "Declare the command, `use` the module that provides it, or fix the spelling; see `vis doc` for signatures.",
            ),
            Lang::Zh | Lang::Ko => (
                "The command name is not in the signature table (`cmd`/`builtin`/`extern`).",
                "Declare the command, `use` the module that provides it, or fix the spelling; see `vis doc` for signatures.",
            ),
            Lang::Ja => (
                "コマンド名がシグネチャ表（`cmd`/`builtin`/`extern`）にありません。",
                "コマンドを宣言するか、提供するモジュールを `use` するか、綴りを直します。シグネチャは `vis doc` で確認できます。",
            ),
        },
        "VS0202" => match lang {
            Lang::Vi => (
                "Dùng `%` như phần trăm (`50%`); ViScript dùng hậu tố `pct`.",
                "Viết `50pct` (hoặc `0.5`); `%` chỉ là phép lấy dư nguyên.",
            ),
            Lang::En => (
                "Used `%` for percent (`50%`); ViScript uses the `pct` suffix.",
                "Write `50pct` (or `0.5`); `%` is only integer remainder.",
            ),
            Lang::Zh | Lang::Ko => (
                "Used `%` for percent (`50%`); ViScript uses the `pct` suffix.",
                "Write `50pct` (or `0.5`); `%` is only integer remainder.",
            ),
            Lang::Ja => (
                "パーセントに `%` を使っています。ViScript は `pct` 接尾辞です。",
                "`50pct`（または `0.5`）と書きます。`%` は整数の剰余だけです。",
            ),
        },
        "VS0203" => match lang {
            Lang::Vi => (
                "Từ khoá cũ đã bỏ (cú pháp đổi ở phiên bản mới).",
                "Đọc gợi ý trong chẩn đoán rồi đổi sang cú pháp mới.",
            ),
            Lang::En => (
                "A removed keyword (syntax changed in a newer version).",
                "Follow the hint in the diagnostic and switch to the new syntax.",
            ),
            Lang::Zh | Lang::Ko => (
                "A removed keyword (syntax changed in a newer version).",
                "Follow the hint in the diagnostic and switch to the new syntax.",
            ),
            Lang::Ja => (
                "廃止されたキーワードです（新しい版で構文が変わりました）。",
                "診断のヒントに従い、新しい構文に直します。",
            ),
        },
        "VS0304" => match lang {
            Lang::Vi => (
                "Hai `const` tham chiếu vòng (A dùng B, B dùng A).",
                "Phá vòng: đổi một hằng thành hàm/biến, hoặc sắp theo thứ tự phụ thuộc.",
            ),
            Lang::En => (
                "Two `const` values reference each other (A uses B, B uses A).",
                "Break the cycle: make one a function/variable, or order them by dependency.",
            ),
            Lang::Zh | Lang::Ko => (
                "Two `const` values reference each other (A uses B, B uses A).",
                "Break the cycle: make one a function/variable, or order them by dependency.",
            ),
            Lang::Ja => (
                "2 つの `const` が相互参照しています（A が B、B が A を使用）。",
                "循環を断ちます。片方を関数/変数にするか、依存順に並べます。",
            ),
        },
        "VS0405" => match lang {
            Lang::Vi => (
                "Đọc trường không khai trên record (map thì dùng `m[\"k\"]`).",
                "Khai trường trong `type`, sửa tên; dữ liệu động dùng map/`json.get_path_*`.",
            ),
            Lang::En => (
                "Reading a field not declared on the record (maps use `m[\"k\"]`).",
                "Declare the field in `type`, fix the name; use maps/`json.get_path_*` for dynamic data.",
            ),
            Lang::Zh | Lang::Ko => (
                "Reading a field not declared on the record (maps use `m[\"k\"]`).",
                "Declare the field in `type`, fix the name; use maps/`json.get_path_*` for dynamic data.",
            ),
            Lang::Ja => (
                "record に宣言されていないフィールドを読んでいます（map は `m[\"k\"]`）。",
                "`type` にフィールドを宣言して名前を直します。動的データは map/`json.get_path_*` を使います。",
            ),
        },
        "VS0415" => match lang {
            Lang::Vi => (
                "`async` sai chỗ: chỉ hàm cấp tệp `async fn` (không closure/biến).",
                "Khai `async fn ten():` ở cấp tệp; gọi `ten().await`.",
            ),
            Lang::En => (
                "`async` in the wrong place: only top-level `async fn` (not closures/bindings).",
                "Declare `async fn name():` at file level; call `name().await`.",
            ),
            Lang::Zh | Lang::Ko => (
                "`async` in the wrong place: only top-level `async fn` (not closures/bindings).",
                "Declare `async fn name():` at file level; call `name().await`.",
            ),
            Lang::Ja => (
                "`async` の位置が不正です。トップレベルの `async fn` のみです（クロージャ/変数不可）。",
                "ファイル直下に `async fn 名前():` を宣言し、`名前().await` で呼びます。",
            ),
        },
        "VS0416" => match lang {
            Lang::Vi => (
                "Range dùng `float`/`size`/kiểu khác; `for` chỉ nhận range `int`.",
                "Đổi cận sang `int` (`1..3`); `1mb..2mb` không dùng được cho `for`.",
            ),
            Lang::En => (
                "A range over `float`/`size`/another type; `for` only accepts `int` ranges.",
                "Use `int` bounds (`1..3`); `1mb..2mb` cannot drive `for`.",
            ),
            Lang::Zh | Lang::Ko => (
                "A range over `float`/`size`/another type; `for` only accepts `int` ranges.",
                "Use `int` bounds (`1..3`); `1mb..2mb` cannot drive `for`.",
            ),
            Lang::Ja => (
                "range が `float`/`size` などです。`for` は `int` の range のみです。",
                "`int` の範囲（`1..3`）を使います。`1mb..2mb` は `for` に使えません。",
            ),
        },
        "VS0602" => match lang {
            Lang::Vi => (
                "Gọi lệnh/`cmd` sai số đối số hoặc kiểu (hàm thường là `VS0401`).",
                "So chữ ký lệnh; truyền đủ và đúng kiểu; xem `vis doc` hoặc khai báo `cmd`.",
            ),
            Lang::En => (
                "A command/`cmd` call has the wrong number or types of arguments (functions use `VS0401`).",
                "Check the command signature; pass all args with the right types; see `vis doc` or the `cmd` declaration.",
            ),
            Lang::Zh | Lang::Ko => (
                "A command/`cmd` call has the wrong number or types of arguments (functions use `VS0401`).",
                "Check the command signature; pass all args with the right types; see `vis doc` or the `cmd` declaration.",
            ),
            Lang::Ja => (
                "コマンド/`cmd` の引数の数または型が違います（通常の関数は `VS0401`）。",
                "コマンドのシグネチャを確認し、正しい数と型で渡します。`vis doc` か `cmd` 宣言を見ます。",
            ),
        },
        "VS0603" => match lang {
            Lang::Vi => (
                "Kiểu ra stage trước ≠ kiểu vào stage sau trong pipeline `|`.",
                "Chèn bước chuyển đổi (`str(x)`/parse) hoặc sửa chữ ký; `vis check` chỉ đúng stage.",
            ),
            Lang::En => (
                "The previous stage output type ≠ the next stage input type in a `|` pipeline.",
                "Insert a conversion (`str(x)`/parse) or fix the signature; `vis check` points at the stage.",
            ),
            Lang::Zh | Lang::Ko => (
                "The previous stage output type ≠ the next stage input type in a `|` pipeline.",
                "Insert a conversion (`str(x)`/parse) or fix the signature; `vis check` points at the stage.",
            ),
            Lang::Ja => (
                "パイプ `|` で前段の出力型と次段の入力型が一致しません。",
                "変換（`str(x)`/parse）を挟むか、シグネチャを直します。`vis check` が該当段を示します。",
            ),
        },
        "VS0701" => match lang {
            Lang::Vi => (
                "`use ./x` trỏ tệp không tồn tại hoặc sai đường dẫn tương đối.",
                "Kiểm đường dẫn so với tệp hiện tại; tạo module; `use` không cần đuôi `.vis`.",
            ),
            Lang::En => (
                "`use ./x` points to a missing file or a wrong relative path.",
                "Check the path relative to the current file; create the module; omit `.vis` in `use`.",
            ),
            Lang::Zh | Lang::Ko => (
                "`use ./x` points to a missing file or a wrong relative path.",
                "Check the path relative to the current file; create the module; omit `.vis` in `use`.",
            ),
            Lang::Ja => (
                "`use ./x` のパス先にファイルがありません（相対パスの誤り）。",
                "現在のファイルからの相対パスを確認し、モジュールを作成します。`use` では `.vis` を付けません。",
            ),
        },
        "VS0702" => match lang {
            Lang::Vi => (
                "Các tệp module `use` vòng (A→B→A).",
                "Phá vòng: tách phần dùng chung sang module thứ ba, hoặc đổi chiều phụ thuộc.",
            ),
            Lang::En => (
                "Module files `use` each other in a cycle (A→B→A).",
                "Break the cycle: extract shared parts into a third module, or reverse the dependency.",
            ),
            Lang::Zh | Lang::Ko => (
                "Module files `use` each other in a cycle (A→B→A).",
                "Break the cycle: extract shared parts into a third module, or reverse the dependency.",
            ),
            Lang::Ja => (
                "モジュールファイルが循環して `use` しています（A→B→A）。",
                "循環を断ちます。共通部分を第三のモジュールに分けるか、依存の向きを変えます。",
            ),
        },
        "VS0103" => match lang {
            Lang::Vi => (
                "Ký tự không thuộc bảng token (ký tự trang trí, escape sai, nháy/backtick lệch).",
                "Xoá/thay ký tự lạ; kiểm cặp nháy/backtick; dùng escape hợp lệ trong chuỗi.",
            ),
            Lang::En => (
                "A character is not in the token table (decorative Unicode, bad escape, mismatched quote).",
                "Remove/replace the character; check quote/backtick pairs; use valid string escapes.",
            ),
            Lang::Zh | Lang::Ko => (
                "A character is not in the token table (decorative Unicode, bad escape, mismatched quote).",
                "Remove/replace the character; check quote/backtick pairs; use valid string escapes.",
            ),
            Lang::Ja => (
                "トークン表にない文字です（装飾 Unicode、誤ったエスケープ、引用符の不一致）。",
                "不要な文字を削除/置換し、引用符/バッククォートの対応と正しいエスケープを確認します。",
            ),
        },
        "VS0108" => match lang {
            Lang::Vi => (
                "Nội suy `{` mở mà thiếu `}` đóng trong chuỗi.",
                "Thêm `}` đóng; muốn in ngoặc literal dùng `{{`/`}}`.",
            ),
            Lang::En => (
                "An interpolation `{` is opened but never closed in the string.",
                "Add the closing `}`; to print literal braces use `{{`/`}}`.",
            ),
            Lang::Zh | Lang::Ko => (
                "An interpolation `{` is opened but never closed in the string.",
                "Add the closing `}`; to print literal braces use `{{`/`}}`.",
            ),
            Lang::Ja => (
                "文字列内で補間 `{` が開いたまま閉じられていません。",
                "閉じる `}` を追加します。リテラルの波括弧は `{{`/`}}` と書きます。",
            ),
        },
        "VS0206" => match lang {
            Lang::Vi => (
                "Khối `else` của `let … else` không thoát (return/break/continue/panic).",
                "Kết thúc else bằng `return`/`break`/`continue`/`panic`, hoặc dùng `match`/`if`.",
            ),
            Lang::En => (
                "The `else` block of `let … else` does not diverge (return/break/continue/panic).",
                "End the else with `return`/`break`/`continue`/`panic`, or use `match`/`if`.",
            ),
            Lang::Zh | Lang::Ko => (
                "The `else` block of `let … else` does not diverge (return/break/continue/panic).",
                "End the else with `return`/`break`/`continue`/`panic`, or use `match`/`if`.",
            ),
            Lang::Ja => (
                "`let … else` の `else` ブロックが脱出していません（return/break/continue/panic）。",
                "else の最後に `return`/`break`/`continue`/`panic` を置くか、`match`/`if` を使います。",
            ),
        },
        "VS0207" => match lang {
            Lang::Vi => (
                "Trộn khoá bản ghi (`k: v`) và khoá map (`\"k\": v`/`[k]: v`) trong cùng `{…}`.",
                "Chọn một dạng: record literal (`k: v`) hoặc map literal (`\"k\": v`); không trộn.",
            ),
            Lang::En => (
                "Mixed record keys (`k: v`) and map keys (`\"k\": v`/`[k]: v`) in one `{…}`.",
                "Use one form: record literal (`k: v`) or map literal (`\"k\": v`); do not mix.",
            ),
            Lang::Zh | Lang::Ko => (
                "Mixed record keys (`k: v`) and map keys (`\"k\": v`/`[k]: v`) in one `{…}`.",
                "Use one form: record literal (`k: v`) or map literal (`\"k\": v`); do not mix.",
            ),
            Lang::Ja => (
                "同じ `{…}` でレコードキー（`k: v`）とマップキー（`\"k\": v`/`[k]: v`）が混在しています。",
                "レコードリテラル（`k: v`）かマップリテラル（`\"k\": v`）の一方に統一します。",
            ),
        },
        "VS0504" => match lang {
            Lang::Vi => (
                "Gửi vào `chan` đã `close` (hoặc đầu nhận đã đóng).",
                "Chỉ gửi trước `close`; kiểm trạng thái/ownership; nhiều producer dùng `select`/cờ dừng.",
            ),
            Lang::En => (
                "Send on a channel already `close`d (or the receiver closed).",
                "Send before `close`; check ownership/state; use `select`/a stop flag with multiple producers.",
            ),
            Lang::Zh | Lang::Ko => (
                "Send on a channel already `close`d (or the receiver closed).",
                "Send before `close`; check ownership/state; use `select`/a stop flag with multiple producers.",
            ),
            Lang::Ja => (
                "`close` 済みのチャネルへ送信しています（受信側が閉じた場合も）。",
                "`close` の前に送信し、所有権/状態を確認します。複数 producer は `select` か停止フラグを使います。",
            ),
        },
        "VS0505" => match lang {
            Lang::Vi => (
                "Mọi tác vụ bị chặn trên kênh và không còn task chạy được (deadlock).",
                "Đảm bảo có producer/consumer; dùng `recv_timeout`/`send_timeout`; kiểm `close` và thứ tự `await`.",
            ),
            Lang::En => (
                "All tasks are blocked on channels and none can run (deadlock).",
                "Ensure a producer/consumer; use `recv_timeout`/`send_timeout`; check `close` and await order.",
            ),
            Lang::Zh | Lang::Ko => (
                "All tasks are blocked on channels and none can run (deadlock).",
                "Ensure a producer/consumer; use `recv_timeout`/`send_timeout`; check `close` and await order.",
            ),
            Lang::Ja => (
                "全タスクがチャネルでブロックされ、実行可能なタスクがありません（デッドロック）。",
                "producer/consumer を確保し、`recv_timeout`/`send_timeout` を使い、`close` と await の順序を確認します。",
            ),
        },
        "VS0506" => match lang {
            Lang::Vi => (
                "Thân `async fn` phát sinh lỗi; lỗi gốc kèm trong thông điệp.",
                "Đọc mã gốc; xử lý bằng `match`/`Result` trong task; tránh trap nếu nơi await muốn xử lý.",
            ),
            Lang::En => (
                "The body of an `async fn` failed; the original error is included.",
                "Read the original code; handle it with `match`/`Result` inside the task; avoid trapping when the caller handles it.",
            ),
            Lang::Zh | Lang::Ko => (
                "The body of an `async fn` failed; the original error is included.",
                "Read the original code; handle it with `match`/`Result` inside the task; avoid trapping when the caller handles it.",
            ),
            Lang::Ja => (
                "`async fn` の本体でエラーが発生しました。元のエラーが含まれます。",
                "元のコードを確認し、タスク内で `match`/`Result` により処理します。呼び出し側で扱う場合は trap を避けます。",
            ),
        },
        "VS0508" => match lang {
            Lang::Vi => (
                "Giá trị không `Sendable` (handle/tài nguyên không chia sẻ được) bị gửi sang task khác.",
                "Gửi dữ liệu thuần (str/int/list/map/record) thay vì handle; tạo handle trong task nhận.",
            ),
            Lang::En => (
                "A non-`Sendable` value (a handle/resource that cannot be shared) was sent to another task.",
                "Send plain data (str/int/list/map/record) instead of handles; create the handle inside the receiving task.",
            ),
            Lang::Zh | Lang::Ko => (
                "A non-`Sendable` value (a handle/resource that cannot be shared) was sent to another task.",
                "Send plain data (str/int/list/map/record) instead of handles; create the handle inside the receiving task.",
            ),
            Lang::Ja => (
                "`Sendable` でない値（共有できないハンドル/リソース）を別タスクへ送っています。",
                "ハンドルではなく純粋なデータ（str/int/list/map/record）を送り、受信側タスクでハンドルを作ります。",
            ),
        },
        "VS0510" => match lang {
            Lang::Vi => (
                "Chương trình vượt ngân sách bước chạy ngữ nghĩa (mặc định hoặc `--max-budget`).",
                "Tối ưu vòng lặp/đệ quy; nâng `--max-budget` có chủ đích; kiểm vòng vô hạn.",
            ),
            Lang::En => (
                "The program exceeded the semantic step budget (default or `--max-budget`).",
                "Optimize loops/recursion; raise `--max-budget` deliberately; check for infinite loops.",
            ),
            Lang::Zh | Lang::Ko => (
                "The program exceeded the semantic step budget (default or `--max-budget`).",
                "Optimize loops/recursion; raise `--max-budget` deliberately; check for infinite loops.",
            ),
            Lang::Ja => (
                "プログラムが意味実行の予算（既定または `--max-budget`）を超えました。",
                "ループ/再帰を最適化し、意図的に `--max-budget` を上げ、無限ループを確認します。",
            ),
        },
        "VS0605" => match lang {
            Lang::Vi => (
                "Dùng `&` chạy nền trong chế độ lệnh; chưa hỗ trợ.",
                "Chạy tuần tự hoặc dùng `async fn`/`spawn`; xem docs chế độ lệnh.",
            ),
            Lang::En => (
                "Background `&` in command mode is not supported yet.",
                "Run sequentially or use `async fn`/`spawn`; see the command-mode docs.",
            ),
            Lang::Zh | Lang::Ko => (
                "Background `&` in command mode is not supported yet.",
                "Run sequentially or use `async fn`/`spawn`; see the command-mode docs.",
            ),
            Lang::Ja => (
                "コマンドモードのバックグラウンド `&` は未対応です。",
                "順次実行するか、`async fn`/`spawn` を使います。コマンドモードの docs を参照してください。",
            ),
        },
        // **ST-787**: phủ nốt 17 mã còn thiếu ⇒ `--long` có mặt cho **cả 57** mã
        // (`vis explain --list` là nguồn đếm; test `explain_long_phu_du_57_ma`).
        "VS0102" => match lang {
            Lang::Vi => (
                "Chuỗi/ký tự dùng `\\` với ký tự không có trong bảng escape (`\\n`, `\\t`, `\\\\`, `\\\"`, `\\0`; `\\xNN` chỉ trong `b\"…\"`).",
                "Dùng escape hợp lệ hoặc viết `\\\\` cho dấu gạch chéo; bảng escape ở SPEC §3.2.",
            ),
            Lang::En => (
                "A string/char uses `\\` with a character not in the escape table (`\\n`, `\\t`, `\\\\`, `\\\"`, `\\0`; `\\xNN` only inside `b\"…\"`).",
                "Use a valid escape, or write `\\\\` for a literal backslash; the table is in SPEC §3.2.",
            ),
            Lang::Zh | Lang::Ko => (
                "A string/char uses `\\` with a character not in the escape table (`\\n`, `\\t`, `\\\\`, `\\\"`, `\\0`; `\\xNN` only inside `b\"…\"`).",
                "Use a valid escape, or write `\\\\` for a literal backslash; the table is in SPEC §3.2.",
            ),
            Lang::Ja => (
                "文字列/文字で `\\` の後にエスケープ表にない文字が続いています（`\\n`、`\\t`、`\\\\`、`\\\"`、`\\0`、`\\xNN` は `b\"…\"` のみ）。",
                "有効なエスケープを使うか、リテラルのバックスラッシュは `\\\\` と書きます。表は SPEC §3.2 を参照。",
            ),
        },
        "VS0105" => match lang {
            Lang::Vi => (
                "`'…'` chỉ nhận đúng **một** scalar Unicode; rỗng, nhiều ký tự, hoặc escape tạo nhiều scalar đều sai.",
                "Viết `'a'`, `'🦀'`; ký tự điều khiển dùng escape (`'\\n'`); nhiều ký tự thì dùng `\"…\"`.",
            ),
            Lang::En => (
                "`'…'` takes exactly one Unicode scalar; empty, multi-character, or escapes producing several scalars are invalid.",
                "Write `'a'` or `'🦀'`; use escapes for control characters (`'\\n'`); use `\"…\"` for more than one character.",
            ),
            Lang::Zh | Lang::Ko => (
                "`'…'` takes exactly one Unicode scalar; empty, multi-character, or escapes producing several scalars are invalid.",
                "Write `'a'` or `'🦀'`; use escapes for control characters (`'\\n'`); use `\"…\"` for more than one character.",
            ),
            Lang::Ja => (
                "`'…'` は Unicode スカラーをちょうど 1 つ取ります。空・複数文字・複数スカラーになるエスケープは不正です。",
                "`'a'` や `'🦀'` と書きます。制御文字はエスケープ（`'\\n'`）、複数文字は `\"…\"` を使います。",
            ),
        },
        "VS0106" => match lang {
            Lang::Vi => (
                "`b\"…\"` chỉ chứa byte ASCII 0x00–0x7F; ký tự Unicode hoặc byte > 0x7F không biểu diễn trực tiếp.",
                "Dùng `\\xNN` cho byte ≥ 0x80; văn bản Unicode dùng `str` thường (`\"…\"`).",
            ),
            Lang::En => (
                "`b\"…\"` holds ASCII bytes 0x00–0x7F only; Unicode characters or bytes > 0x7F cannot appear directly.",
                "Use `\\xNN` for bytes ≥ 0x80; use a normal `str` (`\"…\"`) for Unicode text.",
            ),
            Lang::Zh | Lang::Ko => (
                "`b\"…\"` holds ASCII bytes 0x00–0x7F only; Unicode characters or bytes > 0x7F cannot appear directly.",
                "Use `\\xNN` for bytes ≥ 0x80; use a normal `str` (`\"…\"`) for Unicode text.",
            ),
            Lang::Ja => (
                "`b\"…\"` は ASCII バイト 0x00–0x7F のみです。Unicode 文字や 0x7F 超のバイトは直接書けません。",
                "0x80 以上のバイトは `\\xNN`、Unicode テキストは通常の `str`（`\"…\"`）を使います。",
            ),
        },
        "VS0107" => match lang {
            Lang::Vi => (
                "Tệp dùng tab để thụt lề; lexer coi tab = 4 cột, báo cảnh báo-lỗi nhưng **vẫn lex tiếp**.",
                "Chạy `vis fmt` để đổi tab thành dấu cách; đầu ra `vis fmt` luôn 4 dấu cách.",
            ),
            Lang::En => (
                "The file uses tabs for indentation; the lexer counts a tab as 4 columns, reports a warning-error but **keeps lexing**.",
                "Run `vis fmt` to rewrite tabs as spaces; formatted output always uses 4 spaces.",
            ),
            Lang::Zh | Lang::Ko => (
                "The file uses tabs for indentation; the lexer counts a tab as 4 columns, reports a warning-error but **keeps lexing**.",
                "Run `vis fmt` to rewrite tabs as spaces; formatted output always uses 4 spaces.",
            ),
            Lang::Ja => (
                "ファイルがインデントにタブを使っています。字句解析器はタブを 4 カラムとして扱い、警告エラーを出しつつ **解析を続けます**。",
                "`vis fmt` でタブをスペースに置き換えます。整形後の出力は常に 4 スペースです。",
            ),
        },
        "VS0110" => match lang {
            Lang::Vi => (
                "`^` (chương trình ngoài) chỉ hợp lệ ở **đầu stage** của chế độ lệnh; lexer thường không nhận.",
                "Đặt `^lệnh` ngay sau `|`/đầu dòng lệnh; trong mã dùng `cmd(…)`/`std.process` (hiện `^…` còn VS0606).",
            ),
            Lang::En => (
                "`^` (external program) is only valid at a **stage start** in command mode; the normal lexer rejects it.",
                "Put `^cmd` right after `|` or at the start of a command line; in scripts use `cmd(…)`/`std.process` (see VS0606).",
            ),
            Lang::Zh | Lang::Ko => (
                "`^` (external program) is only valid at a **stage start** in command mode; the normal lexer rejects it.",
                "Put `^cmd` right after `|` or at the start of a command line; in scripts use `cmd(…)`/`std.process` (see VS0606).",
            ),
            Lang::Ja => (
                "`^`（外部プログラム）はコマンドモードの **stage 先頭** でのみ有効で、通常の字句解析器は受け付けません。",
                "`|` の直後かコマンド行の先頭に `^コマンド` を置きます。スクリプトでは `cmd(…)`/`std.process` を使います（VS0606 参照）。",
            ),
        },
        "VS0208" => match lang {
            Lang::Vi => (
                "Literal map viết `{[k]: v}` — `[k]` bị hiểu là **danh sách** khoá, không phải khoá tuple.",
                "Khoá tuple viết `{(k): v}`; muốn giữ danh sách làm khoá thì bọc `{([k]): v}`.",
            ),
            Lang::En => (
                "A map literal writes `{[k]: v}` — `[k]` is parsed as a **list** key, not a tuple key.",
                "Write `{(k): v}` for a tuple key; to keep a list key wrap it as `{([k]): v}`.",
            ),
            Lang::Zh | Lang::Ko => (
                "A map literal writes `{[k]: v}` — `[k]` is parsed as a **list** key, not a tuple key.",
                "Write `{(k): v}` for a tuple key; to keep a list key wrap it as `{([k]): v}`.",
            ),
            Lang::Ja => (
                "マップリテラルで `{[k]: v}` と書くと、`[k]` はタプルではなく **リスト** キーとして解釈されます。",
                "タプルキーは `{(k): v}` と書き、リストキーを保つには `{([k]): v}` と包みます。",
            ),
        },
        "VS0211" => match lang {
            Lang::Vi => (
                "Tên biến/tham số trùng tên module std đã import; `X.xxx(…)` bị hiểu là thành viên của **giá trị**, không phải module.",
                "Đổi tên biến/tham số khỏi tên module std; gọi module đúng tên (vd `str.…`, `list.…`).",
            ),
            Lang::En => (
                "A variable/parameter shadows an imported std module name; `X.xxx(…)` is read as a member of the **value**, not the module.",
                "Rename the variable/parameter away from std module names; call the module by name (e.g. `str.…`, `list.…`).",
            ),
            Lang::Zh | Lang::Ko => (
                "A variable/parameter shadows an imported std module name; `X.xxx(…)` is read as a member of the **value**, not the module.",
                "Rename the variable/parameter away from std module names; call the module by name (e.g. `str.…`, `list.…`).",
            ),
            Lang::Ja => (
                "変数/引数名が import 済みの std モジュール名と重複しています。`X.xxx(…)` はモジュールではなく **値** のメンバーとして解釈されます。",
                "変数/引数名を std モジュール名以外に変更し、モジュールは正しい名前（`str.…`、`list.…` など）で呼び出します。",
            ),
        },
        "VS0509" => match lang {
            Lang::Vi => (
                "Ở chế độ song song (`--workers`/`VIS_WORKERS` > 1), worker ghi biến cấp tệp — không có thứ tự nên kết quả không tất định.",
                "Chỉ **đọc** biến cấp tệp trong worker; ghi qua `chan`/giá trị trả về; hoặc chạy `--workers 1`.",
            ),
            Lang::En => (
                "In parallel mode (`--workers`/`VIS_WORKERS` > 1) a worker writes a file-level variable — unordered, so the result is non-deterministic.",
                "Only **read** file-level variables in workers; write through `chan`/return values; or run with `--workers 1`.",
            ),
            Lang::Zh | Lang::Ko => (
                "In parallel mode (`--workers`/`VIS_WORKERS` > 1) a worker writes a file-level variable — unordered, so the result is non-deterministic.",
                "Only **read** file-level variables in workers; write through `chan`/return values; or run with `--workers 1`.",
            ),
            Lang::Ja => (
                "並列モード（`--workers`/`VIS_WORKERS` > 1）でワーカーがファイルレベル変数へ書き込んでいます。順序がなく結果は非決定的です。",
                "ワーカーではファイルレベル変数を **読む** だけにし、書き込みは `chan`/戻り値を使うか、`--workers 1` で実行します。",
            ),
        },
        "VS0511" => match lang {
            Lang::Vi => (
                "Bytecode chạm hàng rào **fuel an toàn** của VM (100 triệu bước), khác ngân sách ngữ nghĩa `--max-budget` (VS0510).",
                "Kiểm vòng lặp vô hạn/đệ quy sâu; `--unlimited-budget` **không** nâng fuel này; chương trình hợp lệ chạm trần thì báo lỗi.",
            ),
            Lang::En => (
                "Bytecode hit the VM **safety fuel** barrier (100M steps), distinct from the semantic budget `--max-budget` (VS0510).",
                "Check for infinite loops/deep recursion; `--unlimited-budget` does **not** raise this fuel; report a valid program that hits it.",
            ),
            Lang::Zh | Lang::Ko => (
                "Bytecode hit the VM **safety fuel** barrier (100M steps), distinct from the semantic budget `--max-budget` (VS0510).",
                "Check for infinite loops/deep recursion; `--unlimited-budget` does **not** raise this fuel; report a valid program that hits it.",
            ),
            Lang::Ja => (
                "バイトコードが VM の **安全フェイル**（1 億ステップ）に達しました。意味予算 `--max-budget`（VS0510）とは別です。",
                "無限ループや深い再帰を確認します。`--unlimited-budget` はこのフェイルを上げません。正当なプログラムで達する場合は報告してください。",
            ),
        },
        "VS0512" => match lang {
            Lang::Vi => (
                "VM vượt **hạn chót wall-clock** do host đặt (hàng rào an toàn, không phải lỗi logic hay ngân sách).",
                "Tối ưu phần chậm, bỏ chờ vô hạn (`chan.recv`); `--max-budget` không tác động tới hạn này.",
            ),
            Lang::En => (
                "The VM passed a host-set **wall-clock deadline** (safety barrier, not a logic error or a budget).",
                "Optimize the slow part, remove unbounded waits (`chan.recv`); `--max-budget` does not affect this deadline.",
            ),
            Lang::Zh | Lang::Ko => (
                "The VM passed a host-set **wall-clock deadline** (safety barrier, not a logic error or a budget).",
                "Optimize the slow part, remove unbounded waits (`chan.recv`); `--max-budget` does not affect this deadline.",
            ),
            Lang::Ja => (
                "VM がホスト設定の **ウォールクロック期限** を超えました（安全装置であり、論理エラーや予算ではありません）。",
                "遅い部分を最適化し、無制限の待機（`chan.recv`）を避けます。`--max-budget` はこの期限に影響しません。",
            ),
        },
        "VS0606" => match lang {
            Lang::Vi => (
                "Chế độ lệnh gặp `^lệnh` (chương trình ngoài) nhưng tính năng chưa hỗ trợ.",
                "Dùng `cmd(…)` hoặc `std.process` để chạy tiến trình; xem docs chế độ lệnh.",
            ),
            Lang::En => (
                "Command mode met `^cmd` (external program) but the feature is not supported yet.",
                "Use `cmd(…)` or `std.process` to run a process; see the command-mode docs.",
            ),
            Lang::Zh | Lang::Ko => (
                "Command mode met `^cmd` (external program) but the feature is not supported yet.",
                "Use `cmd(…)` or `std.process` to run a process; see the command-mode docs.",
            ),
            Lang::Ja => (
                "コマンドモードで `^コマンド`（外部プログラム）に遭遇しましたが、未対応です。",
                "プロセス実行には `cmd(…)` か `std.process` を使います。コマンドモードの docs を参照。",
            ),
        },
        "VS0703" => match lang {
            Lang::Vi => (
                "Hai `use` trỏ cùng một module (trực tiếp và qua re-export) ⇒ tên trùng/mơ hồ.",
                "Bỏ `use` trùng, chỉ giữ một đường dẫn module; kiểm `pub use` re-export trong module.",
            ),
            Lang::En => (
                "Two `use`s reach the same module (directly and via re-export), so the name is duplicate/ambiguous.",
                "Drop the duplicate `use`, keep one module path; check `pub use` re-exports inside the module.",
            ),
            Lang::Zh | Lang::Ko => (
                "Two `use`s reach the same module (directly and via re-export), so the name is duplicate/ambiguous.",
                "Drop the duplicate `use`, keep one module path; check `pub use` re-exports inside the module.",
            ),
            Lang::Ja => (
                "2 つの `use` が同じモジュールに到達しています（直接と再エクスポート）。名前が重複/曖昧です。",
                "重複する `use` を削除して 1 つの経路にし、モジュール内の `pub use` 再エクスポートを確認します。",
            ),
        },
        "VS0704" => match lang {
            Lang::Vi => (
                "Không phiên bản nào thoả **đồng thời** mọi ràng buộc trong chuỗi phụ thuộc (kèm chuỗi ràng buộc).",
                "Nới ràng buộc (`^1.2` → `>=1.2 <2`), cập nhật gói, hoặc `vis pkg tree` xem chuỗi xung đột.",
            ),
            Lang::En => (
                "No version satisfies **all** constraints in the dependency chain at once (the chain is included).",
                "Relax constraints (`^1.2` → `>=1.2 <2`), update packages, or run `vis pkg tree` to see the conflict chain.",
            ),
            Lang::Zh | Lang::Ko => (
                "No version satisfies **all** constraints in the dependency chain at once (the chain is included).",
                "Relax constraints (`^1.2` → `>=1.2 <2`), update packages, or run `vis pkg tree` to see the conflict chain.",
            ),
            Lang::Ja => (
                "依存チェーン内の **すべて** の制約を同時に満たすバージョンがありません（制約チェーン付き）。",
                "制約を緩め（`^1.2` → `>=1.2 <2`）、パッケージを更新するか、`vis pkg tree` で競合チェーンを確認します。",
            ),
        },
        "VS0705" => match lang {
            // **ST-812**: không chép tay danh sách module (từng lệch 10/27) — trỏ nguồn sự thật.
            Lang::Vi => (
                "`use std`/`use std.<m>` trỏ module `std` không tồn tại (hoặc bị hoãn).",
                "Chọn một module có trong bảng `std.*` (`agent/API-STD.txt` / `vis doc --std`).",
            ),
            Lang::En => (
                "`use std`/`use std.<m>` points to a `std` module that does not exist (or is deferred).",
                "Pick a module listed in `std.*` (`agent/API-STD.txt` / `vis doc --std`).",
            ),
            Lang::Zh | Lang::Ko => (
                "`use std`/`use std.<m>` points to a `std` module that does not exist (or is deferred).",
                "Pick a module listed in `std.*` (`agent/API-STD.txt` / `vis doc --std`).",
            ),
            Lang::Ja => (
                "`use std`/`use std.<m>` が存在しない（または保留中の）`std` モジュールを指しています。",
                "`std.*` の一覧（`agent/API-STD.txt` / `vis doc --std`）から選んでください。",
            ),
        },
        "VS0706" => match lang {
            Lang::Vi => (
                "`use pkg.<tên>` không nạp được gói: chưa cài, sai tên/phiên bản, hoặc lỗi `vis.lock`.",
                "Chạy `vis pkg install`/`vis pkg add …`, kiểm `vis.lock`, rồi chạy lại; lỗi chi tiết in kèm.",
            ),
            Lang::En => (
                "`use pkg.<name>` cannot load the package: not installed, wrong name/version, or a `vis.lock` error.",
                "Run `vis pkg install`/`vis pkg add …`, check `vis.lock`, then retry; the detailed error is printed with it.",
            ),
            Lang::Zh | Lang::Ko => (
                "`use pkg.<name>` cannot load the package: not installed, wrong name/version, or a `vis.lock` error.",
                "Run `vis pkg install`/`vis pkg add …`, check `vis.lock`, then retry; the detailed error is printed with it.",
            ),
            Lang::Ja => (
                "`use pkg.<名前>` がパッケージを読み込めません。未インストール、名前/バージョンの誤り、または `vis.lock` のエラーです。",
                "`vis pkg install`/`vis pkg add …` を実行し、`vis.lock` を確認してから再実行します。詳細エラーも併記されます。",
            ),
        },
        "VS0707" => match lang {
            Lang::Vi => (
                "Băm nội dung gói không khớp `vis.lock`/Checksum DB (sumdb) — gói bị đổi hoặc cache hỏng.",
                "Chạy `vis pkg verify`; cập nhật lock có chủ đích (`vis pkg lock`); xoá cache gói; giữ fail-closed.",
            ),
            Lang::En => (
                "The package content hash does not match `vis.lock`/Checksum DB (sumdb) — the package changed or the cache is corrupt.",
                "Run `vis pkg verify`; update the lock deliberately (`vis pkg lock`); clear the package cache; keep fail-closed.",
            ),
            Lang::Zh | Lang::Ko => (
                "The package content hash does not match `vis.lock`/Checksum DB (sumdb) — the package changed or the cache is corrupt.",
                "Run `vis pkg verify`; update the lock deliberately (`vis pkg lock`); clear the package cache; keep fail-closed.",
            ),
            Lang::Ja => (
                "パッケージ内容のハッシュが `vis.lock`/Checksum DB（sumdb）と一致しません。パッケージ変更かキャッシュ破損です。",
                "`vis pkg verify` を実行し、意図的に lock を更新（`vis pkg lock`）し、キャッシュを消します。fail-closed は維持します。",
            ),
        },
        "VS0708" => match lang {
            Lang::Vi => (
                "Chữ ký số của registry/gói hoặc khoá tin cậy không xác minh được (`[trust] keys`/sumdb).",
                "Kiểm `[trust] keys`/`VIS_SUMDB_URL`, cập nhật registry; xác minh fail-closed nên **không** tắt — báo nhà cung cấp gói.",
            ),
            Lang::En => (
                "The registry/package signature or trusted key could not be verified (`[trust] keys`/sumdb).",
                "Check `[trust] keys`/`VIS_SUMDB_URL`, refresh the registry; verification is fail-closed so **never** disable it — report the package source.",
            ),
            Lang::Zh | Lang::Ko => (
                "The registry/package signature or trusted key could not be verified (`[trust] keys`/sumdb).",
                "Check `[trust] keys`/`VIS_SUMDB_URL`, refresh the registry; verification is fail-closed so **never** disable it — report the package source.",
            ),
            Lang::Ja => (
                "レジストリ/パッケージの署名または信頼キーを検証できません（`[trust] keys`/sumdb）。",
                "`[trust] keys`/`VIS_SUMDB_URL` を確認し、レジストリを更新します。fail-closed のため **無効化せず**、配布元に報告します。",
            ),
        },
        _ => return None,
    };
    Some(LongHelp { cause, fix })
}

/// **ST-316b (`#47`)** — trợ giúp `vis explain` theo ngôn ngữ: **một nguồn** trong `vis-diag`
/// (`vis-cli` chỉ in ra, không giữ bản sao chuỗi). Số khối/mã **đếm động**, không viết cứng.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExplainHelp {
    /// Dòng cú pháp (`dùng:`/`usage:`/`使い方:`).
    pub usage: String,
    /// Dòng số khối/mã + gợi ý `--list`/`--json`.
    pub book: String,
}

/// Trợ giúp `vis explain` cho `lang` (vi/en/ja) — nguồn duy nhất của 3 ngôn ngữ.
pub fn explain_help(lang: Lang) -> ExplainHelp {
    let khoi = BLOCKS_RESERVED.len();
    let ma = all_codes().count();
    let (usage, book) = match lang {
        Lang::Vi => (
            "dùng: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|all] | vis explain --list [--json] [--lang vi|en|ja|all] | vis explain --search <từ khoá>".to_string(),
            format!(
                "sổ mã: {khoi} khối, {ma} mã — `vis explain --list` in toàn bộ (mã + câu ngắn); `--json` in một dòng máy đọc; `--lang all` in cùng lúc vi/en/ja"
            ),
        ),
        Lang::En => (
            "usage: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|all] | vis explain --list [--json] [--lang vi|en|ja|all] | vis explain --search <keyword>".to_string(),
            format!(
                "code book: {khoi} blocks, {ma} codes — `vis explain --list` prints all (code + short text); `--json` prints one machine-readable line; `--lang all` prints vi/en/ja together"
            ),
        ),
        Lang::Zh => (
            "用法: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <关键词>".to_string(),
            format!("代码簿: {khoi} 个区段, {ma} 个代码 — `vis explain --list` 打印全部（代码 + 短文本）; `--json` 输出机器可读的一行; `--lang all` 同时打印 vi/en/ja/zh/ko")
        ),
        Lang::Ko => (
            "사용법: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|zh|ko|all] | vis explain --list [--json] [--lang vi|en|ja|zh|ko|all] | vis explain --search <키워드>".to_string(),
            format!("코드북: {khoi}개 블록, {ma}개 코드 — `vis explain --list`는 전체를 출력합니다 (코드 + 짧은 설명); `--json`은 기계가 읽을 수 있는 한 줄을 출력합니다; `--lang all`은 vi/en/ja/zh/ko를 함께 출력합니다")
        ),
        Lang::Ja => (
            "使い方: vis explain [--json] [--long] <VSxxxx> [--lang vi|en|ja|all] | vis explain --list [--json] [--lang vi|en|ja|all] | vis explain --search <キーワード>".to_string(),
            format!(
                "コード帳: {khoi} ブロック、{ma} コード — `vis explain --list` で全件表示（コード + 短い説明）、`--json` は機械可読な1行、`--lang all` は vi/en/ja を同時に表示"
            ),
        ),
    };
    ExplainHelp { usage, book }
}

/// Nhãn mức theo ngôn ngữ.
pub fn severity_label(sev: Severity, lang: Lang) -> &'static str {
    match (sev, lang) {
        (Severity::Error, Lang::Vi) => "lỗi",
        (Severity::Warning, Lang::Vi) => "cảnh báo",
        (Severity::Error, Lang::En) => "error",
        (Severity::Warning, Lang::En) => "warning",
        (Severity::Error, Lang::Ja) => "エラー",
        (Severity::Warning, Lang::Ja) => "警告",
        (Severity::Error, Lang::Zh) => "错误",
        (Severity::Warning, Lang::Zh) => "警告",
        (Severity::Error, Lang::Ko) => "오류",
        (Severity::Warning, Lang::Ko) => "경고",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::books::all_codes;

    /// **ST-787** — mọi mã trong sổ có **đủ** `cause`/`fix` ở cả ba ngôn ngữ; thêm mã mới mà
    /// quên mô tả dài sẽ đỏ ở đây (đếm động theo `all_codes`, không viết cứng số).
    #[test]
    fn long_help_phu_du_moi_ma_ba_ngon_ngu() {
        let ma: Vec<_> = all_codes().collect();
        assert!(!ma.is_empty());
        for c in ma {
            for lang in [Lang::Vi, Lang::En, Lang::Ja] {
                let h = long_help(c.short, lang)
                    .unwrap_or_else(|| panic!("{} thiếu long_help {lang:?}", c.short));
                assert!(!h.cause.is_empty(), "{} {lang:?}", c.short);
                assert!(!h.fix.is_empty(), "{} {lang:?}", c.short);
            }
        }
    }
}
