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
    /// **ST-1242** — mẫu chi tiết có khoá trong `msg/catalog` (chẩn đoán Tier-1 biên dịch).
    /// `args` theo đúng thứ tự `{0}`, `{1}`, … của mẫu; `Vi` dùng câu fallback gốc.
    Catalog(u16),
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

mod catalog;
mod vs01;
mod vs02;
mod vs03;
mod vs04;
mod vs05;
mod vs06;
mod vs07;
mod vs08;

/// Dựng câu tiếng Việt từ mẫu catalog + args (dùng cho emitter Tier-1 `diag_mau`).
pub fn msg_catalog_vi(key: &str, args: &[String]) -> Option<String> {
    catalog::mau_vi(key, args)
}

/// Mã số (chỉ mục bảng đã sắp xếp) của khoá catalog.
pub fn catalog_id(key: &str) -> Option<u16> {
    catalog::id(key)
}

/// Khoá catalog có tồn tại và mẫu `vi` của nó (phục vụ audit/emitter).
pub fn catalog_vi(key: &str) -> Option<&'static str> {
    catalog::vi_mau(key)
}

/// Danh sách mọi khoá catalog (đã sắp xếp) — audit test khoá đủ 5 ngữ.
pub fn catalog_keys() -> Vec<&'static str> {
    catalog::keys()
}

/// Kiểm tra một khoá catalog có đủ 4 bản dịch không rỗng (audit).
pub fn catalog_co_du_ngu(key: &str) -> bool {
    catalog::co_du_ngu(key)
}

/// Dịch một câu theo mẫu; trả `fallback` khi `Vi`, thiếu mẫu hoặc thiếu args.
pub fn render(id: MsgId, args: &[String], lang: Lang, fallback: &str) -> String {
    if lang == Lang::Vi {
        return fallback.to_string();
    }
    match id {
        MsgId::TypeMismatch
        | MsgId::Arity
        | MsgId::MatchMissing
        | MsgId::NoMethod
        | MsgId::NoField
        | MsgId::NameNotExist => vs01::thu(id, args, lang, fallback),
        MsgId::TypeNotExist
        | MsgId::BranchMismatch
        | MsgId::CompareMismatch
        | MsgId::TraitBoundMissing
        | MsgId::MatchUndetermined
        | MsgId::MatchGenericUndetermined => vs02::thu(id, args, lang, fallback),
        MsgId::IndexOutOfRange
        | MsgId::KeyNotInMap
        | MsgId::MustUse
        | MsgId::IfLetIrrefutable
        | MsgId::IoReadError
        | MsgId::EnumArgMissing => vs03::thu(id, args, lang, fallback),
        MsgId::NotAField
        | MsgId::IndexNegative
        | MsgId::NotIndexable
        | MsgId::InvalidIndexAssign
        | MsgId::WithOnNonRecord
        | MsgId::OverflowI64 => vs04::thu(id, args, lang, fallback),
        MsgId::DivByZero
        | MsgId::ArgTypeMismatch
        | MsgId::SendClosed
        | MsgId::DeadlockKind
        | MsgId::BudgetExceeded
        | MsgId::SafetyFuel => vs05::thu(id, args, lang, fallback),
        MsgId::DeadlineExceeded
        | MsgId::CrossWorkerWrite
        | MsgId::NotSendable
        | MsgId::AssertFailed
        | MsgId::AssertDiff => vs06::thu(id, args, lang, fallback),
        MsgId::NoHost
        | MsgId::NegativeMs
        | MsgId::FrameRequired
        | MsgId::EmptyChanList
        | MsgId::UnsupportedBuiltin => vs07::thu(id, args, lang, fallback),
        MsgId::StreamReentry
        | MsgId::CallbackReturn
        | MsgId::TooManyElements
        | MsgId::PercentOverflow
        | MsgId::TaskFailed => vs08::thu(id, args, lang, fallback),
        MsgId::Catalog(id) => catalog::thu(id, args, lang, fallback),
    }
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

#[path = "../msg_assert.rs"]
mod msg_assert;

#[cfg(test)]
#[path = "../msg_tests.rs"]
mod tests;
