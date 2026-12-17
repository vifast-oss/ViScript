// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1241** — helper đếm vùng nhớ tách cơ cấu từ `value/gc.rs`.
use super::*;

pub(super) fn dem_them(seen: &mut HashMap<usize, (usize, usize)>, p: usize, sc: usize) {
    let e = seen.entry(p).or_insert((0, sc));
    e.0 += 1;
}

/// Đường duyệt cũ (không cache) — fallback khi summary vượt `DEM_CACHE_TOI_DA`.
pub(super) fn dem_khong_cache(v: &Value, seen: &mut HashMap<usize, (usize, usize)>) {
    match v {
        Value::Fn(c) => dem_them(seen, Rc::as_ptr(c) as usize, Rc::strong_count(c)),
        Value::Vm(c) => {
            dem_them(seen, Rc::as_ptr(c) as usize, Rc::strong_count(c));
            for it in c.captured.iter() {
                dem_khong_cache(it, seen);
            }
        }
        Value::Chan(_) => {}
        Value::List(xs) => {
            dem_them(seen, Rc::as_ptr(xs) as usize, Rc::strong_count(xs));
            for it in xs.iter() {
                dem_khong_cache(it, seen);
            }
        }
        Value::Set(xs) => {
            dem_them(seen, Rc::as_ptr(xs) as usize, Rc::strong_count(xs));
            for it in xs.iter() {
                dem_khong_cache(it, seen);
            }
        }
        Value::Map(m) => {
            dem_them(seen, Rc::as_ptr(m) as usize, Rc::strong_count(m));
            for (k, vv) in m.iter() {
                dem_khong_cache(k, seen);
                dem_khong_cache(vv, seen);
            }
        }
        Value::Record(r) => {
            dem_them(seen, Rc::as_ptr(r) as usize, Rc::strong_count(r));
            for (_, vv) in &r.fields {
                dem_khong_cache(vv, seen);
            }
        }
        Value::Enum(e) => {
            dem_them(seen, Rc::as_ptr(e) as usize, Rc::strong_count(e));
            for vv in e.args.iter() {
                dem_khong_cache(vv, seen);
            }
        }
        Value::Stream(s) => {
            dem_them(seen, Rc::as_ptr(s) as usize, Rc::strong_count(s));
            if let Ok(st) = s.try_borrow() {
                match &st.src {
                    super::super::stream::StreamSrc::List { items, .. } => {
                        dem_them(seen, Rc::as_ptr(items) as usize, Rc::strong_count(items));
                        for it in items.iter() {
                            dem_khong_cache(it, seen);
                        }
                    }
                    super::super::stream::StreamSrc::Set { items, .. } => {
                        dem_them(seen, Rc::as_ptr(items) as usize, Rc::strong_count(items));
                        for it in items.iter() {
                            dem_khong_cache(it, seen);
                        }
                    }
                    _ => {}
                }
                for op in &st.ops {
                    match op {
                        super::super::stream::StreamOp::Map(f)
                        | super::super::stream::StreamOp::FilterMap(f)
                        | super::super::stream::StreamOp::Filter(f) => dem_khong_cache(f, seen),
                        _ => {}
                    }
                }
            }
        }
        _ => {}
    }
}

/// Pha 1A: đếm số lần container Rc trung gian được nhìn thấy từ các nút live.
/// Dừng tại biên `Value::Chan` và `Closure.env` (nút được theo dõi riêng).
pub(super) fn dem_container(
    v: &Value,
    seen: &mut HashMap<usize, (usize, usize)>,
    cache: &mut DemCache,
) {
    match dem_cay_con(v, cache) {
        Some(g) => {
            for &(p, c, sc) in g.iter() {
                let e = seen.entry(p).or_insert((0, sc));
                e.0 += c;
            }
        }
        None => dem_khong_cache(v, seen),
    }
}
