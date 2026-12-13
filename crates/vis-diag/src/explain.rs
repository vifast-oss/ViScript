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
            Lang::Ja => (
                "整数の除算または剰余で 0 を使っています。浮動小数点の 0 除算は `inf`/`NaN` になり、trap しません。",
                "除数を先に確認し、trap ではなく `Err`/`None` を返します。意図的に inf/NaN が必要なら浮動小数点を使います。",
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
    }
}
