// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-546/R1** — vị từ khoá hợp lệ theo cấu trúc (`la_kieu_khoa_hop_le`) tách khỏi
//! `hop.rs` để giữ trần 1500 dòng sau khi thêm luật generic-family. Ngữ nghĩa nguyên văn.

use super::*;

/// Khoá/phần tử "so sánh bằng được theo cấu trúc ở mọi độ sâu" (VD-597 Q8, lát #217).
/// Đây là vị từ eq-decidable theo `eq_value` runtime, không phải "hashable" (runtime chỉ
/// băm vô hướng — còn lại quét tuyến tính). Leniency (giữ triết lý ST-28): `TypeRef`
/// trần/generic chưa thay ⇒ `true`; `Record`/`Enum` thiếu id ⇒ `true`; gặp lại id ⇒ `true`.
pub(crate) fn la_kieu_khoa_hop_le(t: &Type, types: &TypeTable) -> bool {
    let mut da_tham: Vec<(u8, u32)> = Vec::new();
    khoa_hop_le_rec(t, types, &mut da_tham)
}

fn khoa_hop_le_rec(t: &Type, types: &TypeTable, da_tham: &mut Vec<(u8, u32)>) -> bool {
    match t {
        Type::Int
        | Type::Float
        | Type::Size
        | Type::Duration
        | Type::Percent
        | Type::Str
        | Type::Bool
        | Type::Bytes
        | Type::Path
        | Type::Instant
        | Type::DateTime
        | Type::TimeZone
        | Type::ZonedDateTime
        | Type::PlainDate
        | Type::PlainTime
        | Type::PlainDateTime
        | Type::Char
        | Type::Unit
        | Type::Error
        | Type::Unknown
        | Type::Never => true,
        Type::List(e) | Type::Set(e) | Type::Opt(e) => khoa_hop_le_rec(e, types, da_tham),
        Type::Map(k, v) | Type::Result(k, v) => {
            khoa_hop_le_rec(k, types, da_tham) && khoa_hop_le_rec(v, types, da_tham)
        }
        Type::Record(id) => {
            if da_tham.contains(&(0, id.0)) {
                return true;
            }
            da_tham.push((0, id.0));
            types.rec(*id).is_none_or(|d| {
                d.fields
                    .iter()
                    .all(|f| khoa_hop_le_rec(&f.ty, types, da_tham))
            })
        }
        Type::Enum(id) => {
            if da_tham.contains(&(1, id.0)) {
                return true;
            }
            da_tham.push((1, id.0));
            types.enum_def(*id).is_none_or(|d| {
                d.variants.iter().all(|v| {
                    v.fields
                        .iter()
                        .all(|f| khoa_hop_le_rec(&f.ty, types, da_tham))
                })
            })
        }
        Type::TypeRef { name, args } => match name.as_str() {
            "Chan" | "chan" | "Task" | "task" | "cap" | "Cap" | "stream" | "AtomicInt"
            | "AtomicBool" | "Mutex" => false,
            _ if args.is_empty() => true,
            _ => args.iter().all(|a| khoa_hop_le_rec(a, types, da_tham)),
        },
        Type::Fn(..) | Type::Stream(_) | Type::DynTrait(_) => false,
    }
}
