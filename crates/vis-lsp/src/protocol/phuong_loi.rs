// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-270** — hover **phương thức lõi** (`list`/`map`/`str`): `xs.get(0)`, `s.upper()`, `m.get(k)`.
//!
//! Hai nguồn, cùng **một** hình dạng markdown:
//! 1. Bảng dùng chung `vis_hir::builtin_method::METHODS` (**ST-516 S2-5**,
//!    thay bảng `PHUONG_LOI` chép tay cũ). Chữ ký ghi tham số **gồm** người nhận.
//! 2. **Sugar R5c** (`x.f(a)` ≡ `<module>.f(x, a)` với `use std/<module>`) — lấy từ
//!    [`FUNCS`](vis_hir::stdlib::FUNCS),
//!    chỉ nhận khi tham số đầu khớp kiểu người nhận (vd `str.join` có tham số đầu `list[str]` ⇒
//!    `s.join(…)` **không** có hover, đúng như tyck từ chối).
//!
//! Không thêm gì vào completion: đây chỉ là tra cứu theo **kiểu tĩnh** của người nhận.

use vis_hir::stdlib::Ty;

/// Module của **kiểu tĩnh** người nhận nếu là kiểu có phương thức lõi.
///
/// Nhận đúng dạng `TypeTable::show` in ra (`str`, `list[int]`, `map[str, int]`); kiểu khác
/// (kể cả `??`/generic chưa chốt) ⇒ `None`, caller trả `null` chứ không đoán.
pub(super) fn module_cua_kieu(kieu: &str) -> Option<&'static str> {
    let k = kieu.trim();
    // **ST-814**: `T?` là `Option` **trước** mọi nhánh khác (`list[int]?` không phải `list`).
    // Caller đã thử `kieu_con` (bóc một lớp `?`) trước khi gọi, nên `Option[P]` vẫn hiện
    // thành viên của `P`.
    if k.ends_with('?') {
        return Some("Option");
    }
    if k == "str" {
        Some("str")
    } else if k == "path" {
        // **ST-1301 (VD-952)**: giá trị `path` có method sugar của `std/path` (`path.*`, ST-1300).
        Some("path")
    } else if matches!(
        k,
        "Instant"
            | "DateTime"
            | "TimeZone"
            | "ZonedDateTime"
            | "PlainDate"
            | "PlainTime"
            | "PlainDateTime"
    ) {
        Some("time")
    } else if k == "list" || k.starts_with("list[") {
        Some("list")
    } else if k == "map" || k.starts_with("map[") {
        Some("map")
    } else if k == "set" || k.starts_with("set[") {
        Some("set")
    } else if k == "stream" || k.starts_with("stream[") {
        Some("stream")
    } else if k == "Chan" || k.starts_with("Chan[") {
        // **ST-516 S2-5**: chỉ mở hover chan (completion giữ nguyên phạm vi
        // set/stream ở `goi_y`).
        Some("chan")
    } else if k == "Option" {
        Some("Option")
    } else if k == "Result" || k.starts_with("Result[") {
        // **ST-815**.
        Some("Result")
    } else {
        None
    }
}

/// Chữ ký lõi đã biết của `module.ten` — tra bảng dùng chung
/// `vis_hir::builtin_method` (ST-516 S2-5; bảng cũ `PHUONG_LOI` đã xoá,
/// hover lấy nguyên văn trường `hien_thi`).
fn chu_ky_loi(module: &str, ten: &str) -> Option<String> {
    vis_hir::builtin_method::METHODS
        .iter()
        .find(|m| m.recv_ten == module && m.ten == ten)
        .map(|m| m.hien_thi.to_string())
}

/// Tên kiểu trong `FUNCS` → hiển thị: biến kiểu `T`/`K`/`V`, `list[…]`, `map[…, …]`;
/// còn lại dùng [`Ty::ten`].
fn ten_ty(t: &Ty) -> String {
    match t {
        Ty::Var(i) => vis_hir::stdlib::ten_bien(*i).to_string(),
        Ty::List(x) => format!("list[{}]", ten_ty(x)),
        Ty::Map(k, v) => format!("map[{}, {}]", ten_ty(k), ten_ty(v)),
        _ => t.ten().to_string(),
    }
}

/// Tham số đầu của hàm `FUNCS` có nhận đúng **loại** người nhận không — cùng luật
/// `kiem_std_method` (người nhận là `list`/`map`/`str`).
///
/// **ST-380c**: `pub(super)` để completion trong `goi_y` dùng **chung** luật khớp người nhận
/// với hover — một nguồn duy nhất, không chép lại bảng điều kiện.
pub(super) fn khop_nhan(module: &str, dau: &Ty) -> bool {
    match module {
        "list" => matches!(dau, Ty::List(_) | Ty::ListStr),
        "map" => matches!(dau, Ty::Map(..)),
        "str" => matches!(dau, Ty::Str),
        // **ST-1301 (VD-952)**: `path.*` nhận `PathLike = str | path`; lọc theo người nhận path.
        "path" => matches!(dau, Ty::PathLike),
        _ => false,
    }
}

/// Chữ ký **sugar** của hàm `std/<module>` (`<module>.<ten>`) nếu tham số đầu khớp người nhận.
fn chu_ky_sugar(module: &str, ten: &str) -> Option<String> {
    let f = vis_hir::stdlib::sig_of(&format!("{module}.{ten}"))?;
    if !khop_nhan(module, f.params.first()?) {
        return None;
    }
    let tham: Vec<String> = f.params.iter().map(ten_ty).collect();
    Some(format!(
        "{}({}) -> {}",
        f.name,
        tham.join(", "),
        ten_ty(&f.ret)
    ))
}

/// Gợi ý phương thức lõi từ bảng dùng chung (dùng cho completion).
/// Trả (label, detail).
pub(super) fn goi_y_loi(module: &str, tien_to: &str) -> Vec<(String, String)> {
    vis_hir::builtin_method::METHODS
        .iter()
        .filter(|m| m.recv_ten == module && m.ten.starts_with(tien_to))
        .map(|m| (m.ten.to_string(), m.hien_thi.to_string()))
        .collect()
}

/// Chữ ký lõi/sugar cho `kieu.ten` (`ST-1325` dùng chung cho hover + signatureHelp).
pub(super) fn chu_ky_phuong(kieu: &str, ten: &str) -> Option<String> {
    let module = module_cua_kieu(kieu)?;
    chu_ky_loi(module, ten).or_else(|| chu_ky_sugar(module, ten))
}

/// Hover markdown cho `kieu.ten` nếu là phương thức lõi/sugar; `None` ⇒ caller trả `null`.
pub(super) fn hover(kieu: &str, ten: &str, lang: vis_diag::Lang) -> Option<String> {
    let module = module_cua_kieu(kieu)?;
    let chu_ky = chu_ky_phuong(kieu, ten)?;
    let mo_ta = match lang {
        vis_diag::Lang::Vi => format!("phương thức lõi của `{module}`"),
        vis_diag::Lang::En => format!("core method of `{module}`"),
        vis_diag::Lang::Ja => format!("`{module}` のコアメソッド"),
        vis_diag::Lang::Zh => format!("`{module}` 的核心方法"),
        vis_diag::Lang::Ko => format!("`{module}`의 핵심 메서드"),
    };
    Some(format!("```vis\n{chu_ky}\n```\n\n{mo_ta}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_stream_module_va_goi_y() {
        assert_eq!(module_cua_kieu("set[int]"), Some("set"));
        assert_eq!(module_cua_kieu("stream[str]"), Some("stream"));
        let set = goi_y_loi("set", "");
        let labels: Vec<_> = set.iter().map(|(l, _)| l.as_str()).collect();
        for m in [
            "len",
            "has",
            "add",
            "remove",
            "union",
            "intersect",
            "diff",
            "to_list",
            "symmetric_diff",
            "is_subset",
            "is_superset",
        ] {
            assert!(labels.contains(&m), "thiếu {m}");
        }
        // Bảng mới: có `first`, không còn nhãn giả next/for_each; `fold` đã có thật từ ST-1386.
        assert!(labels.contains(&"is_empty"), "set thiếu is_empty (S2-5)");
        // **ST-523a (VD-616)**: `list.to_set` phải xuất hiện trong gợi ý của list.
        let list = goi_y_loi("list", "");
        assert!(list.iter().any(|(l, _)| l == "to_set"), "list thiếu to_set");
        let st = goi_y_loi("stream", "");
        let labels: Vec<_> = st.iter().map(|(l, _)| l.as_str()).collect();
        for m in [
            "map",
            "filter",
            "take",
            "skip",
            "collect",
            "count",
            "first",
            "flat_map",
            "take_while",
            "drop_while",
            "enumerate",
            "chain",
            "zip",
            "fold",
            "any",
            "all",
            "find",
            "last",
            "nth",
        ] {
            assert!(labels.contains(&m), "thiếu {m}");
        }
        for fake in ["next", "for_each", "bogus_method"] {
            assert!(!labels.contains(&fake), "nhãn giả {fake} phải vắng mặt");
        }
        assert_eq!(module_cua_kieu("Chan[int]"), Some("chan"));
        // **ST-1301 (VD-952)**: receiver `path` ⇒ hover/completion từ `std/path` (`path.*`, PathLike).
        assert_eq!(module_cua_kieu("path"), Some("path"));
        assert!(khop_nhan("path", &Ty::PathLike));
        assert!(!khop_nhan("path", &Ty::ListStr));
        assert_eq!(
            hover("path", "basename", vis_diag::Lang::Vi).as_deref(),
            Some("```vis\npath.basename(str | path) -> str\n```\n\nphương thức lõi của `path`")
        );
        assert_eq!(
            chu_ky_loi("chan", "send").as_deref(),
            Some("chan.send(Chan[T], T) -> ()")
        );
    }

    /// **ST-814/815** — `Option`/`Result` có bảng phương thức riêng cho hover + completion.
    #[test]
    fn option_result_module_va_goi_y() {
        assert_eq!(module_cua_kieu("int?"), Some("Option"));
        assert_eq!(module_cua_kieu("list[int]?"), Some("Option"));
        assert_eq!(module_cua_kieu("Result[int, str]"), Some("Result"));
        let opt = goi_y_loi("Option", "");
        let labels: Vec<_> = opt.iter().map(|(l, _)| l.as_str()).collect();
        for m in [
            "is_some",
            "is_none",
            "unwrap_or",
            "unwrap_or_else",
            "map",
            "and_then",
            "filter",
            "ok_or",
            "expect",
        ] {
            assert!(labels.contains(&m), "Option thiếu {m}: {labels:?}");
        }
        let res = goi_y_loi("Result", "");
        let labels: Vec<_> = res.iter().map(|(l, _)| l.as_str()).collect();
        for m in [
            "is_ok",
            "is_err",
            "ok",
            "err",
            "unwrap_or",
            "unwrap_or_else",
            "map",
            "map_err",
            "and_then",
            "context",
            "expect",
        ] {
            assert!(labels.contains(&m), "Result thiếu {m}: {labels:?}");
        }
        assert_eq!(
            chu_ky_loi("Option", "map").as_deref(),
            Some("Option.map(Option[T], fn(T) -> U) -> U?")
        );
    }
}
