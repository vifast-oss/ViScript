// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS04xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0401" => match lang {
            Lang::Vi => (
                "Gọi hàm (kể cả hàm `std/<module>`, vd `fs.read`) sai số lượng hoặc thứ tự đối số.",
                "So chữ ký trong `vis doc --std --module <module>` (hoặc API-STD); kiểm đối số có tên/thứ tự.",
            ),
            Lang::En => (
                "A function call (including `std/<module>` functions such as `fs.read`) has the wrong number or order of arguments.",
                "Compare the signature in `vis doc --std --module <module>` (or API-STD); check named/positional order.",
            ),
            Lang::Ja => (
                "関数呼び出し（`std/<module>` の関数、例: `fs.read`）の引数の数または順序が違います。",
                "`vis doc --std --module <module>`（または API-STD）でシグネチャを確認し、引数の順序を見直します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "値に存在しないフィールド・メソッド・型を参照しています。",
                "名前を確認します。map は `m[\"k\"]`、record は `r.k` を使い分け、メソッドは `vis doc --std` で調べます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`let` で宣言した不変束縛への代入です。",
                "再代入が必要なら `var x = …` で宣言します。`let` は一度だけ束縛します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "record に宣言されていないフィールドを読んでいます（map は `m[\"k\"]`）。",
                "`type` にフィールドを宣言して名前を直します。動的データは map/`json.get_path_*` を使います。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`async` の位置が不正です。トップレベルの `async fn` のみです（クロージャ/変数不可）。",
                "ファイル直下に `async fn 名前():` を宣言し、`名前().await` で呼びます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "range が `float`/`size` などです。`for` は `int` の range のみです。",
                "`int` の範囲（`1..3`）を使います。`1mb..2mb` は `for` に使えません。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0417" => match lang {
            Lang::Vi => (
                "Giá trị trả về của lời gọi/phương thức thuần hoặc `Result`/`Option` bị đánh rơi ở câu lệnh độc lập.",
                "Nếu cố ý bỏ, viết `let _ = biểu_thức`; nếu không, gán/dùng kết quả. Hàm IO/print không bị cảnh báo.",
            ),
            Lang::En => (
                "The return value of a pure call/method or `Result`/`Option` is dropped as a standalone statement.",
                "If intentional, write `let _ = expr`; otherwise assign/use the result. IO/print calls are not warned.",
            ),
            Lang::Ja => (
                "純粋な呼び出し/メソッドまたは `Result`/`Option` の戻り値が文として破棄されています。",
                "意図的なら `let _ = 式` と書きます。そうでなければ結果を代入/使用します（IO/print は対象外）。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0418" => match lang {
            Lang::Vi => (
                "Pattern của `if let`/`while let` luôn khớp mọi giá trị của kiểu biểu thức (irrefutable).",
                "Dùng `let pattern = biểu_thức` (hoặc điều kiện `while`); pattern kiểu `Some(v)`/`Ok(v)` không bị cảnh báo.",
            ),
            Lang::En => (
                "The pattern of `if let`/`while let` always matches every value of the expression type (irrefutable).",
                "Use `let pattern = expr` (or a `while` condition); refutable patterns such as `Some(v)`/`Ok(v)` are unaffected.",
            ),
            Lang::Ja => (
                "`if let`/`while let` のパターンが式の型のすべての値に一致します (irrefutable)。",
                "`let パターン = 式`（または `while` の条件）を使ってください。`Some(v)`/`Ok(v)` などは対象外です。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
