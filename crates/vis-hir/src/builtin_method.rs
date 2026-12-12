// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-516 (S1+S2, nợ #226)** — bảng khai báo phương thức builtin dùng chung
//! lower/tyck/runtime. S1 đặt 2 hàng đầu; S2 điền đủ 51 method lõi
//! (list/str/map/set/stream/chan) — bảng là **data-only** ở lát này: tyck/
//! runtime/LSP chuyển sang tra bảng ở các lát sau, handler thực thi giữ
//! nguyên. Chỉ chứa metadata tĩnh; bản thực thi runtime giữ ở `vis-runtime`
//! nên lower/tyck không cần biết `Value`/runtime.

use crate::stdlib::Ty;
use crate::ty::Type;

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
    ChanSend,
    ChanRecv,
    ChanRecvTimeout,
    ChanSendTimeout,
    ChanClose,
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

/// Bảng builtin (57 hàng: 2 hàng S1 + 55 method lõi).
pub const METHODS: &[BuiltinMethod] = &[
    BuiltinMethod {
        id: BuiltinMethodId::SpanToStr,
        recv: RecvKind::Span,
        recv_ten: "Span",
        ten: "to_str",
        arity: 0,
        params: &[],
        ret: Ty::Str,
        hien_thi: "Span.to_str(Span) -> str",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ErrorShow,
        recv: RecvKind::ErrorRec,
        recv_ten: "Error",
        ten: "show",
        arity: 0,
        params: &[],
        ret: Ty::Str,
        hien_thi: "Error.show(Error) -> str",
        dac_thu: DacThu::Thuong,
    },
    // ----- list (16) -----
    BuiltinMethod {
        id: BuiltinMethodId::ListLen,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "len",
        arity: 0,
        params: &[],
        ret: Ty::Int,
        hien_thi: "list.len(list[T]) -> int",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListGet,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "get",
        arity: 1,
        params: &[Ty::Int],
        ret: Ty::Opt(&Ty::Var(0)),
        hien_thi: "list.get(list[T], int) -> T?",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListFirst,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "first",
        arity: 0,
        params: &[],
        ret: Ty::Opt(&Ty::Var(0)),
        hien_thi: "list.first(list[T]) -> T?",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListLast,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "last",
        arity: 0,
        params: &[],
        ret: Ty::Opt(&Ty::Var(0)),
        hien_thi: "list.last(list[T]) -> T?",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListPush,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "push",
        arity: 1,
        params: &[Ty::Var(0)],
        ret: Ty::List(&Ty::Var(0)),
        hien_thi: "list.push(list[T], T) -> list[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListMap,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "map",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.map(list[T], fn(T) -> U) -> list[U]",
        dac_thu: DacThu::HamMap,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListFlatMap,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "flat_map",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.flat_map(list[T], fn(T) -> list[U]) -> list[U]",
        dac_thu: DacThu::HamMap,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListFilterMap,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "filter_map",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.filter_map(list[T], fn(T) -> U?) -> list[U]",
        dac_thu: DacThu::HamMap,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListFilter,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "filter",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.filter(list[T], fn(T) -> bool) -> list[T]",
        dac_thu: DacThu::HamLocChat,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListEnumerate,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "enumerate",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Tuple(&[Ty::Int, Ty::Var(0)])),
        hien_thi: "list.enumerate(list[T]) -> list[tuple[int, T]]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListAny,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "any",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.any(list[T], fn(T) -> bool) -> bool",
        dac_thu: DacThu::HamLocLong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListAll,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "all",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.all(list[T], fn(T) -> bool) -> bool",
        dac_thu: DacThu::HamLocLong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListFind,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "find",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.find(list[T], fn(T) -> bool) -> T?",
        dac_thu: DacThu::HamLocLong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListStream,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "stream",
        arity: 0,
        params: &[],
        ret: Ty::Stream(&Ty::Var(0)),
        hien_thi: "list.stream(list[T]) -> stream[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListEach,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "each",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.each(list[T], fn(T) -> ()) -> ()",
        dac_thu: DacThu::HamEach,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListIsEmpty,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "is_empty",
        arity: 0,
        params: &[],
        ret: Ty::Bool,
        hien_thi: "list.is_empty(list[T]) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListSum,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "sum",
        arity: 0,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "list.sum(list[T]) -> T",
        dac_thu: DacThu::SumSo,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListJoin,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "join",
        arity: 1,
        params: &[Ty::Str],
        ret: Ty::Str,
        hien_thi: "list.join(list[T], str) -> str",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ListToSet,
        recv: RecvKind::List,
        recv_ten: "list",
        ten: "to_set",
        arity: 0,
        params: &[],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "list.to_set(list[T]) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    // ----- str (7) -----
    BuiltinMethod {
        id: BuiltinMethodId::StrLen,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "len",
        arity: 0,
        params: &[],
        ret: Ty::Int,
        hien_thi: "str.len(str) -> int",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StrUpper,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "upper",
        arity: 0,
        params: &[],
        ret: Ty::Str,
        hien_thi: "str.upper(str) -> str",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StrLower,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "lower",
        arity: 0,
        params: &[],
        ret: Ty::Str,
        hien_thi: "str.lower(str) -> str",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StrIsEmpty,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "is_empty",
        arity: 0,
        params: &[],
        ret: Ty::Bool,
        hien_thi: "str.is_empty(str) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StrChars,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "chars",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Str),
        hien_thi: "str.chars(str) -> list[str]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StrContains,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "contains",
        arity: 1,
        params: &[Ty::Str],
        ret: Ty::Bool,
        hien_thi: "str.contains(str, str) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StrSplit,
        recv: RecvKind::Str,
        recv_ten: "str",
        ten: "split",
        arity: 1,
        params: &[Ty::Str],
        ret: Ty::List(&Ty::Str),
        hien_thi: "str.split(str, str) -> list[str]",
        dac_thu: DacThu::Thuong,
    },
    // ----- map (6) -----
    BuiltinMethod {
        id: BuiltinMethodId::MapLen,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "len",
        arity: 0,
        params: &[],
        ret: Ty::Int,
        hien_thi: "map.len(map[K, V]) -> int",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::MapGet,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "get",
        arity: 1,
        params: &[Ty::Var(1)],
        ret: Ty::Opt(&Ty::Var(2)),
        hien_thi: "map.get(map[K, V], K) -> V?",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::MapHas,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "has",
        arity: 1,
        params: &[Ty::Var(1)],
        ret: Ty::Bool,
        hien_thi: "map.has(map[K, V], K) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::MapIsEmpty,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "is_empty",
        arity: 0,
        params: &[],
        ret: Ty::Bool,
        hien_thi: "map.is_empty(map[K, V]) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::MapKeys,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "keys",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Var(1)),
        hien_thi: "map.keys(map[K, V]) -> list[K]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::MapValues,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "values",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Var(2)),
        hien_thi: "map.values(map[K, V]) -> list[V]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::MapEntries,
        recv: RecvKind::Map,
        recv_ten: "map",
        ten: "entries",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Tuple(&[Ty::Var(1), Ty::Var(2)])),
        hien_thi: "map.entries(map[K, V]) -> list[tuple[K, V]]",
        dac_thu: DacThu::Thuong,
    },
    // ----- set (10) -----
    BuiltinMethod {
        id: BuiltinMethodId::SetLen,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "len",
        arity: 0,
        params: &[],
        ret: Ty::Int,
        hien_thi: "set.len(set[T]) -> int",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetIsEmpty,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "is_empty",
        arity: 0,
        params: &[],
        ret: Ty::Bool,
        hien_thi: "set.is_empty(set[T]) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetHas,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "has",
        arity: 1,
        params: &[Ty::Var(0)],
        ret: Ty::Bool,
        hien_thi: "set.has(set[T], T) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetAdd,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "add",
        arity: 1,
        params: &[Ty::Var(0)],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "set.add(set[T], T) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetRemove,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "remove",
        arity: 1,
        params: &[Ty::Var(0)],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "set.remove(set[T], T) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetToList,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "to_list",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Var(0)),
        hien_thi: "set.to_list(set[T]) -> list[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetStream,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "stream",
        arity: 0,
        params: &[],
        ret: Ty::Stream(&Ty::Var(0)),
        hien_thi: "set.stream(set[T]) -> stream[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetUnion,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "union",
        arity: 1,
        params: &[Ty::Set(&Ty::Var(0))],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "set.union(set[T], set[T]) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetIntersect,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "intersect",
        arity: 1,
        params: &[Ty::Set(&Ty::Var(0))],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "set.intersect(set[T], set[T]) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetDiff,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "diff",
        arity: 1,
        params: &[Ty::Set(&Ty::Var(0))],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "set.diff(set[T], set[T]) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetSymmetricDiff,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "symmetric_diff",
        arity: 1,
        params: &[Ty::Set(&Ty::Var(0))],
        ret: Ty::Set(&Ty::Var(0)),
        hien_thi: "set.symmetric_diff(set[T], set[T]) -> set[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetIsSubset,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "is_subset",
        arity: 1,
        params: &[Ty::Set(&Ty::Var(0))],
        ret: Ty::Bool,
        hien_thi: "set.is_subset(set[T], set[T]) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::SetIsSuperset,
        recv: RecvKind::Set,
        recv_ten: "set",
        ten: "is_superset",
        arity: 1,
        params: &[Ty::Set(&Ty::Var(0))],
        ret: Ty::Bool,
        hien_thi: "set.is_superset(set[T], set[T]) -> bool",
        dac_thu: DacThu::Thuong,
    },
    // ----- stream (7) -----
    BuiltinMethod {
        id: BuiltinMethodId::StreamMap,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "map",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "stream.map(stream[T], fn(T) -> U) -> stream[U]",
        dac_thu: DacThu::HamMap,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamFilterMap,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "filter_map",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "stream.filter_map(stream[T], fn(T) -> U?) -> stream[U]",
        dac_thu: DacThu::HamMap,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamFilter,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "filter",
        arity: 1,
        params: &[],
        ret: Ty::Var(0),
        hien_thi: "stream.filter(stream[T], fn(T) -> bool) -> stream[T]",
        dac_thu: DacThu::HamLocChat,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamTake,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "take",
        arity: 1,
        params: &[Ty::Int],
        ret: Ty::Stream(&Ty::Var(0)),
        hien_thi: "stream.take(stream[T], int) -> stream[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamSkip,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "skip",
        arity: 1,
        params: &[Ty::Int],
        ret: Ty::Stream(&Ty::Var(0)),
        hien_thi: "stream.skip(stream[T], int) -> stream[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamCollect,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "collect",
        arity: 0,
        params: &[],
        ret: Ty::List(&Ty::Var(0)),
        hien_thi: "stream.collect(stream[T]) -> list[T]",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamCount,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "count",
        arity: 0,
        params: &[],
        ret: Ty::Int,
        hien_thi: "stream.count(stream[T]) -> int",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::StreamFirst,
        recv: RecvKind::Stream,
        recv_ten: "stream",
        ten: "first",
        arity: 0,
        params: &[],
        ret: Ty::Opt(&Ty::Var(0)),
        hien_thi: "stream.first(stream[T]) -> T?",
        dac_thu: DacThu::Thuong,
    },
    // ----- chan (5) -----
    BuiltinMethod {
        id: BuiltinMethodId::ChanSend,
        recv: RecvKind::Chan,
        recv_ten: "chan",
        ten: "send",
        arity: 1,
        params: &[Ty::Var(0)],
        ret: Ty::Unit,
        hien_thi: "chan.send(Chan[T], T) -> ()",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ChanRecv,
        recv: RecvKind::Chan,
        recv_ten: "chan",
        ten: "recv",
        arity: 0,
        params: &[],
        ret: Ty::Opt(&Ty::Var(0)),
        hien_thi: "chan.recv(Chan[T]) -> T?",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ChanRecvTimeout,
        recv: RecvKind::Chan,
        recv_ten: "chan",
        ten: "recv_timeout",
        arity: 1,
        params: &[Ty::Int],
        ret: Ty::Opt(&Ty::Var(0)),
        hien_thi: "chan.recv_timeout(Chan[T], int) -> T?",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ChanSendTimeout,
        recv: RecvKind::Chan,
        recv_ten: "chan",
        ten: "send_timeout",
        arity: 2,
        params: &[Ty::Int, Ty::Var(0)],
        ret: Ty::Bool,
        hien_thi: "chan.send_timeout(Chan[T], int, T) -> bool",
        dac_thu: DacThu::Thuong,
    },
    BuiltinMethod {
        id: BuiltinMethodId::ChanClose,
        recv: RecvKind::Chan,
        recv_ten: "chan",
        ten: "close",
        arity: 0,
        params: &[],
        ret: Ty::Unit,
        hien_thi: "chan.close(Chan[T]) -> ()",
        dac_thu: DacThu::Thuong,
    },
];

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
        Type::TypeRef { name, args } if name == "Chan" && args.len() == 1 => Some(RecvKind::Chan),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bang_khoa_song_anh() {
        use std::collections::HashSet;
        // 2 hàng Span/Error + 59 method lõi = 61; `show()` phổ quát nằm ở `SHOW_UNIVERSAL`
        // (không tính vào `METHODS` — docs đếm 62 gồm cả `show`).
        assert_eq!(
            METHODS.len(),
            61,
            "METHODS phải là 2 hàng nền + 59 method lõi"
        );
        let mut id_seen = HashSet::new();
        let mut pair_seen = HashSet::new();
        for m in METHODS {
            assert!(id_seen.insert(m.id), "trùng id: {:?}", m.id);
            assert!(
                pair_seen.insert((m.recv, m.ten)),
                "trùng (recv, ten): {:?} {}",
                m.recv,
                m.ten
            );
            assert_eq!(
                tra(m.recv_ten, m.ten),
                Some(m),
                "hàng tự tra chuỗi phải trúng"
            );
            assert_eq!(
                tra_id(m.recv, m.ten),
                Some(m),
                "hàng tự tra kind phải trúng"
            );
            assert!(!m.hien_thi.is_empty(), "hien_thi rỗng: {:?}", m.id);
            if m.dac_thu == DacThu::Thuong {
                assert_eq!(m.params.len(), m.arity as usize, "arity: {:?}", m.id);
            } else {
                assert!(
                    m.params.is_empty(),
                    "đặc thù phải để params rỗng: {:?}",
                    m.id
                );
            }
        }
        assert_eq!(
            tra("Span", "to_str").map(|m| m.id),
            Some(BuiltinMethodId::SpanToStr)
        );
        assert_eq!(
            tra("Error", "show").map(|m| m.id),
            Some(BuiltinMethodId::ErrorShow)
        );
        assert_eq!(
            tra_id(RecvKind::Chan, "send").map(|m| m.id),
            Some(BuiltinMethodId::ChanSend)
        );
        assert!(tra("Span", "show").is_none());
        assert!(
            tra("*", "show").is_none(),
            "SHOW_UNIVERSAL không qua tra() wildcard"
        );
        assert!(tra("Nope", "len").is_none());
    }
}
