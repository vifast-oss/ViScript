// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296c** — API tra cứu chữ ký (`sig_of`/`sig_builtin`/`la_std`/`hoan`/…).

use super::builtin::BUILTIN_FUNCS;
use super::dinh_nghia::StdFn;
use super::registry::{StdId, FUNCS, MODULES};

/// Tra chữ ký **builtin trần** theo tên (`panic`).
pub fn sig_builtin(name: &str) -> Option<&'static StdFn> {
    BUILTIN_FUNCS.iter().find(|f| f.name == name)
}

/// Tên **đã biết nhưng chưa hỗ trợ** ở VS1c — dùng để báo `VS0301` với thông điệp riêng.
/// (ST-33: `json.decode` **đã có** ⇒ bảng **rỗng**; giữ API cho các tên hoãn sau này.)
pub const HA_CHUA_HO_TRO: [&str; 0] = [];

/// Tra chữ ký theo tên đầy đủ.
///
/// **ST-1652 (v0.73.0)**: tra O(1) qua `StdId::from_name` (match sinh compile-time) rồi lấy
/// `FUNCS[id.index()]` thay quét tuyến tính 665 phần tử mỗi lần gọi `std/*`; cùng kết quả,
/// `FUNCS` ↔ `StdId` khoá bởi test registry.
pub fn sig_of(name: &str) -> Option<&'static StdFn> {
    StdId::from_name(name).map(|id| &FUNCS[id.index()])
}

/// **ST-710 (VD-761)** — chữ ký in được cho một hàm `std.*`/builtin/method (`vis repl :doc`).
///
/// - Tên đầy đủ `str.split` hoặc builtin `len` ⇒ `(tham số) -> kiểu trả`;
/// - Tên method dạng `<recv_ten>.<ten>` (vd `map.entries`) ⇒ dùng `hien_thi` của bảng method.
pub fn chu_ky(ten: &str) -> Option<String> {
    if let Some(f) = sig_of(ten).or_else(|| sig_builtin(ten)) {
        let mut out = format!("{}(", f.name);
        for (i, p) in f.params.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            out.push_str(&super::ty::ten_ty(p));
        }
        out.push_str(") -> ");
        out.push_str(&super::ty::ten_ty(&f.ret));
        return Some(out);
    }
    let (recv, method) = ten.rsplit_once('.')?;
    crate::builtin_method::tra(recv, method).map(|m| m.hien_thi.to_string())
}

/// `true` nếu `name` là hàm `std.*` đã cấp.
pub fn la_std(name: &str) -> bool {
    sig_of(name).is_some()
}

/// `true` nếu `name` là tên std **đã biết nhưng hoãn** (báo thông điệp riêng).
pub fn hoan(name: &str) -> bool {
    HA_CHUA_HO_TRO.contains(&name)
}

/// `true` nếu `m` là module std được hỗ trợ.
pub fn module_ho_tro(m: &str) -> bool {
    MODULES.contains(&m)
}

/// **VD-270 (path.normalize)** — module đích của sugar R5c khi tên **không** thuộc module lõi
/// của kiểu nhận: `s.normalize()` ≡ `path.normalize(s)` (đường dẫn POSIX là chuỗi). Chỉ trả
/// `Some` cho cặp đã được duyệt; caller giữ module mặc định khi `None`.
pub fn module_sugar(module: &str, ten: &str) -> Option<&'static str> {
    match (module, ten) {
        ("str", "normalize") => Some("path"),
        _ => None,
    }
}

/// **ST-1393 (0.14-1, VD-1010)** — bảng bí danh phương thức ngắn cho bảy kiểu thời gian hạng
/// nhất: `(khóa loại, tên method, tên hàm std/time)` — một nguồn cho tyck/runtime/REPL.
const TIME_METHOD_ALIASES: &[(&str, &str, &str)] = &[
    ("instant", "epoch_ms", "instant_ms"),
    ("instant", "add_ms", "instant_add_ms"),
    ("instant", "diff_ms", "instant_diff_ms"),
    ("instant", "format_utc", "instant_format_utc"),
    ("datetime", "format", "datetime_format"),
    ("datetime", "instant", "datetime_instant"),
    ("datetime", "epoch_ms", "datetime_ms"),
    ("datetime", "offset", "datetime_offset"),
    ("datetime", "plain", "datetime_plain"),
    ("datetime", "add_ms", "datetime_add_ms"),
    ("datetime", "weekday", "datetime_weekday"),
    ("timezone", "name", "zone_name"),
    ("timezone", "is_fixed", "zone_is_fixed"),
    ("timezone", "offset_at", "zone_offset_at"),
    ("zoned", "instant", "zoned_instant"),
    ("zoned", "epoch_ms", "zoned_ms"),
    ("zoned", "zone", "zoned_zone"),
    ("zoned", "offset", "zoned_offset"),
    ("zoned", "format", "zoned_format"),
    ("zoned", "plain", "zoned_plain"),
    ("zoned", "to_datetime", "zoned_datetime"),
    ("zoned", "with_zone", "zoned_with_zone"),
    ("zoned", "add_ms", "zoned_add_ms"),
    ("zoned", "start_of_day", "zoned_start_of_day"),
    ("date", "year", "date_year"),
    ("date", "month", "date_month"),
    ("date", "day", "date_day"),
    ("date", "weekday", "date_weekday"),
    ("date", "format", "date_format"),
    ("date", "add_days", "date_add_days"),
    ("date", "diff_days", "date_diff_days"),
    ("plain_time", "hour", "plain_time_hour"),
    ("plain_time", "minute", "plain_time_minute"),
    ("plain_time", "second", "plain_time_second"),
    ("plain_time", "millisecond", "plain_time_ms"),
    ("plain_time", "format", "plain_time_format"),
    ("plain_time", "add_ms", "plain_time_add_ms"),
    ("plain_datetime", "date", "plain_datetime_date"),
    ("plain_datetime", "time", "plain_datetime_time"),
    ("plain_datetime", "weekday", "plain_datetime_weekday"),
    ("plain_datetime", "format", "plain_datetime_format"),
    ("plain_datetime", "add_ms", "plain_datetime_add_ms"),
    ("plain_datetime", "at_offset", "plain_datetime_at_offset"),
    ("plain_datetime", "epoch_ms", "plain_datetime_ms"),
    ("plain_datetime", "in_zone", "zoned_from_plain"),
];

/// Trả tên hàm `std/time.<tên>` (không kèm module) của bí danh method ngắn; typechecker,
/// runtime và REPL dùng chung bảng `TIME_METHOD_ALIASES`.
pub fn time_method_alias(recv_kind: &str, ten: &str) -> Option<&'static str> {
    TIME_METHOD_ALIASES
        .iter()
        .find(|(k, m, _)| *k == recv_kind && *m == ten)
        .map(|(_, _, fn_name)| *fn_name)
}

/// **ST-1406** — liệt kê cặp `(method ngắn, tên hàm std/time)` của một loại thời gian (cho
/// REPL `:doc Instant.`/`:doc PlainDate.`/`:doc timezone.`…), theo thứ tự khai trong bảng.
pub fn time_method_aliases(
    recv_kind: &str,
) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
    TIME_METHOD_ALIASES
        .iter()
        .filter(move |(k, _, _)| *k == recv_kind)
        .map(|(_, ten, fn_name)| (*ten, *fn_name))
}

/// **ST-1413** — tên hiển thị chính tắc của bảy kiểu thời gian ↔ khóa loại dùng trong bảng
/// alias (`Instant` ↔ `instant`, `PlainDate` ↔ `date`, …) — một nguồn cho REPL `:doc`/completion.
pub const TIME_TYPE_KINDS: &[(&str, &str)] = &[
    ("Instant", "instant"),
    ("DateTime", "datetime"),
    ("TimeZone", "timezone"),
    ("ZonedDateTime", "zoned"),
    ("PlainDate", "date"),
    ("PlainTime", "plain_time"),
    ("PlainDateTime", "plain_datetime"),
];

/// **ST-1413** — chấp nhận tên kiểu hiển thị (`Instant`, `PlainDate`, …), khóa loại (`instant`,
/// `date`, …) và bí danh ngắn `zoned`/`plain_time`/`plain_datetime`; trả khóa loại.
pub fn time_kind_tu_ten(recv: &str) -> Option<&'static str> {
    if let Some((_, kind)) = TIME_TYPE_KINDS.iter().find(|(ten, _)| *ten == recv) {
        return Some(*kind);
    }
    match recv {
        "instant" | "datetime" | "timezone" | "zoned" | "date" | "plain_time"
        | "plain_datetime" => Some(match recv {
            "instant" => "instant",
            "datetime" => "datetime",
            "timezone" => "timezone",
            "zoned" => "zoned",
            "date" => "date",
            "plain_time" => "plain_time",
            _ => "plain_datetime",
        }),
        "Zoned" => Some("zoned"),
        _ => None,
    }
}

/// Mọi hàm thuộc module `m` (tên đầy đủ), theo thứ tự khai.
pub fn funcs_cua(m: &str) -> impl Iterator<Item = &'static StdFn> {
    let tien = format!("{m}.");
    FUNCS.iter().filter(move |f| f.name.starts_with(&tien))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **ST-1406** — bảng alias thời gian là một nguồn: mọi tên hàm đều có trong `FUNCS` và
    /// tra ngược đúng cặp `(kind, method)`, không trùng cặp.
    #[test]
    fn bang_alias_thoi_gian_khop_funcs_va_khong_trung() {
        let mut seen = std::collections::BTreeSet::new();
        for (kind, method, fn_name) in TIME_METHOD_ALIASES {
            assert!(
                seen.insert((*kind, *method)),
                "alias trùng ({kind}, {method})"
            );
            assert_eq!(
                time_method_alias(kind, method),
                Some(*fn_name),
                "tra ngược ({kind}, {method})"
            );
            let full = format!("time.{fn_name}");
            assert!(
                sig_of(&full).is_some(),
                "alias trỏ hàm không tồn tại `{full}`"
            );
        }
        for kind in [
            "instant",
            "datetime",
            "timezone",
            "zoned",
            "date",
            "plain_time",
            "plain_datetime",
        ] {
            assert!(
                time_method_aliases(kind).next().is_some(),
                "loại `{kind}` phải có ít nhất một alias"
            );
        }
        assert_eq!(time_method_alias("instant", "khong_co"), None);
    }
}

#[cfg(test)]
mod tests_st1652 {
    use super::*;

    /// **ST-1652 (v0.73.0)**: `sig_of` tra O(1) qua `StdId::from_name` khớp tên + `None` với tên lạ.
    #[test]
    fn st1652_sig_of_tra_nhanh() {
        for ten in [
            "map.insert",
            "map.remove",
            "str.trim",
            "http.get",
            "json.encode",
        ] {
            let f = sig_of(ten).expect("tên std hợp lệ");
            assert_eq!(f.name, ten);
            let id = StdId::from_name(ten).expect("StdId khớp");
            assert_eq!(f.name, id.as_str());
        }
        assert!(sig_of("khong.co.ham.nay").is_none());
    }
}
