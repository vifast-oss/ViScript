// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — `Ty`: biến kiểu trong chữ ký `std.*` + `sang_type` + `ten_bien`.
//! Tách nguyên văn khỏi `stdlib.rs` (không đổi API/hành vi).

use crate::ty::Type;

/// Một chỗ trong chữ ký `std.*` — **const-friendly** (`Copy` + `&'static Ty`, dùng được trực tiếp
/// trong `const FUNCS` nhờ promotion), **không** còn "nhận mọi kiểu" (VD-99 (1)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    Int,
    Str,
    /// **ST-1297 (VD-952)** — đối số đường dẫn nhận `str` **hoặc** `path` (`PathLike = str | path`).
    /// Hệ kiểu tĩnh không có union nên `sang_type` hạ an toàn về `{error}` như callback; tyck
    /// kiểm tĩnh riêng (`kiem_std`) chỉ chấp nhận `Type::Str`/`Type::Path`/`Type::Error`, runtime
    /// nhận `Value::Str`/`Value::Path`. Không dùng cho tham số chuỗi thường.
    PathLike,
    /// **ST-1304 (VD-952)** — danh sách phần tử `str` **hoặc** `path` cho `path.join_all`.
    /// Hệ kiểu tĩnh không có union nên `sang_type` hạ về `Type::Error`; tyck/runtime kiểm riêng.
    ListPathLike,
    Bool,
    /// **Sóng 131 (VD-528)** — kiểu `bytes` thật (`Value::Bytes`, `Type::Bytes`).
    Bytes,
    /// **Sóng 132 (VD-529)** — `bool?` (`json.as_bool`).
    OptBool,
    /// **Sóng 132 (VD-529)** — `Json?` (`json.get_path`).
    OptJson,
    /// **Sóng 132 (VD-529)** — `list[Json]?` (`json.as_list`).
    OptListJson,
    /// **Sóng 132 (VD-529)** — `map[str, Json]?` (`json.as_map`).
    OptMapStrJson,
    /// **VD-270 (list-mean)** — `float` vô hướng: phần tử của tham số `list[float]` cho
    /// `std.list.mean`. Trước VD này `Ty` chưa có biến thể `float` vì chưa hàm `std.*` nào
    /// **nhận** float (chỉ có `float?` ở vị trí **trả**).
    Float,
    /// **Sóng 117 (VD-514)** — `list[int]` cho `std.base64.encode`/`decode`.
    ListInt,
    ListStr,
    /// Khoá của `list.sort_by`: `fn(T) -> int` **hoặc** `fn(T) -> str` (ST-56) — **ngoại lệ có ghi**
    /// duy nhất (VD-94 (3)/VD-99 (5)): lambda chưa chú thích là `{error}`, `Type` không có union.
    FnKhoa,
    /// **Sóng 144 (VD-542)** — `fn(T) -> str` cho `list.group_by`; lambda chưa chú thích ⇒
    /// `Type::Error`, tầng chạy kiểm khoá `str` (cùng chính sách `FnKhoa`).
    FnStr,
    /// **Sóng 144 (VD-542)** — `fn(T) -> bool` cho `list.partition`; tầng chạy kiểm kiểu trả.
    FnBool,
    /// **Sóng 154 (VD-552)** — `fn(U, T) -> U` cho `list.reduce`; hạ `Type::Error` như
    /// `FnKhoa`, tầng chạy kiểm (lambda chưa chú thích).
    Fn2,
    /// **Sóng 156 (VD-554)** — `fn(K, V) -> bool` cho `map.filter`; hạ `Type::Error`,
    /// tầng chạy kiểm kiểu trả như `FnBool`.
    Fn2Bool,
    /// `Result[str, str]` — ST-33 (`std.fs.read`, `std.fs.list` lỗi trả `str`).
    ResultStrStr,
    /// `Result[(), str]` — ST-33 (`std.fs.write`).
    ResultUnitStr,
    /// `Result[list[str], str]` — ST-33 (`std.fs.list`).
    ResultListStrStr,
    /// `Result[list[str], Error]` — **ST-1380 (ADR-039/ADR-041)** (`shell.split_posix`/
    /// `shell.split_windows`). Cùng lớp dữ liệu với `ResultListStrStr` nhưng nêu đúng `Error`
    /// theo mẫu `ResultStrErr`/`ResultIntErr` (tên cũ `ResultListStrStr` thuộc thời lỗi `str`).
    ResultListStrErr,
    /// `Result[map[str, {error}], Error]` — ST-109 (`http.head`): map có `status` (int) + `headers`
    /// (map), nên value để `{error}` (động, không ép sai kiểu). **VD-222**: lỗi → bản ghi dựng sẵn `Error`.
    ResultHead,
    /// **Sóng 119 (VD-516)** — `HttpResp`: map `{status:int, headers:map[str,str], body:str}`.
    /// Biểu diễn dưới là map (không thêm `RecId`) để không đụng `Value` 32 B / bảng record dựng sẵn.
    HttpResp,
    /// **ST-1482 (0.17-1/VD-1058)** — `HttpRespBytes`: map
    /// `{status:int, headers:map[str,str], body:bytes}` cho `http.request_bytes*`.
    HttpRespBytes,
    /// **ST-840 (ADR-019 H1)** — `HttpHeadResp`: danh nghĩa cho map `{status:int, headers:map[str,str]}`
    /// của `http.head`/`http.head_timeout`; hạ về `Type::Map(Str, Error)` như `HttpResp`,
    /// chỉ đổi **kiểu hiển thị** để hết rò `{error}`.
    HttpHeadResp,
    /// `Result[HttpResp, Error]` — kiểu trả `std.http.request`/`get_resp`/`post`/…
    ResultHttpRespErr,
    /// **ST-1482 (0.17-1/VD-1058)** — `Result[HttpRespBytes, Error]` cho
    /// `http.request_bytes`/`http.request_bytes_timeout`.
    ResultHttpRespBytesErr,
    /// **ST-732a (ADR-018/VD-765)** — yêu cầu HTTP server:
    /// map `{method, path, query, headers, body}` (đồng nhất map nên hạ như `HttpResp`).
    HttpReq,
    /// **ST-732a** — handler `fn(HttpReq) -> HttpResp`; hạ `Type::Error` (tầng chạy kiểm như
    /// `FnKhoa`/`Fn2`).
    FnHttpReqResp,
    /// **ST-876 (VD-900)** — callback `fn() -> Result[T, Error]` của `sqlite.transaction`; hạ
    /// `Type::Error` (tầng chạy kiểm như các callback khác).
    FnResult,
    /// **ST-876 (VD-900)** — `Result[T, Error]` trả bởi `sqlite.transaction` (T buộc từ callback).
    ResultVarErr,
    /// **ST-1376 (0.13-4d, ADR-039)** — `Result[list[T], Error]` trả bởi `std/coll`
    /// (`sorted_insert`/`sorted_remove`/`merge_sorted`); `T` buộc từ đối số `list[T]`.
    ResultListVarErr,
    /// Bản ghi dựng sẵn `Error` (VD-222 điểm 2–3) — `RecId(0)` trong mọi bảng.
    Error,
    /// Enum dựng sẵn `Json` (VD-222 điểm 4) — `EnumId(0)` trong mọi bảng.
    Json,
    /// `Result[Json, Error]` — chữ ký `std.json.decode` (VD-222 điểm 4; VD-187 dòng buộc).
    ResultJsonErr,
    /// **VD-612 (ST-519a)** — `Result[list[Json], Error]` cho `std.json.decode_lines` (NDJSON).
    ResultListJsonErr,
    /// **VD-614 (ST-521c)** — `Result[bytes, Error]` cho `std.bytes.from_list`.
    ResultBytesErr,
    /// **VD-241 (Gate 1)** — enum `SqlValue` của module `std.sqlite` (`EnumId(1)`); **thuộc module**,
    /// không phải prelude toàn cục (hạ gate).
    SqlValue,
    /// **VD-241 (Gate 1)** — bản ghi `RowSet` của module `std.sqlite` (`RecId(1)`): `columns`
    /// + `rows`.
    RowSet,
    /// **VD-241 (Gate 1)** — `Result[int, Error]` (`std.sqlite.execute`).
    ResultIntErr,
    /// **VD-270 (sqlite-journal-mode)** — `Result[str, Error]` (`std.sqlite.journal_mode`).
    /// `ResultStrStr` cũng hạ ra **cùng** kiểu (`str` + bản ghi `Error` từ VD-222), nhưng tên cũ
    /// thuộc thời `Result[str, str]` (ST-33); biến thể này nêu **đúng** lớp lỗi `Error` theo mẫu
    /// `ResultIntErr`, không ép kiểu gần đúng.
    ResultStrErr,
    /// **VD-241 (Gate 1)** — `Result[bool, Error]` (`std.sqlite.in_transaction`,
    /// `std.sqlite.table_exists`, `std.sqlite.index_exists` — VD-270).
    ResultBoolErr,
    /// **VD-241 (Gate 1)** — `Result[RowSet, Error]` (`std.sqlite.query`).
    ResultRowSetErr,
    /// **VD-270 (sqlite-database-list)** — `list[RowSet]`: mỗi phần tử là **một** `RowSet` của
    /// một hàng `PRAGMA database_list`. `Ty` chưa có `list[RowSet]` cụ thể (chỉ `List(&Ty)` với
    /// `ten()` chung là `"list"`), nên giữ biến riêng để chữ ký/tên hiển thị đúng lớp phần tử.
    ListRowSet,
    /// **VD-270 (sqlite-database-list)** — `Result[list[RowSet], Error]`
    /// (`std.sqlite.database_list`). Theo mẫu [`Ty::ResultRowSetErr`]: giữ đúng cả lớp `list` lẫn
    /// lớp `Result`.
    ResultListRowSetErr,
    /// **ST-873 (VD-896)** — bản ghi dựng sẵn `ProcOut { code: int, stdout: str, stderr: str }`
    /// (`RecId(3)` sau `Error`/`RowSet`/`Span`), trả bởi `proc.run_out`/`run_with_out`.
    ProcOut,
    /// **ST-873 (VD-896)** — `Result[ProcOut, Error]`.
    ResultProcOutErr,
    /// **ST-1706 (v0.91.0, VD-1207)** — bản ghi dựng sẵn `Decimal { mantissa: int, scale: int }`
    /// (`RecId(4)` sau `ProcOut`): số thập phân chính xác `mantissa / 10^scale` (scale 0..=18).
    Decimal,
    /// **ST-1706 (v0.91.0, VD-1207)** — `Result[Decimal, Error]`.
    ResultDecimalErr,
    /// **ST-1707 (v0.91.0, VD-1208)** — bản ghi dựng sẵn
    /// `MultipartPart { name: str, filename: str, content_type: str, body: bytes }` (`RecId(5)`).
    MultipartPart,
    /// **ST-1707 (v0.91.0, VD-1208)** — `list[MultipartPart]`.
    ListMultipartPart,
    /// **ST-1707 (v0.91.0, VD-1208)** — `Result[list[MultipartPart], Error]`.
    ResultListMultipartPartErr,
    /// **ST-874 (VD-898)** — `Result[stream[str], Error]` (`fs.read_lines_stream`).
    ResultStreamStrErr,
    /// **ST-874 (VD-898)** — `Result[stream[list[str]], Error]` (`csv.stream`).
    ResultStreamListStrErr,
    /// **ST-874 (VD-898)** — `Result[stream[Json], Error]` (`json.decode_lines_stream`).
    ResultStreamJsonErr,
    /// **Sóng 123 (VD-520)** — `Result[list[list[str]], Error]` (`std.csv.parse`).
    /// Biểu diễn dưới là `list[list[str]]`; thêm biến riêng để tên hiển thị đúng lớp.
    ResultListListStrErr,
    /// **ST-1449 (0.16-2, VD-1043)** — `Result[list[map[str, str]], Error]` (`http.parse_multipart`).
    /// Mỗi phần multipart là map `{name, filename, content_type, body}` (đều `str`).
    ResultListMapStrStrErr,
    /// **Sóng 125 (VD-522)** — `Result[map[str, str], Error]` (`std.url.parse`).
    ResultMapStrErr,
    /// **ST-731a (VD-765)** — `Result[map[str, int], Error]` (`std.time.parts`).
    ResultMapStrIntErr,
    // ----- ST-1393 (0.14-1, VD-1010): kiểu thời gian hạng nhất -----
    Instant,
    DateTime,
    TimeZone,
    ZonedDateTime,
    PlainDate,
    PlainTime,
    PlainDateTime,
    ResultInstantErr,
    ResultDateTimeErr,
    ResultTimeZoneErr,
    ResultZonedDateTimeErr,
    ResultPlainDateErr,
    ResultPlainTimeErr,
    ResultPlainDateTimeErr,
    /// **ST-1424 (0.15-2B)**: `Result[Semaphore, Error]` cho `sync.semaphore_new`.
    ResultSemaphoreErr,
    /// **ST-1418 (0.15-2B)**: kiểu handle đồng bộ (TypeRef mờ, không `Eq/Ord/Hash/Default`/khoá map).
    AtomicInt,
    AtomicBool,
    Mutex,
    RwLock,
    Once,
    WaitGroup,
    Semaphore,
    /// **VD-267** — `never`: kiểu của biểu thức **không bao giờ cho giá trị** (`panic(…)`).
    /// Chỉ dùng cho chữ ký builtin trần ([`crate::stdlib::BUILTIN_FUNCS`]); `std.*` chưa có hàm nào
    /// trả `never`.
    Never,
    /// **VD-270 (strfind)** — `int?` = `Option[int]`: kiểu trả của `std.str.find`/`rfind`
    /// (vị trí **scalar** Unicode, không khớp ⇒ `None`).
    OptInt,
    /// **VD-270 (fsbytes)** — `Result[list[int], Error]`: kiểu trả của `std.fs.read_bytes`
    /// (mỗi phần tử là một byte `0..=255`).
    ResultListIntErr,
    /// **VD-270 (strstrip)** — `str?` = `Option[str]`: kiểu trả của `std.str.strip_prefix`/
    /// `strip_suffix` (phần còn lại khi khớp; không khớp ⇒ `None`). `Ty` không có biến thể
    /// `Opt` tổng quát, nên giữ biến riêng theo đúng mẫu `OptInt`.
    OptStr,
    /// **VD-270 (parse-float)** — `float?` = `Option[float]`: kiểu trả của `std.str.parse_float`
    /// (chuỗi sai cú pháp/không hữu hạn/tràn ⇒ `None`). Cùng lý do `OptInt`/`OptStr`: `Ty`
    /// không có biến thể `Opt` tổng quát, nên giữ biến riêng theo đúng mẫu.
    OptFloat,
    /// **VD-270 (split-once)** — `list[str]?` = `Option[list[str]]`: kiểu trả của
    /// `std.str.split_once` (tách tại **lần xuất hiện đầu** của `sep` ⇒ `Some` đúng **2** phần;
    /// không khớp ⇒ `None`). Cùng lý do `OptStr`/`OptFloat`: `Ty` không có biến thể `Opt` tổng
    /// quát, nên giữ biến riêng; **không** tái dùng `ListStr` (mất lớp `Option`) hay `OptStr`
    /// (Option của `str`, không phải danh sách).
    OptListStr,
    /// **VD-270 (sqlite-schema-sql)** — `Result[str?, Error]` = `Result[Option[str], Error]`:
    /// kiểu trả của `std.sqlite.schema_sql` (đối tượng không tồn tại hoặc `sql` NULL ⇒ `Ok(None)`).
    /// Không tái dùng `ResultStrStr` (đó là `Result[str, Error]`, không có lớp `Option`) và
    /// `OptStr` (đó là `str?` trần, không có `Result`): `Ty` không có biến thể `Result`/`Opt`
    /// tổng quát, nên giữ một biến **chính xác** theo mẫu `OptStr`/`ResultIntErr` thay vì ép
    /// kiểu gần đúng làm mất lớp `Option` hoặc lớp lỗi.
    ResultOptStrErr,
    /// **Sóng 139 (VD-537)** — `Result[list[str?], Error]`: `regex.captures` (nhóm bắt;
    /// nhóm không tham gia ⇒ `None`, không khớp ⇒ list rỗng).
    ResultListOptStrErr,
    /// **Sóng 139 (VD-537)** — `Result[list[list[str?]], Error]`: `regex.captures_all`.
    ResultListListOptStrErr,
    /// **Biến kiểu** (VD-99 (1)): `0=T`, `1=K`, `2=V` — **thay** `Ty::Any` (đã xoá).
    Var(u8),
    /// `list[T]` — phần tử là biến kiểu (hoặc kiểu lồng, vd `list[list[T]]`).
    List(&'static Ty),
    /// `map[K, V]`.
    Map(&'static Ty, &'static Ty),
    /// **ST-516 S2** — `T?` tổng quát (ret của `get/first/find/recv…`). Chỉ dùng trong
    /// chữ ký method lõi (`builtin_method`); registry `std.*` giữ nguyên các biến thể
    /// cụ thể (`OptInt`…) ở lát này.
    Opt(&'static Ty),
    /// `set[T]` (method lõi `set.*`).
    Set(&'static Ty),
    /// `stream[T]` (method lõi `stream.*` / ret của `*.stream()`).
    Stream(&'static Ty),
    /// `tuple[…]` — hạ thành `TypeRef{name:"tuple"}` như mã hoá hiện hành ở tyck
    /// (`goi.rs:401-404`); **không** thêm `Type::Tuple`.
    Tuple(&'static [Ty]),
    /// `()` — ret của `chan.send/close`, `list.each`.
    Unit,
}

impl Ty {
    /// Kiểu tĩnh **tương ứng** — **tổng** (không `Option`; thay `kieu()` cũ). `Var(i)` hạ thành
    /// `Type::TypeRef` tên `T`/`K`/`V` (tái dùng `TypeRef` — `hop_nhat` đã coi tên trong `gens` là
    /// biến kiểu; **không** thêm `Type::Param`).
    pub fn sang_type(self) -> Type {
        match self {
            Ty::Int => Type::Int,
            Ty::Str => Type::Str,
            // **ST-1297 (VD-952)** — union nội bộ `str | path`: hạ an toàn về `{error}` (tyck tự
            // kiểm ở nhánh `Ty::PathLike` của `kiem_std`, runtime kiểm `Value::Str | Value::Path`).
            Ty::PathLike => Type::Error,
            Ty::ListPathLike => Type::Error,
            Ty::Bool => Type::Bool,
            Ty::Bytes => Type::Bytes,
            Ty::OptBool => Type::Opt(Box::new(Type::Bool)),
            Ty::OptJson => Type::Opt(Box::new(Type::Enum(crate::ty::EnumId(0)))),
            Ty::OptListJson => Type::Opt(Box::new(Type::List(Box::new(Type::Enum(
                crate::ty::EnumId(0),
            ))))),
            Ty::OptMapStrJson => Type::Opt(Box::new(Type::Map(
                Box::new(Type::Str),
                Box::new(Type::Enum(crate::ty::EnumId(0))),
            ))),
            // **VD-270 (list-mean)** — phần tử `list[float]` là `float` thật.
            Ty::Float => Type::Float,
            Ty::ListInt => Type::List(Box::new(Type::Int)),
            Ty::ListStr => Type::List(Box::new(Type::Str)),
            // **VD-222 (điểm 2–3)**: mọi lỗi chuẩn **bản ghi dựng sẵn `Error`** (`RecId(0)` —
            // dựng sẵn chốn đẩy vào bảng trước item đầu tiên, id `0` ổn định).
            Ty::Error => Type::Record(crate::ty::RecId(0)),
            Ty::Json => Type::Enum(crate::ty::EnumId(0)),
            // **VD-241 (Gate 1)** — `SqlValue` `EnumId(1)` / `RowSet` `RecId(1)` (thứ tự dựng ở
            // `lower`: Json=0, SqlValue=1; Error=0, RowSet=1 — id ổn định).
            Ty::SqlValue => Type::Enum(crate::ty::EnumId(1)),
            Ty::RowSet => Type::Record(crate::ty::RecId(1)),
            Ty::ResultIntErr => {
                Type::Result(Box::new(Type::Int), Box::new(Self::Error.sang_type()))
            }
            // **VD-270 (sqlite-journal-mode)** — `Result[str, Error]`: `str` + bản ghi `Error`.
            Ty::ResultStrErr => {
                Type::Result(Box::new(Type::Str), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultBoolErr => {
                Type::Result(Box::new(Type::Bool), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultRowSetErr => Type::Result(
                Box::new(Ty::RowSet.sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            // **VD-270 (sqlite-database-list)** — `list[RowSet]`: `RowSet` là bản ghi dựng sẵn
            // `RecId(1)`, giữ đúng lớp danh sách.
            Ty::ListRowSet => Type::List(Box::new(Type::Record(crate::ty::RecId(1)))),
            // **VD-270 (sqlite-database-list)** — `Result[list[RowSet], Error]`.
            Ty::ResultListRowSetErr => Type::Result(
                Box::new(Ty::ListRowSet.sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-873 (VD-896)** — bản ghi dựng sẵn `ProcOut` (`RecId(3)` sau Error/RowSet/Span).
            Ty::ProcOut => Type::Record(crate::ty::RecId(3)),
            Ty::ResultProcOutErr => Type::Result(
                Box::new(Ty::ProcOut.sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-1706 (v0.91.0, VD-1207)** — bản ghi `Decimal` (`RecId(4)`).
            Ty::Decimal => Type::Record(crate::ty::RecId(4)),
            Ty::ResultDecimalErr => Type::Result(
                Box::new(Ty::Decimal.sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-1707 (v0.91.0, VD-1208)** — bản ghi `MultipartPart` (`RecId(5)`).
            Ty::MultipartPart => Type::Record(crate::ty::RecId(5)),
            Ty::ListMultipartPart => Type::List(Box::new(Ty::MultipartPart.sang_type())),
            Ty::ResultListMultipartPartErr => Type::Result(
                Box::new(Ty::ListMultipartPart.sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultStreamStrErr => Type::Result(
                Box::new(Type::Stream(Box::new(Type::Str))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultStreamListStrErr => Type::Result(
                Box::new(Type::Stream(Box::new(Type::List(Box::new(Type::Str))))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultStreamJsonErr => Type::Result(
                Box::new(Type::Stream(Box::new(Type::Enum(crate::ty::EnumId(0))))),
                Box::new(Self::Error.sang_type()),
            ),
            // **Sóng 123 (VD-520)** — `Result[list[list[str]], Error]` (`std.csv.parse`).
            Ty::ResultListListStrErr => Type::Result(
                Box::new(Type::List(Box::new(Type::List(Box::new(Type::Str))))),
                Box::new(Self::Error.sang_type()),
            ),
            // **Sóng 125 (VD-522)** — `Result[map[str, str], Error]` (`std.url.parse`).
            Ty::ResultMapStrErr => Type::Result(
                Box::new(Type::Map(Box::new(Type::Str), Box::new(Type::Str))),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-1449** — `Result[list[map[str, str]], Error]` (`http.parse_multipart`).
            Ty::ResultListMapStrStrErr => Type::Result(
                Box::new(Type::List(Box::new(Type::Map(
                    Box::new(Type::Str),
                    Box::new(Type::Str),
                )))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultMapStrIntErr => Type::Result(
                Box::new(Type::Map(Box::new(Type::Str), Box::new(Type::Int))),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-1393** — kiểu thời gian hạng nhất + Result tương ứng.
            Ty::Instant => Type::Instant,
            Ty::DateTime => Type::DateTime,
            Ty::TimeZone => Type::TimeZone,
            Ty::ZonedDateTime => Type::ZonedDateTime,
            Ty::PlainDate => Type::PlainDate,
            Ty::PlainTime => Type::PlainTime,
            Ty::PlainDateTime => Type::PlainDateTime,
            Ty::ResultInstantErr => {
                Type::Result(Box::new(Type::Instant), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultDateTimeErr => {
                Type::Result(Box::new(Type::DateTime), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultTimeZoneErr => {
                Type::Result(Box::new(Type::TimeZone), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultZonedDateTimeErr => Type::Result(
                Box::new(Type::ZonedDateTime),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultPlainDateErr => {
                Type::Result(Box::new(Type::PlainDate), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultPlainTimeErr => {
                Type::Result(Box::new(Type::PlainTime), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultPlainDateTimeErr => Type::Result(
                Box::new(Type::PlainDateTime),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::AtomicInt => Type::TypeRef {
                name: "AtomicInt".into(),
                args: Vec::new(),
            },
            Ty::AtomicBool => Type::TypeRef {
                name: "AtomicBool".into(),
                args: Vec::new(),
            },
            Ty::Mutex => Type::TypeRef {
                name: "Mutex".into(),
                args: Vec::new(),
            },
            Ty::RwLock => Type::TypeRef {
                name: "RwLock".into(),
                args: Vec::new(),
            },
            Ty::Once => Type::TypeRef {
                name: "Once".into(),
                args: Vec::new(),
            },
            Ty::WaitGroup => Type::TypeRef {
                name: "WaitGroup".into(),
                args: Vec::new(),
            },
            Ty::Semaphore => Type::TypeRef {
                name: "Semaphore".into(),
                args: Vec::new(),
            },
            Ty::ResultSemaphoreErr => Type::Result(
                Box::new(Type::TypeRef {
                    name: "Semaphore".into(),
                    args: Vec::new(),
                }),
                Box::new(Self::Error.sang_type()),
            ),
            // **VD-267** — `panic(…)` phân kỳ: kiểu `never` (khớp mọi kiểu đích ở `coerce`).
            Ty::Never => Type::Never,
            // **VD-270 (strfind)** — `int?` là `Option[int]` thật (không phải `{error}`).
            Ty::OptInt => Type::Opt(Box::new(Type::Int)),
            // **VD-270 (fsbytes)** — `list[int]` (mỗi phần tử là byte `0..=255`).
            Ty::ResultListIntErr => Type::Result(
                Box::new(Type::List(Box::new(Type::Int))),
                Box::new(Self::Error.sang_type()),
            ),
            // **VD-270 (strstrip)** — `str?` là `Option[str]` thật.
            Ty::OptStr => Type::Opt(Box::new(Type::Str)),
            // **VD-270 (parse-float)** — `float?` là `Option[float]` thật.
            Ty::OptFloat => Type::Opt(Box::new(Type::Float)),
            // **VD-270 (split-once)** — `list[str]?` là `Option[list[str]]` thật.
            Ty::OptListStr => Type::Opt(Box::new(Type::List(Box::new(Type::Str)))),
            // **VD-270 (sqlite-schema-sql)** — `Result[Option[str], Error]`: giữ đúng cả hai lớp.
            Ty::ResultOptStrErr => Type::Result(
                Box::new(Type::Opt(Box::new(Type::Str))),
                Box::new(Self::Error.sang_type()),
            ),
            // **Sóng 139 (VD-537)** — `Result[list[str?], Error]` / `list[list[str?]]`.
            Ty::ResultListOptStrErr => Type::Result(
                Box::new(Type::List(Box::new(Type::Opt(Box::new(Type::Str))))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultListListOptStrErr => Type::Result(
                Box::new(Type::List(Box::new(Type::List(Box::new(Type::Opt(
                    Box::new(Type::Str),
                )))))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultJsonErr => Type::Result(
                Box::new(Type::Enum(crate::ty::EnumId(0))),
                Box::new(Type::Record(crate::ty::RecId(0))),
            ),
            Ty::ResultListJsonErr => Type::Result(
                Box::new(Type::List(Box::new(Type::Enum(crate::ty::EnumId(0))))),
                Box::new(Type::Record(crate::ty::RecId(0))),
            ),
            // **VD-614 (ST-521c)** — `Result[bytes, Error]`.
            Ty::ResultBytesErr => Type::Result(
                Box::new(Type::Bytes),
                Box::new(Type::Record(crate::ty::RecId(0))),
            ),
            Ty::ResultStrStr => {
                Type::Result(Box::new(Type::Str), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultUnitStr => {
                Type::Result(Box::new(Type::Unit), Box::new(Self::Error.sang_type()))
            }
            Ty::ResultListStrStr => Type::Result(
                Box::new(Type::List(Box::new(Type::Str))),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-1380** — `Result[list[str], Error]` (`shell.split_*`).
            Ty::ResultListStrErr => Type::Result(
                Box::new(Type::List(Box::new(Type::Str))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::ResultHead => Type::Result(
                Box::new(Self::HttpHeadResp.sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::HttpResp | Ty::HttpRespBytes | Ty::HttpHeadResp => {
                Type::Map(Box::new(Type::Str), Box::new(Type::Error))
            }
            Ty::HttpReq => Type::Map(Box::new(Type::Str), Box::new(Type::Error)),
            Ty::ResultHttpRespErr | Ty::ResultHttpRespBytesErr => Type::Result(
                Box::new(Type::Map(Box::new(Type::Str), Box::new(Type::Error))),
                Box::new(Self::Error.sang_type()),
            ),
            Ty::Var(i) => Type::TypeRef {
                name: ten_bien(i).to_string(),
                args: Vec::new(),
            },
            Ty::List(t) => Type::List(Box::new(t.sang_type())),
            Ty::Map(k, v) => Type::Map(Box::new(k.sang_type()), Box::new(v.sang_type())),
            Ty::Opt(t) => Type::Opt(Box::new(t.sang_type())),
            Ty::Set(t) => Type::Set(Box::new(t.sang_type())),
            Ty::Stream(t) => Type::Stream(Box::new(t.sang_type())),
            Ty::Tuple(ts) => Type::TypeRef {
                name: "tuple".into(),
                args: ts.iter().map(|t| t.sang_type()).collect(),
            },
            Ty::Unit => Type::Unit,
            // Closure chưa suy kiểu hai chiều (VS0 nợ, xem JOURNAL ST-26) ⇒ vẫn **không** kiểm tĩnh
            // ở tyck; tầng chạy kiểm "gọi được" và "khoá trả `int` **hoặc** `str`" (VS0501, ST-56).
            Ty::FnKhoa
            | Ty::FnStr
            | Ty::FnBool
            | Ty::Fn2
            | Ty::Fn2Bool
            | Ty::FnHttpReqResp
            | Ty::FnResult => Type::Error,
            Ty::ResultVarErr => Type::Result(
                Box::new(Self::Var(0).sang_type()),
                Box::new(Self::Error.sang_type()),
            ),
            // **ST-1376 (0.13-4d, ADR-039)** — `Result[list[T], Error]`.
            Ty::ResultListVarErr => Type::Result(
                Box::new(Type::List(Box::new(Self::Var(0).sang_type()))),
                Box::new(Self::Error.sang_type()),
            ),
        }
    }

    /// Tên hiển thị trong chẩn đoán.
    pub fn ten(self) -> &'static str {
        match self {
            Ty::Int => "int",
            Ty::Str => "str",
            Ty::PathLike => "str | path",
            Ty::ListPathLike => "list[str | path]",
            Ty::Bool => "bool",
            Ty::Bytes => "bytes",
            Ty::OptBool => "bool?",
            Ty::OptJson => "Json?",
            Ty::OptListJson => "list[Json]?",
            Ty::OptMapStrJson => "map[str, Json]?",
            // **VD-270 (list-mean)**
            Ty::Float => "float",
            Ty::ListInt => "list[int]",
            Ty::ListStr => "list[str]",
            // ST-56: khoá nhận **cả** `str` ⇒ tên hiển thị nói đúng hợp đồng mới.
            Ty::FnKhoa => "fn(T) -> int | str",
            Ty::FnStr => "fn(T) -> str",
            Ty::FnBool => "fn(T) -> bool",
            Ty::Fn2 => "fn(U, T) -> U",
            Ty::Fn2Bool => "fn(K, V) -> bool",
            Ty::Error => "Error",
            Ty::Json => "Json",
            Ty::ResultJsonErr => "Result[Json, Error]",
            Ty::ResultListJsonErr => "Result[list[Json], Error]",
            // **VD-614 (ST-521c)**
            Ty::ResultBytesErr => "Result[bytes, Error]",
            // **VD-241 (Gate 1)**
            Ty::SqlValue => "SqlValue",
            Ty::RowSet => "RowSet",
            Ty::ResultIntErr => "Result[int, Error]",
            // **VD-270 (sqlite-journal-mode)**
            Ty::ResultStrErr => "Result[str, Error]",
            Ty::ResultBoolErr => "Result[bool, Error]",
            Ty::ResultRowSetErr => "Result[RowSet, Error]",
            // **VD-270 (sqlite-database-list)**
            Ty::ListRowSet => "list[RowSet]",
            Ty::ResultListRowSetErr => "Result[list[RowSet], Error]",
            // **ST-873 (VD-896)**
            Ty::ProcOut => "ProcOut",
            Ty::ResultProcOutErr => "Result[ProcOut, Error]",
            Ty::Decimal => "Decimal",
            Ty::ResultDecimalErr => "Result[Decimal, Error]",
            Ty::MultipartPart => "MultipartPart",
            Ty::ListMultipartPart => "list[MultipartPart]",
            Ty::ResultListMultipartPartErr => "Result[list[MultipartPart], Error]",
            Ty::ResultStreamStrErr => "Result[stream[str], Error]",
            Ty::ResultStreamListStrErr => "Result[stream[list[str]], Error]",
            Ty::ResultStreamJsonErr => "Result[stream[Json], Error]",
            Ty::ResultListListStrErr => "Result[list[list[str]], Error]",
            Ty::ResultMapStrErr => "Result[map[str, str], Error]",
            Ty::ResultMapStrIntErr => "Result[map[str, int], Error]",
            Ty::ResultListMapStrStrErr => "Result[list[map[str, str]], Error]",
            // **ST-1393**
            Ty::Instant => "Instant",
            Ty::DateTime => "DateTime",
            Ty::TimeZone => "TimeZone",
            Ty::ZonedDateTime => "ZonedDateTime",
            Ty::PlainDate => "PlainDate",
            Ty::PlainTime => "PlainTime",
            Ty::PlainDateTime => "PlainDateTime",
            Ty::ResultInstantErr => "Result[Instant, Error]",
            Ty::ResultDateTimeErr => "Result[DateTime, Error]",
            Ty::ResultTimeZoneErr => "Result[TimeZone, Error]",
            Ty::ResultZonedDateTimeErr => "Result[ZonedDateTime, Error]",
            Ty::ResultPlainDateErr => "Result[PlainDate, Error]",
            Ty::ResultPlainTimeErr => "Result[PlainTime, Error]",
            Ty::ResultPlainDateTimeErr => "Result[PlainDateTime, Error]",
            Ty::AtomicInt => "AtomicInt",
            Ty::AtomicBool => "AtomicBool",
            Ty::Mutex => "Mutex",
            Ty::RwLock => "RwLock",
            Ty::Once => "Once",
            Ty::WaitGroup => "WaitGroup",
            Ty::Semaphore => "Semaphore",
            Ty::ResultSemaphoreErr => "Result[Semaphore, Error]",
            // **VD-267**
            Ty::Never => "never",
            // **VD-270 (strfind)**
            Ty::OptInt => "int?",
            // **VD-270 (fsbytes)**
            Ty::ResultListIntErr => "Result[list[int], Error]",
            // **VD-270 (strstrip)**
            Ty::OptStr => "str?",
            // **VD-270 (parse-float)**
            Ty::OptFloat => "float?",
            // **VD-270 (split-once)**
            Ty::OptListStr => "list[str]?",
            // **VD-270 (sqlite-schema-sql)**
            Ty::ResultOptStrErr => "Result[str?, Error]",
            // **Sóng 139 (VD-537)**
            Ty::ResultListOptStrErr => "Result[list[str?], Error]",
            Ty::ResultListListOptStrErr => "Result[list[list[str?]], Error]",
            // **VD-222**: lỗi → bản ghi dựng sẵn `Error` (trước 18/11: `str`).
            Ty::ResultStrStr => "Result[str, Error]",
            Ty::ResultUnitStr => "Result[(), Error]",
            Ty::ResultListStrStr => "Result[list[str], Error]",
            // **ST-1380** — `Result[list[str], Error]` (`shell.split_*`).
            Ty::ResultListStrErr => "Result[list[str], Error]",
            Ty::ResultHead => "Result[HttpHeadResp, Error]",
            Ty::HttpResp => "HttpResp",
            Ty::HttpRespBytes => "HttpRespBytes",
            Ty::HttpHeadResp => "HttpHeadResp",
            Ty::ResultHttpRespErr => "Result[HttpResp, Error]",
            Ty::ResultHttpRespBytesErr => "Result[HttpRespBytes, Error]",
            Ty::HttpReq => "HttpReq",
            Ty::FnHttpReqResp => "fn(HttpReq) -> HttpResp",
            Ty::FnResult => "fn() -> Result[T, Error]",
            Ty::ResultVarErr => "Result[T, Error]",
            Ty::ResultListVarErr => "Result[list[T], Error]",
            Ty::Var(_) => "biến kiểu",
            Ty::List(_) => "list",
            // **ST-516 S2**: tên thô cho biến thể mới — **không** dùng để in chữ ký
            // method lõi (tyck in từ `Type` đã hạ, LSP dùng `hien_thi` của bảng).
            Ty::Opt(_) => "?",
            Ty::Set(_) => "set",
            Ty::Stream(_) => "stream",
            Ty::Tuple(_) => "tuple",
            Ty::Unit => "()",
            Ty::Map(..) => "map",
        }
    }
}

/// Tên biến kiểu theo chỉ số: `0=T`, `1=K`, `2=V` (VD-99 (1)); ngoài phạm vi ⇒ `T` (không panic).
/// **ST-710 (VD-761)** — in một `Ty` theo cú pháp người dùng (`list[str]`, `Result[Json, Error]`,
/// `tuple[K, V]`…). Nguồn **duy nhất** cho `agent/API-STD.txt` (test đóng băng) và `vis repl :doc`.
pub fn ten_ty(t: &Ty) -> String {
    match t {
        Ty::Int => "int".to_string(),
        Ty::Str => "str".to_string(),
        Ty::PathLike => "str | path".to_string(),
        Ty::ListPathLike => "list[str | path]".to_string(),
        Ty::Bool => "bool".to_string(),
        Ty::Bytes => "bytes".to_string(),
        Ty::OptBool => "bool?".to_string(),
        Ty::OptJson => "Json?".to_string(),
        Ty::OptListJson => "list[Json]?".to_string(),
        Ty::OptMapStrJson => "map[str, Json]?".to_string(),
        Ty::Float => "float".to_string(),
        Ty::HttpResp => "HttpResp".to_string(),
        Ty::HttpRespBytes => "HttpRespBytes".to_string(),
        Ty::HttpHeadResp => "HttpHeadResp".to_string(),
        Ty::ResultHead => "Result[HttpHeadResp, Error]".to_string(),
        Ty::ResultHttpRespErr => "Result[HttpResp, Error]".to_string(),
        Ty::ResultHttpRespBytesErr => "Result[HttpRespBytes, Error]".to_string(),
        Ty::HttpReq => "HttpReq".to_string(),
        Ty::FnHttpReqResp => "fn(HttpReq) -> HttpResp".to_string(),
        Ty::FnResult => "fn() -> Result[T, Error]".to_string(),
        Ty::ResultVarErr => "Result[T, Error]".to_string(),
        Ty::ResultListVarErr => "Result[list[T], Error]".to_string(),
        Ty::Opt(t) => format!("{}?", ten_ty(t)),
        Ty::Set(t) => format!("set[{}]", ten_ty(t)),
        Ty::Stream(t) => format!("stream[{}]", ten_ty(t)),
        Ty::Tuple(ts) => format!(
            "tuple[{}]",
            ts.iter().map(ten_ty).collect::<Vec<_>>().join(", ")
        ),
        Ty::Unit => "()".to_string(),
        Ty::ListInt => "list[int]".to_string(),
        Ty::ListStr => "list[str]".to_string(),
        Ty::FnKhoa => "fn(T) -> int | str".to_string(),
        Ty::FnStr => "fn(T) -> str".to_string(),
        Ty::FnBool => "fn(T) -> bool".to_string(),
        Ty::Fn2 => "fn(U, T) -> U".to_string(),
        Ty::Fn2Bool => "fn(K, V) -> bool".to_string(),
        Ty::ResultStrStr => "Result[str, Error]".to_string(),
        Ty::ResultUnitStr => "Result[(), Error]".to_string(),
        Ty::ResultListStrStr => "Result[list[str], Error]".to_string(),
        Ty::ResultListStrErr => "Result[list[str], Error]".to_string(),
        Ty::Error => "Error".to_string(),
        Ty::Json => "Json".to_string(),
        Ty::ResultJsonErr => "Result[Json, Error]".to_string(),
        Ty::ResultListJsonErr => "Result[list[Json], Error]".to_string(),
        Ty::ResultBytesErr => "Result[bytes, Error]".to_string(),
        Ty::SqlValue => "SqlValue".to_string(),
        Ty::RowSet => "RowSet".to_string(),
        Ty::ResultIntErr => "Result[int, Error]".to_string(),
        Ty::ResultStrErr => "Result[str, Error]".to_string(),
        Ty::ResultBoolErr => "Result[bool, Error]".to_string(),
        Ty::ResultRowSetErr => "Result[RowSet, Error]".to_string(),
        Ty::ListRowSet => "list[RowSet]".to_string(),
        Ty::ResultListRowSetErr => "Result[list[RowSet], Error]".to_string(),
        Ty::ProcOut => "ProcOut".to_string(),
        Ty::ResultProcOutErr => "Result[ProcOut, Error]".to_string(),
        Ty::Decimal => "Decimal".to_string(),
        Ty::ResultDecimalErr => "Result[Decimal, Error]".to_string(),
        Ty::MultipartPart => "MultipartPart".to_string(),
        Ty::ListMultipartPart => "list[MultipartPart]".to_string(),
        Ty::ResultListMultipartPartErr => "Result[list[MultipartPart], Error]".to_string(),
        Ty::ResultStreamStrErr => "Result[stream[str], Error]".to_string(),
        Ty::ResultStreamListStrErr => "Result[stream[list[str]], Error]".to_string(),
        Ty::ResultStreamJsonErr => "Result[stream[Json], Error]".to_string(),
        Ty::ResultListListStrErr => "Result[list[list[str]], Error]".to_string(),
        Ty::ResultMapStrErr => "Result[map[str, str], Error]".to_string(),
        Ty::ResultMapStrIntErr => "Result[map[str, int], Error]".to_string(),
        Ty::ResultListMapStrStrErr => "Result[list[map[str, str]], Error]".to_string(),
        Ty::Instant => "Instant".to_string(),
        Ty::DateTime => "DateTime".to_string(),
        Ty::TimeZone => "TimeZone".to_string(),
        Ty::ZonedDateTime => "ZonedDateTime".to_string(),
        Ty::PlainDate => "PlainDate".to_string(),
        Ty::PlainTime => "PlainTime".to_string(),
        Ty::PlainDateTime => "PlainDateTime".to_string(),
        Ty::ResultInstantErr => "Result[Instant, Error]".to_string(),
        Ty::ResultDateTimeErr => "Result[DateTime, Error]".to_string(),
        Ty::ResultTimeZoneErr => "Result[TimeZone, Error]".to_string(),
        Ty::ResultZonedDateTimeErr => "Result[ZonedDateTime, Error]".to_string(),
        Ty::ResultPlainDateErr => "Result[PlainDate, Error]".to_string(),
        Ty::ResultPlainTimeErr => "Result[PlainTime, Error]".to_string(),
        Ty::ResultPlainDateTimeErr => "Result[PlainDateTime, Error]".to_string(),
        Ty::AtomicInt => "AtomicInt".to_string(),
        Ty::AtomicBool => "AtomicBool".to_string(),
        Ty::Mutex => "Mutex".to_string(),
        Ty::RwLock => "RwLock".to_string(),
        Ty::Once => "Once".to_string(),
        Ty::WaitGroup => "WaitGroup".to_string(),
        Ty::Semaphore => "Semaphore".to_string(),
        Ty::ResultSemaphoreErr => "Result[Semaphore, Error]".to_string(),
        Ty::Never => "never".to_string(),
        Ty::OptInt => "int?".to_string(),
        Ty::ResultListIntErr => "Result[list[int], Error]".to_string(),
        Ty::OptStr => "str?".to_string(),
        Ty::OptFloat => "float?".to_string(),
        Ty::OptListStr => "list[str]?".to_string(),
        Ty::ResultOptStrErr => "Result[str?, Error]".to_string(),
        Ty::ResultListOptStrErr => "Result[list[str?], Error]".to_string(),
        Ty::ResultListListOptStrErr => "Result[list[list[str?]], Error]".to_string(),
        Ty::Var(i) => ten_bien(*i).to_string(),
        Ty::List(t) => format!("list[{}]", ten_ty(t)),
        Ty::Map(k, v) => format!("map[{}, {}]", ten_ty(k), ten_ty(v)),
    }
}

pub fn ten_bien(i: u8) -> &'static str {
    match i {
        1 => "K",
        2 => "V",
        _ => "T",
    }
}
