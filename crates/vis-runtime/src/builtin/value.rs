// SPDX-License-Identifier: MIT OR Apache-2.0
//! **VD-208 (2)** — dựng **giá trị dựng sẵn** qua builtin nội bộ `$value:<tên>`.
//!
//! `$value:` là một **sơ đồ nội bộ**: không tên nào viết được trong mã nguồn (`:` không hợp lệ
//! trong tên dựng sẵn) — chỉ codegen phát ra. Dùng lại opcode `CallBuiltin` (không thêm mã mới).

use vis_core::value::Value;

/// Dựng `Value::Builtin(<tên>)` nếu `ten` là tên dựng sẵn hợp lệ; `None` nếu không.
pub(crate) fn value_builtin(ten: &str) -> Option<Value> {
    match ten {
        "print" => Some(Value::Builtin("print")),
        "len" => Some(Value::Builtin("len")),
        "str" => Some(Value::Builtin("str")),
        // **ST-791**: `int`/`float` là tên dựng sẵn (ép kiểu lõi) — VM phải dựng được như
        // interp để `print(int)`/`print(float)` không lệch engine.
        "int" => Some(Value::Builtin("int")),
        "float" => Some(Value::Builtin("float")),
        // **ST-1292**: `path` là tên dựng sẵn dùng được như giá trị ở cả interp và VM.
        "path" => Some(Value::Builtin("path")),
        "echo" => Some(Value::Builtin("echo")),
        "lines" => Some(Value::Builtin("lines")),
        "take" => Some(Value::Builtin("take")),
        "Ok" => Some(Value::Builtin("Ok")),
        "Err" => Some(Value::Builtin("Err")),
        "Some" => Some(Value::Builtin("Some")),
        "ref" => Some(Value::Builtin("ref")),
        "weak" => Some(Value::Builtin("weak")),
        // **VD-267**: `panic` là giá trị gọi được (`let f = panic; f("x")`).
        "panic" => Some(Value::Builtin("panic")),
        // **ST-888**: thành viên `std.*` dùng như giá trị — payload ngắn `module.ham` (cùng
        // dạng `builtin_name` của interp để `print(f)` in `<builtin bytes.len>` ở mọi engine).
        // Nhận cả tên đầy đủ `std.bytes.len` lẫn tên ngắn `bytes.len` (codegen phát tên ngắn).
        _ => ten
            .strip_prefix("std/")
            .and_then(vis_hir::stdlib::sig_of)
            .or_else(|| vis_hir::stdlib::sig_of(ten))
            .map(|f| Value::Builtin(f.name)),
    }
}
