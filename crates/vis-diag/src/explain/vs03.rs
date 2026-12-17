// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS03xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
        "VS0301" => match lang {
            Lang::Vi => (
                "Tên không có trong scope: sai chính tả, thiếu `use std/<module>`, hoặc mục không `pub`.",
                "Kiểm chính tả; thêm `use std/<module>` (hoặc `vis check --fix`); đánh dấu `pub` cho mục dùng từ module khác.",
            ),
            Lang::En => (
                "The name is not in scope: typo, missing `use std/<module>`, or the item is not `pub`.",
                "Check spelling; add `use std/<module>` (or run `vis check --fix`); mark the item `pub` when used across modules.",
            ),
            Lang::Ja => (
                "名前がスコープにありません。綴り間違い、`use std/<module>` の不足、または `pub` でない項目です。",
                "綴りを確認し、`use std/<module>` を追加します（`vis check --fix` でも可）。別モジュールから使う項目は `pub` にします。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "同じスコープで同名の宣言が重複しています（関数・変数・レコード・モジュールなど）。",
                "名前を変えるか統合します。`main` のあるファイルに `test fn` は置けません（同じスコープ）。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "型名がスコープにありません。綴り間違い、`use` の不足、または `type` 宣言なしです。",
                "`type 名前 …` を宣言するか正しい `use` を追加します。組込み型は `int`/`float`/`str`/`bool`/`bytes`/`list`/`map`/`set`/`Option`/`Result`/`Json` です。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "2 つの `const` が相互参照しています（A が B、B が A を使用）。",
                "循環を断ちます。片方を関数/変数にするか、依存順に並べます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
