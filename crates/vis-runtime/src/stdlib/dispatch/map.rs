// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::*;

/// Các hàm `std.map.*` **chỉ đọc** đối số — nhận lát mượn (0 `Vec` trung gian), ST-420a.
pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.map -----
        // **VD-270 (strlen)**: map rỗng (0 cặp) ⇒ `bool`.
        StdId::MapIsEmpty => {
            let kv = ban_do(name, &args[0], 0, span)?;
            Ok(Value::Bool(kv.is_empty()))
        }
        // **VD-270 (map-contains-key)**: khoá có mặt theo `eq` cấu trúc như `map.has`.
        StdId::MapContainsKey => mapcontainskey::goi(name, args, span),
        // **ST-706 (VD-757)**: `map.from_entries(pairs)` — mỗi phần tử là cặp 2 phần tử
        // (tuple lúc chạy dùng chung mã hoá `Value::list`, như `list.enumerate`/`m.entries()`).
        // `VisMap::from_pairs` last-wins tại chỗ (giữ khoá gốc + vị trí chèn đầu) ⇒ O(n).
        StdId::MapFromEntries => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            // **ST-859**: dựng thẳng `VisMap` có sẵn chỉ mục — bỏ `Vec<(Value, Value)>` trung
            // gian (20k tuple) và clone-once thay vì clone rồi move; giữ nguyên thứ tự/lỗi.
            let mut m = vis_core::value::VisMap::with_capacity_indexed(xs.len());
            for (i, v) in xs.iter().enumerate() {
                let Value::List(kv) = v else {
                    return Err(loi(
                        format!(
                            "`{name}`: phần tử {i} cần cặp `(khoá, giá trị)`, được `{}`",
                            v.show()
                        ),
                        span,
                    ));
                };
                if kv.len() != 2 {
                    return Err(loi(
                        format!(
                            "`{name}`: phần tử {i} cần đúng 2 phần tử, được {}",
                            kv.len()
                        ),
                        span,
                    ));
                }
                match &kv[0] {
                    Value::Str(s) => {
                        m.insert_str(s.clone(), kv[1].clone());
                    }
                    other => {
                        m.insert(other.clone(), kv[1].clone());
                    }
                }
            }
            Ok(Value::map_tu(m))
        }
        StdId::MapKeys | StdId::MapValues => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let out: Vec<Value> = if name == "map.keys" {
                kv.iter().map(|(k, _)| k.clone()).collect()
            } else {
                kv.iter().map(|(_, v)| v.clone()).collect()
            };
            Ok(Value::list(out))
        }
        // **ST-560 (VD-641)**: `map.keys_sorted` — khoá sắp tăng theo `cmp_value` (cùng thứ
        // tự `list.sort`); khoá không so được (NaN/kiểu lạ) ⇒ `Err` VS0501, không trả nửa vời.
        StdId::MapKeysSorted => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let mut ds: Vec<Value> = kv.iter().map(|(k, _)| k.clone()).collect();
            if ds.iter().any(|x| x.cmp_value(x).is_none()) {
                return Err(loi(
                    format!("`{name}`: không so được các khoá (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            let mut khong_so_duoc = false;
            ds.sort_by(|a, b| match a.cmp_value(b) {
                Some(o) => o,
                None => {
                    khong_so_duoc = true;
                    std::cmp::Ordering::Equal
                }
            });
            if khong_so_duoc {
                return Err(loi(
                    format!("`{name}`: không so được các khoá (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            Ok(Value::list(ds))
        }
        // **ST-793**: `map.values_sorted` — giá trị sắp theo **khoá** (`cmp_value`, cùng thứ tự
        // `keys_sorted`); khoá không so được ⇒ `Err`; map rỗng ⇒ `[]`.
        StdId::MapValuesSorted => {
            let kv = ban_do(name, &args[0], 0, span)?;
            if kv.keys().any(|k| k.cmp_value(k).is_none()) {
                return Err(loi(
                    format!("`{name}`: không so được các khoá (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            let mut cap: Vec<&(Value, Value)> = kv.iter().collect();
            let mut hong = false;
            cap.sort_by(|a, b| match a.0.cmp_value(&b.0) {
                Some(o) => o,
                None => {
                    hong = true;
                    std::cmp::Ordering::Equal
                }
            });
            if hong {
                return Err(loi(
                    format!("`{name}`: không so được các khoá (NaN hoặc kiểu chưa có thứ tự)"),
                    span,
                ));
            }
            Ok(Value::list(
                cap.into_iter().map(|(_, v)| v.clone()).collect(),
            ))
        }
        // **ST-553 (VD-632)**: `map.get(k) -> V?` — khoá vắng ⇒ `None`, không trap.
        StdId::MapGet => {
            let kv = ban_do(name, &args[0], 0, span)?;
            Ok(Value::opt(kv.get(&args[1]).cloned()))
        }
        StdId::MapGetOr => {
            let kv = ban_do(name, &args[0], 0, span)?;
            // **ST-365a**: khoá là `Var(1)` như `map.contains_key` — nhận mọi `Value`,
            // không ép `str` (trước đây `chuoi()` dựng `Value::Str` và chặn khoá `int`).
            let k = args[1].clone();
            let mac_dinh = args[2].clone();
            // **ST-315b**: tra qua `VisMap::get` — dùng chỉ mục băm khi map đủ lớn.
            Ok(kv.get(&k).cloned().unwrap_or(mac_dinh))
        }
        // **Sóng 156 (VD-554)** — lọc theo **cặp** `(k, v)`; giữ thứ tự chèn; `f` phải trả `bool`.
        StdId::MapFilter => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let mut out: Vec<(Value, Value)> = Vec::with_capacity(kv.len());
            for (k, v) in kv.iter() {
                match host.call(&args[1], vec![k.clone(), v.clone()], span)? {
                    Value::Bool(true) => out.push((k.clone(), v.clone())),
                    Value::Bool(false) => {}
                    other => {
                        return Err(loi(
                            format!("`{name}`: hàm lọc phải trả `bool`, được `{}`", other.show()),
                            span,
                        ))
                    }
                }
            }
            Ok(Value::map(out))
        }
        // **Sóng 153 (VD-551)** — đảo map: giá trị thành khoá; giá trị trùng ⇒ **khoá cuối
        // thắng**, giữ vị trí xuất hiện đầu. **Sóng 157 (VD-555)**: dựng `VisMap` trực tiếp
        // (chỉ mục băm lười) thay quét tuyến tính `out.iter_mut().find(...)` — O(n²) → O(n)
        // trung bình; `VisMap::insert` đúng hợp đồng Q1/Q2 (khoá trùng: giá trị tại chỗ, giữ
        // khoá gốc + vị trí đầu).
        StdId::MapInvert => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let mut out = vis_core::value::VisMap::with_capacity(kv.len());
            for (k, v) in kv.iter() {
                out.insert(v.clone(), k.clone());
            }
            Ok(vis_core::value::Value::map_tu(out))
        }
        // Ba hàm dưới cần quyền **sở hữu** — xem [`goi_so_huu`].
        StdId::MapMerge | StdId::MapRemove | StdId::MapInsert => {
            unreachable!("map.merge/map.remove/map.insert phải đi `goi_so_huu` (cần sở hữu)")
        }
        _ => unreachable!("dispatch::map::goi chỉ nhận StdId::Map*"),
    }
}

/// `std.map.merge` / `std.map.remove` — sửa map **tại chỗ** khi không chia sẻ (`Rc::make_mut`).
pub(crate) fn goi_so_huu(id: StdId, args: &mut [Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // **ST-316a F5**: gọi thẳng `VisMap::merge` trên map `a` **sở hữu** — last-wins,
        // giữ vị trí `a` cho khoá đã có, nối cuối cho khoá mới; không dựng lại `Vec`.
        StdId::MapMerge => chung::map_merge(name, args, span),
        // **Sóng 158 (VD-556)** — upsert: khoá cũ giữ vị trí + cập nhật giá trị; khoá mới nối cuối.
        StdId::MapInsert => chung::map_insert(name, args, span),
        // **ST-316a F5**: gọi thẳng `VisMap::remove` (xoá tại chỗ khi không chia sẻ, giữ
        // thứ tự Q3 + chỉ mục băm đồng bộ) thay vì lọc rồi dựng lại `Vec`/`Value::map`.
        StdId::MapRemove => chung::map_remove(name, args, span),
        _ => unreachable!("dispatch::map::goi_so_huu chỉ nhận MapMerge/MapRemove"),
    }
}
