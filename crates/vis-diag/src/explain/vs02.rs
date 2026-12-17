// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS02xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "パーセントに `%` を使っています。ViScript は `pct` 接尾辞です。",
                "`50pct`（または `0.5`）と書きます。`%` は整数の剰余だけです。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "廃止されたキーワードです（新しい版で構文が変わりました）。",
                "診断のヒントに従い、新しい構文に直します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`let … else` の `else` ブロックが脱出していません（return/break/continue/panic）。",
                "else の最後に `return`/`break`/`continue`/`panic` を置くか、`match`/`if` を使います。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "同じ `{…}` でレコードキー（`k: v`）とマップキー（`\"k\": v`/`[k]: v`）が混在しています。",
                "レコードリテラル（`k: v`）かマップリテラル（`\"k\": v`）の一方に統一します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "マップリテラルで `{[k]: v}` と書くと、`[k]` はタプルではなく **リスト** キーとして解釈されます。",
                "タプルキーは `{(k): v}` と書き、リストキーを保つには `{([k]): v}` と包みます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "変数/引数名が import 済みの std モジュール名と重複しています。`X.xxx(…)` はモジュールではなく **値** のメンバーとして解釈されます。",
                "変数/引数名を std モジュール名以外に変更し、モジュールは正しい名前（`str.…`、`list.…` など）で呼び出します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
