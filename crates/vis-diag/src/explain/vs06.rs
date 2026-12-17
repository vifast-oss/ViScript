// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS06xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "コマンド名がシグネチャ表（`cmd`/`builtin`/`extern`）にありません。",
                "コマンドを宣言するか、提供するモジュールを `use` するか、綴りを直します。シグネチャは `vis doc` で確認できます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "コマンド/`cmd` の引数の数または型が違います（通常の関数は `VS0401`）。",
                "コマンドのシグネチャを確認し、正しい数と型で渡します。`vis doc` か `cmd` 宣言を見ます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "パイプ `|` で前段の出力型と次段の入力型が一致しません。",
                "変換（`str(x)`/parse）を挟むか、シグネチャを直します。`vis check` が該当段を示します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "コマンドモードのバックグラウンド `&` は未対応です。",
                "順次実行するか、`async fn`/`spawn` を使います。コマンドモードの docs を参照してください。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        // **ST-787**: phủ nốt 17 mã còn thiếu ⇒ `--long` có mặt cho **cả 59** mã
        // (`vis explain --list` là nguồn đếm; test `long_help_phu_du_moi_ma_nam_ngon_ngu`).
        "VS0606" => match lang {
            Lang::Vi => (
                "Chế độ lệnh gặp `^lệnh` (chương trình ngoài) nhưng tính năng chưa hỗ trợ.",
                "Dùng `cmd(…)` hoặc `std/process` để chạy tiến trình; xem docs chế độ lệnh.",
            ),
            Lang::En => (
                "Command mode met `^cmd` (external program) but the feature is not supported yet.",
                "Use `cmd(…)` or `std/process` to run a process; see the command-mode docs.",
            ),
            Lang::Ja => (
                "コマンドモードで `^コマンド`（外部プログラム）に遭遇しましたが、未対応です。",
                "プロセス実行には `cmd(…)` か `std/process` を使います。コマンドモードの docs を参照。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
