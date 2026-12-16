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
                match lang {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vi_tra_fallback_nguyen_van() {
        let fb = "khai báo `let`: cần `int`, được `str`";
        assert_eq!(render(MsgId::TypeMismatch, &[], Lang::Vi, fb), fb);
        // thiếu args ở en/ja cũng phải fallback, không panic/mất câu.
        assert_eq!(render(MsgId::TypeMismatch, &[], Lang::En, fb), fb);
    }

    #[test]
    fn en_ja_dung_tham_so_va_khong_lan_cau_mau() {
        let args = vec!["let declaration".to_string(), "int".into(), "str".into()];
        let en = render(MsgId::TypeMismatch, &args, Lang::En, "x");
        assert!(en.contains("let declaration") && en.contains("int") && en.contains("str"));
        assert!(!en.contains("khai báo"));
        let ja = render(MsgId::TypeMismatch, &args, Lang::Ja, "x");
        assert!(ja.contains("int") && ja.contains("str"));
    }

    #[test]
    fn render_chi_tiet_khong_msg_id_dung_cau_so() {
        let code = &crate::RUNTIME_CODES[1]; // VS0502
        let vi = render_chi_tiet(code, None, &[], Lang::Vi, "chia cho 0");
        assert_eq!(vi, "chia cho 0");
        let en = render_chi_tiet(code, None, &[], Lang::En, "chia cho 0");
        assert!(en.contains("division"), "{en}");
        assert!(!en.contains("chia"), "{en}");
        let ko = render_chi_tiet(code, None, &[], Lang::Ko, "chia cho 0");
        assert!(!ko.contains("chia"), "{ko}");
    }

    #[test]
    fn st1215_all_msg_ids_khop_so_va_taskfailed_giu_chi_tiet() {
        let vi_tri = |id: MsgId| -> usize {
            match id {
                MsgId::TypeMismatch => 0,
                MsgId::Arity => 1,
                MsgId::MatchMissing => 2,
                MsgId::NoMethod => 3,
                MsgId::NoField => 4,
                MsgId::NameNotExist => 5,
                MsgId::TypeNotExist => 6,
                MsgId::BranchMismatch => 7,
                MsgId::CompareMismatch => 8,
                MsgId::TraitBoundMissing => 9,
                MsgId::MatchUndetermined => 10,
                MsgId::MatchGenericUndetermined => 11,
                MsgId::IndexOutOfRange => 12,
                MsgId::KeyNotInMap => 13,
                MsgId::MustUse => 14,
                MsgId::IfLetIrrefutable => 15,
                MsgId::IoReadError => 16,
                MsgId::EnumArgMissing => 17,
                MsgId::NotAField => 18,
                MsgId::IndexNegative => 19,
                MsgId::NotIndexable => 20,
                MsgId::InvalidIndexAssign => 21,
                MsgId::WithOnNonRecord => 22,
                MsgId::OverflowI64 => 23,
                MsgId::ArgTypeMismatch => 24,
                MsgId::DivByZero => 25,
                MsgId::TaskFailed => 26,
                MsgId::SendClosed => 27,
                MsgId::DeadlockKind => 28,
                MsgId::BudgetExceeded => 29,
                MsgId::SafetyFuel => 30,
                MsgId::DeadlineExceeded => 31,
                MsgId::CrossWorkerWrite => 32,
            }
        };
        assert_eq!(ALL_MSG_IDS.len(), 33);
        let mut seen = std::collections::HashSet::new();
        for &id in ALL_MSG_IDS {
            let i = vi_tri(id);
            assert!(i < ALL_MSG_IDS.len(), "{id:?}: index vượt sổ");
            assert_eq!(ALL_MSG_IDS[i], id, "{id:?}: thứ tự sổ lệch vi_tri");
            assert!(seen.insert(id), "{id:?}: trùng trong ALL_MSG_IDS");
        }
        assert_eq!(seen.len(), 33);

        // TaskFailed: có chi tiết gốc thì giữ trong lời dịch, không có vẫn chạy.
        let fb = "tác vụ `w` lỗi: VS0502: chia cho 0";
        let co_chi_tiet = vec![
            "w".to_string(),
            "VS0502".to_string(),
            "chia cho 0".to_string(),
        ];
        let en = render(MsgId::TaskFailed, &co_chi_tiet, Lang::En, fb);
        assert!(
            en.contains("VS0502") && en.contains("division or remainder by zero"),
            "{en}"
        );
        assert!(!en.contains("chia cho 0"), "{en}");
        let khong = vec!["w".to_string(), "VS0502".to_string()];
        let ja = render(MsgId::TaskFailed, &khong, Lang::Ja, fb);
        assert!(ja.contains("VS0502") && ja.contains("0 による除算"), "{ja}");
        // Mã lạ mới dùng chi tiết gốc.
        let la = vec![
            "w".to_string(),
            "VS9999".to_string(),
            "chi tiết".to_string(),
        ];
        let zh = render(MsgId::TaskFailed, &la, Lang::Zh, fb);
        assert!(zh.contains("VS9999") && zh.contains("chi tiết"), "{zh}");
    }

    #[test]
    fn match_missing_va_ten() {
        let a = vec!["Square, Empty".to_string()];
        assert!(render(MsgId::MatchMissing, &a, Lang::En, "x").contains("Square, Empty"));
        let b = vec!["foo".to_string()];
        assert_eq!(
            render(MsgId::NameNotExist, &b, Lang::En, "x"),
            "name not found: `foo`"
        );
    }

    #[test]
    fn st963_divbyzero_render_va_fallback() {
        let fb = "chia hoặc lấy dư cho 0";
        let a = vec!["rem".to_string(), "".to_string()];
        assert_eq!(
            render(MsgId::DivByZero, &a, Lang::En, fb),
            "remainder by zero"
        );
        let b = vec!["div".to_string(), "//".to_string()];
        assert!(render(MsgId::DivByZero, &b, Lang::En, fb).contains("(`//0`)"));
        assert_eq!(render(MsgId::DivByZero, &[], Lang::En, fb), fb);
        assert_eq!(render(MsgId::DivByZero, &a, Lang::Vi, fb), fb);
    }

    #[test]
    fn st870_mọi_msgid_du_nam_ngon_ngu_va_vi_giu_byte() {
        let type_args = vec!["let declaration".to_string(), "int".into(), "str".into()];
        let cases: Vec<(MsgId, Vec<String>, &str)> = vec![
            (MsgId::TypeMismatch, type_args, "kiểu"),
            (MsgId::Arity, vec!["f".into(), "2".into(), "1".into()], "f"),
            (MsgId::MatchMissing, vec!["A".into()], "A"),
            (MsgId::NoMethod, vec!["int".into(), "foo".into()], "foo"),
            (MsgId::NoField, vec!["x".into(), "R".into()], "x"),
            (MsgId::NameNotExist, vec!["foo".into()], "foo"),
            (MsgId::TypeNotExist, vec!["Foo".into()], "Foo"),
            (
                MsgId::BranchMismatch,
                vec!["int".into(), "str".into()],
                "int",
            ),
            (
                MsgId::CompareMismatch,
                vec!["int".into(), "str".into()],
                "int",
            ),
            (
                MsgId::TraitBoundMissing,
                vec!["int".into(), "T".into(), "Show".into()],
                "Show",
            ),
            (MsgId::MatchUndetermined, vec![], "match"),
            (MsgId::MatchGenericUndetermined, vec!["T".into()], "T"),
            (MsgId::IndexOutOfRange, vec!["3".into(), "1".into()], "3"),
            (MsgId::KeyNotInMap, vec!["k".into()], "k"),
            (MsgId::MustUse, vec![], "must_use"),
            (MsgId::IfLetIrrefutable, vec![], "if let"),
            (MsgId::IoReadError, vec!["denied".into()], "denied"),
            (MsgId::EnumArgMissing, vec!["2".into()], "2"),
            (MsgId::NotAField, vec!["x".into()], "x"),
            (MsgId::IndexNegative, vec!["-1".into()], "-1"),
            (MsgId::NotIndexable, vec!["5".into(), "\"k\"".into()], "5"),
            (MsgId::InvalidIndexAssign, vec![], "gán chỉ số không hợp lệ"),
            (MsgId::WithOnNonRecord, vec!["int".into()], "int"),
            (MsgId::OverflowI64, vec![], "tràn i64 lúc chạy (VD-43 #2)"),
            (
                MsgId::ArgTypeMismatch,
                vec!["str.trim".into(), "1".into(), "str".into(), "5".into()],
                "str.trim",
            ),
            (
                MsgId::DivByZero,
                vec!["div".into(), "/".into()],
                "chia cho 0 (`/0`)",
            ),
            (
                MsgId::DivByZero,
                vec!["rem".into(), "%".into()],
                "lấy dư cho 0 (`%0`)",
            ),
            (
                MsgId::TaskFailed,
                vec!["worker".into(), "VS0502".into()],
                "worker",
            ),
            (MsgId::SendClosed, vec![], "gửi vào kênh đã đóng"),
            (
                MsgId::DeadlockKind,
                vec!["send_full".into()],
                "deadlock: `send` vào kênh **đầy**",
            ),
            (
                MsgId::DeadlockKind,
                vec!["recv_empty".into()],
                "deadlock: `recv` trên kênh **rỗng**",
            ),
            (
                MsgId::DeadlockKind,
                vec!["rendezvous".into()],
                "deadlock: rendezvous",
            ),
            (
                MsgId::DeadlockKind,
                vec!["stuck".into()],
                "deadlock: scheduler",
            ),
            (
                MsgId::DeadlockKind,
                vec!["await_self".into()],
                "deadlock: await chính mình",
            ),
            (MsgId::DeadlockKind, vec!["chan0".into()], "chan(0)"),
            (
                MsgId::BudgetExceeded,
                vec!["call".into(), "5".into(), "2".into()],
                "vượt ngân sách ngữ nghĩa",
            ),
            (
                MsgId::BudgetExceeded,
                vec!["worker".into(), "0".into(), "0".into()],
                "vượt ngân sách worker",
            ),
            (
                MsgId::SafetyFuel,
                vec!["200000".into()],
                "VM safety fuel cạn",
            ),
            (
                MsgId::DeadlineExceeded,
                vec![],
                "VM hết thời gian chạy tối đa",
            ),
            (
                MsgId::CrossWorkerWrite,
                vec!["counter".into(), "tang".into()],
                "ghi chéo worker (W>1): biến counter (task `tang`)",
            ),
        ];
        let mut phu: Vec<MsgId> = Vec::new();
        for (id, _args, _fb) in &cases {
            if !phu.contains(id) {
                phu.push(*id);
            }
        }
        for &id in ALL_MSG_IDS {
            assert!(phu.contains(&id), "{id:?} chưa có ca render 5 ngôn ngữ");
        }
        for (id, args, fb) in cases {
            let vi = render(id, &args, Lang::Vi, fb);
            assert_eq!(vi, fb, "{id:?}: Vi phải trả fallback nguyên văn");
            for lang in [Lang::En, Lang::Ja, Lang::Zh, Lang::Ko] {
                let s = render(id, &args, lang, fb);
                assert!(!s.is_empty(), "{id:?}/{lang:?} rỗng");
                assert!(
                    !s.contains("{error}"),
                    "{id:?}/{lang:?} còn placeholder: {s}"
                );
                assert!(
                    !s.contains("không có") && !s.contains("kiểu không"),
                    "{id:?}/{lang:?} lẫn Việt: {s}"
                );
                if lang != Lang::Vi {
                    assert_ne!(s, fb, "{id:?}/{lang:?} trùng fallback Việt");
                }
            }
            // Không ngôn ngữ nào rơi về fallback Việt; en/ja/zh/ko phân biệt nhau.
            let en = render(id, &args, Lang::En, fb);
            for lang in [Lang::Ja, Lang::Zh, Lang::Ko] {
                assert_ne!(render(id, &args, lang, fb), en, "{id:?}/{lang:?} trùng EN");
            }
        }
    }
}
