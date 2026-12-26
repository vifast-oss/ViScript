// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-285 (VD-272)** — `Show` (`Value::show`) + so khớp/so sánh (`eq_value`/`cmp_value`) và
//! các helper băm/so map đi kèm, tách nguyên văn khỏi `value.rs` (R0 refactor, 0 đổi hành vi).
//!
//! Mô-đun con của `value` nên vẫn gọi được helper private của cha (`show_size`, `show_float`, …)
//! và ngược lại; không nhân bản luật.

use std::hash::{BuildHasherDefault, Hasher};

use super::*;

fn show_time(t: &TimeValue, out: &mut String) {
    match t {
        TimeValue::Instant(i) => match i.format_utc() {
            Ok(s) => out.push_str(&s),
            Err(_) => out.push_str(&format!("Instant({})", i.ms)),
        },
        TimeValue::DateTime(d) => match d.format() {
            Ok(s) => out.push_str(&s),
            Err(_) => out.push_str(&format!("DateTime({}, {})", d.ms, d.offset_min)),
        },
        TimeValue::TimeZone(z) => out.push_str(&z.name()),
        TimeValue::ZonedDateTime(z) => match z.format() {
            Ok(s) => out.push_str(&s),
            Err(_) => out.push_str(&format!(
                "ZonedDateTime({}, {}, {})",
                z.ms,
                z.offset_min,
                z.zone.name()
            )),
        },
        TimeValue::PlainDate(d) => out.push_str(&d.format()),
        TimeValue::PlainTime(t) => out.push_str(&t.format()),
        TimeValue::PlainDateTime(p) => out.push_str(&p.format()),
    }
}

impl Value {
    /// `Show` — `str(x)` = `x.show()` (§3.5).
    pub fn show(&self) -> String {
        let mut out = String::new();
        self.show_into(&mut out);
        out
    }

    /// **ST-960** — ghi trực tiếp biểu diễn `Show` vào buffer đích (byte-identical với bản
    /// cũ, bỏ `Vec<String>`/`format!` từng cấp); xem corpus byte-exact trong `tests_st928`.
    pub fn show_into(&self, out: &mut String) {
        match self {
            Value::Unit => out.push_str("()"),
            Value::Int(i) => ghi_so_nguyen(out, *i),
            Value::Float(f) => out.push_str(&show_float(*f)),
            Value::Size(n) => out.push_str(&show_size(*n)),
            Value::Duration(n) => out.push_str(&show_duration(*n)),
            Value::Percent(r) => out.push_str(&show_percent(*r)),
            Value::Str(s) => out.push_str(s),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Bytes(b) => out.push_str(&show_bytes(b)),
            Value::Char(c) => out.push_str(&show_char(*c)),
            Value::Path(p) => out.push_str(p),
            Value::Time(t) => show_time(t, out),
            Value::List(xs) => {
                out.push('[');
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    x.show_into(out);
                }
                out.push(']');
            }
            Value::Set(xs) => {
                out.push_str("set{");
                for (i, x) in xs.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    x.show_into(out);
                }
                out.push('}');
            }
            Value::Map(kv) => {
                out.push('{');
                for (i, (k, v)) in kv.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    show_map_key_into(k, out);
                    out.push_str(": ");
                    v.show_into(out);
                }
                out.push('}');
            }
            Value::Record(r) => {
                let (name, fields) = (&r.name, &r.fields);
                let name_hien = crate::value::ten_hien_thi(name);
                // **VD-222 (điểm 4)** — bản ghi `Error` in thanh gọn chỉ `{message}`; phải
                // rẽ nhánh TRƯỚC mọi `push` để không sót tiền tố `{`/`Error(`.
                if name_hien == "Error" {
                    if let Some((_, v)) = fields.iter().find(|(n, _)| n == "message") {
                        v.show_into(out);
                    } else {
                        out.push_str("{unknown Error}");
                    }
                    return;
                }
                if name_hien.is_empty() {
                    out.push('{');
                } else {
                    out.push_str(name_hien);
                    out.push('(');
                }
                for (i, (n, v)) in fields.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(n);
                    out.push_str(": ");
                    v.show_into(out);
                }
                out.push(if name_hien.is_empty() { '}' } else { ')' });
            }
            Value::Enum(e) => {
                out.push_str(&e.variant);
                if !e.args.is_empty() {
                    out.push('(');
                    for (i, x) in e.args.iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        x.show_into(out);
                    }
                    out.push(')');
                }
            }
            // **VD-204 (1)**: `Option`/`Result` in cùng luật với mọi biến thể enum (`Enum`).
            Value::Range(a, b, incl) => {
                ghi_so_nguyen(out, *a);
                out.push_str("..");
                if *incl {
                    out.push('=');
                }
                ghi_so_nguyen(out, *b);
            }
            // **VD-241 §7/8 (A0, 2026-11-19)** — closure Show đồng nhất một chuỗi: `<fn>` khắp
            // mọi máy (interp lẫn VM), kể cả anonymous. Trước đây interp `<fn>` còn VM `<hàm>`.
            Value::Builtin(name) => {
                out.push_str("<builtin ");
                out.push_str(name);
                out.push('>');
            }
            // **ST-783**: đúng bất biến ngay trên — `<fn>` cho **mọi** hàm, kể cả hàm có tên.
            Value::Fn(_) => out.push_str("<fn>"),
            Value::Vm(_) => out.push_str("<fn>"),
            Value::Task(_) => out.push_str("<tác vụ>"),
            Value::Chan(_) => out.push_str("<kênh>"),
            Value::Stream(_) => out.push_str("<stream>"),
            Value::Ref(_) => out.push_str("<ref>"),
            Value::Weak(_) => out.push_str("<weak>"),
            Value::Sync(h) => {
                out.push('<');
                out.push_str(h.ten());
                out.push('>');
            }
            Value::Cap(c) => {
                out.push_str("<cap[");
                out.push_str(&c.kind);
                if c.root.is_empty() {
                    out.push_str("]>");
                } else {
                    out.push_str("] ");
                    out.push_str(&c.root);
                    out.push('>');
                }
            }
        }
    }

    /// So khớp **cấu trúc** (dùng cho `==`/`!=` và pattern literal); `Percent` so với `Float`
    /// **theo tỉ lệ** (§3.6: `50pct == 0.5`).
    pub fn eq_value(&self, other: &Value) -> bool {
        self.eq_voi(other, &mut EqMemo::default())
    }

    /// **ST-928 (911-A)** — lõi `eq_value` có ghi nhớ. Khóa memo chỉ cho cặp Rc-backed cùng
    /// variant; lá (gồm `Float`/NaN) không memo nên giữ nguyên ngữ nghĩa từng lá. **Không**
    /// shortcut cùng-ptr: container cùng Rc chứa NaN tính thật ra `false` rồi memo cặp `(p, p)`.
    pub(super) fn eq_voi(&self, other: &Value, memo: &mut EqMemo) -> bool {
        let khoa: Option<(usize, usize)> = match (self, other) {
            (Value::List(a), Value::List(b)) => {
                Some((Rc::as_ptr(a) as usize, Rc::as_ptr(b) as usize))
            }
            (Value::Set(a), Value::Set(b)) => {
                Some((Rc::as_ptr(a) as usize, Rc::as_ptr(b) as usize))
            }
            (Value::Map(a), Value::Map(b)) => {
                Some((Rc::as_ptr(a) as usize, Rc::as_ptr(b) as usize))
            }
            (Value::Record(a), Value::Record(b)) => {
                Some((Rc::as_ptr(a) as usize, Rc::as_ptr(b) as usize))
            }
            (Value::Enum(a), Value::Enum(b)) => {
                Some((Rc::as_ptr(a) as usize, Rc::as_ptr(b) as usize))
            }
            _ => None,
        };
        if let Some(k) = khoa {
            if let Some(&v) = memo.get(&k) {
                return v;
            }
        }
        // Mọi đường ra gom về `kq` — cấm `return` giữa chừng.
        let kq = match (self, other) {
            (Value::Percent(a), Value::Float(b)) | (Value::Float(b), Value::Percent(a)) => *a == *b,
            (Value::Int(a), Value::Float(b)) | (Value::Float(b), Value::Int(a)) => {
                (*a as f64) == *b
            }
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Float(a), Value::Float(b)) => a == b,
            (Value::Size(a), Value::Size(b)) | (Value::Duration(a), Value::Duration(b)) => a == b,
            (Value::Percent(a), Value::Percent(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Path(a), Value::Path(b)) => a == b,
            (Value::Time(a), Value::Time(b)) => a == b,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Bytes(a), Value::Bytes(b)) => a == b,
            (Value::Unit, Value::Unit) => true,
            // **ST-1369**: `ref[T]`/`weak[T]` so sánh theo danh tính ô nhớ (không đọc nội dung,
            // tránh mượn chéo/chu trình khi so sánh).
            (Value::Ref(a), Value::Ref(b)) => Rc::ptr_eq(a, b),
            (Value::Weak(a), Value::Weak(b)) => std::rc::Weak::ptr_eq(a, b),
            (Value::Sync(a), Value::Sync(b)) => Arc::ptr_eq(a, b),
            (Value::List(a), Value::List(b)) => {
                a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.eq_voi(y, memo))
            }
            (Value::Set(a), Value::Set(b)) => {
                if a.len() != b.len() {
                    false
                } else {
                    a.iter().all(|x| b.contains_voi(x, memo))
                }
            }
            (Value::Map(a), Value::Map(b)) => {
                // **ST-239 (VD-242 §3.4)**: so **ánh xạ khoá → giá trị**, không phụ thuộc entry
                // trùng hay thứ tự chèn. Gộp last-wins hai vế rồi so từng khoá một.
                // **VD-270 (perf-map-eq)**: khoá vô hướng + map đủ lớn ⇒ chỉ mục băm O(n);
                // còn lại ⇒ nguyên logic O(n²) cũ.
                // **ST-315b**: hai vế đều có chỉ mục băm (map đủ lớn, khoá vô hướng) ⇒ tra
                // thẳng bucket O(1)/khoá; bất biến "một khoá một entry" cho phép so độ dài.
                if a.co_chi_muc() && b.co_chi_muc() {
                    a.len() == b.len() && a.iter().all(|(k, v)| b.co_cap_voi(k, v, memo))
                } else {
                    match eq_map_vo_huong(a.as_slice(), b.as_slice(), memo) {
                        Some(kq2) => kq2,
                        None => eq_map_cham(a.as_slice(), b.as_slice(), memo),
                    }
                }
            }
            (Value::Record(ra), Value::Record(rb)) => {
                let (a, b) = (&ra.fields, &rb.fields);
                if a.len() != b.len() {
                    false
                } else if a
                    .iter()
                    .zip(b)
                    .all(|((n1, v1), (n2, v2))| n1 == n2 && v1.eq_voi(v2, memo))
                {
                    true
                } else {
                    // **VD-270**: đường nhanh theo vị trí lệch ⇒ phép so đa tập cũ.
                    a.iter()
                        .all(|(n, v)| b.iter().any(|(n2, v2)| n == n2 && v.eq_voi(v2, memo)))
                }
            }
            (Value::Enum(a), Value::Enum(b)) => {
                // **VD-204 (1)**: so khớp **cả tên enum** — `Option.Some(5)` ≠ `Foo.Some(5)`
                // (tránh nhập nhằng sau khi gộp `Opt`/`Res` vào `Enum`).
                a.enum_name == b.enum_name
                    && a.variant == b.variant
                    && a.args.len() == b.args.len()
                    && a.args
                        .iter()
                        .zip(b.args.iter())
                        .all(|(x, y)| x.eq_voi(y, memo))
            }
            _ => false,
        };
        if let Some(k) = khoa {
            memo.insert(k, kq);
        }
        kq
    }

    /// `total_cmp` cho kiểu sắp được; `None` = không so được.
    pub fn cmp_value(&self, other: &Value) -> Option<std::cmp::Ordering> {
        match (self, other) {
            (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
            (Value::Size(a), Value::Size(b)) | (Value::Duration(a), Value::Duration(b)) => {
                Some(a.cmp(b))
            }
            (Value::Int(a), Value::Float(b)) => (*a as f64).partial_cmp(b),
            (Value::Float(a), Value::Int(b)) => a.partial_cmp(&(*b as f64)),
            (Value::Float(a), Value::Float(b)) => a.partial_cmp(b),
            (Value::Float(a), Value::Percent(b)) | (Value::Percent(b), Value::Float(a)) => {
                a.partial_cmp(b)
            }
            (Value::Percent(a), Value::Percent(b)) => a.partial_cmp(b),
            (Value::Str(a), Value::Str(b)) | (Value::Path(a), Value::Path(b)) => Some(a.cmp(b)),
            (Value::Time(a), Value::Time(b)) => Some(a.cmp(b)),
            (Value::Char(a), Value::Char(b)) => Some(a.cmp(b)),
            (Value::Bytes(a), Value::Bytes(b)) => Some(a.cmp(b)),
            (Value::Bool(a), Value::Bool(b)) => Some(a.cmp(b)),
            _ => None,
        }
    }
}

/// **VD-270 (perf-map-eq)** — khoá **vô hướng** dùng được chỉ mục băm; biến thể khác
/// (`List`/`Map`/`Record`/`Enum`/`Range`/`Fn`/`Builtin`/`Task`/…) ⇒ `false` để dùng O(n²) cũ.
fn khoa_vo_huong(v: &Value) -> bool {
    matches!(v, Value::Int(_) | Value::Float(_))
        || matches!(v, Value::Size(_) | Value::Duration(_) | Value::Percent(_))
        || matches!(v, Value::Str(_) | Value::Path(_) | Value::Bool(_))
        || matches!(v, Value::Char(_) | Value::Bytes(_))
}

/// Băm **miền số** (`Int`/`Float`/`Percent`) qua `f64`, nhất quán `eq_value`: `Int(1) == Float(1.0)`,
/// `Percent(0.5) == Float(0.5)`; `-0.0 == +0.0` ⇒ cùng băm; NaN giữ bit (bucket không khớp); `Int`
/// > 2^53 có thể trùng băm — bucket còn kiểm.
///
/// **ST-865a**: số nguyên hữu hạn trong `(-2^53, 2^53)` (gồm `-0.0`/`0.0`) băm thẳng giá trị
/// nguyên — **cả** nhánh `Int` lẫn `Float`/`Percent` — nên vẫn khớp `eq_value(Int, Float)`; ngoài
/// miền đó giữ `to_bits()` (biên `Int(2^53+1) ≡ Float(2^53)` rơi cùng nhánh `to_bits`).
fn bam_so(x: f64) -> u64 {
    if x == 0.0 {
        return 0;
    }
    let t = x.trunc();
    if t == x && t.abs() <= 9_007_199_254_740_992.0 {
        return t as i64 as u64;
    }
    x.to_bits()
}

fn bam_raw(tag: u8, bs: &[u8]) -> u64 {
    let mut h = Fnv::default();
    h.write_u8(tag);
    h.write(bs);
    h.finish()
}

/// **ST-420b (VD-503)** — finalizer splitmix64: FNV-1a trên khoá ngắn (số nhỏ, `"k1"`, `"k2"`, …)
/// có **bit thấp phân bố kém**, đúng bit `hashbrown` dùng chọn bucket ⇒ bucket dài, so sánh
/// tuyến tính trong bucket. Trộn một lần rồi mới đưa vào `HashMap` của chỉ mục.
#[inline]
pub(super) fn mix64(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// **ST-420b (VD-503)** — bộ băm cho `HashMap<u64, …>` của [`MapIndex`]/[`SetIndex`]:
/// khoá **đã là băm** của `Value` nên chỉ cần finalizer, không băm lại chuỗi/byte lần hai.
#[derive(Default)]
pub(super) struct IdHash(u64);

impl Hasher for IdHash {
    fn write(&mut self, bytes: &[u8]) {
        let mut h = Fnv::default();
        h.write(bytes);
        self.0 = mix64(h.finish());
    }

    fn write_u64(&mut self, n: u64) {
        self.0 = mix64(n);
    }

    fn finish(&self) -> u64 {
        self.0
    }
}

/// **ST-928 (911-A)** — hasher cho bảng memo của một lần `eq_value`/`bam_khoa` gốc.
/// Khóa là con trỏ Rc (hoặc cặp con trỏ có thứ tự) ⇒ trộn splitmix64 tích lũy; không dùng
/// [`IdHash`] (nó *thay* state mỗi `write` nên khóa cặp chỉ phụ thuộc thành phần cuối).
#[derive(Default)]
pub(super) struct PairHash(u64);

impl Hasher for PairHash {
    fn write(&mut self, bytes: &[u8]) {
        let mut h = Fnv::default();
        h.write(bytes);
        self.0 = mix64(self.0 ^ h.finish());
    }
    fn write_usize(&mut self, v: usize) {
        self.0 = mix64(self.0 ^ (v as u64).wrapping_add(0x9E37_79B9_7F4A_7C15));
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = mix64(self.0 ^ v.wrapping_add(0x9E37_79B9_7F4A_7C15));
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

/// Bảng memo của **một** lần `eq_value` gốc: cặp ptr Rc **có thứ tự** → kết quả đã tính xong.
pub(super) type EqMemo =
    std::collections::HashMap<(usize, usize), bool, BuildHasherDefault<PairHash>>;

/// Bảng memo của **một** lần `bam_khoa` gốc: ptr Rc → băm đã tính (`None` cũng cache).
pub(super) type HashMemo =
    std::collections::HashMap<usize, Option<u64>, BuildHasherDefault<PairHash>>;

/// **ST-1299** — băm byte kiểu khối 8 (0 `unsafe`) cho `Str`/`Path`: ngắn ≤ 8 B gói một
/// word, dài hơn quét `as_chunks::<8>()` + phần dư; vẫn cùng tag/đường với [`bam_str`] và
/// [`bam_khoa_vo_huong`]. `HashIndex` bọc ngoài bằng `IdHash` (còn `mix64`) nên không cần
/// finalizer riêng ở đây.
#[inline]
fn bam_byte_nhanh(tag: u8, bs: &[u8]) -> u64 {
    const K: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ u64::from(tag);
    if bs.len() <= 8 {
        let mut w = 0u64;
        for (i, &b) in bs.iter().enumerate() {
            w |= u64::from(b) << (i * 8);
        }
        return (h ^ w ^ ((bs.len() as u64) << 56)).wrapping_mul(K);
    }
    let (chunks, rem) = bs.as_chunks::<8>();
    for c in chunks {
        let w = u64::from_le_bytes(*c);
        h = (h ^ w).wrapping_mul(K).rotate_left(27);
    }
    if !rem.is_empty() {
        let mut w = 0u64;
        for (i, &b) in rem.iter().enumerate() {
            w |= u64::from(b) << (i * 8);
        }
        h = (h ^ w ^ (rem.len() as u64)).wrapping_mul(K).rotate_left(27);
    }
    h
}

/// **ST-420b (VD-503)** — băm **thẳng** một `str` theo cùng tag/đường của
/// [`bam_khoa_vo_huong`] (`Value::Str`), để tra map bằng `&str` không phải dựng `Value::Str`.
pub(super) fn bam_str(s: &str) -> u64 {
    bam_byte_nhanh(4, s.as_bytes())
}

/// Băm khoá vô hướng **nhất quán với `eq_value`**: `Size`/`Duration`, `Str`/`Path`,
/// `Bool`/`Char`/`Bytes` mỗi loại tag riêng; trùng băm (collision/khác kiểu) do bucket quyết.
///
/// **ST-315b**: `pub(super)` để [`super::map::MapIndex`] dùng **cùng** hợp đồng băm với đường
/// so map — một nguồn, không nhân bản luật.
pub(super) fn bam_khoa_vo_huong(v: &Value) -> Option<u64> {
    Some(match v {
        Value::Int(i) if (-9_007_199_254_740_992..=9_007_199_254_740_992).contains(i) => *i as u64,
        Value::Int(i) => bam_so(*i as f64),
        Value::Float(f) | Value::Percent(f) => bam_so(*f),
        Value::Size(n) => bam_raw(2, &n.to_ne_bytes()),
        Value::Duration(n) => bam_raw(3, &n.to_ne_bytes()),
        Value::Str(s) => bam_byte_nhanh(4, s.as_bytes()),
        Value::Path(p) => bam_byte_nhanh(5, p.as_bytes()),
        Value::Bool(b) => bam_raw(6, &[u8::from(*b)]),
        Value::Char(c) => bam_raw(7, &(*c as u32).to_ne_bytes()),
        Value::Bytes(b) => bam_raw(8, b),
        Value::Time(t) => {
            let mut s = String::new();
            show_time(t, &mut s);
            bam_raw(15, s.as_bytes())
        }
        _ => return None,
    })
}

/// **ST-516 (#232)** — băm khoá **đệ quy** cho cả khoá phức hợp, nhất quán
/// `eq_value` (`eq ⇒ cùng băm`; chiều ngược do bucket so lại bằng `eq_value`
/// quyết): vô hướng qua [`bam_khoa_vo_huong`]; `List` có thứ tự; `Record` bỏ
/// tên kiểu + gộp giao hoán theo trường (trùng tên trường ⇒ `None` để rơi về
/// quét tuyến tính, vì phép so đa tập của `eq_value` lúc đó không còn là hàm
/// của một đa tập khoá-duy-nhất); `Set`/`Map` gộp giao hoán; `Enum` gồm cả
/// tên enum. `None` lan truyền — caller giữ đường quét tuyến tính cũ.
pub(super) fn bam_khoa(v: &Value) -> Option<u64> {
    bam_voi(v, &mut HashMemo::default())
}

/// **ST-928 (911-A)** — như thân cũ nhưng memo theo ptr Rc của nút (gồm cả `None`: là hàm
/// thuần của nút bất biến). Vô hướng vẫn đi đường tắt không memo ở đầu hàm; công thức từng
/// nhánh giữ nguyên từng phép trộn ⇒ hợp đồng `eq ⇒ cùng băm` giữ nguyên.
fn bam_voi(v: &Value, memo: &mut HashMemo) -> Option<u64> {
    if let Some(h) = bam_khoa_vo_huong(v) {
        return Some(h);
    }
    let khoa: Option<usize> = match v {
        Value::List(xs) => Some(Rc::as_ptr(xs) as usize),
        Value::Set(xs) => Some(Rc::as_ptr(xs) as usize),
        Value::Map(m) => Some(Rc::as_ptr(m) as usize),
        Value::Record(r) => Some(Rc::as_ptr(r) as usize),
        Value::Enum(e) => Some(Rc::as_ptr(e) as usize),
        _ => None,
    };
    if let Some(k) = khoa {
        if let Some(&r) = memo.get(&k) {
            return r;
        }
    }
    let kq: Option<u64> = (|| -> Option<u64> {
        match v {
            Value::Unit => Some(bam_raw(9, &[])),
            Value::List(xs) => {
                let mut h = bam_raw(10, &xs.len().to_ne_bytes());
                for x in xs.iter() {
                    h = mix64(h ^ bam_voi(x, memo)?);
                }
                Some(h)
            }
            Value::Record(r) => {
                let mut sum = bam_raw(11, &r.fields.len().to_ne_bytes());
                for (idx, (n, val)) in r.fields.iter().enumerate() {
                    // Trùng tên trường ⇒ `None` (xem `so_none` ở `HashIndex` cho
                    // ca chéo trùng/không-trùng) — kiểm O(f²) không cấp phát.
                    if r.fields[..idx].iter().any(|(pn, _)| pn == n) {
                        return None;
                    }
                    let vh = bam_voi(val, memo)?;
                    sum = sum.wrapping_add(mix64(bam_raw(12, n.as_bytes()) ^ vh));
                }
                Some(sum)
            }
            Value::Set(xs) => {
                let mut sum = bam_raw(13, &xs.len().to_ne_bytes());
                for x in xs.iter() {
                    sum = sum.wrapping_add(mix64(bam_voi(x, memo)?));
                }
                Some(sum)
            }
            Value::Map(m) => {
                let mut sum = bam_raw(14, &m.len().to_ne_bytes());
                for (k, val) in m.iter() {
                    let kh = bam_voi(k, memo)?;
                    let vh = bam_voi(val, memo)?;
                    sum = sum.wrapping_add(mix64(kh ^ vh));
                }
                Some(sum)
            }
            Value::Enum(e) => {
                let mut h = bam_raw(15, e.enum_name.as_bytes());
                h = mix64(h ^ bam_raw(16, e.variant.as_bytes()));
                h = mix64(h ^ (e.args.len() as u64));
                for a in e.args.iter() {
                    h = mix64(h ^ bam_voi(a, memo)?);
                }
                Some(h)
            }
            _ => None,
        }
    })();
    if let Some(k) = khoa {
        memo.insert(k, kq);
    }
    kq
}

/// Chỉ mục băm một vế map đã gộp (`dau` mở, `sau` liên kết; không `Vec` cho từng bucket).
#[derive(Default)]
struct ChiMucKhoa {
    dau: HashMap<u64, usize, BuildHasherDefault<IdHash>>,
    sau: Vec<usize>,
}

impl ChiMucKhoa {
    /// Tìm entry khớp băm + khoá (+ giá trị nếu `gia_tri`); chain mới→cũ nên khi chỉ tìm khoá
    /// thì ghi đè ⇒ trả entry **cũ nhất**, đúng `gop` cũ (eq_value không bắc cầu).
    fn tim(
        &self,
        xs: &[(Value, Value)],
        gop: &[(usize, u64)],
        h: u64,
        k: &Value,
        gia_tri: Option<&Value>,
        memo: &mut EqMemo,
    ) -> Option<usize> {
        let mut i = *self.dau.get(&h)?;
        let mut tim = None;
        while i != usize::MAX {
            let (k2, v2) = &xs[gop[i].0];
            if k2.eq_voi(k, memo) && gia_tri.is_none_or(|v| v.eq_voi(v2, memo)) {
                if gia_tri.is_some() {
                    return Some(i);
                }
                tim = Some(i);
            }
            i = self.sau[i];
        }
        tim
    }

    fn them(&mut self, h: u64) {
        let i = self.sau.len();
        self.sau.push(self.dau.insert(h, i).unwrap_or(usize::MAX));
    }
}

/// Gộp **last-wins** đúng `gop` cũ + dựng chỉ mục băm song song; `None` nếu khoá không vô hướng.
fn gop_vo_huong(
    xs: &[(Value, Value)],
    memo: &mut EqMemo,
) -> Option<(Vec<(usize, u64)>, ChiMucKhoa)> {
    let mut gop: Vec<(usize, u64)> = Vec::with_capacity(xs.len());
    let mut cm = ChiMucKhoa::default();
    for (j, (k, _)) in xs.iter().enumerate() {
        let h = bam_khoa_vo_huong(k)?;
        match cm.tim(xs, &gop, h, k, None, memo) {
            Some(i) => gop[i].0 = j,
            None => {
                cm.them(h);
                gop.push((j, h));
            }
        }
    }
    Some((gop, cm))
}

const NGUONG_MAP_NHANH: usize = 200;

/// **VD-270 (perf-map-eq)** — đường nhanh O(n) trung bình khi mọi khoá hai vế vô hướng và map
/// đủ lớn: gộp last-wins + chỉ mục băm, tra từng khoá trong bucket (`eq_value`). `None` ⇒ logic cũ.
fn eq_map_vo_huong(a: &[(Value, Value)], b: &[(Value, Value)], memo: &mut EqMemo) -> Option<bool> {
    // Nhỏ hơn ngưỡng (crossover debug ~96 khoá/vế): O(n²) cũ rẻ hơn dựng chỉ mục.
    if a.len() + b.len() < NGUONG_MAP_NHANH {
        return None;
    }
    if a.iter().any(|(k, _)| !khoa_vo_huong(k)) || b.iter().any(|(k, _)| !khoa_vo_huong(k)) {
        return None;
    }
    let (ga, _) = gop_vo_huong(a, memo)?;
    let (gb, cmb) = gop_vo_huong(b, memo)?;
    if ga.len() != gb.len() {
        return Some(false);
    }
    for &(ia, h) in &ga {
        let (ka, va) = &a[ia];
        if cmb.tim(b, &gb, h, ka, Some(va), memo).is_none() {
            return Some(false);
        }
    }
    Some(true)
}

/// Logic map O(n²) cũ — **nguyên văn** cho map có khoá không vô hướng.
fn eq_map_cham(a: &[(Value, Value)], b: &[(Value, Value)], memo: &mut EqMemo) -> bool {
    fn gop<'v>(xs: &'v [(Value, Value)], memo: &mut EqMemo) -> Vec<&'v (Value, Value)> {
        let mut out: Vec<&'v (Value, Value)> = Vec::with_capacity(xs.len());
        for e in xs {
            if let Some(prev) = out.iter_mut().find(|p| p.0.eq_voi(&e.0, memo)) {
                *prev = e;
            } else {
                out.push(e);
            }
        }
        out
    }
    let (ga, gb) = (gop(a, memo), gop(b, memo));
    ga.len() == gb.len()
        && ga.iter().all(|(k, v)| {
            gb.iter()
                .any(|(k2, v2)| k.eq_voi(k2, memo) && v.eq_voi(v2, memo))
        })
}

fn show_map_key_into(k: &Value, out: &mut String) {
    match k {
        Value::Str(s) => {
            out.push('"');
            out.push_str(s);
            out.push('"');
        }
        other => other.show_into(out),
    }
}

/// **ST-960** — ghi số nguyên thập phân vào buffer đích; thuật toán sao từ
/// `json/encode.rs` (`so_nguyen`, ST-858): buffer stack 21 byte, `unsigned_abs` cho `i64::MIN`.
fn ghi_so_nguyen(out: &mut String, n: i64) {
    let mut buf = [0u8; 21];
    let mut i = buf.len();
    let am = n < 0;
    let mut x = n.unsigned_abs();
    loop {
        i -= 1;
        buf[i] = b'0' + (x % 10) as u8;
        x /= 10;
        if x == 0 {
            break;
        }
    }
    if am {
        i -= 1;
        buf[i] = b'-';
    }
    if let Ok(s) = std::str::from_utf8(&buf[i..]) {
        out.push_str(s);
    }
}

#[cfg(test)]
#[path = "show_eq_tests.rs"]
mod tests_st928;
