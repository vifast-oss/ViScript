// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-825** — `MsgId` + mẫu câu chẩn đoán đa ngữ (`vi`/`en`/`ja`).
//!
//! Bất biến: `Diagnostic.message` **luôn** là câu tiếng Việt (fallback byte-identical);
//! renderer chỉ dịch khi `lang != Vi` **và** có mẫu. Thiếu mẫu/args ⇒ trả fallback nguyên văn.
//! `args` là `Vec<String>` theo **đúng thứ tự** của từng `MsgId` (hợp đồng tay, ghi ở đây).

use crate::codes::{Code, Lang};

/// Khoá mẫu câu — **không** phải mã chẩn đoán (sổ mã giữ nguyên, R10 không đụng).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MsgId {
    /// `[ctx_en, want, got]` — `ctx_en` rỗng hoặc cụm tiếng Anh (`let declaration`, `argument`, …).
    TypeMismatch,
    /// `[name, want, got]` — chữ ký hàm.
    Arity,
    /// `[missing_csv]` — danh sách nhánh thiếu, cách nhau `, `.
    MatchMissing,
    /// `[ty, name]` — kiểu không có phương thức.
    NoMethod,
    /// `[name]` hoặc `[name, ty]` — bản ghi/kiểu không có trường.
    NoField,
    /// `[name]`.
    NameNotExist,
    /// `[name]`.
    TypeNotExist,
    /// `[a, b]` — hai nhánh `if`/`match` khác kiểu (đối xứng, không want/got).
    BranchMismatch,
    /// `[a, b]` — so sánh `==`/`<` giữa hai kiểu khác nhau (đối xứng).
    CompareMismatch,
    /// `[ty, param, trait]` — kiểu không cài đặt trait bound (`ten` hàm không có trong args).
    TraitBoundMissing,
    /// `[]` — `match` trên kiểu chưa xác định, bắt buộc có nhánh `_`/tên trần.
    MatchUndetermined,
    /// `[name]` — `match` trên tham số kiểu generic chưa xác định.
    MatchGenericUndetermined,
    /// `[index, length]` — chỉ số danh sách/byte ngoài phạm vi lúc chạy.
    IndexOutOfRange,
    /// `[key]` — khoá không có trong `map` lúc chạy.
    KeyNotInMap,
    /// `[]` — `VS0417`: bỏ qua giá trị trả về của lời gọi/phương thức thuần (must_use).
    MustUse,
    /// `[]` — `VS0418`: mẫu `if let`/`while let` luôn khớp (irrefutable).
    IfLetIrrefutable,
    /// `[detail]` — `VS0201`: không đọc được tệp (lỗi I/O hệ thống).
    IoReadError,
    /// `[i]` — enum bộ số không có đối số thứ i lúc chạy (value_ops).
    EnumArgMissing,
    /// `[name]` — tên không phải trường của enum/atom lúc chạy.
    NotAField,
    /// `[i]` — chỉ số âm trên list lúc chạy; gợi ý `.last()`/`xs[i]?`.
    IndexNegative,
    /// `[base, idx]` — không chỉ số được base bằng idx lúc chạy.
    NotIndexable,
    /// `[]` — gán chỉ số không hợp lệ lúc chạy.
    InvalidIndexAssign,
    /// `[got]` — `with` dùng trên giá trị không phải bản ghi.
    WithOnNonRecord,
    /// `[]` — tràn `i64` lúc chạy (VS0507; câu bản địa = sổ mã VS0507, `books.rs`).
    OverflowI64,
    /// `[name, pos, want, got]` — đối số thứ pos của hàm `std.*` sai kiểu lúc chạy.
    ArgTypeMismatch,
    /// `[kind, sym]` — chia/lấy dư cho 0 lúc chạy (VS0502); `kind ∈ {"div","rem"}`,
    /// `sym ∈ {"/","//","%",""}` (rỗng = điểm phát không nêu dấu toán tử).
    DivByZero,
    /// `[name, orig_code, detail?]` — VS0506: thân tác vụ `name` lỗi, mã gốc `orig_code`
    /// (vd `VS0502`), kèm chi tiết gốc nếu có (ST-1215: không mất message khi dịch).
    TaskFailed,
    /// `[]` — VS0504: gửi vào kênh đã đóng.
    SendClosed,
    /// `[kind]` — VS0505 deadlock; `kind ∈ {send_full, recv_empty, rendezvous, stuck, await_self, chan0}`.
    DeadlockKind,
    /// `[kind, want, remaining]` — VS0510 vượt ngân sách ngữ nghĩa (`kind="worker"` cho worker).
    BudgetExceeded,
    /// `[cap]` — VS0511: VM safety fuel cạn (hàng rào bytecode, không phải ngân sách ngữ nghĩa).
    SafetyFuel,
    /// `[]` — VS0512: VM hết thời gian chạy tối đa (deadline wall-clock).
    DeadlineExceeded,
    /// `[vars, task]` — VS0509 ghi chéo worker W>1; `task` là chuỗi hiển thị như câu Vi gốc
    /// (tên hàm ở đường flush, `Debug` của `Vec<TaskId>` ở đường pool-join).
    CrossWorkerWrite,
    /// `[kind, ctx, detail]` — VS0508 giá trị không Sendable; `kind ∈ {range,stream,closure}`,
    /// `ctx ∈ {arg,snapshot_sym,snapshot_global,send,send_timeout,spawnfn,result}`,
    /// `detail` = tên biến (snapshot_sym) / chỉ số toàn cục (snapshot_global) / tên tác vụ
    /// (result) / `""` (các ctx còn lại).
    NotSendable,
    /// `[kind, detail, shown]` — `VS0501` assert đơn giản (`kind ∈ {assert, assert_err}`):
    /// `detail` = thông điệp người dùng (rỗng nếu không có), `shown` = giá trị `Ok(...)`
    /// (chỉ `assert_err`).
    AssertFailed,
    /// `[kind, detail, shown, truncated, count, (token,path,left,right,extra)×count]` —
    /// `VS0501` `assert_eq`/`assert_ne` kèm diff cấu trúc (tối đa 8 mục, stride 5).
    /// `token ∈ {len,only_left,only_right,missing_right,missing_left,bytes,value}`;
    /// `assert_ne` có `count=0` và `shown`=vế trái. Args hỏng ⇒ fallback, không panic.
    AssertDiff,
    /// `[name]` — `VS0604` hàm `std/<name>` không có host trong môi trường này.
    NoHost,
    /// `[name, ms]` — `ms` timeout âm ở chan/select (`VS0501`).
    NegativeMs,
    /// `[name]` — thao tác cần đường frame test/async, runtime đồng bộ chưa hỗ trợ.
    FrameRequired,
    /// `[name]` — danh sách kênh của `select_*` rỗng.
    EmptyChanList,
    /// `[name]` — tên builtin/hàm chưa hỗ trợ ở đường gọi này (`VS0501`).
    UnsupportedBuiltin,
    /// `[]` — stream đang được tiêu thụ lồng nhau (re-entrant pull).
    StreamReentry,
    /// `[kind, shown]` — callback trả sai kiểu; `kind ∈ {flat_map,filter_map,and_then_option,and_then_result,where_bool}`.
    CallbackReturn,
    /// `[kind, limit]` — kết quả stream vượt trần số phần tử (`kind ∈ {collect,count}`).
    TooManyElements,
    /// `[kind]` — tràn miền biểu diễn percent (`kind ∈ {mul,create}`); mã vẫn `VS0507`.
    PercentOverflow,
}

/// **ST-1215** — sổ đầy đủ mọi biến thể `MsgId` (nguồn duy nhất cho test phủ emitter/language).
/// Thêm biến thể mới ⇒ cập nhật `ALL_MSG_IDS` VÀ `vi_tri` trong test (compile/test khoá cứng).
pub const ALL_MSG_IDS: &[MsgId] = &[
    MsgId::TypeMismatch,
    MsgId::Arity,
    MsgId::MatchMissing,
    MsgId::NoMethod,
    MsgId::NoField,
    MsgId::NameNotExist,
    MsgId::TypeNotExist,
    MsgId::BranchMismatch,
    MsgId::CompareMismatch,
    MsgId::TraitBoundMissing,
    MsgId::MatchUndetermined,
    MsgId::MatchGenericUndetermined,
    MsgId::IndexOutOfRange,
    MsgId::KeyNotInMap,
    MsgId::MustUse,
    MsgId::IfLetIrrefutable,
    MsgId::IoReadError,
    MsgId::EnumArgMissing,
    MsgId::NotAField,
    MsgId::IndexNegative,
    MsgId::NotIndexable,
    MsgId::InvalidIndexAssign,
    MsgId::WithOnNonRecord,
    MsgId::OverflowI64,
    MsgId::ArgTypeMismatch,
    MsgId::DivByZero,
    MsgId::TaskFailed,
    MsgId::SendClosed,
    MsgId::DeadlockKind,
    MsgId::BudgetExceeded,
    MsgId::SafetyFuel,
    MsgId::DeadlineExceeded,
    MsgId::CrossWorkerWrite,
    MsgId::NotSendable,
    MsgId::AssertFailed,
    MsgId::AssertDiff,
    MsgId::NoHost,
    MsgId::NegativeMs,
    MsgId::FrameRequired,
    MsgId::EmptyChanList,
    MsgId::UnsupportedBuiltin,
    MsgId::StreamReentry,
    MsgId::CallbackReturn,
    MsgId::TooManyElements,
    MsgId::PercentOverflow,
];

/// Dịch một câu theo mẫu; trả `fallback` khi `Vi`, thiếu mẫu hoặc thiếu args.
pub fn render(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    if lang == Lang::Vi {
        return fallback.to_string();
    }
    let en = lang == Lang::En;
    let a = |i: usize| args.get(i).map(String::as_str);
    let s = match id {
        MsgId::TypeMismatch => {
            let (ctx, want, got) = match (a(0), a(1), a(2)) {
                (Some(c), Some(w), Some(g)) => (c, w, g),
                _ => return fallback.to_string(),
            };
            // **ST-825**: `ctx_en` là cụm **tiếng Anh**; ja không chèn để tránh trộn ngôn ngữ.
            let ctx = if ctx.is_empty() || !en {
                String::new()
            } else {
                format!(" in {ctx}")
            };
            if en {
                format!("type mismatch{ctx}: expected `{want}`, got `{got}`")
            } else if lang == Lang::Zh {
                format!("类型不匹配：期望 `{want}`，得到 `{got}`")
            } else if lang == Lang::Ko {
                format!("타입 불일치: `{want}`을(를) 기대했지만 `{got}`을(를) 받았습니다")
            } else {
                format!("型の不一致{ctx}: `{want}` が必要、`{got}` が渡された")
            }
        }
        MsgId::Arity => {
            let (name, want, got) = match (a(0), a(1), a(2)) {
                (Some(n), Some(w), Some(g)) => (n, w, g),
                _ => return fallback.to_string(),
            };
            if en {
                format!("`{name}` expects {want} argument(s), got {got}")
            } else if lang == Lang::Zh {
                format!("`{name}` 需要 {want} 个参数，得到 {got} 个")
            } else if lang == Lang::Ko {
                format!("`{name}`은(는) 인수 {want}개가 필요하지만 {got}개를 받았습니다")
            } else {
                format!("`{name}` は引数 {want} 個が必要、{got} 個が渡された")
            }
        }
        MsgId::MatchMissing => {
            let Some(ds) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`match` is missing arm(s): {ds} — add them or a wildcard `_`")
            } else if lang == Lang::Zh {
                format!("`match` 缺少分支：{ds} — 请添加这些分支或通配符 `_`")
            } else if lang == Lang::Ko {
                format!("`match`에 누락된 분기가 있습니다: {ds} — 해당 분기나 와일드카드 `_`를 추가하세요")
            } else {
                format!("`match` に足りない分岐: {ds} — 各分岐かワイルドカード `_` を追加")
            }
        }
        MsgId::NoMethod => {
            let (ty, name) = match (a(0), a(1)) {
                (Some(t), Some(n)) => (t, n),
                _ => return fallback.to_string(),
            };
            if en {
                format!("`{ty}` has no method `{name}`")
            } else if lang == Lang::Zh {
                format!("`{ty}` 没有方法 `{name}`")
            } else if lang == Lang::Ko {
                format!("`{ty}`에 메서드 `{name}`이(가) 없습니다")
            } else {
                format!("`{ty}` にメソッド `{name}` はない")
            }
        }
        MsgId::NoField => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match (lang, a(1)) {
                (Lang::En, Some(ty)) => format!("`{ty}` has no field `{name}`"),
                (Lang::Zh, Some(ty)) => format!("`{ty}` 没有字段 `{name}`"),
                (Lang::Ko, Some(ty)) => format!("`{ty}`에 필드 `{name}`이(가) 없습니다"),
                (Lang::Ja, Some(ty)) => format!("`{ty}` にフィールド `{name}` はない"),
                (Lang::En, None) => format!("record has no field `{name}`"),
                (Lang::Zh, None) => format!("record 没有字段 `{name}`"),
                (Lang::Ko, None) => format!("레코드에 필드 `{name}`이(가) 없습니다"),
                (Lang::Ja, None) => format!("レコードにフィールド `{name}` はない"),
                (Lang::Vi, _) => return fallback.to_string(),
            }
        }
        MsgId::NameNotExist => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("name not found: `{name}`")
            } else if lang == Lang::Zh {
                format!("找不到名称：`{name}`")
            } else if lang == Lang::Ko {
                format!("이름을 찾을 수 없습니다: `{name}`")
            } else {
                format!("名前が見つからない: `{name}`")
            }
        }
        MsgId::TypeNotExist => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("type not found: `{name}`")
            } else if lang == Lang::Zh {
                format!("找不到类型：`{name}`")
            } else if lang == Lang::Ko {
                format!("타입을 찾을 수 없습니다: `{name}`")
            } else {
                format!("型が見つからない: `{name}`")
            }
        }
        MsgId::BranchMismatch => {
            let (x, y) = match (a(0), a(1)) {
                (Some(x), Some(y)) => (x, y),
                _ => return fallback.to_string(),
            };
            if en {
                format!("branches have different types: `{x}` and `{y}`")
            } else if lang == Lang::Zh {
                format!("分支类型不同：`{x}` 和 `{y}`")
            } else if lang == Lang::Ko {
                format!("분기들의 타입이 다릅니다: `{x}`과(와) `{y}`")
            } else {
                format!("分岐の型が異なる: `{x}` と `{y}`")
            }
        }
        MsgId::CompareMismatch => {
            let (x, y) = match (a(0), a(1)) {
                (Some(x), Some(y)) => (x, y),
                _ => return fallback.to_string(),
            };
            if en {
                format!("cannot compare types: `{x}` and `{y}`")
            } else if lang == Lang::Zh {
                format!("无法比较类型：`{x}` 和 `{y}`")
            } else if lang == Lang::Ko {
                format!("타입을 비교할 수 없습니다: `{x}`과(와) `{y}`")
            } else {
                format!("比較できない型: `{x}` と `{y}`")
            }
        }
        MsgId::TraitBoundMissing => {
            let (ty, param, tr) = match (a(0), a(1), a(2)) {
                (Some(t), Some(p), Some(k)) => (t, p, k),
                _ => return fallback.to_string(),
            };
            if en {
                format!("type `{ty}` for `{param}` does not implement trait `{tr}`")
            } else if lang == Lang::Zh {
                format!("`{param}` 的类型 `{ty}` 未实现 trait `{tr}`")
            } else if lang == Lang::Ko {
                format!("`{param}`용 타입 `{ty}`은(는) trait `{tr}`을(를) 구현하지 않습니다")
            } else {
                format!("型 `{ty}`（`{param}` 用）は trait `{tr}` を実装していない")
            }
        }
        MsgId::MatchUndetermined => {
            if en {
                "`match` on an undetermined type requires a `_` arm or an unguarded bare-name arm — add a `_` arm or annotate the scrutinee type".to_string()
            } else if lang == Lang::Zh {
                "对未确定类型使用 `match` 时，需要 `_` 分支或无守卫的裸名称分支 — 请添加 `_` 分支或为 scrutinee 标注类型".to_string()
            } else if lang == Lang::Ko {
                "확정되지 않은 타입에 대한 `match`에는 `_` 분기나 가드가 없는 이름 분기가 필요합니다 — `_` 분기를 추가하거나 검사 대상 식에 타입을 주석하세요".to_string()
            } else {
                "未確定の型に対する `match` には `_` 分岐かガードなしの名前分岐が必要です — `_` 分岐を追加するか、対象式に型を注釈してください".to_string()
            }
        }
        MsgId::MatchGenericUndetermined => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`match` on undetermined type parameter `{name}` requires a `_` arm or an unguarded bare-name arm — add a `_` arm")
            } else if lang == Lang::Zh {
                format!("对未确定的类型参数 `{name}` 使用 `match` 时，需要 `_` 分支或无守卫的裸名称分支 — 请添加 `_` 分支")
            } else if lang == Lang::Ko {
                format!("확정되지 않은 타입 매개변수 `{name}`에 대한 `match`에는 `_` 분기나 가드가 없는 이름 분기가 필요합니다 — `_` 분기를 추가하세요")
            } else {
                format!("未確定の型パラメータ `{name}` に対する `match` には `_` 分岐かガードなしの名前分岐が必要です — `_` 分岐を追加してください")
            }
        }
        MsgId::IndexOutOfRange => {
            let (i, len) = match (a(0), a(1)) {
                (Some(i), Some(len)) => (i, len),
                _ => return fallback.to_string(),
            };
            if en {
                format!("index {i} out of range (length {len})")
            } else if lang == Lang::Zh {
                format!("索引 {i} 超出范围（长度 {len}）")
            } else if lang == Lang::Ko {
                format!("인덱스 {i}이(가) 범위를 벗어났습니다 (길이 {len})")
            } else {
                format!("インデックス {i} が範囲外です（長さ {len}）")
            }
        }
        MsgId::KeyNotInMap => {
            let Some(k) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("key `{k}` not found in map")
            } else if lang == Lang::Zh {
                format!("map 中没有键 `{k}`")
            } else if lang == Lang::Ko {
                format!("map에 키 `{k}`이(가) 없습니다")
            } else {
                format!("キー `{k}` が map にありません")
            }
        }
        MsgId::MustUse => match lang {
            Lang::En => "ignored return value of a pure call/method (must_use)".to_string(),
            Lang::Ja => "純粋な呼び出し/メソッドの戻り値を無視しています (must_use)".to_string(),
            Lang::Zh => "忽略了纯调用/方法的返回值（must_use）".to_string(),
            Lang::Ko => "순수 호출/메서드의 반환값을 무시했습니다 (must_use)".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::IfLetIrrefutable => match lang {
            Lang::En => "`if let` pattern is always irrefutable".to_string(),
            Lang::Ja => "`if let` のパターンは常に一致します (irrefutable)".to_string(),
            Lang::Zh => "`if let` 的模式总是匹配（irrefutable）".to_string(),
            Lang::Ko => "`if let` 패턴이 항상 일치합니다 (irrefutable)".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::IoReadError => {
            let Some(detail) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("cannot read file: {detail}"),
                Lang::Ja => format!("ファイルを読み込めません: {detail}"),
                Lang::Zh => format!("无法读取文件：{detail}"),
                Lang::Ko => format!("파일을 읽을 수 없습니다: {detail}"),
                Lang::Vi => return fallback.to_string(),
            }
        }
        MsgId::EnumArgMissing => {
            let Some(i) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("no argument #{i}")
            } else if lang == Lang::Zh {
                format!("没有第 {i} 个参数")
            } else if lang == Lang::Ko {
                format!("{i}번째 인수가 없습니다")
            } else {
                format!("第 {i} 引数はありません")
            }
        }
        MsgId::NotAField => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`{name}` is not a field")
            } else if lang == Lang::Zh {
                format!("`{name}` 不是字段")
            } else if lang == Lang::Ko {
                format!("`{name}`은(는) 필드가 아닙니다")
            } else {
                format!("`{name}` はフィールドではありません")
            }
        }
        MsgId::IndexNegative => {
            let Some(i) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("negative index `{i}` (use `.last()` or `xs[i]?`)")
            } else if lang == Lang::Zh {
                format!("负索引 `{i}`（请使用 `.last()` 或 `xs[i]?`）")
            } else if lang == Lang::Ko {
                format!("음수 인덱스 `{i}` (`.last()` 또는 `xs[i]?`를 사용하세요)")
            } else {
                format!("負のインデックス `{i}`（`.last()` か `xs[i]?` を使ってください）")
            }
        }
        MsgId::NotIndexable => {
            let (Some(base), Some(idx)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            if en {
                format!("cannot index `{base}` with `{idx}`")
            } else if lang == Lang::Zh {
                format!("无法用 `{idx}` 索引 `{base}`")
            } else if lang == Lang::Ko {
                format!("`{base}`을(를) `{idx}`(으)로 인덱싱할 수 없습니다")
            } else {
                format!("`{base}` を `{idx}` でインデックスできません")
            }
        }
        MsgId::InvalidIndexAssign => match lang {
            Lang::En => "invalid index assignment".to_string(),
            Lang::Ja => "無効なインデックス代入".to_string(),
            Lang::Zh => "无效的索引赋值".to_string(),
            Lang::Ko => "잘못된 인덱스 할당".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::WithOnNonRecord => {
            let Some(got) = a(0) else {
                return fallback.to_string();
            };
            if en {
                format!("`with` cannot be used on `{got}`")
            } else if lang == Lang::Zh {
                format!("`with` 不能用于 `{got}`")
            } else if lang == Lang::Ko {
                format!("`with`를 `{got}`에 사용할 수 없습니다")
            } else {
                format!("`with` は `{got}` には使えません")
            }
        }
        MsgId::OverflowI64 => match lang {
            // Câu bản địa phải khớp từng ký tự sổ mã VS0507 (`books.rs`).
            Lang::En => "`i64` overflow at runtime".to_string(),
            Lang::Ja => "実行時の `i64` オーバーフロー".to_string(),
            Lang::Zh => "运行时 `i64` 溢出".to_string(),
            Lang::Ko => "런타임에 `i64` 오버플로가 발생했습니다".to_string(),
            Lang::Vi => return fallback.to_string(),
        },
        MsgId::DivByZero => {
            let (kind, sym) = match (a(0), a(1)) {
                (Some(k), Some(s)) => (k, s),
                _ => return fallback.to_string(),
            };
            let co = if sym.is_empty() {
                String::new()
            } else {
                format!(" (`{sym}0`)")
            };
            let goc = match lang {
                Lang::En => {
                    if kind == "rem" {
                        "remainder by zero"
                    } else {
                        "division by zero"
                    }
                }
                Lang::Ja => {
                    if kind == "rem" {
                        "0 による剰余"
                    } else {
                        "0 による除算"
                    }
                }
                Lang::Zh => {
                    if kind == "rem" {
                        "对零取余"
                    } else {
                        "除以零"
                    }
                }
                Lang::Ko => {
                    if kind == "rem" {
                        "0으로 나눈 나머지"
                    } else {
                        "0으로 나누기"
                    }
                }
                Lang::Vi => return fallback.to_string(),
            };
            format!("{goc}{co}")
        }
        MsgId::ArgTypeMismatch => {
            let (Some(name), Some(pos), Some(want), Some(got)) = (a(0), a(1), a(2), a(3)) else {
                return fallback.to_string();
            };
            if en {
                format!("`{name}`: argument {pos} must be `{want}`, got `{got}`")
            } else if lang == Lang::Zh {
                format!("`{name}`：第 {pos} 个参数需要 `{want}`，得到 `{got}`")
            } else if lang == Lang::Ko {
                format!(
                    "`{name}`: 인수 {pos}개는 `{want}`이(가) 필요합니다. `{got}`을(를) 받았습니다"
                )
            } else {
                format!("`{name}`: 引数 {pos} は `{want}` が必要、`{got}` が渡された")
            }
        }
        MsgId::SendClosed => {
            if en {
                "cannot `send` to a closed channel (it no longer accepts elements)".to_string()
            } else if lang == Lang::Ja {
                "閉じたチャネルへの `send` はできません（要素を受け付けなくなりました）".to_string()
            } else if lang == Lang::Zh {
                "无法向已关闭的通道 `send`（不再接受元素）".to_string()
            } else if lang == Lang::Ko {
                "닫힌 채널에 `send`할 수 없습니다(더 이상 요소를 받지 않음)".to_string()
            } else {
                return fallback.to_string();
            }
        }
        MsgId::DeadlockKind => {
            let Some(kind) = a(0) else {
                return fallback.to_string();
            };
            match (kind, lang) {
                ("send_full", Lang::En) => "deadlock: `send` on a **full** channel and no runnable task remains".to_string(),
                ("send_full", Lang::Ja) => "デッドロック: **満杯**のチャネルへの `send` で、実行可能なタスクが残っていません".to_string(),
                ("send_full", Lang::Zh) => "死锁：向**已满**的通道 `send`，且没有可运行的任务".to_string(),
                ("send_full", Lang::Ko) => "교착 상태: **가득한** 채널에 `send`했지만 실행 가능한 작업이 없습니다".to_string(),
                ("recv_empty", Lang::En) => "deadlock: `recv` on an **empty** channel and no runnable task remains".to_string(),
                ("recv_empty", Lang::Ja) => "デッドロック: **空**のチャネルへの `recv` で、実行可能なタスクが残っていません".to_string(),
                ("recv_empty", Lang::Zh) => "死锁：向**空**通道 `recv`，且没有可运行的任务".to_string(),
                ("recv_empty", Lang::Ko) => "교착 상태: **빈** 채널에 `recv`했지만 실행 가능한 작업이 없습니다".to_string(),
                ("rendezvous", Lang::En) => "deadlock: `send` on rendezvous channel `chan(0)` and no runnable task remains".to_string(),
                ("rendezvous", Lang::Ja) => "デッドロック: ランデブー `chan(0)` への `send` で、実行可能なタスクが残っていません".to_string(),
                ("rendezvous", Lang::Zh) => "死锁：向会合通道 `chan(0)` 执行 `send`，且没有可运行的任务".to_string(),
                ("rendezvous", Lang::Ko) => "교착 상태: 랑데부 채널 `chan(0)`에 `send`했지만 실행 가능한 작업이 없습니다".to_string(),
                ("stuck", Lang::En) => "deadlock: scheduler ran out of ready frames but tasks/frames are still waiting on events that will never arrive".to_string(),
                ("stuck", Lang::Ja) => "デッドロック: スケジューラに準備完了フレームがありませんが、タスク/フレームが永遠に来ないイベントを待っています".to_string(),
                ("stuck", Lang::Zh) => "死锁：调度器没有就绪帧，但任务/帧仍在等待永远不会到达的事件".to_string(),
                ("stuck", Lang::Ko) => "교착 상태: 스케줄러에 준비된 프레임이 없지만 작업/프레임이 절대 오지 않을 이벤트를 기다리고 있습니다".to_string(),
                ("await_self", Lang::En) => "deadlock: task is awaiting itself (awaiting the currently running task)".to_string(),
                ("await_self", Lang::Ja) => "デッドロック: タスクが自分自身（実行中のタスク）を await しています".to_string(),
                ("await_self", Lang::Zh) => "死锁：任务正在等待自身（等待正在运行的任务）".to_string(),
                ("await_self", Lang::Ko) => "교착 상태: 작업이 자기 자신(현재 실행 중인 작업)을 기다리고 있습니다".to_string(),
                ("chan0", Lang::En) => "`chan[T](0)`: capacity-0 channel (rendezvous) requires a real scheduler — not supported in this build; use capacity ≥ 1".to_string(),
                ("chan0", Lang::Ja) => "`chan[T](0)`: 容量 0 のチャネル（ランデブー）には実スケジューラが必要 — このビルドでは未対応。容量 ≥ 1 を使用してください".to_string(),
                ("chan0", Lang::Zh) => "`chan[T](0)`：容量 0 的通道（会合）需要真正的调度器——当前构建尚不支持；请使用容量 ≥ 1".to_string(),
                ("chan0", Lang::Ko) => "`chan[T](0)`: 용량 0 채널(랑데부)은 실제 스케줄러가 필요합니다 — 이 빌드에서는 미지원; 용량 ≥ 1을 사용하세요".to_string(),
                _ => return fallback.to_string(),
            }
        }
        MsgId::BudgetExceeded => {
            let Some(kind) = a(0) else {
                return fallback.to_string();
            };
            if kind == "worker" {
                // **ST-1246**: còn lại thật (>0) thì nêu; "0" (điểm cũ) giữ nguyên câu chung.
                let rem = a(2).filter(|r| *r != "0");
                match lang {
                    Lang::En if rem.is_some() => {
                        format!(
                            "worker semantic budget exceeded (remaining {})",
                            rem.unwrap()
                        )
                    }
                    Lang::Ja if rem.is_some() => {
                        format!("ワーカーの意味予算を超過しました（残り {}）", rem.unwrap())
                    }
                    Lang::Zh if rem.is_some() => {
                        format!("超出了工作线程的语义预算（剩余 {}）", rem.unwrap())
                    }
                    Lang::Ko if rem.is_some() => {
                        format!("작업자 시맨틱 예산을 초과했습니다(남음 {})", rem.unwrap())
                    }
                    Lang::En => "worker semantic budget exceeded".to_string(),
                    Lang::Ja => "ワーカーの意味予算を超過しました".to_string(),
                    Lang::Zh => "超出了工作线程的语义预算".to_string(),
                    Lang::Ko => "작업자 시맨틱 예산을 초과했습니다".to_string(),
                    _ => return fallback.to_string(),
                }
            } else {
                let (Some(want), Some(rem)) = (a(1), a(2)) else {
                    return fallback.to_string();
                };
                match lang {
                    Lang::En => format!("semantic budget exceeded ({kind}): need {want}, remaining {rem} — use `--max-budget <N>` or `--unlimited-budget`"),
                    Lang::Ja => format!("意味予算を超過しました（{kind}）：必要 {want}、残り {rem} — `--max-budget <N>` または `--unlimited-budget` を使用"),
                    Lang::Zh => format!("超出语义预算（{kind}）：需要 {want}，剩余 {rem} — 请使用 `--max-budget <N>` 或 `--unlimited-budget`"),
                    Lang::Ko => format!("시맨틱 예산 초과({kind}): 필요 {want}, 남음 {rem} — `--max-budget <N>` 또는 `--unlimited-budget`을 사용하세요"),
                    _ => return fallback.to_string(),
                }
            }
        }
        MsgId::SafetyFuel => {
            let Some(cap) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("VM safety fuel exhausted (>{cap} instructions) — bytecode safety barrier, not a semantic budget"),
                Lang::Ja => format!("VM 安全フェイル枯渇（>{cap} 命令）— バイトコード安全装置、意味予算ではない"),
                Lang::Zh => format!("VM 安全燃料耗尽（>{cap} 条指令）— bytecode 安全屏障，非语义预算"),
                Lang::Ko => format!("VM 안전 연료 소진(>{cap}개 명령) — 바이트코드 안전 장벽, 시맨틱 예산이 아님"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::DeadlineExceeded => match lang {
            Lang::En => "VM execution deadline exceeded (maximum wall-clock runtime)".to_string(),
            Lang::Ja => "VM 実行期限超過（最大ウォールクロック時間）".to_string(),
            Lang::Zh => "VM 执行期限已超过（最大墙钟运行时长）".to_string(),
            Lang::Ko => "VM 실행 마감 시간을 초과했습니다 (최대 벽시계 실행 시간)".to_string(),
            _ => return fallback.to_string(),
        },
        MsgId::CrossWorkerWrite => {
            let (Some(vars), Some(task)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("cross-worker write (W>1): variable {vars} (task `{task}`)"),
                Lang::Ja => {
                    format!("クロスワーカー書き込み（W>1）：変数 {vars}（タスク `{task}`）")
                }
                Lang::Zh => format!("跨工作线程写入（W>1）：变量 {vars}（任务 `{task}`）"),
                Lang::Ko => format!("교차 작업자 쓰기(W>1): 변수 {vars} (작업 `{task}`)"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::NotSendable => {
            let (Some(kind), Some(ctx)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            let detail = a(2).unwrap_or("");
            // Cụm loại giá trị theo ngôn ngữ đích.
            let loai = match (kind, lang) {
                ("range", Lang::En) => "an internal range",
                ("range", Lang::Ja) => "内部 Range",
                ("range", Lang::Zh) => "内部 Range",
                ("range", Lang::Ko) => "내부 Range",
                ("stream", Lang::En) => "a stream",
                ("stream", Lang::Ja) => "ストリーム",
                ("stream", Lang::Zh) => "流",
                ("stream", Lang::Ko) => "스트림",
                ("closure", Lang::En) => "a closure/handle/Task/capability",
                ("closure", Lang::Ja) => "クロージャ/ハンドル/Task/キャパビリティ",
                ("closure", Lang::Zh) => "闭包/句柄/Task/能力",
                ("closure", Lang::Ko) => "클로저/핸들/Task/캡",
                _ => return fallback.to_string(),
            };
            let them = if detail.is_empty() {
                String::new()
            } else {
                format!(" ({detail})")
            };
            match (ctx, lang) {
                ("spawnfn", Lang::En) => {
                    format!("`spawn` closure is not Sendable with `--workers > 1`{them}: {loai}")
                }
                ("spawnfn", Lang::Ja) => {
                    format!("`--workers > 1` では `spawn` クロージャは送信できません{them}：{loai}")
                }
                ("spawnfn", Lang::Zh) => {
                    format!("`--workers > 1` 时 `spawn` 闭包不可发送{them}：{loai}")
                }
                ("spawnfn", Lang::Ko) => {
                    format!("`--workers > 1`에서는 `spawn` 클로저를 보낼 수 없습니다{them}: {loai}")
                }
                ("send", Lang::En) => format!("cannot `send` a not-Sendable value{them}: {loai}"),
                ("send", Lang::Ja) => format!("送信できない値を `send` できません{them}：{loai}"),
                ("send", Lang::Zh) => format!("无法 `send` 不可发送的值{them}：{loai}"),
                ("send", Lang::Ko) => {
                    format!("보낼 수 없는 값을 `send`할 수 없습니다{them}: {loai}")
                }
                ("send_timeout", Lang::En) => {
                    format!("cannot `send_timeout` a not-Sendable value{them}: {loai}")
                }
                ("send_timeout", Lang::Ja) => {
                    format!("送信できない値を `send_timeout` できません{them}：{loai}")
                }
                ("send_timeout", Lang::Zh) => {
                    format!("无法 `send_timeout` 不可发送的值{them}：{loai}")
                }
                ("send_timeout", Lang::Ko) => {
                    format!("보낼 수 없는 값을 `send_timeout`할 수 없습니다{them}: {loai}")
                }
                ("snapshot_sym", Lang::En) => {
                    format!("snapshot variable `{detail}` is not Sendable: {loai}")
                }
                ("snapshot_sym", Lang::Ja) => {
                    format!("スナップショット変数 `{detail}` は送信できません：{loai}")
                }
                ("snapshot_sym", Lang::Zh) => format!("快照变量 `{detail}` 不可发送：{loai}"),
                ("snapshot_sym", Lang::Ko) => {
                    format!("스냅샷 변수 `{detail}`을(를) 보낼 수 없습니다: {loai}")
                }
                ("snapshot_global", Lang::En) => {
                    format!("snapshot global {detail} is not Sendable: {loai}")
                }
                ("snapshot_global", Lang::Ja) => {
                    format!("スナップショット全域 {detail} は送信できません：{loai}")
                }
                ("snapshot_global", Lang::Zh) => format!("快照全局变量 {detail} 不可发送：{loai}"),
                ("snapshot_global", Lang::Ko) => {
                    format!("스냅샷 전역 {detail}을(를) 보낼 수 없습니다: {loai}")
                }
                ("arg", Lang::En) => format!("argument is not Sendable{them}: {loai}"),
                ("arg", Lang::Ja) => format!("引数は送信できません{them}：{loai}"),
                ("arg", Lang::Zh) => format!("参数不可发送{them}：{loai}"),
                ("arg", Lang::Ko) => format!("인수를 보낼 수 없습니다{them}: {loai}"),
                ("result", Lang::En) => format!("task result is not Sendable{them}: {loai}"),
                ("result", Lang::Ja) => format!("タスク結果は送信できません{them}：{loai}"),
                ("result", Lang::Zh) => format!("任务结果不可发送{them}：{loai}"),
                ("result", Lang::Ko) => format!("작업 결과를 보낼 수 없습니다{them}: {loai}"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::AssertFailed => {
            let (Some(kind), Some(detail)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            let suffix = if detail.is_empty() {
                String::new()
            } else {
                format!(": {detail}")
            };
            match (kind, lang) {
                ("assert", Lang::En) => format!("assertion failed{suffix}"),
                ("assert", Lang::Ja) => format!("アサーション失敗{suffix}"),
                ("assert", Lang::Zh) => format!("断言失败{suffix}"),
                ("assert", Lang::Ko) => format!("단언 실패{suffix}"),
                ("assert_err", Lang::En) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err failed{suffix}: expected Err, got Ok({shown})")
                }
                ("assert_err", Lang::Ja) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err 失敗{suffix}：Err を期待、Ok({shown}) を取得")
                }
                ("assert_err", Lang::Zh) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err 失败{suffix}：期望 Err，得到 Ok({shown})")
                }
                ("assert_err", Lang::Ko) => {
                    let shown = a(2).unwrap_or("");
                    format!("assert_err 실패{suffix}: Err을 기대했지만 Ok({shown})을 받았습니다")
                }
                _ => return fallback.to_string(),
            }
        }
        MsgId::AssertDiff => msg_assert::render_assertdiff(args, lang, fallback),
        MsgId::NoHost => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("`std/{name}` is not supported in this environment (no host)"),
                Lang::Ja => format!("`std/{name}` はこの環境では未対応です（ホストなし）"),
                Lang::Zh => format!("`std/{name}` 在当前环境不受支持（无宿主）"),
                Lang::Ko => {
                    format!("`std/{name}`은(는) 이 환경에서 지원되지 않습니다(호스트 없음)")
                }
                _ => return fallback.to_string(),
            }
        }
        MsgId::NegativeMs => {
            let (Some(name), Some(ms)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("`{name}`: `ms` must not be negative (got {ms})"),
                Lang::Ja => format!("`{name}`: `ms` は負にはできません（{ms}）"),
                Lang::Zh => format!("`{name}`：`ms` 不能为负（得到 {ms}）"),
                Lang::Ko => format!("`{name}`: `ms`는 음수가 될 수 없습니다({ms})"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::FrameRequired => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("`{name}` requires the frame test/async path - the synchronous runtime does not support it yet"),
                Lang::Ja => format!("`{name}` には frame test/async 経路が必要です — 同期ランタイムはまだ対応していません"),
                Lang::Zh => format!("`{name}` 需要 frame test/async 路径——同步运行时尚不支持"),
                Lang::Ko => format!("`{name}`은 frame test/async 경로가 필요합니다 — 동기 런타임은 아직 지원하지 않습니다"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::EmptyChanList => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!(
                    "`{name}`: channel list is **empty** - at least one channel is required"
                ),
                Lang::Ja => format!(
                    "`{name}`: チャネルリストが**空**です — 少なくとも1つのチャネルが必要です"
                ),
                Lang::Zh => format!("`{name}`：通道列表**为空**——至少需要一个通道"),
                Lang::Ko => {
                    format!("`{name}`: 채널 목록이 **비어 있습니다** — 채널이 최소 하나 필요합니다")
                }
                _ => return fallback.to_string(),
            }
        }
        MsgId::UnsupportedBuiltin => {
            let Some(name) = a(0) else {
                return fallback.to_string();
            };
            match lang {
                Lang::En => format!("unknown name `{name}`"),
                Lang::Ja => format!("未知の名前 `{name}`"),
                Lang::Zh => format!("未知名称 `{name}`"),
                Lang::Ko => format!("알 수 없는 이름 `{name}`"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::StreamReentry => match lang {
            Lang::En => "stream is being consumed re-entrantly".to_string(),
            Lang::Ja => "ストリームが再入的に消費されています".to_string(),
            Lang::Zh => "流正在被重入消费".to_string(),
            Lang::Ko => "스트림이 재진입으로 소비되고 있습니다".to_string(),
            _ => return fallback.to_string(),
        },
        MsgId::CallbackReturn => {
            let (Some(kind), Some(shown)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            let (en_t, ja_t, zh_t, ko_t) = match kind {
                "flat_map" => (
                    "`flat_map` callback must return `list`, got `{s}`",
                    "`flat_map` コールバックは `list` を返さなければなりません（{s}）",
                    "`flat_map` 回调必须返回 `list`，得到 `{s}`",
                    "`flat_map` 콜백은 `list`를 반환해야 합니다({s})",
                ),
                "filter_map" => (
                    "`filter_map` callback must return `Option`, got `{s}`",
                    "`filter_map` コールバックは `Option` を返さなければなりません（{s}）",
                    "`filter_map` 回调必须返回 `Option`，得到 `{s}`",
                    "`filter_map` 콜백은 `Option`을 반환해야 합니다({s})",
                ),
                "and_then_option" => (
                    "`and_then` callback must return `Option`, got `{s}`",
                    "`and_then` コールバックは `Option` を返さなければなりません（{s}）",
                    "`and_then` 回调必须返回 `Option`，得到 `{s}`",
                    "`and_then` 콜백은 `Option`을 반환해야 합니다({s})",
                ),
                "and_then_result" => (
                    "`and_then` callback must return `Result`, got `{s}`",
                    "`and_then` コールバックは `Result` を返さなければなりません（{s}）",
                    "`and_then` 回调必须返回 `Result`，得到 `{s}`",
                    "`and_then` 콜백은 `Result`를 반환해야 합니다({s})",
                ),
                "where_bool" => (
                    "`where`: filter callback must return `bool`, got `{s}`",
                    "`where`：フィルタコールバックは `bool` を返さなければなりません（{s}）",
                    "`where`：过滤回调必须返回 `bool`，得到 `{s}`",
                    "`where`: 필터 콜백은 `bool`을 반환해야 합니다({s})",
                ),
                _ => return fallback.to_string(),
            };
            match lang {
                Lang::En => en_t.replace("{s}", shown),
                Lang::Ja => ja_t.replace("{s}", shown),
                Lang::Zh => zh_t.replace("{s}", shown),
                Lang::Ko => ko_t.replace("{s}", shown),
                _ => return fallback.to_string(),
            }
        }
        MsgId::TooManyElements => {
            let (Some(kind), Some(limit)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            match (kind, lang) {
                ("collect", Lang::En) => {
                    format!("`collect`: result too large (> {limit} elements)")
                }
                ("collect", Lang::Ja) => format!("`collect`：結果が大きすぎます（> {limit} 要素）"),
                ("collect", Lang::Zh) => format!("`collect`：结果过大（> {limit} 个元素）"),
                ("collect", Lang::Ko) => format!("`collect`: 결과가 너무 큽니다(> {limit}개 요소)"),
                ("count", Lang::En) => format!("`count`: exceeds {limit} elements"),
                ("count", Lang::Ja) => format!("`count`：{limit} 要素を超えます"),
                ("count", Lang::Zh) => format!("`count`：超过 {limit} 个元素"),
                ("count", Lang::Ko) => format!("`count`: {limit}개 요소를 초과합니다"),
                _ => return fallback.to_string(),
            }
        }
        MsgId::PercentOverflow => msg_assert::render_percent_overflow(args, lang, fallback),
        MsgId::TaskFailed => {
            let (Some(name), Some(orig)) = (a(0), a(1)) else {
                return fallback.to_string();
            };
            // ST-1215/ST-1219: mã gốc tra sổ mã theo ngôn ngữ đích (không trộn câu Việt);
            // mã lạ mới dùng chi tiết gốc truyền kèm (nếu có).
            let detail = a(2).filter(|d| !d.is_empty());
            let mo_ta = match super::lookup_str(orig) {
                Some(code) => code.message(lang).to_string(),
                None => detail.unwrap_or(orig).to_string(),
            };
            let orig = if mo_ta == orig {
                orig.to_string()
            } else {
                format!("{orig}: {mo_ta}")
            };
            if en {
                format!("task `{name}` failed: {orig}")
            } else if lang == Lang::Ja {
                format!("タスク `{name}` が失敗しました: {orig}")
            } else if lang == Lang::Zh {
                format!("任务 `{name}` 失败：{orig}")
            } else if lang == Lang::Ko {
                format!("작업 `{name}` 실패: {orig}")
            } else {
                return fallback.to_string();
            }
        }
    };
    s
}

/// Câu chẩn đoán cho **một mã** khi có/không có [`MsgId`].
///
/// Bất biến: `lang == Vi` trả `fallback` nguyên văn (byte-identical). Với ngôn ngữ khác,
/// thiếu mẫu/args ⇒ dùng `code.message(lang)` thay vì rơi về tiếng Việt; nhờ vậy mọi
/// chẩn đoán đều có câu đúng ngôn ngữ, kể cả emitter chưa gắn [`MsgId`].
pub fn render_chi_tiet(
    code: &'static Code,
    id: Option<MsgId>,
    args: &[String],
    lang: Lang,
    fallback: &str,
) -> String {
    if lang == Lang::Vi {
        return fallback.to_string();
    }
    let du_phong = code.message(lang);
    match id {
        Some(id) => render(id, args, lang, du_phong),
        None => du_phong.to_string(),
    }
}

#[path = "msg_assert.rs"]
mod msg_assert;

#[cfg(test)]
#[path = "msg_tests.rs"]
mod tests;
