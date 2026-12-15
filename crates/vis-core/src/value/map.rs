// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-315b (VD-291 §3.2)** — `VisMap`: bảng khoá → giá trị **giữ thứ tự chèn**, chia sẻ qua
//! `Rc` + copy-on-write (`Value::Map(Rc<VisMap>)`), chỉ mục băm **lười** cho map đủ lớn.
//!
//! # Hợp đồng ngữ nghĩa (chốt Q1–Q3 của `VD-291` §3.2)
//!
//! - **Q1**: khoá trùng theo [`Value::eq_value`] (`1`/`1.0`, `0.5`/`50pct`, `NaN` không bằng
//!   chính nó) ⇒ [`VisMap::insert`] cập nhật **giá trị tại chỗ**, giữ **khoá gốc** và **vị trí
//!   chèn đầu**. `NaN` không khớp chính nó nên mỗi lần chèn `NaN` là một entry mới — y hệt hành vi
//!   quét tuyến tính trước đây.
//! - **Q2**: `json.decode` last-wins — dựng map qua [`VisMap::from_pairs`] nên chỉ còn **một**
//!   entry cho mỗi khoá, giá trị cuối, vị trí đầu; bỏ vòng quét O(N²) ở decoder.
//! - **Q3**: `Show`/`keys()` theo thứ tự chèn; [`VisMap::remove`] bỏ mục, [`VisMap::insert`] lại
//!   chèn **cuối** — byte-for-byte như `Vec<(Value, Value)>` cũ.
//!
//! # Chỉ mục băm
//!
//! [`MapIndex`] chỉ dựng khi `entries.len() >= NGUONG_CHI_MUC` **và** có ít nhất một khoá băm
//! được (map nhỏ như JSON-RPC của LSP không cấp phát thêm). Chỉ mục phủ mọi khoá `bam_khoa`
//! băm được (`Some`) ở [`super::show_eq`] — nhất quán `eq_value` (`Int`/`Float`/`Percent`
//! cùng miền số, `-0.0 == +0.0`, trùng băm do bucket `eq_value` quyết). Khoá `None`
//! (Dyn/Range/Fn/task…, record trùng tên trường) rơi về quét tuyến tính; khi chỉ mục chứa
//! entry `None` nào (`so_none > 0`) thì **mọi** tra đều quét để giữ ngữ nghĩa `eq` không
//! đối xứng, nên chỉ mục **không thể** trả sai.
//!
//! Đột biến nào cũng giữ chỉ mục đồng bộ: [`VisMap::insert`] nối thêm vào bucket, [`VisMap::remove`]
//! dựng lại (hoặc bỏ) chỉ mục. **ST-421e (VD-504)**: `Clone` **chép cả** chỉ mục — bản cũ bỏ
//! chỉ mục rồi `insert` dựng lại (băm lại N khoá + N `HashMap::insert`) sau mỗi `Rc::make_mut`;
//! chép `HashMap` là memcpy nên luôn rẻ hơn. Chỉ mục chỉ chứa `u64`/`usize` (không có `Value`)
//! nên không thêm cạnh GC.

use std::fmt;
use std::ops::Deref;

use super::show_eq::{bam_khoa, bam_str, EqMemo};
use super::Value;

/// Ngưỡng dựng chỉ mục băm (số entry). Dưới ngưỡng, quét tuyến tính rẻ hơn cấp phát `HashMap`.
///
/// Chọn `8` sau khi đo `N = 1, 4, 8, 16, 79, 316` (`agent/JOURNAL/st315b-map-cow.md`): map nhỏ
/// (JSON-RPC của LSP, `{}`/`{a: 1}`) không cấp phát phụ; từ 8 khoá trở lên chỉ mục đã thắng rõ.
pub const NGUONG_CHI_MUC: usize = super::hash_index::NGUONG_CHI_MUC;

/// Chỉ mục băm của [`VisMap`] — wrapper mỏng quanh lõi `HashIndex` dùng chung.
#[derive(Default, Clone)]
pub struct MapIndex {
    pub(super) ix: super::hash_index::HashIndex,
}

impl MapIndex {
    fn dung(entries: &[(Value, Value)]) -> Option<Box<MapIndex>> {
        // **ST-858/859**: dưới ngưỡng thì khỏi băm lại toàn bộ khoá để đếm (đường nóng map
        // nhỏ 1–7 khoá, vd JSON object 3 trường).
        if entries.len() < NGUONG_CHI_MUC {
            return None;
        }
        let so_khoa_bam = entries
            .iter()
            .filter(|(k, _)| bam_khoa(k).is_some())
            .count();
        super::hash_index::HashIndex::dung(entries.len(), so_khoa_bam, |i| bam_khoa(&entries[i].0))
            .map(|h| Box::new(MapIndex { ix: *h }))
    }

    /// Xoá entry `i` khỏi chỉ mục (đi trước dịch chuyển `entries`).
    fn xoa(&mut self, i: usize, h: Option<u64>) {
        self.ix.xoa(i, h);
    }

    /// Nối entry `i` vào đầu bucket của nó (nhận sẵn băm).
    fn them_bam(&mut self, h: Option<u64>, i: usize) {
        self.ix.them_bam(h, i);
    }

    /// Vị trí entry khớp `h` + `k` (**cũ nhất** trong bucket — chuỗi mới→cũ, nên ghi đè lần
    /// khớp cuối), đúng `find` tuyến tính cũ.
    fn tim(&self, entries: &[(Value, Value)], h: u64, k: &Value) -> Option<usize> {
        let mut i = *self.ix.dau.get(&h)?;
        let mut tim = None;
        while i != usize::MAX {
            if entries[i].0.eq_value(k) {
                tim = Some(i);
            }
            i = self.ix.sau[i];
        }
        tim
    }

    /// `true` nếu bucket `h` có entry khớp **cả** khoá `k` lẫn giá trị `v`
    /// (dùng chung memo của lần `eq_value` gốc quanh nó — ST-928).
    fn co_cap_voi(
        &self,
        entries: &[(Value, Value)],
        h: u64,
        k: &Value,
        v: &Value,
        memo: &mut EqMemo,
    ) -> bool {
        let Some(mut i) = self.ix.dau.get(&h).copied() else {
            return false;
        };
        while i != usize::MAX {
            let (k2, v2) = &entries[i];
            if k2.eq_voi(k, memo) && v2.eq_voi(v, memo) {
                return true;
            }
            i = self.ix.sau[i];
        }
        false
    }
}

/// Bảng khoá → giá trị giữ **thứ tự chèn**, chia sẻ qua `Rc` + CoW.
///
/// Bất biến: mỗi khoá (theo [`Value::eq_value`]) xuất hiện **tối đa một** lần. Mọi đường dựng
/// (`Value::map`, `from_pairs`, deserialize) đều đi qua [`VisMap::insert`].
pub struct VisMap {
    entries: Vec<(Value, Value)>,
    index: Option<Box<MapIndex>>,
}

impl Default for VisMap {
    fn default() -> Self {
        VisMap::new()
    }
}

impl Clone for VisMap {
    /// Bản sao cho `Rc::make_mut`: chép entry **và** chỉ mục (memcpy, rẻ hơn băm lại N khoá).
    fn clone(&self) -> Self {
        VisMap {
            entries: self.entries.clone(),
            index: self.index.clone(),
        }
    }
}

impl fmt::Debug for VisMap {
    /// `Debug` chỉ in entry (không in chỉ mục) để đầu ra tất định như `Vec` cũ.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.entries.iter()).finish()
    }
}

impl Deref for VisMap {
    type Target = [(Value, Value)];

    /// Cho phép mọi thao tác **chỉ đọc** của slice (`iter`, `len`, `is_empty`, `first`, `[i]`…)
    /// trên `Rc<VisMap>` mà không phải sửa 45 điểm khớp mẫu.
    fn deref(&self) -> &[(Value, Value)] {
        &self.entries
    }
}

impl<'a> IntoIterator for &'a VisMap {
    type Item = &'a (Value, Value);
    type IntoIter = std::slice::Iter<'a, (Value, Value)>;

    fn into_iter(self) -> Self::IntoIter {
        self.entries.iter()
    }
}

impl VisMap {
    /// Map rỗng, **không** cấp phát.
    pub fn new() -> Self {
        VisMap {
            entries: Vec::new(),
            index: None,
        }
    }

    /// Map rỗng với sức chứa `n` entry.
    pub fn with_capacity(n: usize) -> Self {
        VisMap {
            entries: Vec::with_capacity(n),
            index: None,
        }
    }

    /// **ST-859**: map rỗng cấp sẵn `n` entry **và** chỉ mục băm `n` bucket khi bulk ≥ 64 —
    /// chèn tuần tự khỏi rehash/tăng bảng; vẫn giữ nguyên `insert` (last-wins/NaN/eq).
    pub fn with_capacity_indexed(n: usize) -> Self {
        if n >= 64 {
            VisMap {
                entries: Vec::with_capacity(n),
                index: Some(Box::new(MapIndex {
                    ix: super::hash_index::HashIndex::with_capacity(n),
                })),
            }
        } else {
            VisMap::with_capacity(n)
        }
    }

    /// Dựng từ danh sách cặp, **last-wins** tại chỗ (giữ khoá gốc + vị trí đầu) — nguồn duy nhất
    /// cho literal `{}`, `Instr::MakeMap` của VM, `json.decode`, snapshot worker.
    pub fn from_pairs(pairs: impl IntoIterator<Item = (Value, Value)>) -> Self {
        let it = pairs.into_iter();
        let (lo, hi) = it.size_hint();
        let cap = hi.unwrap_or(lo);
        // **ST-859**: bulk lớn + mọi khoá băm được ⇒ dựng sẵn chỉ mục `cap` bucket + `Vec`
        // `cap` entry rồi `insert` (tránh `HashMap` tăng dần/rehash từng chặng 8→…→n và
        // tránh `MapIndex::dung` đếm lại toàn bộ); khoá không băm được (record trùng trường…)
        // rơi về đường tuần tự cũ đúng ngữ nghĩa.
        if cap >= 64 {
            let mut m = VisMap::with_capacity_indexed(cap);
            for (k, v) in it {
                m.insert(k, v);
            }
            return m;
        }
        let mut m = VisMap::with_capacity(cap);
        for (k, v) in it {
            m.insert(k, v);
        }
        m
    }

    /// **ST-864a**: như [`Self::from_pairs`] nhưng nhận lát phẳng `[k0, v0, k1, v1, …]` —
    /// bỏ `Vec<(Value, Value)>` trung gian cho literal map từ stack VM / interp.
    pub fn from_flat(flat: Vec<Value>) -> Self {
        let n = flat.len() / 2;
        let mut m = if n >= 64 {
            VisMap::with_capacity_indexed(n)
        } else {
            VisMap::with_capacity(n)
        };
        let mut it = flat.into_iter();
        while let (Some(k), Some(v)) = (it.next(), it.next()) {
            m.insert(k, v);
        }
        m
    }

    /// Số entry.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Không có entry nào.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Toàn bộ entry theo thứ tự chèn.
    pub fn as_slice(&self) -> &[(Value, Value)] {
        &self.entries
    }

    /// Entry theo thứ tự chèn (tường minh — `Deref` cũng cho `iter()`).
    pub fn iter(&self) -> std::slice::Iter<'_, (Value, Value)> {
        self.entries.iter()
    }

    /// Khoá theo thứ tự chèn.
    pub fn keys(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(k, _)| k)
    }

    /// Giá trị theo thứ tự chèn.
    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.entries.iter().map(|(_, v)| v)
    }

    /// `true` nếu map đang có chỉ mục băm (chỉ để test/đo).
    #[doc(hidden)]
    pub fn co_chi_muc(&self) -> bool {
        self.index.is_some()
    }

    /// Vị trí entry khớp `k` theo [`Value::eq_value`]; dùng chỉ mục khi có và khoá vô hướng.
    fn vi_tri(&self, k: &Value) -> Option<usize> {
        if let Some(ix) = &self.index {
            if ix.ix.so_none == 0 {
                if let Some(h) = bam_khoa(k) {
                    return ix.tim(&self.entries, h, k);
                }
            }
        }
        self.entries.iter().position(|(k2, _)| k2.eq_value(k))
    }

    /// Giá trị theo khoá (so [`Value::eq_value`]).
    pub fn get(&self, k: &Value) -> Option<&Value> {
        self.vi_tri(k).map(|i| &self.entries[i].1)
    }

    /// **ST-420b (VD-503)** — tra khoá `str` **không** dựng `Value::Str`: băm thẳng
    /// `bam_str` rồi so `Value::Str` trong bucket; fallback quét tuyến tính khi chưa có chỉ
    /// mục (map nhỏ). Chỉ khớp khoá `Str` — đúng `eq_value` (`Str` ≠ `Path`).
    pub fn get_str(&self, k: &str) -> Option<&Value> {
        if let Some(ix) = &self.index {
            let h = bam_str(k);
            let mut i = *ix.ix.dau.get(&h)?;
            let mut tim = None;
            while i != usize::MAX {
                if let Value::Str(s) = &self.entries[i].0 {
                    if s == k {
                        tim = Some(i);
                    }
                }
                i = ix.ix.sau[i];
            }
            return tim.map(|i| &self.entries[i].1);
        }
        self.entries.iter().find_map(|(k2, v)| match k2 {
            Value::Str(s) if s == k => Some(v),
            _ => None,
        })
    }

    /// Có khoá `k` không.
    pub fn contains_key(&self, k: &Value) -> bool {
        self.vi_tri(k).is_some()
    }

    /// **ST-928 (911-A)** — như [`Self::co_cap`] nhưng dùng chung memo của lần `eq_value`
    /// gốc quanh nó, để DAG lồng qua map không bùng nổ mũ.
    pub(super) fn co_cap_voi(&self, k: &Value, v: &Value, memo: &mut EqMemo) -> bool {
        if let Some(ix) = &self.index {
            if ix.ix.so_none == 0 {
                if let Some(h) = bam_khoa(k) {
                    return ix.co_cap_voi(&self.entries, h, k, v, memo);
                }
            }
        }
        self.entries
            .iter()
            .any(|(k2, v2)| k2.eq_voi(k, memo) && v2.eq_voi(v, memo))
    }

    /// Có **cặp** khoá `k` + giá trị `v` không (dùng cho so map: `eq_value` cũ xét *một* cặp
    /// bất kỳ khớp cả khoá lẫn giá trị, không chỉ entry đầu khớp khoá).
    pub fn co_cap(&self, k: &Value, v: &Value) -> bool {
        self.co_cap_voi(k, v, &mut EqMemo::default())
    }

    /// Chèn/cập nhật **last-wins**: khoá trùng ⇒ giá trị tại chỗ, giữ khoá gốc + vị trí đầu.
    /// Trả giá trị cũ nếu có.
    pub fn insert(&mut self, k: Value, v: Value) -> Option<Value> {
        // **ST-315b review F3**: sau `Rc::make_mut` bản sao mất chỉ mục; nếu đang cập nhật khoá
        // **đã có**, dựng lại chỉ mục trước khi tra để các lần `get` sau không quét N.
        if self.index.is_none() && self.entries.len() >= NGUONG_CHI_MUC {
            self.index = MapIndex::dung(&self.entries);
        }
        // **ST-858/859**: chưa có chỉ mục băm (map nhỏ) thì không cần băm khoá — đường quét
        // tuyến tính quyết định trùng, `them_bam` bị bỏ qua vì `index` vẫn `None`.
        let h = if self.index.is_some() {
            bam_khoa(&k)
        } else {
            None
        };
        // **ST-859**: chỉ mục sẵn + khoá băm được + không có khoá `None` ⇒ một lần dò
        // `HashMap` (`tim_hoac_them`) thay cho `tim` rồi `them_bam`.
        if let (Some(ix), Some(h)) = (self.index.as_mut(), h) {
            if ix.ix.so_none == 0 {
                let i = self.entries.len();
                let tim = {
                    let entries = &self.entries;
                    ix.ix.tim_hoac_them(h, i, |j| entries[j].0.eq_value(&k))
                };
                if let Some(j) = tim {
                    return Some(std::mem::replace(&mut self.entries[j].1, v));
                }
                self.entries.push((k, v));
                return None;
            }
        }
        let da_co = match (&self.index, h) {
            (Some(ix), Some(h)) if ix.ix.so_none == 0 => ix.tim(&self.entries, h, &k),
            _ => self.entries.iter().position(|(kk, _)| kk.eq_value(&k)),
        };
        if let Some(i) = da_co {
            return Some(std::mem::replace(&mut self.entries[i].1, v));
        }
        self.entries.push((k, v));
        let i = self.entries.len() - 1;
        match self.index.as_mut() {
            Some(ix) => ix.them_bam(h, i),
            None => self.index = MapIndex::dung(&self.entries),
        }
        None
    }

    /// **ST-884** — như [`Self::insert`] cho khoá `Str` đã sở hữu: băm thẳng `bam_str`, so trực
    /// tiếp `Value::Str` (bỏ dựng `Value::Str(k)` trung gian + `eq_value` tổng quát) — dùng cho
    /// `json.decode` và `map.from_entries`.
    pub fn insert_str(&mut self, k: String, v: Value) -> Option<Value> {
        if self.index.is_none() && self.entries.len() >= NGUONG_CHI_MUC {
            self.index = MapIndex::dung(&self.entries);
        }
        let h = if self.index.is_some() {
            Some(bam_str(&k))
        } else {
            None
        };
        if let (Some(ix), Some(h)) = (self.index.as_mut(), h) {
            if ix.ix.so_none == 0 {
                let i = self.entries.len();
                let tim = {
                    let entries = &self.entries;
                    ix.ix
                        .tim_hoac_them(h, i, |j| matches!(&entries[j].0, Value::Str(s) if s == &k))
                };
                if let Some(j) = tim {
                    return Some(std::mem::replace(&mut self.entries[j].1, v));
                }
                self.entries.push((Value::Str(k), v));
                return None;
            }
        }
        let da_co = self
            .entries
            .iter()
            .position(|(kk, _)| matches!(kk, Value::Str(s) if s == &k));
        if let Some(i) = da_co {
            return Some(std::mem::replace(&mut self.entries[i].1, v));
        }
        self.entries.push((Value::Str(k), v));
        let i = self.entries.len() - 1;
        match self.index.as_mut() {
            Some(ix) => ix.them_bam(h, i),
            None => self.index = MapIndex::dung(&self.entries),
        }
        None
    }

    /// Xoá khoá `k`, trả giá trị cũ. Các entry còn lại **giữ nguyên thứ tự**; `set` lại sau đó
    /// chèn **cuối** (Q3).
    pub fn remove(&mut self, k: &Value) -> Option<Value> {
        let i = self.vi_tri(k)?;
        let h = bam_khoa(&self.entries[i].0);
        let (_, v) = self.entries.remove(i);
        if let Some(ix) = &mut self.index {
            ix.xoa(i, h);
        }
        Some(v)
    }

    /// Gộp `other` vào `self` (last-wins, giữ vị trí của `self` cho khoá đã có, nối cuối cho
    /// khoá mới) — đúng `map.merge` cũ.
    pub fn merge(&mut self, other: &VisMap) {
        if self.index.is_none() {
            self.index = MapIndex::dung(&self.entries);
        }
        for (k, v) in &other.entries {
            self.insert(k.clone(), v.clone());
        }
    }

    /// Biến đổi **value** tại chỗ (không di chuyển `VisMap`), giữ key/thứ tự/chỉ mục.
    pub fn map_values_mut(&mut self, mut f: impl FnMut(Value) -> Value) {
        for (_, v) in self.entries.iter_mut() {
            let old = std::mem::replace(v, Value::Unit);
            *v = f(old);
        }
    }

    /// Biến đổi **value** và trả lại `VisMap` (dùng khi đã sở hữu).
    pub fn map_values(mut self, f: impl FnMut(Value) -> Value) -> Self {
        self.map_values_mut(f);
        self
    }

    /// Bọc thành `Value::Map` chia sẻ.
    ///
    /// **ST-317a**: map rỗng dùng singleton (`{}` 0 cấp phát) — mọi đường ghi đều
    /// `Rc::make_mut` nên không thể sửa bản dùng chung.
    pub fn thanh_gia_tri(self) -> Value {
        if self.is_empty() {
            return Value::map_rong();
        }
        Value::Map(std::rc::Rc::new(self))
    }

    /// Bóc toàn bộ entry (dùng khi đã sở hữu `VisMap`, ví dụ `Rc::try_unwrap`).
    pub fn into_entries(self) -> Vec<(Value, Value)> {
        self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value::show;

    fn s(x: &str) -> Value {
        Value::Str(x.into())
    }

    /// **ST-864a**: `from_flat` phải y hệt `from_pairs` (last-wins giữ vị trí đầu, `Int`/`Float`
    /// cùng miền, `NaN` không khớp chính nó) và bulk ≥ 64 có chỉ mục.
    #[test]
    fn from_flat_khop_from_pairs_va_bulk() {
        let pa = vec![Value::Int(1), Value::Int(20), s("a"), Value::Int(1)];
        let pb = vec![
            Value::Float(1.0),
            Value::Int(30),
            s("a"),
            Value::Int(2),
            Value::Float(f64::NAN),
            Value::Int(7),
            Value::Float(f64::NAN),
            Value::Int(8),
        ];
        let a = VisMap::from_flat(pa.clone());
        let b = VisMap::from_flat(pb.clone());
        let pairs = |flat: &[Value]| -> Vec<(Value, Value)> {
            flat.as_chunks::<2>()
                .0
                .iter()
                .map(|c| (c[0].clone(), c[1].clone()))
                .collect()
        };
        assert_eq!(
            show(&a.clone().thanh_gia_tri()),
            show(&Value::map(pairs(&pa)))
        );
        assert_eq!(
            show(&b.clone().thanh_gia_tri()),
            show(&Value::map(pairs(&pb)))
        );
        assert_eq!(b.len(), 4, "Int/Float trùng miền gộp, hai NaN tách entry");
        assert_eq!(b.get(&Value::Int(1)).map(Value::show), Some("30".into()));
        assert_eq!(b.get(&s("a")).map(Value::show), Some("2".into()));

        // Bulk ≥ 64: dựng chỉ mục sẵn nhưng kết quả y hệt từng cặp.
        for bulk in [64usize, 150] {
            let mut flat = Vec::with_capacity(bulk * 2);
            let mut ps = Vec::with_capacity(bulk);
            for i in 0..bulk {
                let k = Value::Int((i as i64) % 70);
                let v = Value::Int((i as i64) * 2);
                flat.push(k.clone());
                flat.push(v.clone());
                ps.push((k, v));
            }
            let mf = VisMap::from_flat(flat);
            let mp = VisMap::from_pairs(ps);
            let unique = bulk.min(70);
            assert_eq!(mf.len(), unique);
            assert!(mf.co_chi_muc());
            for i in 0..unique as i64 {
                assert!(mf.get(&Value::Int(i)).is_some());
            }
            assert_eq!(show(&mf.thanh_gia_tri()), show(&mp.thanh_gia_tri()));
        }
    }

    /// **ST-859**: `from_pairs` bulk ≥ 64 dựng chỉ mục sẵn nhưng phải y hệt `insert` tuần tự
    /// (last-wins giữ vị trí đầu, khoá trùng số học, NaN không khớp chính nó).
    #[test]
    fn from_pairs_bulk_khop_insert_tuan_tu() {
        let mut pairs: Vec<(Value, Value)> = Vec::new();
        for i in 0..150 {
            pairs.push((s(&format!("k{}", i % 90)), Value::Int(i)));
        }
        pairs.push((Value::Int(1), Value::Int(1000)));
        pairs.push((Value::Float(1.0), Value::Int(1001)));
        pairs.push((Value::Float(f64::NAN), Value::Int(7)));
        pairs.push((Value::Float(f64::NAN), Value::Int(8)));
        let bulk = VisMap::from_pairs(pairs.clone());
        let mut seq = VisMap::new();
        for (k, v) in pairs {
            seq.insert(k, v);
        }
        assert_eq!(bulk.len(), seq.len(), "cùng số entry");
        assert!(bulk.co_chi_muc(), "bulk ≥64 phải có sẵn chỉ mục");
        let bk: Vec<String> = bulk.keys().map(Value::show).collect();
        let sk: Vec<String> = seq.keys().map(Value::show).collect();
        assert_eq!(bk, sk, "cùng thứ tự chèn/giữ khoá gốc");
        let bv: Vec<String> = bulk.values().map(Value::show).collect();
        let sv: Vec<String> = seq.values().map(Value::show).collect();
        assert_eq!(bv, sv, "cùng giá trị last-wins/NaN");
        assert!(bulk
            .get(&s("k0"))
            .is_some_and(|v| v.eq_value(&Value::Int(90))));
        assert!(bulk
            .get(&Value::Int(1))
            .is_some_and(|v| v.eq_value(&Value::Int(1001))));
    }

    #[test]
    fn giu_thu_tu_va_last_wins_tai_cho() {
        let mut m = VisMap::new();
        m.insert(s("a"), Value::Int(1));
        m.insert(s("b"), Value::Int(2));
        m.insert(s("a"), Value::Int(3));
        assert_eq!(m.len(), 2);
        assert!(m.get(&s("a")).is_some_and(|v| v.eq_value(&Value::Int(3))));
        assert_eq!(m.keys().map(|k| k.show()).collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(show(&m.clone().thanh_gia_tri()), "{\"a\": 3, \"b\": 2}");
    }

    #[test]
    fn map_values_giu_thu_tu_va_chi_muc() {
        let mut m = VisMap::new();
        for i in 0..10 {
            m.insert(s(&format!("k{i}")), Value::Int(i));
        }
        assert!(m.co_chi_muc(), "10 khoá vô hướng phải có chỉ mục");
        let m = m.map_values(|v| match v {
            Value::Int(n) => Value::Int(n + 100),
            x => x,
        });
        assert!(m.co_chi_muc(), "map_values không được làm mất chỉ mục");
        assert_eq!(
            m.keys().map(Value::show).collect::<Vec<_>>(),
            (0..10).map(|i| format!("k{i}")).collect::<Vec<_>>(),
            "giữ nguyên thứ tự chèn"
        );
        assert_eq!(
            m.get_str("k7").map(Value::show),
            Some("107".to_string()),
            "giá trị đã biến đổi, khoá/chỉ mục vẫn đúng"
        );
    }

    #[test]
    fn khoa_trung_eq_value_int_float_percent() {
        let mut m = VisMap::new();
        m.insert(Value::Int(1), Value::Int(10));
        m.insert(Value::Float(1.0), Value::Int(20));
        assert_eq!(m.len(), 1);
        assert!(m
            .get(&Value::Int(1))
            .is_some_and(|v| v.eq_value(&Value::Int(20))));
        assert!(m
            .get(&Value::Float(1.0))
            .is_some_and(|v| v.eq_value(&Value::Int(20))));

        let mut m = VisMap::new();
        m.insert(Value::Percent(0.5), Value::Int(1));
        m.insert(Value::Float(0.5), Value::Int(2));
        assert_eq!(m.len(), 1);
        assert!(m
            .get(&Value::Percent(0.5))
            .is_some_and(|v| v.eq_value(&Value::Int(2))));
    }

    #[test]
    fn nan_khong_khop_chinh_no() {
        let mut m = VisMap::new();
        m.insert(Value::Float(f64::NAN), Value::Int(1));
        m.insert(Value::Float(f64::NAN), Value::Int(2));
        assert_eq!(m.len(), 2);
        assert!(m.get(&Value::Float(f64::NAN)).is_none());
    }

    #[test]
    fn get_float_khi_co_int_va_percent_tra_entry_cu_nhat() {
        // `eq_value(Int, Percent)` **sai** (không bắc cầu qua Float) nên map giữ **hai** entry;
        // `Float(1.0)` khớp cả hai ⇒ `get` phải trả entry **chèn trước** như `find` tuyến tính cũ.
        let mut m = VisMap::new();
        m.insert(Value::Int(1), Value::Int(10));
        m.insert(Value::Percent(1.0), Value::Int(20));
        assert_eq!(m.len(), 2);
        assert_eq!(
            m.get(&Value::Float(1.0)).map(Value::show),
            Some("10".to_string())
        );
        assert_eq!(
            m.get(&Value::Int(1)).map(Value::show),
            Some("10".to_string())
        );
        assert_eq!(
            m.get(&Value::Percent(1.0)).map(Value::show),
            Some("20".to_string())
        );
        // `insert(Float(1.0))` cập nhật entry **cũ nhất** (Int) như quét tuyến tính cũ.
        m.insert(Value::Float(1.0), Value::Int(99));
        assert_eq!(m.len(), 2);
        assert_eq!(
            m.get(&Value::Int(1)).map(Value::show),
            Some("99".to_string())
        );
    }

    #[test]
    fn remove_roi_set_lai_chen_cuoi() {
        let mut m = VisMap::new();
        m.insert(s("a"), Value::Int(1));
        m.insert(s("b"), Value::Int(2));
        m.insert(s("c"), Value::Int(3));
        assert!(m
            .remove(&s("b"))
            .is_some_and(|v| v.eq_value(&Value::Int(2))));
        m.insert(s("b"), Value::Int(9));
        assert_eq!(show(&m.thanh_gia_tri()), "{\"a\": 1, \"c\": 3, \"b\": 9}");
    }

    #[test]
    fn remove_va_merge_khoa_khong_bac_cau_n8() {
        // **ST-316a F5** (đóng finding `ST-315b` F5): 8 entry, trong đó `Int(1)` và
        // `Percent(1.0)` **băm trùng** (cùng miền số với `Float(1.0)`) nhưng `eq_value` **sai**
        // (không bắc cầu) ⇒ phải là **hai** entry; bucket chỉ mục chứa cả hai nên `get`/`remove`/
        // `merge` phải trả đúng entry như quét tuyến tính cũ, không gộp nham.
        let mut m = VisMap::new();
        m.insert(Value::Int(1), Value::Int(10));
        m.insert(Value::Percent(1.0), Value::Int(20));
        for i in 0..6 {
            m.insert(Value::Int(100 + i), Value::Int(i));
        }
        assert_eq!(m.len(), 8);
        assert!(m.co_chi_muc(), "8 entry phải dựng chỉ mục băm");
        assert_eq!(
            m.keys().map(Value::show).collect::<Vec<_>>(),
            ["1", "100pct", "100", "101", "102", "103", "104", "105"]
        );
        // `Float(1.0)` khớp cả hai khoá băm trùng ⇒ trả entry **chèn trước** (`Int(1)`).
        assert_eq!(
            m.get(&Value::Float(1.0)).map(Value::show),
            Some("10".to_string())
        );
        assert_eq!(
            m.get(&Value::Int(1)).map(Value::show),
            Some("10".to_string())
        );
        assert_eq!(
            m.get(&Value::Percent(1.0)).map(Value::show),
            Some("20".to_string())
        );

        // `remove(Int(1))` chỉ bỏ đúng entry đó; `Percent(1.0)` còn nguyên, thứ tự giữ (Q3).
        assert!(m
            .remove(&Value::Int(1))
            .is_some_and(|v| v.eq_value(&Value::Int(10))));
        assert_eq!(m.len(), 7);
        assert!(m.get(&Value::Int(1)).is_none());
        assert_eq!(
            m.get(&Value::Percent(1.0)).map(Value::show),
            Some("20".to_string())
        );
        assert_eq!(
            m.get(&Value::Float(1.0)).map(Value::show),
            Some("20".to_string()),
            "`Float` còn khớp entry cũ nhất còn lại (Percent)"
        );
        assert_eq!(
            m.keys().map(Value::show).collect::<Vec<_>>(),
            ["100pct", "100", "101", "102", "103", "104", "105"]
        );
        // Chèn lại `Int(1)` ⇒ **cuối** (Q3), vẫn tách khỏi `Percent(1.0)`.
        m.insert(Value::Int(1), Value::Int(11));
        assert_eq!(m.len(), 8);
        assert_eq!(
            m.keys().last().map(Value::show),
            Some("1".to_string()),
            "remove rồi set lại phải chèn cuối"
        );

        // `merge` với `Float(1.0)` cập nhật entry **cũ nhất** (`Percent`), **không** đụng `Int(1)`;
        // khoá mới nối cuối, khoá đã có giữ vị trí.
        let other = VisMap::from_pairs(vec![
            (Value::Float(1.0), Value::Int(99)),
            (Value::Int(7), Value::Int(70)),
        ]);
        m.merge(&other);
        assert_eq!(m.len(), 9);
        assert_eq!(
            m.get(&Value::Percent(1.0)).map(Value::show),
            Some("99".to_string())
        );
        assert_eq!(
            m.get(&Value::Int(1)).map(Value::show),
            Some("11".to_string()),
            "`Int(1)` tách khỏi `Float`/`Percent`, không bị `merge` ghi đè"
        );
        assert_eq!(
            m.keys().map(Value::show).collect::<Vec<_>>(),
            ["100pct", "100", "101", "102", "103", "104", "105", "1", "7"]
        );
        assert_eq!(
            show(&m.thanh_gia_tri()),
            "{100pct: 99, 100: 0, 101: 1, 102: 2, 103: 3, 104: 4, 105: 5, 1: 11, 7: 70}"
        );
    }

    #[test]
    fn chi_muc_dung_tu_nguong_va_khoa_phuc_tap_fallback() {
        let nho = VisMap::from_pairs(
            (0..NGUONG_CHI_MUC - 1).map(|i| (Value::Int(i as i64), Value::Int(0))),
        );
        assert!(!nho.co_chi_muc());
        let lon =
            VisMap::from_pairs((0..NGUONG_CHI_MUC).map(|i| (Value::Int(i as i64), Value::Int(0))));
        assert!(lon.co_chi_muc());

        let mut m =
            VisMap::from_pairs((0..NGUONG_CHI_MUC).map(|i| (Value::Int(i as i64), Value::Int(0))));
        m.insert(Value::list(vec![Value::Int(1)]), Value::Int(7));
        assert!(m
            .get(&Value::list(vec![Value::Int(1)]))
            .is_some_and(|v| v.eq_value(&Value::Int(7))));
        assert_eq!(m.len(), NGUONG_CHI_MUC + 1);
    }

    #[test]
    fn toan_khoa_phuc_tap_co_cap_chi_muc() {
        // **ST-315b review F2**: N ≥ ngưỡng nhưng **mọi** khoá đều không băm được ⇒ tuyệt đối
        // không dựng `dau`/`sau`; get/insert/remove vẫn đúng bằng quét tuyến tính.
        // **ST-516 (#232)**: khoá phức hợp nay băm được đệ quy (`bam_khoa`) ⇒
        // map toàn khoá phức tạp **có** chỉ mục từ ngưỡng trở lên; ngữ nghĩa
        // get/insert/remove không đổi.
        let mut m =
            VisMap::from_pairs((0..16).map(|i| (Value::list(vec![Value::Int(i)]), Value::Int(i))));
        assert_eq!(m.len(), 16);
        assert!(
            m.co_chi_muc(),
            "toàn khoá phức tạp (list) nay được cấp phát chỉ mục"
        );
        assert!(m
            .get(&Value::list(vec![Value::Int(3)]))
            .is_some_and(|v| v.eq_value(&Value::Int(3))));
        assert!(m
            .insert(Value::list(vec![Value::Int(3)]), Value::Int(99))
            .is_some_and(|v| v.eq_value(&Value::Int(3))));
        assert_eq!(m.len(), 16, "insert khoá trùng không thêm entry");
        assert!(m.co_chi_muc(), "insert khoá phức tạp giữ chỉ mục");
        assert!(m
            .remove(&Value::list(vec![Value::Int(5)]))
            .is_some_and(|v| v.eq_value(&Value::Int(5))));
        assert_eq!(m.len(), 15);
        assert!(m.co_chi_muc(), "remove giữ chỉ mục cho khoá phức tạp");

        // `merge` last-wins + nối cuối, vẫn không dựng chỉ mục khi mọi khoá phức tạp.
        let khac =
            VisMap::from_pairs((16..20).map(|i| (Value::list(vec![Value::Int(i)]), Value::Int(i))));
        m.merge(&khac);
        assert_eq!(m.len(), 19);
        assert!(m.co_chi_muc(), "merge khoá phức tạp giữ chỉ mục");
        assert!(m
            .get(&Value::list(vec![Value::Int(19)]))
            .is_some_and(|v| v.eq_value(&Value::Int(19))));
        assert_eq!(
            m.keys().map(Value::show).collect::<Vec<_>>()[15..],
            ["[16]", "[17]", "[18]", "[19]"],
            "merge nối khoá mới ở cuối, giữ thứ tự chèn"
        );

        // Có **một** khoá vô hướng ⇒ chỉ mục được dựng (không tắt chỉ mục vĩnh viễn).
        m.insert(Value::Str("k".into()), Value::Int(1));
        assert!(m.co_chi_muc(), "có khoá băm được phải dựng chỉ mục");
        assert!(m
            .get(&Value::Str("k".into()))
            .is_some_and(|v| v.eq_value(&Value::Int(1))));
    }

    /// **ST-420b (VD-503)** — `get_str` phải bằng `get(&Value::Str)` trên mọi cỡ map (có/không
    /// chỉ mục), **không** khớp khoá `Path`/`Int` khác kiểu.
    #[test]
    fn get_str_khop_get_value_str() {
        for n in [0usize, 1, 7, 8, 9, 64] {
            let mut m = VisMap::new();
            for i in 0..n {
                m.insert(s(&format!("k{i}")), Value::Int(i as i64));
            }
            for i in 0..n {
                let k = format!("k{i}");
                assert_eq!(
                    m.get_str(&k).map(Value::show),
                    m.get(&s(&k)).map(Value::show),
                    "n={n} khoá {k}"
                );
            }
            assert!(m.get_str("khong-co").is_none());
        }
        let mut m = VisMap::new();
        m.insert(Value::Path("p".into()), Value::Int(1));
        m.insert(Value::Int(2), Value::Int(2));
        assert!(m.get_str("p").is_none(), "Path không phải Str");
        assert!(m.get_str("2").is_none(), "Int không phải Str");
    }
    /// **ST-516 (#232)**: khoá phức hợp hoà-hợp `eq_value` phải cùng băm
    /// (`eq ⇒ hash bằng nhau`); chiều ngược do bucket so lại quyết.
    #[test]
    fn bam_khoa_phuc_nhat_quan_eq() {
        use super::super::show_eq::bam_khoa;
        let rec_ab = Value::record(
            "Hop",
            vec![("a".into(), Value::Int(1)), ("b".into(), s("x"))],
        );
        let rec_ba = Value::record(
            "TenKhac",
            vec![("b".into(), s("x")), ("a".into(), Value::Int(1))],
        );
        let set_12 = Value::set(vec![Value::Int(1), Value::Int(2)]);
        let set_21 = Value::set(vec![Value::Int(2), Value::Int(1)]);
        let pairs: Vec<(Value, Value)> = vec![
            (rec_ab, rec_ba),
            (
                Value::list(vec![Value::Int(0)]),
                Value::list(vec![Value::Float(0.0)]),
            ),
            (
                Value::list(vec![Value::Float(-0.0)]),
                Value::list(vec![Value::Float(0.0)]),
            ),
            (
                Value::map(vec![(s("a"), Value::Int(1)), (s("b"), Value::Int(2))]),
                Value::map(vec![(s("b"), Value::Int(2)), (s("a"), Value::Int(1))]),
            ),
            (set_12, set_21),
            (Value::Unit, Value::Unit),
            (
                Value::list(vec![Value::record("", vec![("k".into(), Value::Int(3))])]),
                Value::list(vec![Value::record(
                    "Ten",
                    vec![("k".into(), Value::Int(3))],
                )]),
            ),
        ];
        for (a, b) in &pairs {
            assert!(a.eq_value(b), "cặp phải eq: {} vs {}", a.show(), b.show());
            assert_eq!(
                bam_khoa(a),
                bam_khoa(b),
                "eq phải cùng băm: {} vs {}",
                a.show(),
                b.show()
            );
        }
        // Enum khác tên enum: không eq, và băm phải khác nhánh enum.
        let e1 = Value::enum_val("Option", "Some", vec![Value::Int(1)]);
        let e2 = Value::enum_val("Foo", "Some", vec![Value::Int(1)]);
        assert!(!e1.eq_value(&e2));
        assert_ne!(bam_khoa(&e1), bam_khoa(&e2));
        // Trường trùng tên: eq may đúng theo đa tập nhưng băm từ chối (None ⇒ quét tuyến tính).
        let dup = Value::record(
            "",
            vec![("a".into(), Value::Int(1)), ("a".into(), Value::Int(1))],
        );
        assert_eq!(bam_khoa(&dup), None);
        // Khoá record trong map lớn thật: get đúng sau khi có chỉ mục.
        let mut m = VisMap::new();
        for i in 0..16 {
            m.insert(
                Value::record("", vec![("i".into(), Value::Int(i))]),
                Value::Int(i * 10),
            );
        }
        assert!(m.co_chi_muc(), "16 khoá bản ghi phải có chỉ mục");
        assert!(m
            .get(&Value::record("TenKhac", vec![("i".into(), Value::Int(7))]))
            .is_some_and(|v| v.eq_value(&Value::Int(70))));
    }
    /// **ST-516 (#232, AN)**: ca chéo trùng-tên/không-trùng-tên qua `so_none` —
    /// `dup=[a:1,a:1]` băm `None` nhưng `eq` với `nodup=[a:1,b:1]` ở một chiều
    /// (đa tập của `eq_value`); map chứa entry `None` phải quét tuyến tính để
    /// không mất khoá, và trở lại đường bucket sau khi gỡ hết entry `None`.
    #[test]
    fn khoa_trung_ten_truong_qua_so_none() {
        let dup = Value::record(
            "",
            vec![("a".into(), Value::Int(1)), ("a".into(), Value::Int(1))],
        );
        let nodup = Value::record(
            "",
            vec![("a".into(), Value::Int(1)), ("b".into(), Value::Int(1))],
        );
        assert!(dup.eq_value(&nodup));
        assert!(!nodup.eq_value(&dup));
        let mut m = VisMap::new();
        for i in 0..8 {
            m.insert(s(&format!("k{i}")), Value::Int(i as i64));
        }
        m.insert(dup.clone(), Value::Int(111));
        assert_eq!(m.len(), 9);
        assert!(
            m.get(&nodup).is_some_and(|v| v.eq_value(&Value::Int(111))),
            "get(nodup) phải quét trúng entry dup"
        );
        let cu = m.insert(nodup.clone(), Value::Int(113));
        assert!(
            matches!(cu.as_ref(), Some(v) if v.eq_value(&Value::Int(111))),
            "insert phải cập nhật entry dup: {cu:?}"
        );
        assert_eq!(m.len(), 9, "không thêm entry mới");
        assert!(m
            .remove(&nodup)
            .is_some_and(|v| v.eq_value(&Value::Int(113))));
        assert_eq!(m.len(), 8);
        // Sau khi gỡ entry None, bucket lại dùng được với khoá cũ.
        assert!(m.get(&s("k3")).is_some_and(|v| v.eq_value(&Value::Int(3))));
        // Chiều ngược: map chỉ chứa nodup + padding, get(dup) phải None.
        let mut m2 = VisMap::new();
        for i in 0..8 {
            m2.insert(s(&format!("k{i}")), Value::Int(i as i64));
        }
        m2.insert(nodup.clone(), Value::Int(5));
        assert!(
            m2.get(&dup).is_none(),
            "nodup.eq(dup)=false và query None ⇒ quét ra None"
        );
    }
}
