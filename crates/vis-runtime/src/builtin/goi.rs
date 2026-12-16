// SPDX-License-Identifier: MIT OR Apache-2.0
//! Bộ **điều phối lời gọi** builtin ([`call`]) và helper `exec` (ST-34).

use vis_syntax::Span;

use crate::codes::RT;
use vis_core::host::{KetQua, MucFs};
use vis_core::value::Value;

use super::{
    chuoi_quyen, sap_xep_theo_khoa, thoi_gian_utc, trap, trap_argtype, trap_arity, trap_dich, Host,
    KieuKhoa,
};

/// Tách `stdout` thành `list[str]` — **bỏ** newline cuối, không sinh dòng rỗng thừa (ST-34).
fn dong_cua(s: &str) -> Value {
    let mut t = s;
    if let Some(x) = t.strip_suffix('\n') {
        t = x;
    }
    let mut dong: Vec<Value> = Vec::new();
    if !t.is_empty() {
        for d in t.split('\n') {
            dong.push(Value::Str(d.to_string()));
        }
    }
    Value::list(dong)
}

/// Record `{stdout: list[str], stderr: list[str], code: int}` cho `| complete` (ST-34).
fn nha_ket_qua(kq: KetQua) -> Value {
    Value::record(
        String::new(),
        vec![
            ("stdout".into(), dong_cua(&kq.stdout)),
            ("stderr".into(), dong_cua(&kq.stderr)),
            ("code".into(), Value::Int(kq.code as i64)),
        ],
    )
}

/// **ST-380a** — ép kiểu lõi `int(x)`/`float(x)`, dùng chung cho interp và VM.
///
/// Nhận `int`/`float`/`bool`; `str` bị **từ chối rõ ràng** (dùng `str.parse_int`/
/// `str.parse_float` — VD-270) nên không có trap ngầm. `float → int` cắt về 0 và
/// chặn `NaN`/∞/vượt miền bằng `VS0507`, không để Rust `as i64` bão hoà im lặng
/// (cùng nguyên tắc VD-243 #172 ở `pct_nhan_f64`).
fn ep_kieu(name: &str, args: &[Value], span: Span) -> vis_core::trap::R<Value> {
    if args.len() != 1 {
        return Err(trap_arity(
            name,
            "1",
            args.len(),
            format!("`{name}` cần 1 đối số"),
            span,
        ));
    }
    let muoi = name == "int";
    Ok(match &args[0] {
        Value::Int(i) => {
            if muoi {
                Value::Int(*i)
            } else {
                Value::Float(*i as f64)
            }
        }
        Value::Float(f) => {
            if muoi {
                // 2^63 — `i64::MAX as f64` làm tròn lên chính giá trị này.
                const GIOI: f64 = 9_223_372_036_854_775_808.0;
                if !f.is_finite() || *f < i64::MIN as f64 || *f >= GIOI {
                    return Err(super::overflow(span));
                }
                Value::Int(f.trunc() as i64)
            } else {
                Value::Float(*f)
            }
        }
        Value::Bool(b) => {
            if muoi {
                Value::Int(i64::from(*b))
            } else {
                Value::Float(if *b { 1.0 } else { 0.0 })
            }
        }
        Value::Str(sv) => {
            return Err(trap_argtype(
                name,
                1,
                "int/float/bool",
                sv.clone(),
                format!(
                    "`{name}` không nhận `str` — dùng `str.parse_{}()`",
                    if muoi { "int" } else { "float" }
                ),
                span,
            ))
        }
        other => {
            return Err(trap_argtype(
                name,
                1,
                "int/float/bool",
                other.show(),
                format!("`{name}` không nhận `{}`", other.show()),
                span,
            ))
        }
    })
}

pub fn call(
    host: &mut dyn Host,
    name: &str,
    args: Vec<Value>,
    span: Span,
) -> vis_core::trap::R<Value> {
    // **Sóng 185 (VD-582)**: `$json:encode[_pretty]` nội bộ của sugar `to json` — bóc Ok,
    // Err (không hữu hạn...) thành trap như hành vi cũ của `std.json.encode` qua sugar.
    if name == "$json:encode" || name == "$json:encode_pretty" {
        if args.len() != 1 {
            return Err(trap(RT, "nội bộ $json:encode: sai số đối số", span));
        }
        return vis_core::json::json_strict(&args[0], name.ends_with("_pretty"))
            .map(Value::Str)
            .map_err(|e| trap(RT, e, span));
    }
    // **ST-821**: `in`/`not in` hạ thành `$in(a, b)` — builtin nội bộ, phân xử theo kiểu `b`.
    if name == "$in" {
        let [a, b] = args.as_slice() else {
            return Err(trap(RT, "nội bộ `$in`: cần đúng 2 đối số", span));
        };
        return super::toan_tu::thuoc(a.clone(), b.clone(), span);
    }
    // **ST-302 (#8)**: runtime `derives Json` — descriptor do lower sinh, người dùng không thấy.
    if name == "$json:to" || name == "$json:from" {
        if args.len() != 2 {
            return Err(trap(RT, "derives Json: sai số đối số nội bộ", span));
        }
        let Value::Str(desc) = &args[1] else {
            return Err(trap(RT, "derives Json: thiếu descriptor", span));
        };
        if name == "$json:to" {
            return vis_core::json::derive::to_json(&args[0], desc)
                .map_err(|e| trap(RT, format!("to_json: {e}"), span));
        }
        return match vis_core::json::derive::from_json(&args[0], desc) {
            Ok(v) => Ok(Value::ok(v)),
            Err(e) => Ok(Value::err(Value::ban_ghi_error(e, None))),
        };
    }
    // **VD-208 (2)**: `$value:<tên>` — dựng **giá trị dựng sẵn** (dùng được như hàm ở cả hai
    // đường). `:` không hợp lệ trong tên ⇒ người dùng không viết được; `vis_fmt`/`check` không đụng.
    // **VD-218 (2026-11-18)**: tên `$value:…` **không bao giờ** xuất hiện ở thông báo lỗi/stack trace.
    if let Some(ten) = name.strip_prefix("$value:") {
        return super::value::value_builtin(ten)
            .ok_or_else(|| trap(RT, "giá trị dựng sẵn không xác định", span));
    }
    // **ST-293 (VD-274/VD-280)**: select nhiều kênh — logic/wait-set ở `rt/select.rs`.
    if matches!(
        name,
        "select_recv" | "select_recv_timeout" | "select_send" | "select_send_timeout"
    ) {
        return crate::rt::select::call(host, name, args, span);
    }
    // **ST-844 (ADR-022/VD-875)** — structured concurrency phase A (free builtin, không API-STD).
    if matches!(
        name,
        "task_cancel" | "task_await_timeout" | "task_all" | "task_race"
    ) {
        return super::task::goi(host, name, args, span);
    }
    // **ST-60 (VD-95)**: ba builtin **nội bộ** của async — tên có `$` ⇒ người dùng **không** viết
    // được. `Int` của chúng là **handle của host** (interp: `sym`; VM: chỉ số hàm bytecode),
    // **không** phải giá trị chương trình. Phòng thủ: bytecode đột biến ⇒ `VS0501`, **không** panic.
    if let Some(kieu) = name.strip_prefix('$') {
        // **ST-61 (VD-96)**: `$kenh(n)` — tạo kênh đệm `n` (`n ≥ 0`; âm ⇒ `VS0501`).
        if kieu == "kenh" {
            return match args.into_iter().next() {
                Some(Value::Int(cap)) => crate::rt::tao_kenh(host, cap, span),
                _ => Err(trap(
                    crate::codes::RT,
                    "`chan[T](n)` cần dung lượng `int`",
                    span,
                )),
            };
        }
        // **VD-241 §3** — nội bộ: nâng giá trị tới đủ `depth` lớp `Opt` (đối số 2).
        if kieu == "lift-opt" {
            return Ok(crate::lift::lift_opt_args(args));
        }
        // **ST-844c (ADR-022 §4)**: `$spawnfn(callee, args…)` — spawn closure/giá trị hàm.
        // Không Sendable qua pool ⇒ `VS0508` trước khi tạo task.
        if kieu == "spawnfn" {
            let mut it = args.into_iter();
            let Some(callee) = it.next() else {
                return Err(trap(crate::codes::RT, "`$spawnfn` thiếu giá trị hàm", span));
            };
            let con: Vec<Value> = it.collect();
            if host.worker_parallel() {
                return Err(trap_dich(
                    crate::codes::NOT_SENDABLE,
                    "`spawn` closure không Sendable khi `--workers > 1`",
                    span,
                    vis_diag::MsgId::NotSendable,
                    ["closure".to_string(), "spawnfn".to_string(), String::new()],
                ));
            }
            let ten = match &callee {
                Value::Fn(c) if !c.name.is_empty() => c.name.clone(),
                _ => "<closure>".to_string(),
            };
            let t = host.sched().borrow_mut().spawn_fn(callee, con, ten, span);
            return Ok(Value::Task(t));
        }
        if kieu == "await" {
            return match args.into_iter().next() {
                Some(Value::Task(t)) => host.await_task(&t, span),
                _ => Err(trap(crate::codes::RT, "`await` cần một `Task[T]`", span)),
            };
        }
        // **ST-844b (ADR-022 §3)**: ba builtin nội bộ của `scope:` — không có trong `API-STD`.
        if kieu == "scope_enter" {
            let h = host.sched().borrow_mut().scope_enter();
            return Ok(Value::Int(i64::from(h)));
        }
        if kieu == "scope_exit" {
            crate::rt::scope_exit(host, span)?;
            return Ok(Value::Unit);
        }
        if kieu == "scope_abort_one" {
            crate::rt::scope_abort_one(host, span);
            return Ok(Value::Unit);
        }
        // **ST-845b (ADR-023 §5)**: `$spawn_dyn(recv, "method", args…)` — spawn method động
        // (`d.m()` trên `dyn Trait`). Không có handle `int` đứng đầu như `$spawn`/`$tac_vu`.
        if kieu == "spawn_dyn" {
            let mut it = args.into_iter();
            let Some(recv) = it.next() else {
                return Err(trap(crate::codes::RT, "`$spawn_dyn` thiếu receiver", span));
            };
            let Some(Value::Str(method)) = it.next() else {
                return Err(trap(
                    crate::codes::RT,
                    "`$spawn_dyn` thiếu tên phương thức",
                    span,
                ));
            };
            let con: Vec<Value> = it.collect();
            return host.spawn_dyn_method(recv, &method, con, span);
        }
        let fi = match args.first() {
            Some(Value::Int(i)) if *i >= 0 && *i <= u32::MAX as i64 => *i as u32,
            _ => {
                return Err(trap(
                    crate::codes::RT,
                    format!("`{name}`: handle tác vụ không hợp lệ"),
                    span,
                ))
            }
        };
        let con: Vec<Value> = args.into_iter().skip(1).collect();
        return match kieu {
            "tac_vu" => {
                let t = host
                    .sched()
                    .borrow_mut()
                    .tao(fi, con, host.ten_than(fi), span);
                Ok(Value::Task(t))
            }
            "spawn" => {
                let ten = host.ten_than(fi);
                host.spawn_task(fi, con, ten, span)
            }
            _ => Err(trap(
                crate::codes::RT,
                format!("builtin nội bộ `{name}` chưa hỗ trợ"),
                span,
            )),
        };
    }
    // ST-27/ST-34: `exec.[complete.][raw.]<ten>` — chương trình ngoài, do **host** chạy.
    // - đối số 0: `argv` (`list[str]`); đối số 1 (ST-34): **stdin** (`str` hoặc `list[str]`);
    // - tiền tố `complete.` ⇒ trả **record** `{stdout, stderr, code}`, exit≠0 **không** là lỗi.
    if let Some(mut ten) = name.strip_prefix("exec.") {
        let mut complete = false;
        if let Some(t) = ten.strip_prefix("complete.") {
            ten = t;
            complete = true;
        }
        let mut raw = false;
        if let Some(t) = ten.strip_prefix("raw.") {
            ten = t;
            raw = true;
        }
        let ds: Vec<String> = match args.first() {
            Some(Value::List(xs)) => xs
                .iter()
                .map(|v| match v {
                    Value::Str(s) => s.clone(),
                    other => other.show(),
                })
                .collect(),
            _ => Vec::new(),
        };
        // **Một** quy tắc cho cả hai đường (ST-34): `list[str]` ⇒ nối `\n` **+ newline cuối**;
        // `str` ⇒ **nguyên văn** (không thêm newline); khác ⇒ `show()`.
        let stdin = match args.get(1) {
            Some(Value::Str(s)) => s.clone(),
            Some(Value::List(xs)) => {
                let mut t = xs
                    .iter()
                    .map(|v| match v {
                        Value::Str(s) => s.clone(),
                        other => other.show(),
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                if !t.is_empty() {
                    t.push('\n');
                }
                t
            }
            Some(other) => other.show(),
            None => String::new(),
        };
        if complete {
            return match host.ngoai_day_du(ten, &ds, &stdin, span) {
                Some(Ok(kq)) => Ok(nha_ket_qua(kq)),
                Some(Err(e)) => Err(e),
                None => Err(trap(
                    &vis_diag::COMMAND_CODES[3],
                    format!(
                        "chương trình ngoài `{ten}` chưa hỗ trợ ở môi trường này (không có host)"
                    ),
                    span,
                )),
            };
        }
        return match host.ngoai(ten, &ds, raw, &stdin, span) {
            Some(kq) => kq,
            None => Err(trap(
                &vis_diag::COMMAND_CODES[3],
                format!("chương trình ngoài `{ten}` chưa hỗ trợ ở môi trường này (không có host)"),
                span,
            )),
        };
    }
    // ST-26: `std.*` — một hiện thực dùng chung cho interp và VM (VD-55).
    if name.starts_with("std/") {
        return crate::stdlib::call(host, name.trim_start_matches("std/"), args, span);
    }
    // **ST-888**: `Value::Builtin` của `std.*` mang payload **ngắn** (`bytes.len`) — gọi qua
    // biến/HOF (`let f = bytes.len; f(b)`) phải dispatch cùng bảng `std.*`, không rơi trap.
    if vis_hir::stdlib::sig_of(name).is_some() {
        return crate::stdlib::call(host, name, args, span);
    }
    match name {
        "print" => {
            // **R6d (VD-178)**: nhiều đối số cách nhau **1 dấu cách**; `print()` ⇒ chỉ `\n`.
            let dong = args.iter().map(Value::show).collect::<Vec<_>>().join(" ");
            host.out().push_str(&dong);
            host.out().push('\n');
            Ok(Value::Unit)
        }
        "str" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "str",
                    "1",
                    args.len(),
                    "`str` cần 1 đối số",
                    span,
                ));
            }
            Ok(Value::Str(args[0].show()))
        }
        "stream" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "stream",
                    "1",
                    args.len(),
                    "`stream` cần 1 đối số",
                    span,
                ));
            }
            crate::builtin::method::stream_from_value(args.into_iter().next().unwrap(), span)
        }
        // **ST-380a** — ép kiểu lõi (tyck đã chặn `str`; runtime phòng thủ bytecode lạ).
        "int" | "float" => ep_kieu(name, &args, span),
        // **ST-79 (VD-108)**: `assert(điều_kiện)` cho `test fn`; sai ⇒ trap `VS0501` để
        // `vis test` in `not ok` (không thêm mã mới — yêu cầu ST-79).
        "assert" => super::assert::assert_builtin(&args, span),
        "assert_eq" => super::assert::assert_eq_builtin(&args, span),
        "assert_ne" => super::assert::assert_ne_builtin(&args, span),
        "assert_err" => super::assert::assert_err_builtin(&args, span),
        // **VD-267**: `panic(msg)` — trap `VS0501` (exit 101), không Rust panic/abort.
        "panic" => super::panic::panic_builtin(&args, span),
        // ST-18 — 3 lệnh builtin chế độ lệnh (`echo`/`lines`/`take`), thuần, không FS.
        "echo" => {
            if args.len() > 4 {
                return Err(trap_arity(
                    "echo",
                    "at most 4",
                    args.len(),
                    "`echo` nhận tối đa 4 đối số",
                    span,
                ));
            }
            let upper = match args.get(3) {
                Some(Value::Bool(b)) => *b,
                None => false,
                Some(other) => {
                    return Err(trap_argtype(
                        "echo",
                        4,
                        "bool",
                        other.show(),
                        "`--upper` cần `bool`",
                        span,
                    ))
                }
            };
            let mut phan: Vec<String> = Vec::new();
            for (idx, a) in args.iter().take(3).enumerate() {
                match a {
                    Value::Str(s) => {
                        if !s.is_empty() {
                            phan.push(s.clone());
                        }
                    }
                    _ => {
                        return Err(trap_argtype(
                            "echo",
                            idx + 1,
                            "str",
                            a.show(),
                            "`echo` cần đối số `str`",
                            span,
                        ))
                    }
                }
            }
            let kq = phan.join(" ");
            Ok(Value::Str(if upper { kq.to_uppercase() } else { kq }))
        }
        "lines" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "lines",
                    "1",
                    args.len(),
                    "`lines` cần 1 đối số",
                    span,
                ));
            }
            let Value::Str(s) = &args[0] else {
                return Err(trap_argtype(
                    "lines",
                    1,
                    "str",
                    args[0].show(),
                    "`lines` cần `str`",
                    span,
                ));
            };
            let mut ds: Vec<Value> = s.split('\n').map(|x| Value::Str(x.to_string())).collect();
            if matches!(ds.last(), Some(Value::Str(x)) if x.is_empty()) {
                ds.pop();
            }
            Ok(Value::list(ds))
        }
        "take" => {
            if args.len() != 2 {
                return Err(trap_arity(
                    "take",
                    "2",
                    args.len(),
                    "`take` cần 2 đối số",
                    span,
                ));
            }
            let (xs, n) = match (&args[0], &args[1]) {
                (Value::List(xs), Value::Int(n)) => (xs, n),
                (other, _) if !matches!(other, Value::List(_)) => {
                    return Err(trap_argtype(
                        "take",
                        1,
                        "list[str]",
                        args[0].show(),
                        "`take` cần `list[str]` và `int`",
                        span,
                    ))
                }
                (_, other) => {
                    return Err(trap_argtype(
                        "take",
                        2,
                        "int",
                        other.show(),
                        "`take` cần `list[str]` và `int`",
                        span,
                    ))
                }
            };
            let n = (*n).max(0) as usize;
            Ok(Value::list(xs.iter().take(n).cloned().collect()))
        }
        // ST-42: `ls`/`open` qua `FsHost` (thật hoặc `--fs-mock`).
        "ls" => {
            let p = match args.first() {
                Some(Value::Str(s)) => s.clone(),
                None => ".".to_string(),
                Some(other) => {
                    return Err(trap_argtype(
                        "ls",
                        1,
                        "str",
                        other.show(),
                        format!("`ls`: đường dẫn cần `str`, được `{}`", other.show()),
                        span,
                    ))
                }
            };
            let all = matches!(args.get(1), Some(Value::Bool(true)));
            let host = host.fs().ok_or_else(|| {
                // **ST-1254**: nhất quán exec — thiếu host hệ thống là VS0604, không phải VS0501.
                trap(
                    &vis_diag::COMMAND_CODES[3],
                    "`ls` chưa hỗ trợ ở môi trường này (không có host hệ tệp)",
                    span,
                )
            })?;
            let muc = host
                .list_entries(&p)
                .map_err(|e| trap(RT, format!("`ls {p}`: {e}"), span))?;
            let mut ds: Vec<MucFs> = muc
                .into_iter()
                .filter(|m| all || !m.name.starts_with('.'))
                .collect();
            // **Sắp theo tên (byte)** — ổn định giữa hệ tệp.
            ds.sort_by(|a, b| a.name.as_bytes().cmp(b.name.as_bytes()));
            let long = matches!(args.get(2), Some(Value::Bool(true)));
            Ok(Value::list(
                ds.into_iter()
                    .map(|m| {
                        // **ST-240 / VD-242 §4 (nợ #171)**: host ép `SystemTime` (u128 ns) sang
                        // `i64`; mtime > 2262 tràn thành số âm ⇒ `thoi_gian_utc` in năm 1861.
                        // Thời gian trước epoch là bất biến sai ở đây ⇒ thay bằng `–` (được VD-242
                        // cho phép) và kẹp `modified` về biên, không in số âm vô nghĩa.
                        let ns = m.modified_ns.max(0);
                        let hien_thoi = m.modified_ns >= 0;
                        let mut truong = vec![
                            ("name".to_string(), Value::Str(m.name)),
                            ("size".to_string(), Value::Size(m.size as i64)),
                            ("modified".to_string(), Value::Duration(ns)),
                            ("is_file".to_string(), Value::Bool(m.is_file)),
                        ];
                        let ten = if long {
                            truong.push(("mode".to_string(), Value::Str(chuoi_quyen(m.mode))));
                            truong.push((
                                "modified_time".to_string(),
                                Value::Str(if hien_thoi {
                                    thoi_gian_utc(ns)
                                } else {
                                    "–".to_string()
                                }),
                            ));
                            "FileEntryLong"
                        } else {
                            "FileEntry"
                        };
                        Value::record(ten, truong)
                    })
                    .collect(),
            ))
        }
        "open" => {
            // ST-56 (phòng thủ): bytecode bị **đột biến** (`fuzz_mutate`) có thể gọi với `argc`
            // sai ⇒ `args[0]` panic. Front end **đã** kiểm số đối số ⇒ mã hợp lệ không đổi.
            let p = match args.first() {
                Some(Value::Str(p)) => p,
                Some(other) => {
                    return Err(trap_argtype(
                        "open",
                        1,
                        "str",
                        other.show(),
                        "`open` cần `str`",
                        span,
                    ))
                }
                None => return Err(trap_arity("open", "1", 0, "`open` cần `str`", span)),
            };
            let host = host.fs().ok_or_else(|| {
                trap(
                    &vis_diag::COMMAND_CODES[3],
                    "`open` chưa hỗ trợ ở môi trường này (không có host hệ tệp)",
                    span,
                )
            })?;
            let s = host
                .read(p)
                .map_err(|e| trap(RT, format!("`open {p}`: {e}"), span))?;
            Ok(Value::Str(s))
        }
        // ST-41: `Render` — **chỉ** cho giá trị cuối pipeline (`boc_render`); `print` giữ nguyên.
        "render" => {
            // ST-56 (phòng thủ): `argc = 0` từ bytecode **đột biến** từng panic ở đây.
            let Some(v) = args.first() else {
                return Err(trap_arity("render", "1", 0, "`render` cần 1 đối số", span));
            };
            let co_ban_ghi = matches!(args.get(1), Some(Value::Bool(true)));
            match crate::render::in_gia_tri(v, co_ban_ghi) {
                Some(s) => {
                    host.out().push_str(&s);
                    Ok(Value::Unit)
                }
                None => {
                    host.out().push_str(&v.show());
                    host.out().push('\n');
                    Ok(Value::Unit)
                }
            }
        }
        // ST-40b: `get`/`select` — chiếu từng phần tử qua closure (cùng một hiện thực cho hai đường).
        "get" | "select" => {
            // ST-56 (phòng thủ): số đối số — xem ghi chú ở `open`.
            let (xs, f) = match (args.first(), args.get(1)) {
                (Some(Value::List(xs)), Some(f)) => (xs, f),
                (None, _) => {
                    return Err(trap_arity(
                        name,
                        "2",
                        args.len(),
                        format!("`{name}` cần `list` và hàm"),
                        span,
                    ))
                }
                (Some(other), _) if !matches!(other, Value::List(_)) => {
                    return Err(trap_argtype(
                        name,
                        1,
                        "list",
                        other.show(),
                        format!("`{name}` cần `list` và hàm"),
                        span,
                    ))
                }
                (Some(_), None) => {
                    return Err(trap_arity(
                        name,
                        "2",
                        args.len(),
                        format!("`{name}` cần `list` và hàm"),
                        span,
                    ))
                }
                _ => unreachable!("đã phủ đủ (list, f) ở trên"),
            };
            let f = f.clone();
            let mut out: Vec<Value> = Vec::with_capacity(xs.len());
            for x in xs.iter().cloned() {
                out.push(host.call_1(&f, x, span)?);
            }
            Ok(Value::list(out))
        }
        // ST-39: `sort_by` — khoá `int/size/duration/percent/str`; **ổn định** cả hai chiều (đảo
        // comparator, `sort_by` của Rust ổn định), `--desc` mặc định `false`.
        "sort_by" => {
            // ST-56 (phòng thủ): số đối số — xem ghi chú ở `open`.
            let (xs, f) = match (args.first(), args.get(1)) {
                (Some(Value::List(xs)), Some(f)) => (xs, f),
                (None, _) => {
                    return Err(trap_arity(
                        "sort_by",
                        "2",
                        args.len(),
                        "`sort_by` cần `list` và hàm",
                        span,
                    ))
                }
                (Some(other), _) if !matches!(other, Value::List(_)) => {
                    return Err(trap_argtype(
                        "sort_by",
                        1,
                        "list",
                        other.show(),
                        "`sort_by` cần `list` và hàm",
                        span,
                    ))
                }
                (Some(_), None) => {
                    return Err(trap_arity(
                        "sort_by",
                        "2",
                        args.len(),
                        "`sort_by` cần `list` và hàm",
                        span,
                    ))
                }
                _ => unreachable!("đã phủ đủ (list, f) ở trên"),
            };
            let desc = match args.get(2) {
                None => false,
                Some(Value::Bool(b)) => *b,
                Some(other) => {
                    return Err(trap_argtype(
                        "sort_by",
                        3,
                        "bool",
                        other.show(),
                        format!("`sort_by`: `--desc` cần `bool`, được `{}`", other.show()),
                        span,
                    ))
                }
            };
            // ST-53: cùng lõi với `std.list.sort_by` (khoá rộng hơn, `--desc`).
            sap_xep_theo_khoa(host, xs, f, desc, KieuKhoa::Moi, "sort_by", span)
        }
        // ST-38: `where`/`each` — closure-arg; **một** hiện thực cho cả hai đường (`Host::call`).
        "where" => {
            if args.len() != 2 {
                return Err(trap_arity(
                    "where",
                    "2",
                    args.len(),
                    "`where` cần 2 đối số",
                    span,
                ));
            }
            let Value::List(xs) = &args[0] else {
                return Err(trap_argtype(
                    "where",
                    1,
                    "list",
                    args[0].show(),
                    "`where` cần `list`",
                    span,
                ));
            };
            let f = args[1].clone();
            let mut out: Vec<Value> = Vec::new();
            for x in xs.iter().cloned() {
                match host.call_1(&f, x.clone(), span)? {
                    Value::Bool(true) => out.push(x),
                    Value::Bool(false) => {}
                    other => {
                        return Err(trap_dich(
                            RT,
                            format!("`where`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                            vis_diag::MsgId::CallbackReturn,
                            ["where_bool".to_string(), other.show()],
                        ))
                    }
                }
            }
            Ok(Value::list(out))
        }
        "each" => {
            if args.len() != 2 {
                return Err(trap_arity(
                    "each",
                    "2",
                    args.len(),
                    "`each` cần 2 đối số",
                    span,
                ));
            }
            let Value::List(xs) = &args[0] else {
                return Err(trap_argtype(
                    "each",
                    1,
                    "list",
                    args[0].show(),
                    "`each` cần `list`",
                    span,
                ));
            };
            let f = args[1].clone();
            for x in xs.iter().cloned() {
                host.call_1(&f, x, span)?;
            }
            Ok(Value::Unit)
        }
        "first" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "first",
                    "1",
                    args.len(),
                    "`first` cần 1 đối số",
                    span,
                ));
            }
            let Value::List(xs) = &args[0] else {
                return Err(trap_argtype(
                    "first",
                    1,
                    "list",
                    args[0].show(),
                    "`first` cần `list`",
                    span,
                ));
            };
            Ok(Value::opt(xs.first().cloned()))
        }
        "count" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "count",
                    "1",
                    args.len(),
                    "`count` cần 1 đối số",
                    span,
                ));
            }
            let Value::List(xs) = &args[0] else {
                return Err(trap_argtype(
                    "count",
                    1,
                    "list",
                    args[0].show(),
                    "`count` cần `list`",
                    span,
                ));
            };
            Ok(Value::Int(xs.len() as i64))
        }
        "len" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "len",
                    "1",
                    args.len(),
                    "`len` cần 1 đối số",
                    span,
                ));
            }
            match &args[0] {
                Value::Str(s) => Ok(Value::Int(s.chars().count() as i64)),
                Value::List(xs) => Ok(Value::Int(xs.len() as i64)),
                Value::Set(xs) => Ok(Value::Int(xs.len() as i64)),
                Value::Map(kv) => Ok(Value::Int(kv.len() as i64)),
                Value::Bytes(b) => Ok(Value::Int(b.len() as i64)),
                other => Err(trap_argtype(
                    "len",
                    1,
                    "str/list/set/map/bytes",
                    other.show(),
                    format!("`len` chưa hỗ trợ cho `{}` ở VS0", other.show()),
                    span,
                )),
            }
        }
        "Some" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "Some",
                    "1",
                    args.len(),
                    "`Some` cần 1 đối số",
                    span,
                ));
            }
            let mut it = args.into_iter();
            let v = it.next().unwrap_or(Value::Unit);
            Ok(Value::some(v))
        }
        "None" => Ok(Value::none()),
        "Ok" => {
            if args.len() != 1 {
                return Err(trap_arity("Ok", "1", args.len(), "`Ok` cần 1 đối số", span));
            }
            let mut it = args.into_iter();
            let v = it.next().unwrap_or(Value::Unit);
            Ok(Value::ok(v))
        }
        "Err" => {
            if args.len() != 1 {
                return Err(trap_arity(
                    "Err",
                    "1",
                    args.len(),
                    "`Err` cần 1 đối số",
                    span,
                ));
            }
            let mut it = args.into_iter();
            let v = it.next().unwrap_or(Value::Unit);
            Ok(Value::err(v))
        }
        // ST-56 (VD-92): `ref(x)` là **biểu thức** hạ identity — cái tên `ref` **không** phải hàm.
        "ref" => Err(trap(
            RT,
            "`ref` chỉ là biểu thức `ref(x)`, không phải hàm",
            span,
        )),
        other => Err(trap_dich(
            RT,
            format!("tên `{other}` chưa hỗ trợ ở VS0"),
            span,
            vis_diag::MsgId::UnsupportedBuiltin,
            [other.to_string()],
        )),
    }
}

#[cfg(test)]
mod ep_kieu_tests {
    use super::ep_kieu;
    use vis_core::value::Value;
    use vis_syntax::Span;

    fn goi(ten: &str, v: Value) -> vis_core::trap::R<Value> {
        ep_kieu(ten, &[v], Span::new(0, 0))
    }

    fn ok(ten: &str, v: Value) -> Value {
        goi(ten, v).expect("không trap")
    }

    fn err(ten: &str, v: Value) -> (&'static str, String) {
        match goi(ten, v) {
            Err(vis_core::trap::Abort::Trap(t)) => (t.code.short, t.msg),
            other => panic!("trap mong đợi, được {other:?}"),
        }
    }

    #[test]
    fn identity_va_bool() {
        assert_eq!(ok("int", Value::Int(-7)).show(), "-7");
        assert_eq!(ok("float", Value::Float(1.5)).show(), "1.5");
        assert_eq!(ok("int", Value::Bool(true)).show(), "1");
        assert_eq!(ok("int", Value::Bool(false)).show(), "0");
        assert_eq!(ok("float", Value::Bool(true)).show(), "1");
        assert_eq!(ok("float", Value::Bool(false)).show(), "0");
        assert_eq!(ok("float", Value::Int(3)).show(), "3");
        assert!(matches!(ok("int", Value::Int(-7)), Value::Int(_)));
        assert!(matches!(ok("float", Value::Int(3)), Value::Float(_)));
    }

    #[test]
    fn float_sang_int_cat_ve_khong() {
        assert_eq!(ok("int", Value::Float(3.9)).show(), "3");
        assert_eq!(ok("int", Value::Float(-3.9)).show(), "-3");
        assert_eq!(
            ok("int", Value::Float(i64::MIN as f64)).show(),
            i64::MIN.to_string()
        );
        assert!(matches!(ok("int", Value::Float(3.9)), Value::Int(_)));
    }

    #[test]
    fn float_sang_int_vuot_mien_la_vs0507() {
        for f in [
            f64::NAN,
            f64::INFINITY,
            f64::NEG_INFINITY,
            9_223_372_036_854_775_808.0,
            // làm tròn f64: +1 so với 2^63 vẫn dính biên, phải lùi rõ 1 ULP (2048)
            -9_223_372_036_854_778_000.0,
        ] {
            assert_eq!(err("int", Value::Float(f)).0, "VS0507", "f = {f}");
        }
    }

    #[test]
    fn str_va_kieu_khac_bi_tu_choi_ro() {
        let (ma, msg) = err("int", Value::Str("42".into()));
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("str.parse_int"), "{msg}");
        let (ma, msg) = err("float", Value::Str("1.5".into()));
        assert_eq!(ma, "VS0501");
        assert!(msg.contains("str.parse_float"), "{msg}");
        assert_eq!(err("int", Value::Unit).0, "VS0501");
    }
}
