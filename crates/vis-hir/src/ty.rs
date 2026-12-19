// SPDX-License-Identifier: MIT OR Apache-2.0
//! Hệ kiểu của VS0 — [`Type`] (VD-43) + bảng kiểu người dùng ([`TypeTable`]).
//!
//! # Phạm vi ST-11
//!
//! Hạ (lower) **không kiểm kiểu**: nó chỉ *điền* kiểu cho literal và dựng mặt nạ kiểu cho bản
//! ghi/enum. Tên kiểu **chưa khai trong tệp** giữ nguyên dạng [`Type::TypeRef`] —
//! **không** báo `VS0301` cho kiểu ở ST-11 (VD-44 #2); ST-12 phân giải kiểu rồi mới báo.
//!
//! Kiểu dựng sẵn theo VD-43: `int`, `size`, `duration`, `percent`, `str`, `bool`, `bytes`,
//! `path`, `char`, cùng `float` (thiết kế §3.1, §3.6; VD-44 #1 yêu cầu hạ được `float`),
//! `list[T]`, `map[K, V]`, `Result[T, E]`, `fn(A, B) -> C`, `T?`, `()` và `{error}`.

use std::fmt;

use vis_syntax::Span;

/// Chỉ số bản ghi trong [`TypeTable`] (`type …:` khai báo hoặc bản ghi ẩn danh).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RecId(pub u32);

/// Chỉ số enum trong [`TypeTable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EnumId(pub u32);

/// Kiểu của VS0.
///
/// `TypeRef` là **tên kiểu chưa phân giải** (VD-44 #2): `Config`, `Ctx`, `cap[Dir]`,
/// `ref[T]`… đều đi qua đây ở ST-11 mà **không** sinh chẩn đoán. ST-12 thay bằng kiểu thật.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Type {
    Int,
    Float,
    Size,
    Duration,
    Percent,
    Str,
    Bool,
    Bytes,
    Path,
    /// **ST-1393 (0.14-1, VD-1010)** — bảy kiểu thời gian hạng nhất.
    Instant,
    DateTime,
    TimeZone,
    ZonedDateTime,
    PlainDate,
    PlainTime,
    PlainDateTime,
    Char,
    List(Box<Type>),
    /// **ST-410c (ADR-014 Pha 2B)**: `set[T]` — tập hợp có thứ tự chèn, không trùng.
    Set(Box<Type>),
    /// **ST-412b (ADR-014 Pha 3A)**: `stream[T]` — iterator lười, chỉ tiêu thụ khi collect/count/first/for.
    Stream(Box<Type>),
    /// **ST-412c (ADR-014 Pha 3B)**: `dyn Trait` — đối tượng trait động (0 unsafe).
    DynTrait(String),
    Map(Box<Type>, Box<Type>),
    Record(RecId),
    Enum(EnumId),
    Opt(Box<Type>),
    Result(Box<Type>, Box<Type>),
    Fn(Box<[Type]>, Box<Type>),
    /// Tên kiểu chưa phân giải (kèm đối số generic nếu có): `Config`, `cap[Dir]`, `Json`.
    TypeRef {
        name: String,
        args: Vec<Type>,
    },
    Unit,
    /// **Phân kỳ** (`return`, khối toàn `return`, `match` mọi nhánh `return`) — ST-13b mục 1:
    /// tương thích với **mọi** kiểu (không bao giờ cho giá trị).
    Never,
    /// `{error}` — kiểu "không biết/không hợp lệ", lan truyền im lặng (thiết kế §14.3).
    Error,
    /// `{chua-suy}` — chưa suy được (E-UNK, ST-515 spike N), phân biệt `{error}` đã-báo-lỗi/chữ-ký-động.
    Unknown,
}

impl Type {
    /// `true` nếu là `{error}`.
    pub const fn is_error(&self) -> bool {
        matches!(self, Type::Error)
    }

    /// `true` nếu là `{chua-suy}` (spike N).
    pub const fn is_unknown(&self) -> bool {
        matches!(self, Type::Unknown)
    }

    /// `true` nếu là `{error}` hoặc `{chua-suy}` (spike N).
    pub const fn is_error_or_unknown(&self) -> bool {
        matches!(self, Type::Error | Type::Unknown)
    }

    /// `true` nếu là `T?`.
    pub const fn is_opt(&self) -> bool {
        matches!(self, Type::Opt(_))
    }

    /// Bỏ **một** lớp `Option`; kiểu khác trả nguyên nó.
    pub fn skip_opt(&self) -> &Type {
        match self {
            Type::Opt(t) => t,
            t => t,
        }
    }

    /// Kiểu dựng sẵn theo tên (VD-43 + `float`). `None` nếu không phải kiểu dựng sẵn.
    pub fn builtin(name: &str) -> Option<Type> {
        Some(match name {
            "int" => Type::Int,
            "float" => Type::Float,
            "size" => Type::Size,
            "duration" => Type::Duration,
            "percent" => Type::Percent,
            "str" => Type::Str,
            "bool" => Type::Bool,
            "bytes" => Type::Bytes,
            "path" => Type::Path,
            "Instant" | "instant" => Type::Instant,
            "DateTime" | "datetime" => Type::DateTime,
            "TimeZone" | "timezone" => Type::TimeZone,
            "ZonedDateTime" | "zoned_datetime" | "zoneddatetime" => Type::ZonedDateTime,
            "PlainDate" | "plain_date" | "plaindate" => Type::PlainDate,
            "PlainTime" | "plain_time" | "plaintime" => Type::PlainTime,
            "PlainDateTime" | "plain_datetime" | "plaindatetime" => Type::PlainDateTime,
            // **ST-1418**: handle đồng bộ — opaque `TypeRef` (không thêm biến thể `Type`).
            "AtomicInt" | "atomic_int" => Type::TypeRef {
                name: "AtomicInt".into(),
                args: Vec::new(),
            },
            "AtomicBool" | "atomic_bool" => Type::TypeRef {
                name: "AtomicBool".into(),
                args: Vec::new(),
            },
            "Mutex" | "mutex" => Type::TypeRef {
                name: "Mutex".into(),
                args: Vec::new(),
            },
            "RwLock" | "rwlock" => Type::TypeRef {
                name: "RwLock".into(),
                args: Vec::new(),
            },
            "Once" | "once" => Type::TypeRef {
                name: "Once".into(),
                args: Vec::new(),
            },
            "WaitGroup" | "waitgroup" => Type::TypeRef {
                name: "WaitGroup".into(),
                args: Vec::new(),
            },
            "Semaphore" | "semaphore" => Type::TypeRef {
                name: "Semaphore".into(),
                args: Vec::new(),
            },
            "char" => Type::Char,
            "unit" => Type::Unit,
            _ => return None,
        })
    }

    /// Tên hiển thị **ổn định** (chỉ dùng mã kiểu, không cần bảng): `list[int]`, `int?`,
    /// `fn(int) -> bool`, `record#0`, `{error}`.
    ///
    /// Muốn tên **có thật** của bản ghi/enum thì dùng [`TypeTable::show`].
    pub fn name(&self) -> String {
        match self {
            Type::Int => "int".into(),
            Type::Float => "float".into(),
            Type::Size => "size".into(),
            Type::Duration => "duration".into(),
            Type::Percent => "percent".into(),
            Type::Str => "str".into(),
            Type::Bool => "bool".into(),
            Type::Bytes => "bytes".into(),
            Type::Path => "path".into(),
            Type::Instant => "Instant".into(),
            Type::DateTime => "DateTime".into(),
            Type::TimeZone => "TimeZone".into(),
            Type::ZonedDateTime => "ZonedDateTime".into(),
            Type::PlainDate => "PlainDate".into(),
            Type::PlainTime => "PlainTime".into(),
            Type::PlainDateTime => "PlainDateTime".into(),
            Type::Char => "char".into(),
            Type::List(t) => format!("list[{}]", t.name()),
            Type::Set(t) => format!("set[{}]", t.name()),
            Type::Stream(t) => format!("stream[{}]", t.name()),
            Type::DynTrait(name) => format!("dyn {name}"),
            Type::Map(k, v) => format!("map[{}, {}]", k.name(), v.name()),
            Type::Record(id) => format!("record#{}", id.0),
            Type::Enum(id) => format!("enum#{}", id.0),
            Type::Opt(t) => format!("{}?", t.name()),
            Type::Result(a, b) => format!("Result[{}, {}]", a.name(), b.name()),
            Type::Fn(args, ret) => {
                let mut s = String::from("fn(");
                for (i, a) in args.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&a.name());
                }
                s.push_str(") -> ");
                s.push_str(&ret.name());
                s
            }
            Type::TypeRef { name, args } => {
                if args.is_empty() {
                    name.clone()
                } else {
                    let inner: Vec<String> = args.iter().map(Type::name).collect();
                    format!("{name}[{}]", inner.join(", "))
                }
            }
            Type::Unit => "()".into(),
            Type::Never => "never".into(),
            Type::Error => "{error}".into(),
            Type::Unknown => "{chua-suy}".into(),
        }
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.name())
    }
}

/// Một trường của bản ghi / biến thể enum.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDef {
    pub name: String,
    pub ty: Type,
    pub span: Span,
    /// Có giá trị mặc định trong khai báo (`email: str? = None`).
    pub has_default: bool,
}

/// Khai báo bản ghi (`type User: …`) hoặc bản ghi **ẩn danh** (literal `{name: …}`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecDef {
    /// `None` = bản ghi ẩn danh dựng từ literal.
    pub name: Option<String>,
    pub fields: Vec<FieldDef>,
    pub span: Span,
    /// `true` nếu là bản ghi dựng tại chỗ cho một literal (ST-12 có thể bỏ qua khi so khớp).
    pub anonymous: bool,
}

/// Một biến thể enum (`Circle(r: float)`, `Empty`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantDef {
    pub name: String,
    pub fields: Vec<FieldDef>,
    pub span: Span,
}

/// Khai báo enum (`enum Shape: …`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDef {
    pub name: String,
    pub variants: Vec<VariantDef>,
    pub span: Span,
}

/// **ST-514 lát 1 (VD-597 Q1)**: chữ ký một phương thức trait cho gọi qua `dyn` —
/// kiểu từng tham số (không kể `self`), trait khai báo gốc (`origin`, giữ cho lát
/// flatten siêu-trait #228), kiểu trả và cờ có thân mặc định. Arity suy từ `params`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraitMethodSig {
    pub params: Vec<Type>,
    pub origin: String,
    pub ret: Type,
    pub co_than: bool,
    /// **ST-845 (ADR-023)** — `async fn` trong trait: gọi qua `dyn` trả `Task[ret]`.
    pub is_async: bool,
}

/// Bảng kiểu người dùng của **một** lượt hạ: bản ghi + enum, đánh số ổn định theo thứ tự khai báo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TypeTable {
    recs: Vec<RecDef>,
    enums: Vec<EnumDef>,
    /// ST-35: **instantiation** — với mỗi `RecId`/`EnumId` sinh từ `Hop[int]`, ghi `(tên gốc, đối số kiểu)`.
    /// `None` = kiểu khai báo gốc. Nhờ vậy tyck hợp nhất được `Hop[T]` ↔ `Hop[int]` **và** giữ
    /// `Hop[int] ≠ Hop[str]` (hai id khác nhau).
    rec_inst: Vec<Option<(String, Vec<Type>)>>,
    enum_inst: Vec<Option<(String, Vec<Type>)>>,
    /// **ST-868** — id kiểu gốc của từng instantiation (để `impl` cùng family generic khớp nhau
    /// mà hai kiểu trùng tên ở hai module vẫn tách biệt).
    rec_inst_base: Vec<Option<RecId>>,
    enum_inst_base: Vec<Option<EnumId>>,
    /// ST-35: với mỗi bản ghi, **vị trí tham số kiểu** của từng trường (`None` = kiểu cụ thể).
    rec_pos: Vec<Vec<Option<usize>>>,
    /// ST-35: như `rec_pos` nhưng cho enum — `[biến thể][trường]`.
    enum_pos: Vec<Vec<Vec<Option<usize>>>>,
    /// ST-412c (ADR-014 Pha 3B): chữ ký phương thức trait cho `dyn Trait`
    /// (trait, method, chữ ký). ST-514 lát 1: sig mang kiểu tham số để tyck
    /// kiểm từng đối số qua `dyn` (trước đây chỉ có arity).
    pub trait_methods: Vec<(String, String, TraitMethodSig)>,
}

impl TypeTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn recs(&self) -> &[RecDef] {
        &self.recs
    }

    pub fn enums(&self) -> &[EnumDef] {
        &self.enums
    }

    /// Ghi vị trí tham số kiểu cho trường của bản ghi **gốc** (ST-35).
    pub fn set_rec_pos(&mut self, id: RecId, pos: Vec<Option<usize>>) {
        if self.rec_pos.len() <= id.0 as usize {
            self.rec_pos.resize(id.0 as usize + 1, Vec::new());
        }
        self.rec_pos[id.0 as usize] = pos;
    }

    /// Vị trí tham số kiểu của trường bản ghi gốc (rỗng nếu chưa ghi).
    pub fn rec_pos(&self, id: RecId) -> &[Option<usize>] {
        self.rec_pos
            .get(id.0 as usize)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Ghi vị trí tham số kiểu cho biến thể enum **gốc** (ST-35).
    pub fn set_enum_pos(&mut self, id: EnumId, pos: Vec<Vec<Option<usize>>>) {
        if self.enum_pos.len() <= id.0 as usize {
            self.enum_pos.resize(id.0 as usize + 1, Vec::new());
        }
        self.enum_pos[id.0 as usize] = pos;
    }

    /// Vị trí tham số kiểu của biến thể enum gốc (rỗng nếu chưa ghi).
    pub fn enum_pos(&self, id: EnumId) -> &[Vec<Option<usize>>] {
        self.enum_pos
            .get(id.0 as usize)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    /// Ghi một **instantiation** của bản ghi (`Hop[int]`) — id mới, cùng tên gốc.
    pub fn push_rec_inst(
        &mut self,
        base_id: RecId,
        base: String,
        args: Vec<Type>,
        mut def: RecDef,
    ) -> RecId {
        let id = RecId(self.recs.len() as u32);
        def.anonymous = false;
        self.recs.push(def);
        self.rec_inst.push(Some((base, args)));
        self.rec_inst_base.push(Some(base_id));
        self.rec_pos.push(Vec::new());
        id
    }

    /// Ghi một **instantiation** của enum (`Or[int, str]`).
    pub fn push_enum_inst(
        &mut self,
        base_id: EnumId,
        base: String,
        args: Vec<Type>,
        def: EnumDef,
    ) -> EnumId {
        let id = EnumId(self.enums.len() as u32);
        self.enums.push(def);
        self.enum_inst.push(Some((base, args)));
        self.enum_inst_base.push(Some(base_id));
        self.enum_pos.push(Vec::new());
        id
    }

    /// Id kiểu **gốc** của bản ghi/enum (chính nó nếu không phải instantiation).
    pub fn rec_base_id(&self, id: RecId) -> RecId {
        self.rec_inst_base
            .get(id.0 as usize)
            .and_then(|x| *x)
            .unwrap_or(id)
    }

    /// Như [`TypeTable::rec_base_id`] cho enum.
    pub fn enum_base_id(&self, id: EnumId) -> EnumId {
        self.enum_inst_base
            .get(id.0 as usize)
            .and_then(|x| *x)
            .unwrap_or(id)
    }

    /// Tìm instantiation **cùng kiểu gốc** theo `(base_id, tên, đối số)` — không lẫn kiểu trùng
    /// tên ở module khác.
    pub fn find_rec_inst_of(&self, base_id: RecId, name: &str, args: &[Type]) -> Option<RecId> {
        self.rec_inst.iter().enumerate().find_map(|(i, x)| match x {
            Some((n, a))
                if n == name
                    && a.as_slice() == args
                    && self.rec_base_id(RecId(i as u32)) == base_id =>
            {
                Some(RecId(i as u32))
            }
            _ => None,
        })
    }

    /// Như [`TypeTable::find_rec_inst_of`] cho enum.
    pub fn find_enum_inst_of(&self, base_id: EnumId, name: &str, args: &[Type]) -> Option<EnumId> {
        self.enum_inst
            .iter()
            .enumerate()
            .find_map(|(i, x)| match x {
                Some((n, a))
                    if n == name
                        && a.as_slice() == args
                        && self.enum_base_id(EnumId(i as u32)) == base_id =>
                {
                    Some(EnumId(i as u32))
                }
                _ => None,
            })
    }

    /// `(tên gốc, đối số)` nếu `id` là một instantiation (ST-35).
    pub fn rec_inst_of(&self, id: RecId) -> Option<&(String, Vec<Type>)> {
        self.rec_inst.get(id.0 as usize).and_then(|x| x.as_ref())
    }

    /// Như [`TypeTable::rec_inst_of`] cho enum.
    pub fn enum_inst_of(&self, id: EnumId) -> Option<&(String, Vec<Type>)> {
        self.enum_inst.get(id.0 as usize).and_then(|x| x.as_ref())
    }

    /// ST-35: tìm **instantiation** đã có theo `(tên gốc, đối số)` — `None` nếu chưa ai dựng.
    pub fn find_rec_inst(&self, name: &str, args: &[Type]) -> Option<RecId> {
        self.rec_inst.iter().enumerate().find_map(|(i, x)| match x {
            Some((n, a)) if n == name && a.as_slice() == args => Some(RecId(i as u32)),
            _ => None,
        })
    }

    /// Như [`TypeTable::find_rec_inst`] cho enum.
    pub fn find_enum_inst(&self, name: &str, args: &[Type]) -> Option<EnumId> {
        self.enum_inst
            .iter()
            .enumerate()
            .find_map(|(i, x)| match x {
                Some((n, a)) if n == name && a.as_slice() == args => Some(EnumId(i as u32)),
                _ => None,
            })
    }

    /// Id bản ghi gốc (khai báo) theo tên — bỏ qua bản instantiation.
    pub fn find_rec_base(&self, name: &str) -> Option<RecId> {
        self.recs.iter().enumerate().find_map(|(i, d)| {
            (d.name.as_deref() == Some(name) && self.rec_inst.get(i).is_none_or(|x| x.is_none()))
                .then_some(RecId(i as u32))
        })
    }

    /// Id enum gốc (khai báo) theo tên.
    pub fn find_enum_base(&self, name: &str) -> Option<EnumId> {
        self.enums.iter().enumerate().find_map(|(i, d)| {
            (d.name == name && self.enum_inst.get(i).is_none_or(|x| x.is_none()))
                .then_some(EnumId(i as u32))
        })
    }

    /// ST-42: tra bản ghi **theo tên** (prelude `FileEntry`/`ProcEntry`).
    pub fn rec_by_name(&self, ten: &str) -> Option<RecId> {
        self.recs
            .iter()
            .position(|r| r.name.as_deref() == Some(ten))
            .map(|i| RecId(i as u32))
    }

    pub fn rec(&self, id: RecId) -> Option<&RecDef> {
        self.recs.get(id.0 as usize)
    }

    pub fn enum_def(&self, id: EnumId) -> Option<&EnumDef> {
        self.enums.get(id.0 as usize)
    }

    /// Thêm bản ghi, trả `RecId` vừa cấp.
    pub fn push_rec(&mut self, rec: RecDef) -> RecId {
        let id = RecId(self.recs.len() as u32);
        self.recs.push(rec);
        self.rec_inst.push(None);
        self.rec_inst_base.push(None);
        self.rec_pos.push(Vec::new());
        id
    }

    /// Thêm enum, trả `EnumId` vừa cấp.
    pub fn push_enum(&mut self, e: EnumDef) -> EnumId {
        let id = EnumId(self.enums.len() as u32);
        self.enums.push(e);
        self.enum_inst.push(None);
        self.enum_inst_base.push(None);
        self.enum_pos.push(Vec::new());
        id
    }

    /// Truy cập **ghi** bản ghi theo id (ST-25: hạ đa tệp điền trường sau khi predeclare).
    pub fn rec_mut(&mut self, id: RecId) -> Option<&mut RecDef> {
        self.recs.get_mut(id.0 as usize)
    }

    /// Truy cập **ghi** enum theo id (ST-25).
    pub fn enum_mut(&mut self, id: EnumId) -> Option<&mut EnumDef> {
        self.enums.get_mut(id.0 as usize)
    }

    /// Tên **có thật** của kiểu: bản ghi/enum đã khai in tên; bản ghi **ẩn danh** in theo cú pháp
    /// kiểu bản ghi `{a: int, b: str}` (trường theo thứ tự khai báo, kiểu trường in đệ quy bằng
    /// `show`). Id không có trong bảng ⇒ [`Type::name`].
    pub fn show(&self, ty: &Type) -> String {
        match ty {
            Type::Record(id) => match self.rec(*id) {
                Some(RecDef { name: Some(n), .. }) => n.clone(),
                Some(r) => {
                    let truong: Vec<String> = r
                        .fields
                        .iter()
                        .map(|f| format!("{}: {}", f.name, self.show(&f.ty)))
                        .collect();
                    format!("{{{}}}", truong.join(", "))
                }
                None => ty.name(),
            },
            Type::Enum(id) => match self.enum_def(*id) {
                Some(e) => e.name.clone(),
                None => ty.name(),
            },
            Type::List(t) => format!("list[{}]", self.show(t)),
            Type::Map(k, v) => format!("map[{}, {}]", self.show(k), self.show(v)),
            Type::Opt(t) => format!("{}?", self.show(t)),
            // **ST-840 (ADR-019 H1)** — `http.head`/`http.head_timeout` trả
            // `map[str, {error}]` bọc `Result`; tyck chưa có kiểu map danh nghĩa nên in
            // tên hiển thị `HttpHeadResp` thay vì rò `{error}` nội bộ. Hình dạng này cũng
            // là `Result[HttpResp, Error]` của `http.get_resp`; ADR-019 chấp nhận tên head
            // cho cả hai (chỉ đổi **hiển thị**, runtime/`Value`/`VBC1` không đổi).
            Type::Result(a, _)
                if matches!(&**a, Type::Map(k, v)
                    if **k == Type::Str && **v == Type::Error) =>
            {
                "Result[HttpHeadResp, Error]".to_string()
            }
            Type::Result(a, b) => format!("Result[{}, {}]", self.show(a), self.show(b)),
            Type::Fn(args, ret) => {
                let inner: Vec<String> = args.iter().map(|a| self.show(a)).collect();
                format!("fn({}) -> {}", inner.join(", "), self.show(ret))
            }
            Type::TypeRef { name, args } => {
                if args.is_empty() {
                    name.clone()
                } else {
                    let inner: Vec<String> = args.iter().map(|a| self.show(a)).collect();
                    format!("{name}[{}]", inner.join(", "))
                }
            }
            other => other.name(),
        }
    }

    /// Trường của bản ghi theo tên (ST-12 dùng).
    pub fn field(&self, id: RecId, name: &str) -> Option<&FieldDef> {
        self.rec(id)?.fields.iter().find(|f| f.name == name)
    }

    /// Biến thể của enum theo tên.
    pub fn variant(&self, id: EnumId, name: &str) -> Option<&VariantDef> {
        self.enum_def(id)?.variants.iter().find(|v| v.name == name)
    }
}

/// **VD-269** — kiểu kết quả của `recv?.m(…)` (lift `Option` **một lớp**):
/// `U` ⇒ `U?`; `U?` ⇒ `U?` (không bọc hai lớp); `Error` giữ `Error`; `()` giữ `()`.
///
/// `()` **không** thành `()?`: ngôn ngữ biểu diễn được `()?` (`Some(())`), nhưng giữ `()` cho
/// lời gọi phương thức **chỉ vì tác dụng phụ** (`u?.ping()` ở câu lệnh) không bị coi là giá trị
/// `Option` — hai engine bỏ qua lift khi kết quả là `Value::Unit`; `impl` khai `-> ()?` vẫn
/// trả `Opt(Unit)` vì đó là kiểu khai **tường minh**.
pub fn nang_optional(t: Type) -> Type {
    match t {
        Type::Error | Type::Unknown | Type::Opt(_) | Type::Unit | Type::Never => t,
        other => Type::Opt(Box::new(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **VD-269** — lift `Option` một lớp, không bọc `Some` hai lần, giữ `()`.
    #[test]
    fn nang_optional_mot_lop() {
        assert_eq!(nang_optional(Type::Int), Type::Opt(Box::new(Type::Int)));
        assert_eq!(
            nang_optional(Type::Opt(Box::new(Type::Int))),
            Type::Opt(Box::new(Type::Int))
        );
        assert_eq!(nang_optional(Type::Unit), Type::Unit);
        assert_eq!(nang_optional(Type::Error), Type::Error);
    }

    #[test]
    fn ten_hien_thi_on_dinh() {
        assert_eq!(Type::Int.name(), "int");
        assert_eq!(Type::Float.name(), "float");
        assert_eq!(
            Type::List(Box::new(Type::Map(
                Box::new(Type::Str),
                Box::new(Type::Int)
            )))
            .name(),
            "list[map[str, int]]"
        );
        assert_eq!(Type::Opt(Box::new(Type::Int)).name(), "int?");
        assert_eq!(
            Type::Result(
                Box::new(Type::Unit),
                Box::new(Type::TypeRef {
                    name: "AnyError".into(),
                    args: vec![],
                })
            )
            .name(),
            "Result[(), AnyError]"
        );
        assert_eq!(
            Type::Fn(
                vec![Type::Int, Type::Str].into_boxed_slice(),
                Box::new(Type::Bool)
            )
            .name(),
            "fn(int, str) -> bool"
        );
        assert_eq!(
            Type::TypeRef {
                name: "cap".into(),
                args: vec![Type::TypeRef {
                    name: "Dir".into(),
                    args: vec![]
                }]
            }
            .name(),
            "cap[Dir]"
        );
        assert_eq!(Type::Error.name(), "{error}");
        assert_eq!(format!("{}", Type::Unit), "()");
    }

    #[test]
    fn kieu_dung_san_va_bang_kieu() {
        for n in [
            "int", "float", "size", "duration", "percent", "str", "bool", "bytes", "path", "char",
        ] {
            assert!(Type::builtin(n).is_some(), "thiếu kiểu dựng sẵn {n}");
        }
        assert!(
            Type::builtin("Json").is_none(),
            "Json là TypeRef, không dựng sẵn"
        );

        let mut t = TypeTable::new();
        let id = t.push_rec(RecDef {
            name: Some("User".into()),
            fields: vec![FieldDef {
                name: "name".into(),
                ty: Type::Str,
                span: Span::new(0, 1),
                has_default: false,
            }],
            span: Span::new(0, 1),
            anonymous: false,
        });
        assert_eq!(t.show(&Type::Record(id)), "User");
        assert_eq!(t.show(&Type::Opt(Box::new(Type::Record(id)))), "User?");
        assert_eq!(t.field(id, "name").map(|f| f.ty.clone()), Some(Type::Str));
        assert!(t.field(id, "age").is_none());

        let anon = t.push_rec(RecDef {
            name: None,
            fields: vec![],
            span: Span::new(0, 1),
            anonymous: true,
        });
        // T-02: bản ghi ẩn danh in theo cú pháp kiểu bản ghi, không lộ id nội bộ.
        assert_eq!(t.show(&Type::Record(anon)), "{}");
        let anon2 = t.push_rec(RecDef {
            name: None,
            fields: vec![
                FieldDef {
                    name: "u".into(),
                    ty: Type::Record(id),
                    span: Span::new(0, 1),
                    has_default: false,
                },
                FieldDef {
                    name: "n".into(),
                    ty: Type::Opt(Box::new(Type::List(Box::new(Type::Int)))),
                    span: Span::new(0, 1),
                    has_default: false,
                },
            ],
            span: Span::new(0, 1),
            anonymous: true,
        });
        assert_eq!(t.show(&Type::Record(anon2)), "{u: User, n: list[int]?}");
        assert_eq!(Type::Record(anon2).name(), format!("record#{}", anon2.0));
        assert_eq!(t.rec(id).and_then(|r| r.name.as_deref()), Some("User"));
    }
}
