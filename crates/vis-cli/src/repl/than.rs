// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1239** — helper tách cơ cấu khỏi tệp cha.
use super::*;

/// **ST-1064** — đọc tệp `:load` có trần: từ chối FIFO/không phải tệp thường trước khi mở,
/// đọc handle `take(max+1)`, UTF-8 giữ nguyên thông điệp chuẩn thư viện.
pub(super) fn doc_tep_load(path: &str) -> io::Result<String> {
    // **ST-1172**: helper fsio chung (O_NONBLOCK + kiểm handle + trần), giữ thông điệp cũ.
    vis_core::host::fsio::doc_chuoi_thuong_co_tran(
        std::path::Path::new(path),
        MAX_LOAD_BYTES as u64,
        false,
    )
}

/// **ST-1312 (VD-956)** — chữ ký khai báo do người dùng định nghĩa trong phiên (`:doc`).
/// Trả `None` nếu không khớp tên; ưu tiên `impl`/`trait` theo dạng `Type.method`, rồi tới item
/// cấp tệp, cuối cùng là phương thức khớp tên duy nhất.
pub(super) fn chu_ky_nguoi_dung(loaded: &vis_loader::modules::Loaded, ten: &str) -> Vec<String> {
    use vis_hir::hir::{HFn, HItem};
    use vis_hir::FnKind;

    fn gen_cua(f: &HFn) -> String {
        if f.generics.is_empty() {
            return String::new();
        }
        let mut ds = Vec::new();
        for g in &f.generics {
            let bounds = f
                .generic_bounds
                .iter()
                .find(|(n, _)| n == g)
                .map(|(_, b)| b.join(" + "));
            match bounds {
                Some(b) if !b.is_empty() => ds.push(format!("{g}: {b}")),
                _ => ds.push(g.clone()),
            }
        }
        format!("[{}]", ds.join(", "))
    }

    fn chu_ky_ham(f: &HFn, loaded: &vis_loader::modules::Loaded, prefix: Option<&str>) -> String {
        let params: Vec<String> = f
            .params
            .iter()
            .map(|p| {
                if p.is_self {
                    if p.is_var_self {
                        "var self".to_string()
                    } else {
                        "self".to_string()
                    }
                } else {
                    let named = if p.named { "--" } else { "" };
                    format!("{named}{}: {}", p.name, loaded.types.show(&p.ty))
                }
            })
            .collect();
        let ten = match prefix {
            Some(p) => format!("{p}.{}", f.name),
            None => f.name.clone(),
        };
        let mut dau = match f.kind {
            FnKind::Cmd => "cmd ".to_string(),
            FnKind::Test => "test fn ".to_string(),
            FnKind::Bench => "bench fn ".to_string(),
            _ => {
                if f.is_async {
                    "async fn ".to_string()
                } else {
                    "fn ".to_string()
                }
            }
        };
        dau.push_str(&format!(
            "{ten}{}({}) -> {}",
            gen_cua(f),
            params.join(", "),
            loaded.types.show(&f.ret)
        ));
        dau
    }

    fn gen_cua_generic(generics: &[String], bounds: &[(String, Vec<String>)]) -> String {
        if generics.is_empty() {
            return String::new();
        }
        let ds: Vec<String> = generics
            .iter()
            .map(|g| {
                let b = bounds
                    .iter()
                    .find(|(n, _)| n == g)
                    .map(|(_, b)| b.join(" + "));
                match b {
                    Some(b) if !b.is_empty() => format!("{g}: {b}"),
                    _ => g.clone(),
                }
            })
            .collect();
        format!("[{}]", ds.join(", "))
    }

    if let Some((loai, method)) = ten.split_once('.') {
        let mut out = Vec::new();
        for it in &loaded.hir.items {
            match it {
                HItem::Impl(i) if i.ty.name() == loai || loaded.types.show(&i.ty) == loai => {
                    for m in &i.methods {
                        if m.name == method {
                            out.push(chu_ky_ham(m, loaded, Some(loai)));
                        }
                    }
                }
                HItem::Trait(t) if t.name == loai => {
                    for m in &t.methods {
                        if m.name == method {
                            out.push(chu_ky_ham(m, loaded, Some(loai)));
                        }
                    }
                }
                // **ST-1330 (VD-969)**: `:doc Type.field` và `:doc Enum.Variant`.
                HItem::Rec(r) if r.name == loai => {
                    for f in &r.fields {
                        if f.name == method {
                            out.push(format!("{}: {}", f.name, loaded.types.show(&f.ty)));
                        }
                    }
                }
                HItem::Enum(e) if e.name == loai => {
                    for v in &e.variants {
                        if v.name == method {
                            if v.fields.is_empty() {
                                out.push(v.name.clone());
                            } else {
                                let fs: Vec<String> = v
                                    .fields
                                    .iter()
                                    .map(|f| format!("{}: {}", f.name, loaded.types.show(&f.ty)))
                                    .collect();
                                out.push(format!("{}({})", v.name, fs.join(", ")));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if !out.is_empty() {
            return out;
        }
    }

    for it in &loaded.hir.items {
        match it {
            HItem::Fn(f) if f.name == ten => return vec![chu_ky_ham(f, loaded, None)],
            HItem::Extern(x) if x.name == ten => {
                // **ST-1351 (VD-990)**: giữ `--tên` và `...rest: T` đúng như nguồn (variadic hạ
                // thành `list[T]` trong HIR, bỏ lớp list khi hiển thị).
                let params: Vec<String> = x
                    .params
                    .iter()
                    .map(|p| {
                        let mut s = String::new();
                        if p.named {
                            s.push_str("--");
                        }
                        if p.variadic {
                            s.push_str("...");
                        }
                        s.push_str(&p.name);
                        s.push_str(": ");
                        let ty = if p.variadic {
                            match &p.ty {
                                vis_hir::Type::List(inner) => inner.as_ref(),
                                other => other,
                            }
                        } else {
                            &p.ty
                        };
                        s.push_str(&loaded.types.show(ty));
                        s
                    })
                    .collect();
                return vec![format!("extern cmd {}({})", x.name, params.join(", "))];
            }
            HItem::Rec(r) if r.name == ten => {
                let fields: Vec<String> = r
                    .fields
                    .iter()
                    .map(|f| format!("{}: {}", f.name, loaded.types.show(&f.ty)))
                    .collect();
                return vec![format!(
                    "type {}{} {{ {} }}",
                    r.name,
                    gen_cua_generic(&r.generics, &r.generic_bounds),
                    fields.join(", ")
                )];
            }
            HItem::Enum(e) if e.name == ten => {
                let variants: Vec<String> = e
                    .variants
                    .iter()
                    .map(|v| {
                        if v.fields.is_empty() {
                            v.name.clone()
                        } else {
                            let fs: Vec<String> = v
                                .fields
                                .iter()
                                .map(|f| format!("{}: {}", f.name, loaded.types.show(&f.ty)))
                                .collect();
                            format!("{}({})", v.name, fs.join(", "))
                        }
                    })
                    .collect();
                return vec![format!(
                    "enum {}{} {{ {} }}",
                    e.name,
                    gen_cua_generic(&e.generics, &e.generic_bounds),
                    variants.join(", ")
                )];
            }
            HItem::Alias(a) if a.name == ten => {
                return vec![format!(
                    "{} {} = {}",
                    if a.is_newtype { "newtype" } else { "alias" },
                    a.name,
                    loaded.types.show(&a.ty)
                )];
            }
            HItem::Const(c) if c.name == ten => {
                return vec![format!("const {}: {}", c.name, loaded.types.show(&c.ty))];
            }
            HItem::Trait(t) if t.name == ten => {
                let ms: Vec<String> = t
                    .methods
                    .iter()
                    .map(|m| {
                        format!(
                            "fn {}({}) -> {}",
                            m.name,
                            m.params
                                .iter()
                                .map(|p| if p.is_self {
                                    "self".to_string()
                                } else {
                                    format!("{}: {}", p.name, loaded.types.show(&p.ty))
                                })
                                .collect::<Vec<_>>()
                                .join(", "),
                            loaded.types.show(&m.ret)
                        )
                    })
                    .collect();
                return vec![format!("trait {} {{ {} }}", t.name, ms.join("; "))];
            }
            _ => {}
        }
    }

    let mut out = Vec::new();
    for it in &loaded.hir.items {
        match it {
            HItem::Impl(i) => {
                for m in &i.methods {
                    if m.name == ten {
                        out.push(chu_ky_ham(m, loaded, Some(&i.ty.name())));
                    }
                }
            }
            HItem::Trait(t) => {
                for m in &t.methods {
                    if m.name == ten {
                        out.push(chu_ky_ham(m, loaded, Some(&t.name)));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// **ST-1327 (VD-966)** — liệt kê thành viên khi `:doc <receiver>.`: hàm `std/<receiver>.*`,
/// phương thức lõi `METHODS` (và `SHOW_UNIVERSAL` cho `*`), trường bản ghi + phương thức
/// `impl`/trait của phiên; khử trùng theo nhãn đầy đủ, sắp theo byte.
pub(super) fn liet_ke_thanh_vien(
    loaded: Option<&vis_loader::modules::Loaded>,
    recv: &str,
) -> Vec<String> {
    use vis_hir::hir::HItem;
    let prefix = format!("{recv}.");
    let mut ds: Vec<(String, String)> = Vec::new();
    let mut da: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    // **ST-1353 (VD-992)**: `:doc std.` liệt kê mọi module chuẩn kèm số hàm.
    if recv == "std" {
        for m in vis_hir::stdlib::MODULES {
            let label = format!("std.{m}");
            if da.insert(label.clone()) {
                let n = vis_hir::stdlib::FUNCS
                    .iter()
                    .filter(|f| {
                        f.name
                            .split_once('.')
                            .is_some_and(|(modname, _)| modname == m)
                    })
                    .count();
                ds.push((label, format!("std/{m} ({n} hàm)")));
            }
        }
    }
    for f in vis_hir::stdlib::FUNCS.iter() {
        if f.name.starts_with(&prefix) && da.insert(f.name.to_string()) {
            if let Some(sig) = vis_hir::stdlib::chu_ky(f.name) {
                ds.push((f.name.to_string(), sig));
            }
        }
    }
    for m in vis_hir::builtin_method::METHODS.iter() {
        if m.recv_ten == recv {
            let label = format!("{}.{}", m.recv_ten, m.ten);
            if da.insert(label.clone()) {
                ds.push((label, m.hien_thi.to_string()));
            }
        }
    }
    // **ST-1406**: `:doc Instant.`/`:doc PlainDate.`/`:doc ZonedDateTime.`/`:doc timezone.`…
    // liệt kê method sugar của bảy kiểu thời gian kèm chữ ký hàm std/time tương ứng.
    let kind_tg = match recv {
        "instant" | "Instant" => Some("instant"),
        "datetime" | "DateTime" => Some("datetime"),
        "timezone" | "TimeZone" => Some("timezone"),
        "zoned" | "ZonedDateTime" | "zoned_datetime" => Some("zoned"),
        "date" | "PlainDate" => Some("date"),
        "plain_time" | "PlainTime" => Some("plain_time"),
        "plain_datetime" | "PlainDateTime" => Some("plain_datetime"),
        _ => None,
    };
    if let Some(kind) = kind_tg {
        for (method, fn_name) in vis_hir::stdlib::time_method_aliases(kind) {
            let label = format!("{recv}.{method}");
            if da.insert(label.clone()) {
                let sig = vis_hir::stdlib::chu_ky(&format!("time.{fn_name}"))
                    .unwrap_or_else(|| format!("time.{fn_name}"));
                ds.push((label, sig));
            }
        }
    }
    if recv == "*" {
        let m = &vis_hir::builtin_method::SHOW_UNIVERSAL;
        let label = format!("*.{}", m.ten);
        if da.insert(label.clone()) {
            ds.push((label, m.hien_thi.to_string()));
        }
    }
    if let Some(loaded) = loaded {
        for it in &loaded.hir.items {
            match it {
                HItem::Rec(r) if r.name == recv => {
                    for f in &r.fields {
                        let label = format!("{recv}.{}", f.name);
                        if da.insert(label.clone()) {
                            ds.push((label, format!("{}: {}", f.name, loaded.types.show(&f.ty))));
                        }
                    }
                }
                HItem::Enum(e) if e.name == recv => {
                    for v in &e.variants {
                        let label = format!("{recv}.{}", v.name);
                        if da.insert(label.clone()) {
                            let chu = if v.fields.is_empty() {
                                v.name.clone()
                            } else {
                                let fs: Vec<String> = v
                                    .fields
                                    .iter()
                                    .map(|f| format!("{}: {}", f.name, loaded.types.show(&f.ty)))
                                    .collect();
                                format!("{}({})", v.name, fs.join(", "))
                            };
                            ds.push((label, chu));
                        }
                    }
                }
                HItem::Impl(i) if i.ty.name() == recv || loaded.types.show(&i.ty) == recv => {
                    for m in &i.methods {
                        let label = format!("{recv}.{}", m.name);
                        if da.insert(label.clone()) {
                            if let Some(sig) = chu_ky_nguoi_dung(loaded, &label).into_iter().next()
                            {
                                ds.push((label, sig));
                            }
                        }
                    }
                }
                HItem::Trait(t) if t.name == recv => {
                    for m in &t.methods {
                        let label = format!("{recv}.{}", m.name);
                        if da.insert(label.clone()) {
                            if let Some(sig) = chu_ky_nguoi_dung(loaded, &label).into_iter().next()
                            {
                                ds.push((label, sig));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    ds.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    ds.into_iter().map(|(l, s)| format!("{l}  {s}")).collect()
}

pub(super) fn help() -> Vec<&'static str> {
    vec![
        ":help          trợ giúp",
        ":type <expr>   in kiểu tĩnh của biểu thức",
        ":doc <tên|recv.> in chữ ký std/builtin/method hoặc khai báo trong phiên; `recv.` liệt kê thành viên (vd :doc str.split, :doc list.)",
        ":env           liệt kê tên + kiểu tĩnh của phiên",
        ":load <tệp>    nộp cả tệp như một khối (không in giá trị cuối)",
        ":reset         xoá trạng thái phiên",
        ":quit          thoát",
    ]
}

/// **ST-824** — in giá trị biểu thức: chuỗi bọc nháy kép, còn lại `Value::show()`.
pub(super) fn hien_gia_tri(v: &vis_core::Value) -> String {
    match v {
        vis_core::Value::Str(s) => format!("{s:?}"),
        other => other.show(),
    }
}

pub(super) fn usage_text() -> &'static str {
    "dùng: vis repl [--lang vi|en|ja|zh|ko] [--format text|viterm]"
}

/// **ST-1216** — ngôn ngữ mặc định: `VIS_LANG` > `[diagnostics] lang` trong `vis.toml`
/// (parent-walk từ cwd) > `vi`; `--lang` trên CLI thắng vòng này.
pub(super) fn lang_mac_dinh() -> Lang {
    if let Some(l) = std::env::var("VIS_LANG").ok().and_then(|v| Lang::parse(&v)) {
        return l;
    }
    vis_pkg::pkg::vis_toml::doc_vis_toml(std::path::Path::new("."))
        .ok()
        .flatten()
        .and_then(|(_, t)| t.diag_lang.as_deref().and_then(Lang::parse))
        .unwrap_or(Lang::Vi)
}

pub(super) fn usage() -> ExitCode {
    eprintln!("{}", usage_text());
    ExitCode::from(2)
}

pub(super) fn su_kien_loi_runtime(d: &Diagnostic) -> SuKien {
    SuKien::ChanDoan(ChanDoan {
        // **ST-1399**: runtime error trong REPL cũng mang vị trí như chẩn đoán cú pháp/kiểu
        // (văn bản ảo `-`), để text/viterm không mất `line:col`.
        path: Some("-".to_string()),
        line: d.line,
        col: d.col,
        code: d.code.short.to_string(),
        message: d.message.clone(),
        msg_id: d.msg_id,
        args: d.args.clone(),
    })
}
