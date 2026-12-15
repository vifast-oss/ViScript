// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-285 (VD-272)** — `Show` (`Value::show`) + so khớp/so sánh (`eq_value`/`cmp_value`) và
//! các helper băm/so map đi kèm, tách nguyên văn khỏi `value.rs` (R0 refactor, 0 đổi hành vi).
//!
//! Mô-đun con của `value` nên vẫn gọi được helper private của cha (`show_size`, `show_float`, …)
//! và ngược lại; không nhân bản luật.

use std::hash::{BuildHasherDefault, Hasher};

use super::*;

impl Value {
    /// `Show` — `str(x)` = `x.show()` (§3.5).
    pub fn show(&self) -> String {
        match self {
            Value::Unit => "()".into(),
            Value::Int(i) => i.to_string(),
            Value::Float(f) => show_float(*f),
            Value::Size(n) => show_size(*n),
            Value::Duration(n) => show_duration(*n),
            Value::Percent(r) => show_percent(*r),
            Value::Str(s) => s.clone(),
            Value::Bool(b) => b.to_string(),
            Value::Bytes(b) => show_bytes(b),
            Value::Char(c) => show_char(*c),
            Value::Path(p) => p.clone(),
            Value::List(xs) => {
                let body: Vec<String> = xs.iter().map(Value::show).collect();
                format!("[{}]", body.join(", "))
            }
            Value::Set(xs) => {
                let body: Vec<String> = xs.iter().map(Value::show).collect();
                format!("set{{{}}}", body.join(", "))
            }
            Value::Map(kv) => {
                let body: Vec<String> = kv
                    .iter()
                    .map(|(k, v)| format!("{}: {}", show_map_key(k), v.show()))
                    .collect();
                format!("{{{}}}", body.join(", "))
            }
            Value::Record(r) => {
                let (name, fields) = (&r.name, &r.fields);
                let name_hien = crate::value::ten_hien_thi(name);
                // **VD-222 (điểm 4)** — bản ghi `Error` dựng sẵn in **thanh gọn** = chỉ `{message}`
                // để các ca `Err(e): print(e)` byte-identical với thời `err(str)`; `source`/`span`
                // vẫn hiện khi in đủ (`{e.message}`) hoặc in bằng `{e}` khi cần đầy đủ.
                if name_hien == "Error" {
                    return fields
                        .iter()
                        .find(|(n, _)| n == "message")
                        .map(|(_, v)| v.show())
                        .unwrap_or_else(|| "{unknown Error}".to_string());
                }
                let body: Vec<String> = fields
                    .iter()
                    .map(|(n, v)| format!("{n}: {}", v.show()))
                    .collect();
                if name_hien.is_empty() {
                    format!("{{{}}}", body.join(", "))
                } else {
                    format!("{name_hien}({})", body.join(", "))
                }
            }
            Value::Enum(e) => {
                if e.args.is_empty() {
                    e.variant.to_string()
                } else {
                    let body: Vec<String> = e.args.iter().map(Value::show).collect();
                    format!("{}({})", e.variant, body.join(", "))
                }
            }
            // **VD-204 (1)**: `Option`/`Result` in cùng luật với mọi biến thể enum (`Enum`).
            Value::Range(a, b, incl) => {
                format!("{a}..{}{b}", if *incl { "=" } else { "" })
            }
            // **VD-241 §7/8 (A0, 2026-11-19)** — closure Show đồng nhất một chuỗi: `<fn>` khắp
            // mọi máy (interp lẫn VM), kể cả anonymous. Trước đây interp `<fn>` còn VM `<hàm>`.
            Value::Builtin(name) => format!("<builtin {name}>"),
            // **ST-783**: đúng bất biến ngay trên — `<fn>` cho **mọi** hàm, kể cả hàm có tên.
            // Trước đây interp in `<fn tên>` còn VM in `<fn>` ⇒ cùng chương trình, hai kết quả.
            // Tên hàm vẫn còn trong `Closure.name` cho thông điệp arity (đường riêng, không qua Show).
            Value::Fn(_) => "<fn>".into(),
            Value::Vm(_) => "<fn>".to_string(),
            Value::Task(_) => "<tác vụ>".to_string(),
            Value::Chan(_) => "<kênh>".to_string(),
            Value::Stream(_) => "<stream>".to_string(),
            Value::Cap(c) => {
                if c.root.is_empty() {
                    format!("<cap[{}]>", c.kind)
                } else {
                    format!("<cap[{}] {}>", c.kind, c.root)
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
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Bytes(a), Value::Bytes(b)) => a == b,
            (Value::Unit, Value::Unit) => true,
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

/// **ST-420b (VD-503)** — băm **thẳng** một `str` theo cùng tag/đường của
/// [`bam_khoa_vo_huong`] (`Value::Str`), để tra map bằng `&str` không phải dựng `Value::Str`.
pub(super) fn bam_str(s: &str) -> u64 {
    bam_raw(4, s.as_bytes())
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
        Value::Str(s) => bam_raw(4, s.as_bytes()),
        Value::Path(p) => bam_raw(5, p.as_bytes()),
        Value::Bool(b) => bam_raw(6, &[u8::from(*b)]),
        Value::Char(c) => bam_raw(7, &(*c as u32).to_ne_bytes()),
        Value::Bytes(b) => bam_raw(8, b),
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

fn show_map_key(k: &Value) -> String {
    match k {
        Value::Str(s) => format!("\"{s}\""),
        other => other.show(),
    }
}

#[cfg(test)]
mod tests_st928 {
    use super::*;

    fn dag_list_voi_day(depth: usize, day: i64) -> Value {
        let mut x = Value::list(vec![Value::Int(day)]);
        for _ in 0..depth {
            x = Value::list(vec![x.clone(), x.clone()]);
        }
        x
    }

    fn dag_list(depth: usize) -> Value {
        dag_list_voi_day(depth, 1)
    }

    fn dag_map_voi(depth: usize, lech: bool) -> Value {
        let mut m = Value::map(
            (0..8)
                .map(|i| (Value::Str(format!("k{i}")), Value::Int(i)))
                .collect(),
        );
        for lv in 0..depth {
            let mut pairs: Vec<(Value, Value)> = vec![
                (Value::Str("a".into()), m.clone()),
                (Value::Str("b".into()), m.clone()),
            ];
            for i in 0..6 {
                let val = if lech && lv == depth - 1 && i == 0 {
                    Value::Int(999)
                } else {
                    Value::Int(i)
                };
                pairs.push((Value::Str(format!("pad{lv}_{i}")), val));
            }
            m = Value::map(pairs);
        }
        m
    }

    fn dag_map(depth: usize) -> Value {
        dag_map_voi(depth, false)
    }

    fn dag_set(depth: usize) -> Value {
        let mut x = Value::set(vec![Value::list(vec![Value::Int(1)])]);
        for _ in 0..depth {
            x = Value::set(vec![Value::map(vec![(Value::Str("x".into()), x.clone())])]);
        }
        x
    }

    #[test]
    fn st928_dag_list_map_set_khong_mu() {
        let a = dag_list(24);
        let b = dag_list(24);
        assert!(a.eq_value(&b) && b.eq_value(&a));
        let khac = dag_list_voi_day(24, 2);
        assert!(!a.eq_value(&khac) && !khac.eq_value(&a));

        let a = dag_map(14);
        let b = dag_map(14);
        assert!(a.eq_value(&b) && b.eq_value(&a));
        let khac = dag_map_voi(14, true);
        assert!(!a.eq_value(&khac) && !khac.eq_value(&a));

        let a = dag_set(14);
        let b = dag_set(14);
        assert!(a.eq_value(&b) && b.eq_value(&a));
        assert_eq!(bam_khoa(&a), bam_khoa(&b));
        assert!(bam_khoa(&a).is_some());

        let a = dag_list(24);
        let b = dag_list(24);
        assert!(bam_khoa(&a).is_some() && bam_khoa(&a) == bam_khoa(&b));
        let a = dag_map(14);
        let b = dag_map(14);
        assert!(bam_khoa(&a).is_some() && bam_khoa(&a) == bam_khoa(&b));
    }

    #[test]
    fn st928_cung_rc_chua_nan_van_false_va_thu_tu_khoa() {
        let x = Value::list(vec![Value::Float(f64::NAN)]);
        assert!(!x.eq_value(&x.clone()), "cùng Rc nhưng NaN vẫn false");
        assert!(!x.eq_value(&x));

        let dup = Value::record(
            "",
            vec![("a".into(), Value::Int(1)), ("a".into(), Value::Int(1))],
        );
        let nodup = Value::record(
            "",
            vec![("a".into(), Value::Int(1)), ("b".into(), Value::Int(1))],
        );
        for _ in 0..2 {
            assert!(dup.eq_value(&nodup));
            assert!(!nodup.eq_value(&dup));
        }
        assert_eq!(bam_khoa(&dup), None);
    }

    fn oracle_eq(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Percent(x), Value::Float(y)) | (Value::Float(y), Value::Percent(x)) => *x == *y,
            (Value::Int(x), Value::Float(y)) | (Value::Float(y), Value::Int(x)) => {
                (*x as f64) == *y
            }
            (Value::Float(x), Value::Float(y)) => x == y,
            (Value::List(x), Value::List(y)) => {
                x.len() == y.len() && x.iter().zip(y.iter()).all(|(u, v)| oracle_eq(u, v))
            }
            (Value::Set(x), Value::Set(y)) => {
                x.len() == y.len() && x.iter().all(|u| y.iter().any(|v| oracle_eq(u, v)))
            }
            (Value::Map(x), Value::Map(y)) => {
                fn gop(m: &VisMap) -> Vec<&(Value, Value)> {
                    let mut out: Vec<&(Value, Value)> = Vec::new();
                    for e in m.iter() {
                        if let Some(p) = out.iter_mut().find(|p| oracle_eq(&p.0, &e.0)) {
                            *p = e;
                        } else {
                            out.push(e);
                        }
                    }
                    out
                }
                let (ga, gb) = (gop(x), gop(y));
                ga.len() == gb.len()
                    && ga.iter().all(|(k, v)| {
                        gb.iter()
                            .any(|(k2, v2)| oracle_eq(k, k2) && oracle_eq(v, v2))
                    })
            }
            (Value::Record(x), Value::Record(y)) => {
                x.fields.len() == y.fields.len()
                    && x.fields
                        .iter()
                        .all(|(n, v)| y.fields.iter().any(|(n2, v2)| n == n2 && oracle_eq(v, v2)))
            }
            (Value::Enum(x), Value::Enum(y)) => {
                x.enum_name == y.enum_name
                    && x.variant == y.variant
                    && x.args.len() == y.args.len()
                    && x.args
                        .iter()
                        .zip(y.args.iter())
                        .all(|(u, v)| oracle_eq(u, v))
            }
            (Value::Int(x), Value::Int(y)) => x == y,
            (Value::Size(x), Value::Size(y)) | (Value::Duration(x), Value::Duration(y)) => x == y,
            (Value::Percent(x), Value::Percent(y)) => x == y,
            (Value::Str(x), Value::Str(y)) | (Value::Path(x), Value::Path(y)) => x == y,
            (Value::Bool(x), Value::Bool(y)) => x == y,
            (Value::Char(x), Value::Char(y)) => x == y,
            (Value::Bytes(x), Value::Bytes(y)) => x == y,
            (Value::Unit, Value::Unit) => true,
            _ => false,
        }
    }

    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1);
            self.0 >> 33
        }
    }

    fn sinh_gia_tri(rng: &mut Lcg, depth: usize, kho: &mut Vec<Value>) -> Value {
        if depth == 0 || rng.next().is_multiple_of(4) {
            return match rng.next() % 10 {
                0 => Value::Int((rng.next() % 3) as i64 - 1),
                1 => Value::Float(match rng.next() % 4 {
                    0 => f64::NAN,
                    1 => 0.0,
                    2 => -0.0,
                    _ => (rng.next() % 3) as f64 - 1.0,
                }),
                2 => Value::Percent(match rng.next() % 3 {
                    0 => 0.5,
                    1 => 1.0,
                    _ => f64::NAN,
                }),
                3 => {
                    let s = ["a", "b", "x"][(rng.next() as usize) % 3];
                    Value::Str(s.to_string())
                }
                4 => Value::Bool(rng.next().is_multiple_of(2)),
                5 => Value::Unit,
                6 => Value::Char(if rng.next().is_multiple_of(2) {
                    'a'
                } else {
                    'b'
                }),
                7 => Value::Bytes(vec![(rng.next() % 3) as u8]),
                8 => Value::Size((rng.next() % 3) as i64),
                _ => Value::Duration((rng.next() % 3) as i64),
            };
        }
        if !kho.is_empty() && rng.next().is_multiple_of(4) {
            return kho[(rng.next() as usize) % kho.len()].clone();
        }
        let n = (rng.next() % 4) as usize;
        let v = match rng.next() % 5 {
            0 => Value::list((0..n).map(|_| sinh_gia_tri(rng, depth - 1, kho)).collect()),
            1 => Value::set((0..n).map(|_| sinh_gia_tri(rng, depth - 1, kho)).collect()),
            2 => {
                let pairs = (0..n)
                    .map(|_| {
                        (
                            sinh_gia_tri(rng, depth - 1, kho),
                            sinh_gia_tri(rng, depth - 1, kho),
                        )
                    })
                    .collect();
                Value::map(pairs)
            }
            3 => {
                let fs: Vec<(String, Value)> = (0..n)
                    .map(|_i| {
                        let ten = match rng.next() % 3 {
                            0 => "a",
                            1 => "b",
                            _ => "c",
                        };
                        (ten.to_string(), sinh_gia_tri(rng, depth - 1, kho))
                    })
                    .collect();
                Value::record(
                    if rng.next().is_multiple_of(2) {
                        ""
                    } else {
                        "R"
                    },
                    fs,
                )
            }
            _ => {
                if rng.next().is_multiple_of(2) {
                    Value::some(sinh_gia_tri(rng, depth - 1, kho))
                } else {
                    Value::none()
                }
            }
        };
        if kho.len() < 400 {
            kho.push(v.clone());
        }
        v
    }

    #[test]
    fn st928_oracle_differential() {
        let mut rng = Lcg(0x5eed_9280_1234_abcd);
        let mut kho = Vec::new();
        let mut vals = Vec::new();
        for _ in 0..180 {
            vals.push(sinh_gia_tri(&mut rng, 3, &mut kho));
        }
        for a in &vals {
            for b in &vals {
                let got = a.eq_value(b);
                let want = oracle_eq(a, b);
                assert_eq!(got, want, "lệch oracle: {a:?} vs {b:?}");
                if want {
                    assert_eq!(
                        bam_khoa(a),
                        bam_khoa(b),
                        "eq nhưng lệch băm: {a:?} vs {b:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn st960_ghi_so_bien_va_range() {
        for n in [
            0,
            1,
            -1,
            9,
            10,
            -10,
            99,
            100,
            -100,
            1234567890,
            i64::MIN,
            i64::MAX,
        ] {
            assert_eq!(Value::Int(n).show(), n.to_string(), "int {n}");
        }
        assert_eq!(
            Value::Range(i64::MIN, i64::MAX, false).show(),
            "-9223372036854775808..9223372036854775807"
        );
    }

    #[test]
    fn st960_show_luoi_byte_exact() {
        let s = |x: &str| Value::Str(x.into());
        let m = |pairs: Vec<(Value, Value)>| Value::map(pairs);
        let rec = |ten: &str, fs: Vec<(&str, Value)>| {
            Value::record(
                ten,
                fs.into_iter().map(|(k, v)| (k.to_string(), v)).collect(),
            )
        };
        let cap_w = Value::cap("Dir", "./x", false);
        let cases: Vec<(Value, &str)> = vec![
            (Value::Unit, "()"),
            (Value::Float(f64::NAN), "NaN"),
            (Value::Float(f64::INFINITY), "inf"),
            (Value::Float(f64::NEG_INFINITY), "-inf"),
            (Value::Float(1.0), "1"),
            (Value::Float(1.5), "1.5"),
            (Value::Size(0), "0b"),
            (Value::Size(1024), "1.02kb"),
            (Value::Size(999_995), "1000kb"),
            (Value::Size(-1024), "-1.02kb"),
            (Value::Duration(0), "0ns"),
            (Value::Duration(150_000_000), "150ms"),
            (Value::Duration(90_000_000_000), "1m30s"),
            (Value::Percent(0.5), "50pct"),
            (Value::Percent(0.125), "12.5pct"),
            (Value::Str("a\nb".into()), "a\nb"),
            (Value::Bool(true), "true"),
            (Value::Bool(false), "false"),
            (Value::Bytes(vec![b'a', b'b', b'c']), "b\"abc\""),
            (
                Value::Bytes(vec![0, 34, 92, 255]),
                "b\"\\x00\\x22\\x5c\\xff\"",
            ),
            (Value::Char('a'), "'a'"),
            (Value::Char('\n'), "'\\n'"),
            (Value::Char('\''), "'\\''"),
            (Value::Path("a/b".into()), "a/b"),
            (Value::list(vec![]), "[]"),
            (Value::list(vec![Value::Int(1), Value::Int(2)]), "[1, 2]"),
            (
                Value::list(vec![Value::list(vec![Value::Int(1)]), Value::list(vec![])]),
                "[[1], []]",
            ),
            (Value::set(vec![]), "set{}"),
            (
                Value::set(vec![Value::Int(2), Value::Int(1), Value::Int(2)]),
                "set{2, 1}",
            ),
            (m(vec![]), "{}"),
            (
                m(vec![(s("b"), Value::Int(2)), (s("a"), Value::Int(1))]),
                "{\"b\": 2, \"a\": 1}",
            ),
            (
                m(vec![(s("a"), Value::Int(1)), (s("a"), Value::Int(2))]),
                "{\"a\": 2}",
            ),
            (m(vec![(s("a\"b"), Value::Int(1))]), "{\"a\"b\": 1}"),
            (m(vec![(Value::Int(1), Value::Int(2))]), "{1: 2}"),
            (
                m(vec![(
                    Value::list(vec![Value::Int(1), Value::Int(2)]),
                    Value::Bool(true),
                )]),
                "{[1, 2]: true}",
            ),
            (rec("", vec![]), "{}"),
            (rec("", vec![("x", Value::Int(1))]), "{x: 1}"),
            (
                rec("Hop", vec![("a", Value::Int(1)), ("b", s("s"))]),
                "Hop(a: 1, b: s)",
            ),
            (rec("Hop#R3", vec![("a", Value::Int(1))]), "Hop(a: 1)"),
            (rec("Hop", vec![]), "Hop()"),
            (Value::ban_ghi_error("lỗi!", None), "lỗi!"),
            (Value::ban_ghi_error("lỗi!", Some(Value::Int(7))), "lỗi!"),
            (
                rec("Error", vec![("source", Value::none())]),
                "{unknown Error}",
            ),
            (rec("Error", vec![("message", Value::Int(42))]), "42"),
            (
                rec("Error", vec![("message", s("dau")), ("message", s("sau"))]),
                "dau",
            ),
            (Value::none(), "None"),
            (Value::some(Value::Int(1)), "Some(1)"),
            (
                Value::enum_val("E", "A", vec![Value::Int(1), Value::Int(2)]),
                "A(1, 2)",
            ),
            (Value::enum_val("E", "B", vec![]), "B"),
            (Value::Range(0, 10, false), "0..10"),
            (Value::Range(0, 10, true), "0..=10"),
            (Value::Builtin("print"), "<builtin print>"),
            (
                Value::Vm(std::rc::Rc::new(VmFunc {
                    idx: 0,
                    captured: vec![],
                })),
                "<fn>",
            ),
            (Value::cap("Dir", "./x", true), "<cap[Dir] ./x>"),
            (Value::cap("Dir", "", true), "<cap[Dir]>"),
            (cap_w, "<cap[Dir] ./x>"),
        ];
        for (i, (v, want)) in cases.iter().enumerate() {
            assert_eq!(&v.show(), want, "ca corpus {i}: {v:?}");
        }
    }
}
