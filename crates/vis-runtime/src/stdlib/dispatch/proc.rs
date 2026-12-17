// SPDX-License-Identifier: MIT OR Apache-2.0
//! **Sóng 126 (VD-523)** — `std.proc.run(cmd, args, stdin) -> Result[map[str,str], Error]`.
//!
//! Đi qua `Host::ngoai_day_du` sẵn có (native `Ngoai` đã có timeout/allowlist/cap stdin);
//! **không** thêm trait host mới, **không** qua shell. Map trả về luôn có
//! `{stdout, stderr, code, ok}` với `code`/`ok` dạng chuỗi để giữ `map[str,str]`.
//! Exit ≠ 0 vẫn là `Ok` (dữ liệu); lỗi spawn/timeout là `Err(Error)` dữ liệu; thiếu host
//! hoặc bị `cap[Proc]` từ chối ⇒ trap `VS0604` theo mẫu `exec.complete`.

use super::super::*;
use vis_core::host::KetQua;

/// **ST-1245** — bóc `list[str]` cho `proc.*` (`Result`): phần tử sai kiểu ⇒ `Err(Error)`
/// dữ liệu thay vì trap `VS0501`; sai kiểu cả đối số vẫn là bất biến kiểu (`danh_sach`).
fn argv_kq(
    name: &str,
    args: &[Value],
    i: usize,
    span: Span,
) -> Result<Result<Vec<String>, String>, Abort> {
    let xs = danh_sach(name, &args[i], i, span)?;
    let mut ds = Vec::with_capacity(xs.len());
    for (j, v) in xs.iter().enumerate() {
        let Value::Str(s) = v else {
            return Ok(Err(format!(
                "`{name}`: args[{j}] phải là `str`, được `{}`",
                v.show()
            )));
        };
        ds.push(s.clone());
    }
    Ok(Ok(ds))
}

/// **ST-1245** — bóc `map[str, str]` env (`proc.run_with*`): lỗi khoá/giá trị ⇒ `Err` dữ liệu.
fn env_kq(
    name: &str,
    args: &[Value],
    i: usize,
    span: Span,
) -> Result<Result<Vec<(String, String)>, String>, Abort> {
    let bd = ban_do(name, &args[i], i, span)?;
    let mut env = Vec::with_capacity(bd.iter().count());
    for (k, v) in bd.iter() {
        let Value::Str(k) = k else {
            return Ok(Err(format!(
                "`{name}`: khoá env phải là `str`, được `{}`",
                k.show()
            )));
        };
        let Value::Str(v) = v else {
            return Ok(Err(format!(
                "`{name}`: giá trị env `{k}` phải là `str`, được `{}`",
                v.show()
            )));
        };
        env.push((k.clone(), v.clone()));
    }
    Ok(Ok(env))
}

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::ProcRun => {
            // **Audit Sóng 126**: chặn trước khi gọi host — `ngoai_day_du` blocking tới timeout.
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let cmd = chuoi(name, &args[0], 0, span)?;
            let ds = match argv_kq(name, args, 1, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let stdin = chuoi(name, &args[2], 2, span)?;
            ket_qua(host.ngoai_day_du(cmd, &ds, stdin, span), name, span)
        }
        StdId::ProcPid => {
            // WASI không có khái niệm PID; tài liệu ghi 0 = không xác định.
            let pid = if cfg!(target_arch = "wasm32") {
                0
            } else {
                std::process::id() as i64
            };
            Ok(Value::Int(pid))
        }
        StdId::ProcExit => {
            let code = so(name, &args[0], 0, span)?;
            if !(0..=255).contains(&code) {
                return Err(loi(
                    format!("`{name}`: mã thoát phải trong 0..=255, được {code}"),
                    span,
                ));
            }
            host.exit_now(code as i32);
            Ok(Value::Unit)
        }
        StdId::ProcRunWith | StdId::ProcRunWithOut => {
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let cmd = chuoi(name, &args[0], 0, span)?;
            let ds = match argv_kq(name, args, 1, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let stdin = chuoi(name, &args[2], 2, span)?;
            let cwd = chuoi(name, &args[3], 3, span)?;
            let env = match env_kq(name, args, 4, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let cwd = if cwd.is_empty() { None } else { Some(cwd) };
            let r = host.ngoai_day_du_with(cmd, &ds, stdin, cwd, &env, span);
            if id == StdId::ProcRunWithOut {
                ket_qua_out(r, name, span)
            } else {
                ket_qua(r, name, span)
            }
        }
        // **ST-873 (VD-896)** — bản record `ProcOut { code: int, stdout: str, stderr: str }`.
        StdId::ProcRunOut => {
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let cmd = chuoi(name, &args[0], 0, span)?;
            let ds = match argv_kq(name, args, 1, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let stdin = chuoi(name, &args[2], 2, span)?;
            ket_qua_out(host.ngoai_day_du(cmd, &ds, stdin, span), name, span)
        }
        // **ST-877 (VD-901)** — `proc.spawn(cmd, args, stdin) -> Result[stream[str], Error]`.
        StdId::ProcSpawn => {
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let cmd = chuoi(name, &args[0], 0, span)?;
            let ds = match argv_kq(name, args, 1, span)? {
                Ok(v) => v,
                Err(m) => return Ok(Value::err(Value::ban_ghi_error(m, None))),
            };
            let stdin = chuoi(name, &args[2], 2, span)?;
            match host.ngoai_dong(cmd, &ds, stdin, span) {
                None => Err(khong_host(name, span)),
                Some(Ok(reader)) => {
                    let st = vis_core::value::VisStream {
                        src: vis_core::value::StreamSrc::Lines {
                            reader: vis_core::value::stream::SharedLineReader(std::rc::Rc::new(
                                std::cell::RefCell::new(reader),
                            )),
                            label: "proc.spawn",
                        },
                        ops: Vec::new(),
                        done: false,
                    };
                    Ok(Value::ok(Value::Stream(std::rc::Rc::new(
                        std::cell::RefCell::new(st),
                    ))))
                }
                Some(Err(Abort::Trap(t))) if t.code.short == "VS0604" => Err(Abort::Trap(t)),
                Some(Err(Abort::Trap(t))) => Ok(Value::err(Value::ban_ghi_error(t.msg, None))),
                Some(Err(other)) => Err(other),
            }
        }
        // **ST-950b** (VD-927) — `proc.spawn_with(cmd, args, stdin, timeout_ms, idle_timeout_ms, stderr)`.
        StdId::ProcSpawnWith => {
            if host.sched().borrow().frame.enabled {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                    None,
                )));
            }
            let cmd = chuoi(name, &args[0], 0, span)?;
            let ds = match argv_kq(name, args, 1, span)? {
                Ok(v) => v,
                Err(m) => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("{} {m}", vis_core::limits::PROC_SPAWN_BAD_ARG_TAG),
                        None,
                    )))
                }
            };
            let stdin = chuoi(name, &args[2], 2, span)?;
            let timeout = so(name, &args[3], 3, span)?;
            let idle = so(name, &args[4], 4, span)?;
            let stderr_s = chuoi(name, &args[5], 5, span)?;
            if timeout < 0 {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!(
                        "{} `timeout_ms` phải >= 0, được {timeout}",
                        vis_core::limits::PROC_SPAWN_BAD_ARG_TAG
                    ),
                    None,
                )));
            }
            if idle < 0 {
                return Ok(Value::err(Value::ban_ghi_error(
                    format!(
                        "{} `idle_timeout_ms` phải >= 0, được {idle}",
                        vis_core::limits::PROC_SPAWN_BAD_ARG_TAG
                    ),
                    None,
                )));
            }
            let stderr = match stderr_s {
                "inherit" => vis_core::host::StderrMode::Inherit,
                "discard" => vis_core::host::StderrMode::Discard,
                "pipe" => vis_core::host::StderrMode::Pipe,
                khac => {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!(
                            "{} `stderr` phải là \"inherit\", \"discard\" hoặc \"pipe\", được \"{khac}\"",
                            vis_core::limits::PROC_SPAWN_BAD_ARG_TAG
                        ),
                        None,
                    )));
                }
            };
            let opts = vis_core::host::SpawnOpts {
                timeout_ms: timeout as u64,
                idle_timeout_ms: idle as u64,
                stderr,
            };
            match host.ngoai_dong_voi(cmd, &ds, stdin, &opts, span) {
                None => Err(khong_host(name, span)),
                Some(Ok(reader)) => {
                    let st = vis_core::value::VisStream {
                        src: vis_core::value::StreamSrc::Lines {
                            reader: vis_core::value::stream::SharedLineReader(std::rc::Rc::new(
                                std::cell::RefCell::new(reader),
                            )),
                            label: "proc.spawn",
                        },
                        ops: Vec::new(),
                        done: false,
                    };
                    Ok(Value::ok(Value::Stream(std::rc::Rc::new(
                        std::cell::RefCell::new(st),
                    ))))
                }
                Some(Err(Abort::Trap(t))) if t.code.short == "VS0604" => Err(Abort::Trap(t)),
                Some(Err(Abort::Trap(t))) => Ok(Value::err(Value::ban_ghi_error(t.msg, None))),
                Some(Err(other)) => Err(other),
            }
        }
        _ => unreachable!("dispatch::proc::goi chỉ nhận StdId::Proc*"),
    }
}

/// **ST-873 (VD-896)** — dựng record `ProcOut { code, stdout, stderr }` (kiểu tĩnh chặt hơn map
/// chuỗi cũ: `code` là `int`, không còn `ok` chuỗi; `code == 0` tương đương `ok`).
fn proc_out(kq: KetQua) -> Value {
    Value::record(
        "ProcOut",
        vec![
            ("code".into(), Value::Int(i64::from(kq.code))),
            ("stdout".into(), Value::Str(kq.stdout)),
            ("stderr".into(), Value::Str(kq.stderr)),
        ],
    )
}

fn ket_qua_out(r: Option<Result<KetQua, Abort>>, name: &str, span: Span) -> R<Value> {
    match r {
        None => Err(khong_host(name, span)),
        Some(Ok(kq)) => Ok(Value::ok(proc_out(kq))),
        Some(Err(Abort::Trap(t))) if t.code.short == "VS0604" => Err(Abort::Trap(t)),
        Some(Err(Abort::Trap(t))) => Ok(Value::err(Value::ban_ghi_error(t.msg, None))),
        Some(Err(other)) => Err(other),
    }
}

fn ket_qua(r: Option<Result<vis_core::host::KetQua, Abort>>, name: &str, span: Span) -> R<Value> {
    match r {
        None => Err(khong_host(name, span)),
        Some(Ok(kq)) => Ok(Value::ok(Value::map(vec![
            (Value::Str("stdout".into()), Value::Str(kq.stdout)),
            (Value::Str("stderr".into()), Value::Str(kq.stderr)),
            (Value::Str("code".into()), Value::Str(kq.code.to_string())),
            (
                Value::Str("ok".into()),
                Value::Str(if kq.code == 0 { "true" } else { "false" }.into()),
            ),
        ]))),
        // Bị từ chối quyền ⇒ trap VS0604 (không biến thành dữ liệu để tránh nuốt lỗi an ninh).
        Some(Err(Abort::Trap(t))) if t.code.short == "VS0604" => Err(Abort::Trap(t)),
        Some(Err(Abort::Trap(t))) => Ok(Value::err(Value::ban_ghi_error(t.msg, None))),
        Some(Err(other)) => Err(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stdlib::st420a_tests::HostGia;

    fn goi1(h: &mut HostGia, id: StdId, args: &[Value]) -> R<Value> {
        goi(h, id, args, Span::default())
    }

    fn lay(m: &[(Value, Value)], k: &str) -> Option<String> {
        m.iter().find_map(|(kk, vv)| match (kk, vv) {
            (Value::Str(kk), Value::Str(vv)) if kk == k => Some(vv.clone()),
            _ => None,
        })
    }

    #[test]
    fn run_map_va_exit_khac_0() {
        let mut h = HostGia::new();
        let v = goi1(
            &mut h,
            StdId::ProcRun,
            &[
                Value::Str("mock-ok".into()),
                Value::list(vec![Value::Str("a".into()), Value::Str("b".into())]),
                Value::Str("in".into()),
            ],
        )
        .unwrap();
        let Value::Enum(e) = v else {
            panic!("cần Ok")
        };
        assert_eq!(e.variant, "Ok");
        let Value::Map(m) = &e.args[0] else {
            panic!("cần map")
        };
        assert_eq!(lay(m, "stdout").as_deref(), Some("in|a,b"));
        assert_eq!(lay(m, "stderr").as_deref(), Some("e"));
        assert_eq!(lay(m, "code").as_deref(), Some("0"));
        assert_eq!(lay(m, "ok").as_deref(), Some("true"));

        let v = goi1(
            &mut h,
            StdId::ProcRun,
            &[
                Value::Str("mock-exit7".into()),
                Value::list(vec![]),
                Value::Str(String::new()),
            ],
        )
        .unwrap();
        let Value::Enum(e) = v else {
            panic!("cần Ok")
        };
        let Value::Map(m) = &e.args[0] else {
            panic!("cần map")
        };
        assert_eq!(lay(m, "code").as_deref(), Some("7"));
        assert_eq!(lay(m, "ok").as_deref(), Some("false"));
    }

    #[test]
    fn run_with_truyen_cwd_env() {
        let mut h = HostGia::new();
        let env = Value::map(vec![
            (Value::Str("A".into()), Value::Str("1".into())),
            (Value::Str("B".into()), Value::Str("hai".into())),
        ]);
        let v = goi1(
            &mut h,
            StdId::ProcRunWith,
            &[
                Value::Str("mock-with".into()),
                Value::list(vec![Value::Str("x".into())]),
                Value::Str("in".into()),
                Value::Str("/tmp".into()),
                env,
            ],
        )
        .unwrap();
        let Value::Enum(e) = v else {
            panic!("cần Ok")
        };
        let Value::Map(m) = &e.args[0] else {
            panic!("cần map")
        };
        assert_eq!(lay(m, "stdout").as_deref(), Some("/tmp|A=1,B=hai|in"));
        assert_eq!(lay(m, "code").as_deref(), Some("0"));
    }

    #[test]
    fn loi_du_lieu_va_thieu_host() {
        let mut h = HostGia::new();
        // Lỗi host (không phải VS0604) ⇒ Err dữ liệu.
        let v = goi1(
            &mut h,
            StdId::ProcRun,
            &[
                Value::Str("mock-err".into()),
                Value::list(vec![]),
                Value::Str(String::new()),
            ],
        )
        .unwrap();
        assert!(matches!(v, Value::Enum(e) if e.variant == "Err"));
        // Thiếu host ⇒ trap.
        let e = goi1(
            &mut h,
            StdId::ProcRun,
            &[
                Value::Str("khong-co".into()),
                Value::list(vec![]),
                Value::Str(String::new()),
            ],
        )
        .unwrap_err();
        assert!(format!("{e:?}").contains("VS0604"));
    }

    #[test]
    fn frame_async_tra_err_khong_block() {
        let mut h = HostGia::new();
        h.sched.borrow_mut().frame.enabled = true;
        let v = goi1(
            &mut h,
            StdId::ProcRun,
            &[
                Value::Str("mock-ok".into()),
                Value::list(vec![]),
                Value::Str(String::new()),
            ],
        )
        .unwrap();
        assert!(matches!(v, Value::Enum(e) if e.variant == "Err"));
    }

    /// **ST-1245** — phần tử `argv`/`env` sai kiểu ở hàm `Result` => `Err(Error)` dữ liệu, không trap.
    #[test]
    fn st1245_argv_va_env_sai_kieu_la_err_du_lieu() {
        let mut h = HostGia::new();
        let v = goi1(
            &mut h,
            StdId::ProcRun,
            &[
                Value::Str("mock-ok".into()),
                Value::list(vec![Value::Int(1)]),
                Value::Str(String::new()),
            ],
        )
        .unwrap();
        match v {
            Value::Enum(e) if e.variant == "Err" => {
                assert!(e.args[0].show().contains("args[0]"), "{}", e.args[0].show());
            }
            other => panic!("argv sai kiểu phải trả Err, được {other:?}"),
        }
        let v = goi1(
            &mut h,
            StdId::ProcRunWith,
            &[
                Value::Str("mock-ok".into()),
                Value::list(vec![]),
                Value::Str(String::new()),
                Value::Str(String::new()),
                Value::map(vec![(Value::Str("A".into()), Value::Int(1))]),
            ],
        )
        .unwrap();
        match v {
            Value::Enum(e) if e.variant == "Err" => {
                assert!(
                    e.args[0].show().contains("giá trị env"),
                    "{}",
                    e.args[0].show()
                );
            }
            other => panic!("env sai kiểu phải trả Err, được {other:?}"),
        }
    }
}
