// SPDX-License-Identifier: MIT OR Apache-2.0
//! Kiểu/tiện ích tra bảng builtin — tách khỏi `builtin_method.rs` (R1-mềm).

use crate::stdlib::Ty;
use crate::ty::Type;

use super::METHODS;

/// Định danh một phương thức builtin trong bảng ([`METHODS`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuiltinMethodId {
    SpanToStr,
    ErrorShow,
    /// `show()` phổ quát — **không** nằm trong [`METHODS`]; tyck dùng với
    /// cổng `co_show` cho nguyên thủy/container (ST-516 S4).
    ShowUniversal,
    ListLen,
    ListGet,
    ListFirst,
    ListLast,
    ListPush,
    ListMap,
    ListFlatMap,
    ListFilterMap,
    ListFilter,
    ListEnumerate,
    ListAny,
    ListAll,
    ListFind,
    ListStream,
    ListEach,
    ListIsEmpty,
    ListSum,
    ListJoin,
    ListToSet,
    StrLen,
    StrUpper,
    StrLower,
    StrIsEmpty,
    StrChars,
    StrContains,
    StrSplit,
    MapLen,
    MapGet,
    MapHas,
    MapIsEmpty,
    MapKeys,
    MapValues,
    /// **ST-705 (VD-756)** — `map.entries()`: `list[tuple[K, V]]` theo thứ tự chèn.
    MapEntries,
    SetLen,
    SetIsEmpty,
    SetHas,
    SetAdd,
    SetRemove,
    SetToList,
    SetStream,
    SetUnion,
    SetIntersect,
    SetDiff,
    SetSymmetricDiff,
    SetIsSubset,
    SetIsSuperset,
    StreamMap,
    StreamFilterMap,
    StreamFilter,
    StreamTake,
    StreamSkip,
    StreamCollect,
    StreamCount,
    StreamFirst,
    /// **ST-1386 (0.13-3b/ADR-036)** — adapter lười mới cho `stream[T]`.
    StreamFlatMap,
    StreamTakeWhile,
    StreamDropWhile,
    StreamEnumerate,
    StreamChain,
    StreamZip,
    /// **ST-1386** — bộ tiêu thụ mới.
    StreamFold,
    StreamAny,
    StreamAll,
    StreamFind,
    StreamLast,
    StreamNth,
    /// **ST-1415 (0.15-1B)** — tiêu thụ `stream[Result[T, E]]` dừng sớm ở `Err`.
    StreamTryCollect,
    StreamTryForEach,
    ChanSend,
    ChanRecv,
    ChanRecvTimeout,
    ChanSendTimeout,
    ChanClose,
    /// **ST-814**: phương thức lõi `Option[T]` (10 hàm).
    OptionIsSome,
    OptionIsNone,
    OptionUnwrapOr,
    OptionUnwrapOrElse,
    OptionMap,
    OptionAndThen,
    OptionFilter,
    OptionOkOr,
    OptionExpect,
    /// **ST-815**: phương thức lõi `Result[T, E]` (13 hàm).
    ResultIsOk,
    ResultIsErr,
    ResultOk,
    ResultErr,
    ResultUnwrapOr,
    ResultUnwrapOrElse,
    ResultMap,
    ResultMapErr,
    ResultAndThen,
    ResultContext,
    ResultExpect,
    /// **[ST-975]** — bóc giá trị, trap khi vắng mặt (đối xứng `expect`).
    OptionUnwrap,
    ResultUnwrap,
    ResultUnwrapErr,
}

/// Loại receiver của một hàng (khoá chính khi tra ở tyck/runtime).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecvKind {
    /// Mọi receiver (chỉ dùng cho [`SHOW_UNIVERSAL`]).
    Any,
    List,
    Str,
    Map,
    Set,
    Stream,
    Chan,
    Span,
    ErrorRec,
    /// **ST-814**: receiver `T?` (`Type::Opt`).
    Option,
    /// **ST-815**: receiver `Result[T, E]`.
    Result,
}

/// Cách tyck xử lý một hàng: `Thuong` = arity + arg_ty + ret mẫu là đủ;
/// các giá trị còn lại = tyck rẽ theo `id` vào nhánh tay giữ nguyên văn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DacThu {
    Thuong,
    HamMap,
    HamLocChat,
    HamLocLong,
    HamEach,
    SumSo,
    /// **ST-1386** — hàng đặc thù khác (vd `stream.chain`/`zip`/`fold`): tyck rẽ theo `id`.
    DacBiet,
}

/// Một hàng của bảng builtin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuiltinMethod {
    pub id: BuiltinMethodId,
    pub recv: RecvKind,
    /// Tên kiểu nhận như lower/tyck nhìn thấy (`"list"`, `"Span"`, …).
    /// Riêng chan là `"chan"` chữ thường (khoá module LSP) trong khi tên
    /// kiểu nội bộ là `"Chan"` — tra theo chuỗi với `"Chan"` sẽ trượt;
    /// đường chan phải dùng [`tra_id`].
    pub recv_ten: &'static str,
    /// Tên phương thức (`"to_str"`, `"len"`, …).
    pub ten: &'static str,
    /// Số đối số (không kể receiver) — đúng cho cả hàng đặc thù.
    pub arity: u8,
    /// Mẫu tham số; **rỗng** khi `dac_thu != Thuong` (params/ret không được
    /// đọc ở tyck cho các hàng đó — rẽ theo `id` trước).
    pub params: &'static [Ty],
    /// Mẫu kiểu trả; chỉ có nghĩa khi `dac_thu == Thuong`.
    pub ret: Ty,
    /// Chữ ký hiển thị cho LSP, gồm receiver — chép nguyên văn `PHUONG_LOI`
    /// cho các hàng đã có hover.
    pub hien_thi: &'static str,
    pub dac_thu: DacThu,
}

/// Hàng `show()` phổ quát — tách riêng **không** bỏ vào [`METHODS`] và
/// `tra()` không khớp wildcard: `tra()` còn được lower dùng để giữ lời gọi
/// động, wildcard sẽ làm `Span.show()`/record lạ lọt qua lower rồi chết ở
/// tyck bằng thông điệp khác. Tyck là nơi tiêu thụ duy nhất của hàng này.
pub const SHOW_UNIVERSAL: BuiltinMethod = BuiltinMethod {
    id: BuiltinMethodId::ShowUniversal,
    recv: RecvKind::Any,
    recv_ten: "*",
    ten: "show",
    arity: 0,
    params: &[],
    ret: crate::stdlib::Ty::Str,
    hien_thi: "*.show() -> str",
    dac_thu: DacThu::Thuong,
};

/// Tra hàng theo `(tên kiểu nhận, tên phương thức)`; `None` = không phải
/// phương thức builtin trong bảng. Lưu ý: với `chan` (tên nội bộ `"Chan"`),
/// tra theo chuỗi `"Chan"` sẽ trượt — đường chan dùng [`tra_id`].
pub fn tra(recv_ten: &str, ten: &str) -> Option<&'static BuiltinMethod> {
    METHODS
        .iter()
        .find(|m| m.recv_ten == recv_ten && m.ten == ten)
}

/// Tra hàng theo ([`RecvKind`], tên phương thức).
pub fn tra_id(kind: RecvKind, ten: &str) -> Option<&'static BuiltinMethod> {
    METHODS.iter().find(|m| m.recv == kind && m.ten == ten)
}

/// Suy kind từ `Type` (không cần TypeTable): List/Str/Map/Set/Stream/
/// Chan (`TypeRef "Chan"` 1 tham số). `Record(_)` ⇒ `None` — tên
/// `"Span"`/`"Error"` phải do caller đưa vào [`tra`] như S1.
pub fn loai_cua(ty: &Type) -> Option<RecvKind> {
    match ty {
        Type::List(_) => Some(RecvKind::List),
        Type::Str => Some(RecvKind::Str),
        Type::Map(..) => Some(RecvKind::Map),
        Type::Set(_) => Some(RecvKind::Set),
        Type::Stream(_) => Some(RecvKind::Stream),
        // **ST-814/815**: receiver Option/Result.
        Type::Opt(_) => Some(RecvKind::Option),
        Type::Result(..) => Some(RecvKind::Result),
        Type::TypeRef { name, args } if name == "Chan" && args.len() == 1 => Some(RecvKind::Chan),
        _ => None,
    }
}
