// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS01xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "数値リテラルの書式（`_`、`0x`/`0b`）が不正、または `i64` の範囲外です。",
                "桁を確認します。`i64` を超える場合は `float` か文字列にして明示的に parse します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "インデント（タブ/空白）が不統一、または DEDENT が外側のブロック階層と一致しません。",
                "4 つの空白で統一し、`vis fmt --write` を実行してから入れ子ブロックを確認します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "トークン表にない文字です（装飾 Unicode、誤ったエスケープ、引用符の不一致）。",
                "不要な文字を削除/置換し、引用符/バッククォートの対応と正しいエスケープを確認します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "文字列内で補間 `{` が開いたまま閉じられていません。",
                "閉じる `}` を追加します。リテラルの波括弧は `{{`/`}}` と書きます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0102" => match lang {
            Lang::Vi => (
                "Chuỗi/ký tự dùng `\\` với ký tự không có trong bảng escape (`\\n`, `\\t`, `\\\\`, `\\\"`, `\\0`; `\\xNN` chỉ trong `b\"…\"`).",
                "Dùng escape hợp lệ hoặc viết `\\\\` cho dấu gạch chéo; bảng escape ở SPEC §3.2.",
            ),
            Lang::En => (
                "A string/char uses `\\` with a character not in the escape table (`\\n`, `\\t`, `\\\\`, `\\\"`, `\\0`; `\\xNN` only inside `b\"…\"`).",
                "Use a valid escape, or write `\\\\` for a literal backslash; the table is in SPEC §3.2.",
            ),
            Lang::Ja => (
                "文字列/文字で `\\` の後にエスケープ表にない文字が続いています（`\\n`、`\\t`、`\\\\`、`\\\"`、`\\0`、`\\xNN` は `b\"…\"` のみ）。",
                "有効なエスケープを使うか、リテラルのバックスラッシュは `\\\\` と書きます。表は SPEC §3.2 を参照。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`'…'` は Unicode スカラーをちょうど 1 つ取ります。空・複数文字・複数スカラーになるエスケープは不正です。",
                "`'a'` や `'🦀'` と書きます。制御文字はエスケープ（`'\\n'`）、複数文字は `\"…\"` を使います。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`b\"…\"` は ASCII バイト 0x00–0x7F のみです。Unicode 文字や 0x7F 超のバイトは直接書けません。",
                "0x80 以上のバイトは `\\xNN`、Unicode テキストは通常の `str`（`\"…\"`）を使います。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "ファイルがインデントにタブを使っています。字句解析器はタブを 4 カラムとして扱い、警告エラーを出しつつ **解析を続けます**。",
                "`vis fmt` でタブをスペースに置き換えます。整形後の出力は常に 4 スペースです。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0110" => match lang {
            Lang::Vi => (
                "`^` (chương trình ngoài) chỉ hợp lệ ở **đầu stage** của chế độ lệnh; lexer thường không nhận.",
                "Đặt `^lệnh` ngay sau `|`/đầu dòng lệnh; trong mã dùng `cmd(…)`/`std/process` (hiện `^…` còn VS0606).",
            ),
            Lang::En => (
                "`^` (external program) is only valid at a **stage start** in command mode; the normal lexer rejects it.",
                "Put `^cmd` right after `|` or at the start of a command line; in scripts use `cmd(…)`/`std/process` (see VS0606).",
            ),
            Lang::Ja => (
                "`^`（外部プログラム）はコマンドモードの **stage 先頭** でのみ有効で、通常の字句解析器は受け付けません。",
                "`|` の直後かコマンド行の先頭に `^コマンド` を置きます。スクリプトでは `cmd(…)`/`std/process` を使います（VS0606 参照）。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
