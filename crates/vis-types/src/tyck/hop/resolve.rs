// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-764 A1** — phân giải tên kiểu + đăng ký chữ ký phương thức.

use super::la_kieu_khoa_hop_le;
use crate::tyck::*;

impl<'a> Checker<'a> {
    pub(crate) fn resolve_ann(&mut self, ty: &Type, span: Span) -> Type {
        match ty {
            Type::Int
            | Type::Float
            | Type::Size
            | Type::Duration
            | Type::Percent
            | Type::Str
            | Type::Bool
            | Type::Bytes
            | Type::Path
            | Type::Instant
            | Type::DateTime
            | Type::TimeZone
            | Type::ZonedDateTime
            | Type::PlainDate
            | Type::PlainTime
            | Type::PlainDateTime
            | Type::Char
            | Type::Unit
            | Type::Never
            | Type::Error
            | Type::Unknown
            | Type::Record(_)
            | Type::Enum(_) => ty.clone(),
            Type::Opt(inner) => {
                let t = self.resolve_ann(inner, span);
                // **R2 (VD-178)**: `T??` hợp lệ — optional lồng tuỳ ý (`Opt[Opt[T]]`).
                Type::Opt(Box::new(t))
            }
            Type::List(t) => Type::List(Box::new(self.resolve_ann(t, span))),
            Type::Set(t) => {
                let e = self.resolve_ann(t, span);
                if !e.is_error() && !la_kieu_khoa_hop_le(&e, self.types) {
                    let shown = self.show(&e);
                    self.chan_doan_khoa_neu_chua_co(span, "t0324", &[shown]);
                    return Type::Error;
                }
                Type::Set(Box::new(e))
            }
            Type::Stream(t) => Type::Stream(Box::new(self.resolve_ann(t, span))),
            Type::DynTrait(name) => {
                let exists =
                    name == "Show" || self.types.trait_methods.iter().any(|(t, _, _)| t == name);
                if !exists {
                    self.diag_mau(
                        NO_TYPE,
                        "t0173",
                        span,
                        std::slice::from_ref(&(name).to_string()),
                    );
                }
                Type::DynTrait(name.clone())
            }
            Type::Map(k, v) => {
                let kk = self.resolve_ann(k, span);
                let vv = self.resolve_ann(v, span);
                if !kk.is_error() && !la_kieu_khoa_hop_le(&kk, self.types) {
                    let shown = self.show(&kk);
                    self.chan_doan_khoa_neu_chua_co(span, "t0325", &[shown]);
                    return Type::Error;
                }
                Type::Map(Box::new(kk), Box::new(vv))
            }
            Type::Result(a, b) => Type::Result(
                Box::new(self.resolve_ann(a, span)),
                Box::new(self.resolve_ann(b, span)),
            ),
            Type::Fn(args, ret) => Type::Fn(
                args.iter()
                    .map(|a| self.resolve_ann(a, span))
                    .collect::<Vec<_>>()
                    .into_boxed_slice(),
                Box::new(self.resolve_ann(ret, span)),
            ),
            Type::TypeRef { name, args } => {
                // ST-28: `T` là **tham số kiểu** đang có hiệu lực ⇒ giữ nguyên làm **dấu** để
                // hợp nhất ở call-site; nơi dùng cho thân hàm sẽ được `erase_gen` xoá thành `{error}`.
                if args.is_empty() && self.generic_scope.iter().any(|g| g == name) {
                    return Type::TypeRef {
                        name: name.clone(),
                        args: Vec::new(),
                    };
                }
                self.resolve_named(name, args, span)
            }
        }
    }

    pub(super) fn resolve_named(&mut self, name: &str, args: &[Type], span: Span) -> Type {
        // **ST-72 (VD-106 (1))**: `cap[Dir|File|Net|Proc|Env|Term]` — kiểu quyền **dựng sẵn**.
        // Đối số **không** resolve như kiểu thường: `Dir/File/…` **không** có nghĩa ngoài `cap`
        // (tránh biến chúng thành kiểu toàn cục).
        if name == "cap" || name == "Cap" {
            return self.resolve_cap(args, span);
        }
        let resolved: Vec<Type> = args.iter().map(|a| self.resolve_ann(a, span)).collect();
        // **ST-1369**: `ref[T]`/`weak[T]` là kiểu tham chiếu thật; sai số tham số kiểu báo
        // `VS0401` nêu rõ số lượng (không rơi `VS0303` "kiểu không tồn tại/chưa hỗ trợ").
        if matches!(name, "ref" | "Ref" | "weak" | "Weak") && resolved.len() != 1 {
            let ten = if name.eq_ignore_ascii_case("ref") {
                "ref"
            } else {
                "weak"
            };
            let msg = format!(
                "kiểu `{name}` cần đúng 1 tham số kiểu — dùng `{ten}[T]` (nhận {} tham số)",
                resolved.len()
            );
            self.diag_msg(
                crate::tyck::ARG_COUNT,
                msg,
                span,
                vis_diag::MsgId::Arity,
                vec![
                    name.to_string(),
                    "1".to_string(),
                    resolved.len().to_string(),
                ],
            );
            return Type::Error;
        }
        // **VD-222** — Json=EnumId(0)·Error/AnyError/Span tra theo tên (ST-410d: .vish có prelude).
        if args.is_empty() {
            match name {
                "Json" => return Type::Enum(vis_hir::ty::EnumId(0)),
                "Error" | "AnyError" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("Error")
                            .unwrap_or(vis_hir::ty::RecId(0)),
                    );
                }
                "Span" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("Span")
                            .unwrap_or(vis_hir::ty::RecId(2)),
                    );
                }
                // **ST-873 (VD-896)** — bản ghi dựng sẵn `ProcOut` (`RecId(3)` sau Error/RowSet/Span).
                "ProcOut" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("ProcOut")
                            .unwrap_or(vis_hir::ty::RecId(3)),
                    );
                }
                // **ST-1706/ST-1707 (v0.91.0)** — `Decimal` (RecId 4), `MultipartPart` (RecId 5).
                "Decimal" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("Decimal")
                            .unwrap_or(vis_hir::ty::RecId(4)),
                    );
                }
                "MultipartPart" => {
                    return Type::Record(
                        self.types
                            .rec_by_name("MultipartPart")
                            .unwrap_or(vis_hir::ty::RecId(5)),
                    );
                }
                _ => {}
            }
        }
        match (name, resolved.len()) {
            ("list", 1) => return Type::List(Box::new(resolved[0].clone())),
            ("set", 1) => {
                if !resolved[0].is_error() && !la_kieu_khoa_hop_le(&resolved[0], self.types) {
                    let shown = self.show(&resolved[0]);
                    self.chan_doan_khoa_neu_chua_co(span, "t0324", &[shown]);
                    return Type::Error;
                }
                return Type::Set(Box::new(resolved[0].clone()));
            }
            ("stream", 1) => return Type::Stream(Box::new(resolved[0].clone())),
            ("map", 2) => {
                if !resolved[0].is_error() && !la_kieu_khoa_hop_le(&resolved[0], self.types) {
                    let shown = self.show(&resolved[0]);
                    self.chan_doan_khoa_neu_chua_co(span, "t0325", &[shown]);
                    return Type::Error;
                }
                return Type::Map(Box::new(resolved[0].clone()), Box::new(resolved[1].clone()));
            }
            // **ST-61 (VD-96)**: `Chan[T]` — kênh đệm hữu hạn (kiểu dựng sẵn, như `Task`).
            ("Chan" | "chan", 1) => {
                return Type::TypeRef {
                    name: "Chan".into(),
                    args: vec![resolved[0].clone()],
                }
            }
            // **ST-60 (VD-95 (3))**: `Task[T]` — kiểu dựng sẵn của tác vụ `async`.
            ("Task" | "task", 1) => {
                return Type::TypeRef {
                    name: "Task".into(),
                    args: vec![resolved[0].clone()],
                }
            }
            ("Result" | "result", 2) => {
                return Type::Result(Box::new(resolved[0].clone()), Box::new(resolved[1].clone()))
            }
            ("Option" | "option", 1) => return Type::Opt(Box::new(resolved[0].clone())),
            // **ST-1369 (ADR-035 hướng A)**: `ref[T]`/`weak[T]` — tham chiếu heap thật dùng
            // `TypeRef` (không thêm biến thể `Type`), chuẩn hoá chữ thường.
            ("ref" | "Ref", 1) => {
                return Type::TypeRef {
                    name: "ref".into(),
                    args: vec![resolved[0].clone()],
                }
            }
            ("weak" | "Weak", 1) => {
                return Type::TypeRef {
                    name: "weak".into(),
                    args: vec![resolved[0].clone()],
                }
            }
            // ST-11 mã hoá kiểu tuple là `TypeRef{name:"tuple"}` — giữ nguyên (kiểu cấu trúc).
            ("tuple", _) => {
                return Type::TypeRef {
                    name: "tuple".into(),
                    args: resolved,
                }
            }
            (_, 0) => {
                if let Some(t) = Type::builtin(name) {
                    return t;
                }
            }
            _ => {}
        }
        // ST-35: tham số kiểu **đang có hiệu lực** (`T` trong `fn f[T]`) ⇒ giữ ký hiệu.
        if resolved.is_empty() && self.generic_scope.iter().any(|g| g == name) {
            return Type::TypeRef {
                name: name.to_string(),
                args: Vec::new(),
            };
        }
        // **#249-A**: đối số còn ký hiệu generic (`Hop[T]` trong thân/sig generic) ⇒
        // giữ `TypeRef` ký hiệu, không chốt về instantiation ký hiệu trong bảng
        // (instantiation đó chỉ dựng để `self` đọc trường ở tầng hạ). Nếu chốt ở
        // đây, kiểu trả `Hop[T]` thành `Record(Hop[T])` và `thay_gen` tại call-site
        // không thay được nữa.
        if resolved
            .iter()
            .any(|t| matches!(t, Type::TypeRef { args, .. } if args.is_empty()))
        {
            if self.quiet == 0 {
                self.kiem_bounds_kieu(name, &resolved, span);
            }
            return Type::TypeRef {
                name: name.to_string(),
                args: resolved,
            };
        }
        // ST-35: kiểu **người dùng generic** — instantiation đã dựng trong bảng, hoặc bản gốc.
        if let Some(id) = self.types.find_rec_inst(name, &resolved) {
            if self.quiet == 0 {
                self.kiem_bounds_kieu(name, &resolved, span);
            }
            return Type::Record(id);
        }
        if let Some(id) = self.types.find_enum_inst(name, &resolved) {
            if self.quiet == 0 {
                self.kiem_bounds_kieu(name, &resolved, span);
            }
            return Type::Enum(id);
        }
        if resolved.is_empty() {
            if let Some(id) = self.types.find_rec_base(name) {
                return Type::Record(id);
            }
            if let Some(id) = self.types.find_enum_base(name) {
                return Type::Enum(id);
            }
        }
        // VD-48(a): kiểu **ngoài VS0** (`ref`, `weak`, `Future`, …) vẫn là `VS0303`.
        // **ST-805**: các kiểu dựng sẵn đã hỗ trợ (`list`/`set`/`stream`/`map`/`Option`/`Result`/`Chan`/`Task`)
        // khi viết thiếu/sai số tham số kiểu không còn báo sai "chưa hỗ trợ".
        // **ST-825**: các tên kiểu "viết hoa kiểu Rust/C#" có gợi ý `str`/`int`/… — dùng
        // `TypeNotExist` cho cả nhánh này (vi giữ nguyên câu + gợi ý).
        if name == "void" {
            self.diag_mau(NO_TYPE_NAME, "t0341", span, &[]);
        } else if let Some(mau) = match name {
            "list" => Some("1 tham số kiểu — dùng `list[T]` (vd `list[int]`)"),
            "set" => Some("1 tham số kiểu — dùng `set[T]` (vd `set[int]`)"),
            "stream" => Some("1 tham số kiểu — dùng `stream[T]` (vd `stream[int]`)"),
            "map" => Some("2 tham số kiểu — dùng `map[K, V]` (vd `map[str, int]`)"),
            "Option" | "option" => Some("1 tham số kiểu — dùng `Option[T]` hoặc `T?`"),
            "Result" | "result" => {
                Some("2 tham số kiểu — dùng `Result[T, E]` (vd `Result[int, Error]`)")
            }
            "Chan" | "chan" => Some("1 tham số kiểu — dùng `Chan[T]`"),
            "Task" | "task" => Some("1 tham số kiểu — dùng `Task[T]`"),
            "ref" | "Ref" => Some("1 tham số kiểu — dùng `ref[T]` (vd `ref[int]`)"),
            "weak" | "Weak" => Some("1 tham số kiểu — dùng `weak[T]` (vd `weak[int]`)"),
            _ => None,
        } {
            self.diag_mau(
                NO_TYPE_NAME,
                "t0342",
                span,
                &[
                    (name).to_string(),
                    (mau).to_string(),
                    (resolved.len()).to_string(),
                ],
            );
        } else if let Some(goi_y) = match name {
            // **ST-642 (VD-703)**: tên kiểu viết hoa kiểu Rust/C# — ViScript dùng chữ thường.
            "String" => Some("str"),
            "Int" | "Integer" => Some("int"),
            "Float" | "Double" => Some("float"),
            "Bool" | "Boolean" => Some("bool"),
            "Char" => Some("char"),
            // **ST-649 (VD-709)**: tên container kiểu Python/Java/C#/JS.
            "dict" | "Dict" | "Map" => Some("map"),
            "List" | "Array" | "array" => Some("list"),
            "Set" => Some("set"),
            _ => None,
        } {
            let msg = format!("kiểu `{name}` không tồn tại — ViScript dùng `{goi_y}`");
            self.diag_msg(
                NO_TYPE_NAME,
                msg,
                span,
                vis_diag::MsgId::TypeNotExist,
                vec![name.to_string()],
            );
        } else if vd238::la_kieu_ngoai_vs0(name) {
            self.diag_mau(
                NO_TYPE_NAME,
                "t0343",
                span,
                std::slice::from_ref(&(name).to_string()),
            );
        } else {
            let msg = format!(
                "tên không tồn tại: kiểu `{name}` chưa hỗ trợ (VD-43) và không được khai trong tệp"
            );
            self.diag_msg(
                NO_TYPE_NAME,
                msg,
                span,
                vis_diag::MsgId::TypeNotExist,
                vec![name.to_string()],
            );
        }
        Type::Error
    }

    /// `cap[X]`: đúng 1 đối số, `X` ∈ {Dir, File, Net, Proc, Env, Term}; biểu diễn
    /// `TypeRef{"cap", [TypeRef{X}]}` (rẻ: dùng lại `TypeRef`, không thêm biến thể `Type`).
    pub(super) fn resolve_cap(&mut self, args: &[Type], span: Span) -> Type {
        const KINDS: [&str; 6] = ["Dir", "File", "Net", "Proc", "Env", "Term"];
        if args.len() != 1 {
            self.diag_mau(
                NO_TYPE,
                "t0265",
                span,
                std::slice::from_ref(&(args.len()).to_string()),
            );
            return Type::Error;
        }
        let kind = match &args[0] {
            Type::TypeRef { name, args } if args.is_empty() => name.clone(),
            _ => {
                self.diag_mau(NO_TYPE, "t0266", span, &[]);
                return Type::Error;
            }
        };
        if !KINDS.contains(&kind.as_str()) {
            self.diag_mau(
                NO_TYPE,
                "t0267",
                span,
                std::slice::from_ref(&(kind).to_string()),
            );
            return Type::Error;
        }
        Type::TypeRef {
            name: "cap".into(),
            args: vec![Type::TypeRef {
                name: kind,
                args: Vec::new(),
            }],
        }
    }

    // ----- duyệt chương trình -----

    /// **VD-265** — chữ ký phương thức `impl` vào `sigs`/`env` (cùng quy tắc hàm cấp tệp:
    /// giữ `TypeRef{"T"}` khi hợp nhất call-site, thân dùng bản đã xoá generic).
    /// Không đẩy vào `item_types` (tên phương thức không phải item cấp tệp).
    pub(crate) fn dang_ky_sig_phuong_thuc(&mut self, f: &HFn, recv: Option<&Type>) {
        let luu = std::mem::take(&mut self.generic_scope);
        self.generic_scope = f.generics.clone();
        let raw_params: Vec<Type> = f
            .params
            .iter()
            .map(|p| {
                // **VD-270**: `self` của `impl Hop[T]` mang kiểu nhận **còn ký hiệu**
                // (`TypeRef{"Hop", [T]}`) để `hop_nhat` buộc được `T` từ đối số thật
                // (`Hop[int]`) rồi thay vào kiểu trả. HParam.ty vẫn `{error}` (VD-262) nên
                // chỉ chèn ở đây — thân phương thức không đổi chẩn đoán.
                if p.is_self && !f.generics.is_empty() {
                    if let Some(t) = recv {
                        return t.clone();
                    }
                }
                self.resolve_ann(&p.ty, p.span)
            })
            .collect();
        let raw_ret = self.resolve_ann(&f.ret, f.span);
        self.generic_scope = luu;
        let params: Vec<Type> = raw_params
            .iter()
            .map(|t| self.chuan(&erase_gen(t, &f.generics)))
            .collect();
        let ret = self.chuan(&erase_gen(&raw_ret, &f.generics));
        let ty = Type::Fn(params.clone().into_boxed_slice(), Box::new(ret.clone()));
        self.set_ty(f.sym, ty);
        let generic_bounds = self.bounds_cho_impl(recv, &f.generic_bounds);
        if let Some(slot) = self.sigs.get_mut(f.sym as usize) {
            *slot = Some(FnSig {
                name: f.name.clone(),
                is_async: f.is_async,
                params: f
                    .params
                    .iter()
                    .zip(params.iter())
                    .map(|(p, t)| (p.name.clone(), t.clone(), p.default.is_some(), p.named))
                    .collect(),
                ret,
                variadic: f.params.last().map(|p| p.variadic).unwrap_or(false),
                generics: f.generics.clone(),
                generic_bounds,
                raw_params,
                raw_ret,
            });
        }
    }
}
