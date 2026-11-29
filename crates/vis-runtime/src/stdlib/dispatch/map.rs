// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::*;

pub(crate) fn goi(id: StdId, args: &mut [Value], span: Span) -> R<Value> {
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
        StdId::MapKeys | StdId::MapValues => {
            let kv = ban_do(name, &args[0], 0, span)?;
            let out: Vec<Value> = if name == "map.keys" {
                kv.iter().map(|(k, _)| k.clone()).collect()
            } else {
                kv.iter().map(|(_, v)| v.clone()).collect()
            };
            Ok(Value::list(out))
        }
        StdId::MapMerge => {
            // **ST-316a F5**: gọi thẳng `VisMap::merge` trên map `a` **sở hữu** — last-wins,
            // giữ vị trí `a` cho khoá đã có, nối cuối cho khoá mới; không dựng lại `Vec`.
            chung::map_merge(name, args, span)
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
        StdId::MapRemove => {
            // **ST-316a F5**: gọi thẳng `VisMap::remove` (xoá tại chỗ khi không chia sẻ, giữ
            // thứ tự Q3 + chỉ mục băm đồng bộ) thay vì lọc rồi dựng lại `Vec`/`Value::map`.
            chung::map_remove(name, args, span)
        }
        _ => unreachable!("dispatch::map::goi chỉ nhận StdId::Map*"),
    }
}
