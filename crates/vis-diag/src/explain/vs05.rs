// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1238** — mô tả dài `VS05xx` tách cơ cấu từ `explain.rs` (giữ nguyên văn).

use crate::codes::Lang;

pub(super) fn tra(short: &str, lang: Lang) -> Option<(&'static str, &'static str)> {
    Some(match short {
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
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "実行時に未対応の演算・機能か、`vis check` を通過した型エラーです。",
                "メッセージを読み、同等の書き方に変え、`vis check` を実行します。std は正しいメソッド/引数を使います。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "list/str/bytes のインデックスが範囲外です（負数または `len` 以上）。",
                "先に `len` を確認し、`xs.get(i)`（`Option`）や `str.slice` を使います。末尾の添字を仮定しないでください。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "加算・乗算・parse が `i64` を超えました。ViScript はラップしません。",
                "精度損失を許容できるなら `float` を使い、加算前に確認します。`list.sum` はラップせずオーバーフローを報告します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`close` 済みのチャネルへ送信しています（受信側が閉じた場合も）。",
                "`close` の前に送信し、所有権/状態を確認します。複数 producer は `select` か停止フラグを使います。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "全タスクがチャネルでブロックされ、実行可能なタスクがありません（デッドロック）。",
                "producer/consumer を確保し、`recv_timeout`/`send_timeout` を使い、`close` と await の順序を確認します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`async fn` の本体でエラーが発生しました。元のエラーが含まれます。",
                "元のコードを確認し、タスク内で `match`/`Result` により処理します。呼び出し側で扱う場合は trap を避けます。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "`Sendable` でない値（共有できないハンドル/リソース）を別タスクへ送っています。",
                "ハンドルではなく純粋なデータ（str/int/list/map/record）を送り、受信側タスクでハンドルを作ります。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "プログラムが意味実行の予算（既定または `--max-budget`）を超えました。",
                "ループ/再帰を最適化し、意図的に `--max-budget` を上げ、無限ループを確認します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "並列モード（`--workers`/`VIS_WORKERS` > 1）でワーカーがファイルレベル変数へ書き込んでいます。順序がなく結果は非決定的です。",
                "ワーカーではファイルレベル変数を **読む** だけにし、書き込みは `chan`/戻り値を使うか、`--workers 1` で実行します。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "バイトコードが VM の **安全フェイル**（1 億ステップ）に達しました。意味予算 `--max-budget`（VS0510）とは別です。",
                "無限ループや深い再帰を確認します。`--unlimited-budget` はこのフェイルを上げません。正当なプログラムで達する場合は報告してください。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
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
            Lang::Ja => (
                "VM がホスト設定の **ウォールクロック期限** を超えました（安全装置であり、論理エラーや予算ではありません）。",
                "遅い部分を最適化し、無制限の待機（`chan.recv`）を避けます。`--max-budget` はこの期限に影響しません。",
            ),
            _ => unreachable!("zh/ko đã xử lý ở đầu hàm"),
        },
        _ => return None,
    })
}
