// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS07xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
        "VS0701" => match lang {
            Lang::Vi => (
                "`use ./x` trỏ tệp không tồn tại hoặc sai đường dẫn tương đối.",
                "Kiểm đường dẫn so với tệp hiện tại; tạo module; `use` không cần đuôi `.vis`.",
            ),
            Lang::En => (
                "`use ./x` points to a missing file or a wrong relative path.",
                "Check the path relative to the current file; create the module; omit `.vis` in `use`.",
            ),
            Lang::Ja => (
                "`use ./x` のパス先にファイルがありません（相対パスの誤り）。",
                "現在のファイルからの相対パスを確認し、モジュールを作成します。`use` では `.vis` を付けません。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "モジュールファイルが循環して `use` しています（A→B→A）。",
                "循環を断ちます。共通部分を第三のモジュールに分けるか、依存の向きを変えます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "2 つの `use` が同じモジュールに到達しています（直接と再エクスポート）。名前が重複/曖昧です。",
                "重複する `use` を削除して 1 つの経路にし、モジュール内の `pub use` 再エクスポートを確認します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "依存チェーン内の **すべて** の制約を同時に満たすバージョンがありません（制約チェーン付き）。",
                "制約を緩め（`^1.2` → `>=1.2 <2`）、パッケージを更新するか、`vis pkg tree` で競合チェーンを確認します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0705" => match lang {
            // **ST-812**: không chép tay danh sách module (từng lệch 10/27) — trỏ nguồn sự thật.
            Lang::Vi => (
                "`use std`/`use std/<m>` trỏ module `std` không tồn tại (hoặc bị hoãn).",
                "Chọn một module `std/<module>` có trong `agent/API-STD.txt` / `vis doc --std` (vd `use std/fs`).",
            ),
            Lang::En => (
                "`use std`/`use std/<m>` points to a `std` module that does not exist (or is deferred).",
                "Pick a `std/<module>` listed in `agent/API-STD.txt` / `vis doc --std` (e.g. `use std/fs`).",
            ),
            Lang::Ja => (
                "`use std`/`use std/<m>` が存在しない（または保留中の）`std` モジュールを指しています。",
                "`agent/API-STD.txt` / `vis doc --std` にある `std/<module>`（例: `use std/fs`）から選んでください。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        "VS0706" => match lang {
            Lang::Vi => (
                "`use pkg/<tên>` không nạp được gói: chưa cài, sai tên/phiên bản, hoặc lỗi `vis.lock`.",
                "Chạy `vis sync`/`vis add …`, kiểm `vis.lock`, rồi chạy lại; lỗi chi tiết in kèm.",
            ),
            Lang::En => (
                "`use pkg/<name>` cannot load the package: not installed, wrong name/version, or a `vis.lock` error.",
                "Run `vis sync`/`vis add …`, check `vis.lock`, then retry; the detailed error is printed with it.",
            ),
            Lang::Ja => (
                "`use pkg/<名前>` がパッケージを読み込めません。未インストール、名前/バージョンの誤り、または `vis.lock` のエラーです。",
                "`vis sync`/`vis add …` を実行し、`vis.lock` を確認してから再実行します。詳細エラーも併記されます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "パッケージ内容のハッシュが `vis.lock`/Checksum DB（sumdb）と一致しません。パッケージ変更かキャッシュ破損です。",
                "`vis pkg verify` を実行し、意図的に lock を更新（`vis pkg lock`）し、キャッシュを消します。fail-closed は維持します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "レジストリ/パッケージの署名または信頼キーを検証できません（`[trust] keys`/sumdb）。",
                "`[trust] keys`/`VIS_SUMDB_URL` を確認し、レジストリを更新します。fail-closed のため **無効化せず**、配布元に報告します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
