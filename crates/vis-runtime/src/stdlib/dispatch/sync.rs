// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1418 (0.15-2B)** — `std/sync` MVP: `AtomicInt`, `AtomicBool`, `Mutex` closure-scoped.
//! Lock dùng RAII guard (nhả cả khi callback trap), không poison; callback treo (`Pending`)
//! bị từ chối dạng trap rõ thay vì treo/retry.

use super::super::*;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use vis_core::value::{SyncHandle, SyncMutex};

fn sync_arg<'a>(
    args: &'a [Value],
    i: usize,
    name: &str,
    want: &str,
    span: Span,
) -> R<&'a SyncHandle> {
    match args.get(i) {
        Some(Value::Sync(h)) => Ok(h.as_ref()),
        Some(other) => Err(loi_dich(
            format!(
                "`{name}`: đối số {} cần `{want}`, được `{}`",
                i + 1,
                other.show()
            ),
            span,
            vis_diag::MsgId::ArgTypeMismatch,
            [
                name.to_string(),
                (i + 1).to_string(),
                want.to_string(),
                other.show(),
            ],
        )),
        None => Err(loi(format!("`{name}`: thiếu đối số {}", i + 1), span)),
    }
}

pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::SyncAtomicIntNew => {
            let Value::Int(init) = &args[0] else {
                return Err(loi(format!("`{name}`: cần `int`"), span));
            };
            Ok(Value::Sync(Arc::new(SyncHandle::AtomicInt(
                std::sync::atomic::AtomicI64::new(*init),
            ))))
        }
        StdId::SyncAtomicIntLoad
        | StdId::SyncAtomicIntStore
        | StdId::SyncAtomicIntAdd
        | StdId::SyncAtomicIntSub
        | StdId::SyncAtomicIntSwap
        | StdId::SyncAtomicIntCas => {
            let h = sync_arg(args, 0, name, "AtomicInt", span)?;
            let Some(a) = h.atomic_int() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `AtomicInt`"), span));
            };
            match id {
                StdId::SyncAtomicIntLoad => Ok(Value::Int(a.load(Ordering::SeqCst))),
                StdId::SyncAtomicIntStore => {
                    let Value::Int(v) = &args[1] else {
                        return Err(loi(format!("`{name}`: cần `int`"), span));
                    };
                    Ok(Value::Int(a.swap(*v, Ordering::SeqCst)))
                }
                StdId::SyncAtomicIntAdd | StdId::SyncAtomicIntSub => {
                    let Value::Int(d) = &args[1] else {
                        return Err(loi(format!("`{name}`: cần `int`"), span));
                    };
                    let cu = if id == StdId::SyncAtomicIntAdd {
                        a.fetch_add(*d, Ordering::SeqCst)
                    } else {
                        a.fetch_sub(*d, Ordering::SeqCst)
                    };
                    Ok(Value::Int(cu))
                }
                StdId::SyncAtomicIntSwap => {
                    let Value::Int(v) = &args[1] else {
                        return Err(loi(format!("`{name}`: cần `int`"), span));
                    };
                    Ok(Value::Int(a.swap(*v, Ordering::SeqCst)))
                }
                StdId::SyncAtomicIntCas => {
                    let (Value::Int(mong), Value::Int(moi)) = (&args[1], &args[2]) else {
                        return Err(loi(format!("`{name}`: cần `int, int`"), span));
                    };
                    Ok(Value::Bool(
                        a.compare_exchange(*mong, *moi, Ordering::SeqCst, Ordering::SeqCst)
                            .is_ok(),
                    ))
                }
                _ => unreachable!(),
            }
        }
        StdId::SyncAtomicBoolNew => {
            let Value::Bool(init) = &args[0] else {
                return Err(loi(format!("`{name}`: cần `bool`"), span));
            };
            Ok(Value::Sync(Arc::new(SyncHandle::AtomicBool(
                std::sync::atomic::AtomicBool::new(*init),
            ))))
        }
        StdId::SyncAtomicBoolLoad
        | StdId::SyncAtomicBoolStore
        | StdId::SyncAtomicBoolSwap
        | StdId::SyncAtomicBoolCas => {
            let h = sync_arg(args, 0, name, "AtomicBool", span)?;
            let Some(a) = h.atomic_bool() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `AtomicBool`"), span));
            };
            match id {
                StdId::SyncAtomicBoolLoad => Ok(Value::Bool(a.load(Ordering::SeqCst))),
                StdId::SyncAtomicBoolStore => {
                    let Value::Bool(v) = &args[1] else {
                        return Err(loi(format!("`{name}`: cần `bool`"), span));
                    };
                    Ok(Value::Bool(a.swap(*v, Ordering::SeqCst)))
                }
                StdId::SyncAtomicBoolSwap => {
                    let Value::Bool(v) = &args[1] else {
                        return Err(loi(format!("`{name}`: cần `bool`"), span));
                    };
                    Ok(Value::Bool(a.swap(*v, Ordering::SeqCst)))
                }
                StdId::SyncAtomicBoolCas => {
                    let (Value::Bool(mong), Value::Bool(moi)) = (&args[1], &args[2]) else {
                        return Err(loi(format!("`{name}`: cần `bool, bool`"), span));
                    };
                    Ok(Value::Bool(
                        a.compare_exchange(*mong, *moi, Ordering::SeqCst, Ordering::SeqCst)
                            .is_ok(),
                    ))
                }
                _ => unreachable!(),
            }
        }
        StdId::SyncMutexNew => Ok(Value::Sync(Arc::new(SyncHandle::Mutex(SyncMutex::new())))),
        StdId::SyncMutexWith => {
            let h = sync_arg(args, 0, name, "Mutex", span)?;
            let Some(m) = h.mutex() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `Mutex`"), span));
            };
            let cb = &args[1];
            if !matches!(cb, Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
                return Err(loi(
                    format!("`{name}`: đối số 2 phải là hàm `fn() -> Result[T, Error]`"),
                    span,
                ));
            }
            let guard = match m.lock() {
                Ok(g) => g,
                Err(_) => {
                    return Ok(Value::err(Value::ban_ghi_error_kem(
                        format!("`{name}`: mutex đã bị giữ bởi chính callback hiện tại (tái nhập)"),
                        "sync",
                        name,
                        None,
                    )))
                }
            };
            let kq = host.call(cb, Vec::new(), span);
            drop(guard);
            match kq {
                Ok(v) => {
                    let la_result = matches!(
                        v.as_enum(),
                        Some((e, _, ag)) if e == "Result" && ag.len() == 1
                    );
                    if la_result {
                        Ok(v)
                    } else {
                        Ok(Value::err(Value::ban_ghi_error_kem(
                            format!("`{name}`: callback phải trả `Result[T, Error]`"),
                            "argument",
                            name,
                            None,
                        )))
                    }
                }
                Err(Abort::Pending(_)) => Err(loi(
                    format!("`{name}`: callback không được `await`/treo trong mutex_with"),
                    span,
                )),
                Err(e) => Err(e),
            }
        }
        StdId::SyncRwLockNew => Ok(Value::Sync(Arc::new(SyncHandle::RwLock(
            vis_core::value::SyncRwLock::new(),
        )))),
        StdId::SyncRwLockRead | StdId::SyncRwLockWrite => {
            let h = sync_arg(args, 0, name, "RwLock", span)?;
            let Some(r) = h.rwlock() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `RwLock`"), span));
            };
            let cb = &args[1];
            if !matches!(cb, Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
                return Err(loi(
                    format!("`{name}`: đối số 2 phải là hàm `fn() -> Result[T, Error]`"),
                    span,
                ));
            }
            let guard = if id == StdId::SyncRwLockRead {
                r.read().ok()
            } else {
                r.write().ok()
            };
            let Some(guard) = guard else {
                return Ok(Value::err(Value::ban_ghi_error_kem(
                    format!(
                        "`{name}`: {} đã bị giữ bởi chính callback hiện tại (tái nhập)",
                        if id == StdId::SyncRwLockRead {
                            "rwlock read"
                        } else {
                            "rwlock write"
                        }
                    ),
                    "sync",
                    name,
                    None,
                )));
            };
            let kq = host.call(cb, Vec::new(), span);
            drop(guard);
            match kq {
                Ok(v) => {
                    let la_result = matches!(
                        v.as_enum(),
                        Some((e, _, ag)) if e == "Result" && ag.len() == 1
                    );
                    if la_result {
                        Ok(v)
                    } else {
                        Ok(Value::err(Value::ban_ghi_error_kem(
                            format!("`{name}`: callback phải trả `Result[T, Error]`"),
                            "argument",
                            name,
                            None,
                        )))
                    }
                }
                Err(Abort::Pending(_)) => Err(loi(
                    format!("`{name}`: callback không được `await`/treo trong rwlock"),
                    span,
                )),
                Err(e) => Err(e),
            }
        }
        StdId::SyncOnceNew => Ok(Value::Sync(Arc::new(SyncHandle::Once(
            vis_core::value::SyncOnce::new(),
        )))),
        StdId::SyncOnceWith => {
            let h = sync_arg(args, 0, name, "Once", span)?;
            let Some(o) = h.once() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `Once`"), span));
            };
            let cb = &args[1];
            if !matches!(cb, Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
                return Err(loi(
                    format!("`{name}`: đối số 2 phải là hàm `fn() -> Result[T, Error]`"),
                    span,
                ));
            }
            let mut entry = match o.enter() {
                Ok(Some(g)) => g,
                Ok(None) => return Ok(Value::ok(Value::Bool(false))),
                Err(_) => {
                    return Ok(Value::err(Value::ban_ghi_error_kem(
                        format!("`{name}`: once đang chạy bởi chính callback hiện tại (tái nhập)"),
                        "sync",
                        name,
                        None,
                    )))
                }
            };
            let kq = host.call(cb, Vec::new(), span);
            match kq {
                Ok(v) => {
                    let res = v.as_enum();
                    match res {
                        Some((e, var, ag)) if e == "Result" && ag.len() == 1 => {
                            if var == "Ok" {
                                entry.commit();
                                drop(entry);
                                Ok(Value::ok(Value::Bool(true)))
                            } else {
                                drop(entry);
                                Ok(Value::err(ag[0].clone()))
                            }
                        }
                        _ => {
                            drop(entry);
                            Ok(Value::err(Value::ban_ghi_error_kem(
                                format!("`{name}`: callback phải trả `Result[T, Error]`"),
                                "argument",
                                name,
                                None,
                            )))
                        }
                    }
                }
                Err(Abort::Pending(_)) => {
                    drop(entry);
                    Err(loi(
                        format!("`{name}`: callback không được `await`/treo trong once_with"),
                        span,
                    ))
                }
                Err(e) => {
                    drop(entry);
                    Err(e)
                }
            }
        }
        StdId::SyncWaitGroupNew => Ok(Value::Sync(Arc::new(SyncHandle::WaitGroup(
            vis_core::value::SyncWaitGroup::new(),
        )))),
        StdId::SyncWaitGroupAdd => {
            let h = sync_arg(args, 0, name, "WaitGroup", span)?;
            let Some(wg) = h.waitgroup() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `WaitGroup`"), span));
            };
            let Value::Int(n) = &args[1] else {
                return Err(loi(format!("`{name}`: đối số 2 cần `int`"), span));
            };
            match wg.add(*n) {
                Some(v) => Ok(Value::ok(Value::Int(v as i64))),
                None => Ok(Value::err(Value::ban_ghi_error_kem(
                    format!("`{name}`: n phải >= 0 và không tràn bộ đếm"),
                    "argument",
                    name,
                    None,
                ))),
            }
        }
        StdId::SyncWaitGroupDone => {
            let h = sync_arg(args, 0, name, "WaitGroup", span)?;
            let Some(wg) = h.waitgroup() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `WaitGroup`"), span));
            };
            match wg.done() {
                Some(v) => Ok(Value::ok(Value::Int(v as i64))),
                None => Ok(Value::err(Value::ban_ghi_error_kem(
                    format!("`{name}`: done khi bộ đếm đang 0 (underflow)"),
                    "sync",
                    name,
                    None,
                ))),
            }
        }
        StdId::SyncWaitGroupWait => {
            let h = sync_arg(args, 0, name, "WaitGroup", span)?;
            let Some(wg) = h.waitgroup() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `WaitGroup`"), span));
            };
            let Value::Int(ms) = &args[1] else {
                return Err(loi(format!("`{name}`: đối số 2 cần `int`"), span));
            };
            if *ms < 0 {
                return Ok(Value::err(Value::ban_ghi_error_kem(
                    format!("`{name}`: timeout_ms không được âm (nhận {ms})"),
                    "argument",
                    name,
                    None,
                )));
            }
            let ok = wg.wait(*ms as u64);
            Ok(Value::ok(Value::Bool(ok)))
        }
        StdId::SyncSemaphoreNew => {
            let Value::Int(n) = &args[0] else {
                return Err(loi(format!("`{name}`: cần `int`"), span));
            };
            let Ok(permits) = usize::try_from(*n) else {
                return Ok(Value::err(Value::ban_ghi_error_kem(
                    format!("`{name}`: số permit phải >= 0 (nhận {n})"),
                    "argument",
                    name,
                    None,
                )));
            };
            Ok(Value::ok(Value::Sync(Arc::new(SyncHandle::Semaphore(
                vis_core::value::SyncSemaphore::new(permits),
            )))))
        }
        StdId::SyncSemaphoreAvailable => {
            let h = sync_arg(args, 0, name, "Semaphore", span)?;
            let Some(sem) = h.semaphore() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `Semaphore`"), span));
            };
            Ok(Value::Int(sem.available() as i64))
        }
        StdId::SyncSemaphoreWith => {
            let h = sync_arg(args, 0, name, "Semaphore", span)?;
            let Some(sem) = h.semaphore() else {
                return Err(loi(format!("`{name}`: đối số 1 cần `Semaphore`"), span));
            };
            let Value::Int(ms) = &args[1] else {
                return Err(loi(format!("`{name}`: đối số 2 cần `int`"), span));
            };
            if *ms < 0 {
                return Ok(Value::err(Value::ban_ghi_error_kem(
                    format!("`{name}`: timeout_ms không được âm (nhận {ms})"),
                    "argument",
                    name,
                    None,
                )));
            }
            let cb = &args[2];
            if !matches!(cb, Value::Fn(_) | Value::Vm(_) | Value::Builtin(_)) {
                return Err(loi(
                    format!("`{name}`: đối số 3 phải là hàm `fn() -> Result[T, Error]`"),
                    span,
                ));
            }
            let guard = match sem.acquire(*ms as u64) {
                Ok(g) => g,
                Err(vis_core::value::sync::SyncSemaphoreError::Reentrant) => {
                    return Ok(Value::err(Value::ban_ghi_error_kem(
                        format!(
                            "`{name}`: semaphore đã bị giữ bởi chính callback hiện tại (tái nhập)"
                        ),
                        "sync",
                        name,
                        None,
                    )))
                }
                Err(vis_core::value::sync::SyncSemaphoreError::Timeout) => {
                    return Ok(Value::err(Value::ban_ghi_error_kem(
                        format!("`{name}`: hết thời gian chờ permit sau {ms} ms"),
                        "sync",
                        name,
                        None,
                    )))
                }
            };
            let kq = host.call(cb, Vec::new(), span);
            drop(guard);
            match kq {
                Ok(v) => {
                    let la_result = matches!(
                        v.as_enum(),
                        Some((e, _, ag)) if e == "Result" && ag.len() == 1
                    );
                    if la_result {
                        Ok(v)
                    } else {
                        Ok(Value::err(Value::ban_ghi_error_kem(
                            format!("`{name}`: callback phải trả `Result[T, Error]`"),
                            "argument",
                            name,
                            None,
                        )))
                    }
                }
                Err(Abort::Pending(_)) => Err(loi(
                    format!("`{name}`: callback không được `await`/treo trong semaphore_with"),
                    span,
                )),
                Err(e) => Err(e),
            }
        }
        _ => unreachable!("dispatch::sync nhận StdId ngoài std/sync"),
    }
}
