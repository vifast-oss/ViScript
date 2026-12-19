// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1388 (0.13-2a, ADR-038)** — runtime dùng chung cho `derives Ord` (`$derive:cmp`) và
//! `derives Hash` (`$derive:hash`). Chạy trong `vis-runtime` nên interp/VM khớp nhau tuyệt đối
//! (cùng một `Value`); không thêm opcode/ABI.
//!
//! - `Ord`: so đệ quy theo thứ tự trường/bien thể; thứ tự biến thể enum lấy từ descriptor
//!   `Ten=V1,V2;...` do lower sinh (nếu thiếu — generic chưa instantiate — rơi về tên biến thể).
//! - `Hash`: FNV-1a 64-bit ổn định trên toàn bộ `Value`; set/map băm **không phụ thuộc thứ tự
//!   chèn** để giữ bất biến `eq_value ⇒ cùng băm`.

use std::cmp::Ordering;

use super::trap_arity;
use vis_core::value::{ten_hien_thi, Value};
use vis_syntax::Span;

struct BangEnum<'a> {
    ten: &'a str,
    bien_the: Vec<&'a str>,
}

fn doc_bang(desc: &str) -> Vec<BangEnum<'_>> {
    let mut out = Vec::new();
    for muc in desc.split(';') {
        let Some((ten, ds)) = muc.split_once('=') else {
            continue;
        };
        if ten.is_empty() {
            continue;
        }
        let bien_the: Vec<&str> = ds.split(',').filter(|s| !s.is_empty()).collect();
        out.push(BangEnum { ten, bien_the });
    }
    out
}

fn hang_bien_the(bang: &[BangEnum<'_>], enum_name: &str, variant: &str) -> Option<usize> {
    let ten = ten_hien_thi(enum_name);
    if let Some(b) = bang.iter().find(|b| b.ten == ten) {
        if let Some(i) = b.bien_the.iter().position(|v| *v == variant) {
            return Some(i);
        }
    }
    let builtin: &[&str] = match ten {
        "Option" => &["None", "Some"],
        "Result" => &["Ok", "Err"],
        _ => &[],
    };
    builtin.iter().position(|v| *v == variant)
}

fn cmp_ord(a: &Value, b: &Value, bang: &[BangEnum<'_>]) -> Ordering {
    match (a, b) {
        (Value::Unit, Value::Unit) => Ordering::Equal,
        (Value::Bool(x), Value::Bool(y)) => x.cmp(y),
        (Value::Int(x), Value::Int(y)) => x.cmp(y),
        (Value::Size(x), Value::Size(y)) | (Value::Duration(x), Value::Duration(y)) => x.cmp(y),
        (Value::Float(x), Value::Float(y))
        | (Value::Percent(x), Value::Percent(y))
        | (Value::Float(x), Value::Percent(y))
        | (Value::Percent(x), Value::Float(y)) => x.total_cmp(y),
        (Value::Str(x), Value::Str(y)) | (Value::Path(x), Value::Path(y)) => x.cmp(y),
        (Value::Char(x), Value::Char(y)) => x.cmp(y),
        (Value::Bytes(x), Value::Bytes(y)) => x.cmp(y),
        (Value::Time(x), Value::Time(y)) => x.cmp(y),
        (Value::List(xs), Value::List(ys)) => {
            for (x, y) in xs.iter().zip(ys.iter()) {
                let o = cmp_ord(x, y, bang);
                if o != Ordering::Equal {
                    return o;
                }
            }
            xs.len().cmp(&ys.len())
        }
        (Value::Set(xs), Value::Set(ys)) => {
            let mut vx: Vec<&Value> = xs.iter().collect();
            let mut vy: Vec<&Value> = ys.iter().collect();
            vx.sort_by(|x, y| cmp_ord(x, y, bang));
            vy.sort_by(|x, y| cmp_ord(x, y, bang));
            for (x, y) in vx.iter().zip(vy.iter()) {
                let o = cmp_ord(x, y, bang);
                if o != Ordering::Equal {
                    return o;
                }
            }
            vx.len().cmp(&vy.len())
        }
        (Value::Map(xs), Value::Map(ys)) => {
            let mut vx: Vec<(&Value, &Value)> = xs.iter().map(|e| (&e.0, &e.1)).collect();
            let mut vy: Vec<(&Value, &Value)> = ys.iter().map(|e| (&e.0, &e.1)).collect();
            vx.sort_by(|x, y| cmp_ord(x.0, y.0, bang));
            vy.sort_by(|x, y| cmp_ord(x.0, y.0, bang));
            for ((kx, vx), (ky, vy)) in vx.iter().zip(vy.iter()) {
                let o = cmp_ord(kx, ky, bang);
                if o != Ordering::Equal {
                    return o;
                }
                let o = cmp_ord(vx, vy, bang);
                if o != Ordering::Equal {
                    return o;
                }
            }
            vx.len().cmp(&vy.len())
        }
        (Value::Record(rx), Value::Record(ry)) => {
            for ((nx, vx), (ny, vy)) in rx.fields.iter().zip(ry.fields.iter()) {
                let o = nx.cmp(ny);
                if o != Ordering::Equal {
                    return o;
                }
                let o = cmp_ord(vx, vy, bang);
                if o != Ordering::Equal {
                    return o;
                }
            }
            rx.fields.len().cmp(&ry.fields.len())
        }
        (Value::Enum(ex), Value::Enum(ey)) => {
            let ten_x = ten_hien_thi(ex.enum_name.as_str());
            let ten_y = ten_hien_thi(ey.enum_name.as_str());
            let o = ten_x.cmp(ten_y);
            if o != Ordering::Equal {
                return o;
            }
            let rx = hang_bien_the(bang, ex.enum_name.as_str(), ex.variant.as_str());
            let ry = hang_bien_the(bang, ey.enum_name.as_str(), ey.variant.as_str());
            match (rx, ry) {
                (Some(ix), Some(iy)) => {
                    let o = ix.cmp(&iy);
                    if o != Ordering::Equal {
                        return o;
                    }
                }
                _ => {
                    let o = ex.variant.as_str().cmp(ey.variant.as_str());
                    if o != Ordering::Equal {
                        return o;
                    }
                }
            }
            let ax = ex.args.as_slice();
            let ay = ey.args.as_slice();
            for (x, y) in ax.iter().zip(ay.iter()) {
                let o = cmp_ord(x, y, bang);
                if o != Ordering::Equal {
                    return o;
                }
            }
            ax.len().cmp(&ay.len())
        }
        (x, y) => match x.cmp_value(y) {
            Some(o) => o,
            None => Ordering::Equal,
        },
    }
}

fn fnv1a(seed: u64, bytes: &[u8]) -> u64 {
    let mut h = seed;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn u64_bytes(x: u64) -> [u8; 8] {
    x.to_le_bytes()
}

fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn bam(v: &Value, seed: u64) -> u64 {
    let mut h = seed;
    let tag: u8 = match v {
        Value::Unit => 0,
        Value::Bool(_) => 1,
        Value::Int(_) => 2,
        Value::Size(_) => 3,
        Value::Duration(_) => 4,
        Value::Percent(_) => 5,
        Value::Str(_) => 6,
        Value::Path(_) => 7,
        Value::Char(_) => 8,
        Value::Bytes(_) => 9,
        Value::List(_) => 10,
        Value::Set(_) => 11,
        Value::Map(_) => 12,
        Value::Record(_) => 13,
        Value::Enum(_) => 14,
        Value::Float(_) => 15,
        Value::Range(..) => 16,
        Value::Time(_) => 18,
        _ => 17,
    };
    h = fnv1a(h, &[tag]);
    match v {
        Value::Unit => h,
        Value::Bool(b) => fnv1a(h, &[u8::from(*b)]),
        Value::Int(i) => fnv1a(h, &i.to_le_bytes()),
        Value::Size(i) | Value::Duration(i) => fnv1a(h, &i.to_le_bytes()),
        Value::Percent(p) | Value::Float(p) => {
            let bits = if *p == 0.0 { 0u64 } else { p.to_bits() };
            fnv1a(h, &bits.to_le_bytes())
        }
        Value::Str(s) => fnv1a(h, s.as_bytes()),
        Value::Path(s) => fnv1a(h, s.as_bytes()),
        Value::Time(t) => {
            let s = Value::Time(t.clone()).show();
            fnv1a(h, s.as_bytes())
        }
        Value::Char(c) => fnv1a(h, &(*c as u32).to_le_bytes()),
        Value::Bytes(b) => fnv1a(h, b),
        Value::List(xs) => {
            h = fnv1a(h, &u64_bytes(xs.len() as u64));
            for x in xs.iter() {
                h = fnv1a(h, &u64_bytes(bam(x, h)));
            }
            h
        }
        Value::Set(xs) => {
            // Không phụ thuộc thứ tự chèn: XOR/trộn từng phần tử + độ dài.
            let mut acc: u64 = 0;
            for x in xs.iter() {
                acc ^= mix64(bam(x, 0xcbf2_9ce4_8422_2325));
            }
            fnv1a(h, &u64_bytes(xs.len() as u64 ^ mix64(acc)))
        }
        Value::Map(kv) => {
            let mut acc: u64 = 0;
            for (k, v) in kv.iter() {
                let hk = bam(k, 0xcbf2_9ce4_8422_2325);
                let hv = bam(v, 0xcbf2_9ce4_8422_2325);
                acc ^= mix64(hk ^ mix64(hv));
            }
            fnv1a(h, &u64_bytes(kv.len() as u64 ^ mix64(acc)))
        }
        Value::Record(r) => {
            h = fnv1a(h, &u64_bytes(r.fields.len() as u64));
            for (n, x) in &r.fields {
                h = fnv1a(h, n.as_bytes());
                h = fnv1a(h, &u64_bytes(bam(x, h)));
            }
            h
        }
        Value::Enum(e) => {
            h = fnv1a(h, e.enum_name.as_bytes());
            h = fnv1a(h, e.variant.as_bytes());
            let ax = e.args.as_slice();
            h = fnv1a(h, &u64_bytes(ax.len() as u64));
            for x in ax {
                h = fnv1a(h, &u64_bytes(bam(x, h)));
            }
            h
        }
        Value::Range(a, b, incl) => {
            h = fnv1a(h, &a.to_le_bytes());
            h = fnv1a(h, &b.to_le_bytes());
            fnv1a(h, &[u8::from(*incl)])
        }
        _ => h,
    }
}

pub(crate) fn goi_cmp(args: Vec<Value>, span: Span) -> vis_core::trap::R<Value> {
    let desc = match args.as_slice() {
        [_, _, Value::Str(d)] => d.clone(),
        _ => {
            return Err(trap_arity(
                "$derive:cmp",
                "3",
                args.len(),
                "`$derive:cmp` cần 3 đối số (a, b, descriptor)",
                span,
            ))
        }
    };
    let bang = doc_bang(&desc);
    let ord = match (args.first(), args.get(1)) {
        (Some(a), Some(b)) => cmp_ord(a, b, &bang),
        _ => Ordering::Equal,
    };
    Ok(Value::Int(match ord {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }))
}

pub(crate) fn goi_hash(args: Vec<Value>, span: Span) -> vis_core::trap::R<Value> {
    match args.as_slice() {
        [v] => {
            let h = bam(v, 0xcbf2_9ce4_8422_2325);
            Ok(Value::Int((h & 0x7fff_ffff_ffff_ffff) as i64))
        }
        _ => Err(trap_arity(
            "$derive:hash",
            "1",
            args.len(),
            "`$derive:hash` cần đúng 1 đối số",
            span,
        )),
    }
}
