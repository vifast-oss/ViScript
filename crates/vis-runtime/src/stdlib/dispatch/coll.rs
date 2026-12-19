// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1376 (0.13-4d, ADR-039)** — `std/coll`: thuật toán bộ sưu tập **thuần**, tất định trên
//! `list[T]` hiện có (không thêm biến thể `Value` mới, không sửa tham số đầu vào).
//!
//! - `sorted_insert(xs, item) -> Result[list[T], Error]`: chèn `item` vào danh sách **sắp tăng**
//!   theo `Value::cmp_value` (cùng thứ tự `list.sort`). Vị trí chèn là **biên dưới** (trước mọi
//!   phần tử so bằng `item`). `xs` không sắp tăng hoặc phần tử/giá trị không so được (NaN, kiểu
//!   chưa có thứ tự) ⇒ `Err(Error)` dữ liệu — kiểm tra **trước** khi dựng kết quả.
//! - `sorted_remove(xs, item) -> Result[list[T], Error]`: xoá **một** lần xuất hiện đầu của `item`
//!   (theo `cmp_value`) khỏi danh sách đã sắp tăng; không có ⇒ trả danh sách y hệt. Cùng điều
//!   kiện lỗi `Err(Error)` như `sorted_insert`.
//! - `merge_sorted(a, b) -> Result[list[T], Error]`: trộn **ổn định** hai danh sách đã sắp tăng;
//!   phần tử so bằng nhau lấy từ `a` trước. Cả hai danh sách phải sắp tăng và so được ⇒ nếu
//!   không `Err(Error)` dữ liệu (không trả nửa vời). Trần `LIST_MAX_ELEMS` cũng trả `Err`.
//! - `rotate_left(xs, n) -> list[T]` / `rotate_right(xs, n) -> list[T]`: xoay vòng theo modulo
//!   độ dài; `n` âm nghĩa là xoay chiều ngược lại; `xs` rỗng ⇒ `[]`; không bao giờ panic (kể
//!   cả `n = i64::MIN`). Không đổi danh sách gốc.

use super::super::*;
use std::cmp::Ordering;

fn loi_sap_xep(ten: &str, m: String) -> String {
    format!("`{ten}`: {m}")
}

/// Kiểm tra **toàn bộ** `xs` so được và sắp tăng không giảm theo `cmp_value`.
fn kiem_sap_tang(ten: &str, xs: &[Value]) -> Result<(), String> {
    for (i, x) in xs.iter().enumerate() {
        if x.cmp_value(x).is_none() {
            return Err(loi_sap_xep(
                ten,
                format!("không so được phần tử tại chỉ số {i} (NaN hoặc kiểu chưa có thứ tự)"),
            ));
        }
        if i > 0 {
            match xs[i - 1].cmp_value(x) {
                Some(Ordering::Greater) => {
                    return Err(loi_sap_xep(
                        ten,
                        format!("danh sách không sắp tăng tại chỉ số {i}"),
                    ))
                }
                Some(_) => {}
                None => {
                    return Err(loi_sap_xep(
                        ten,
                        format!(
                            "không so được cặp phần tử tại chỉ số {} và {i} (NaN hoặc kiểu chưa có thứ tự)",
                            i - 1
                        ),
                    ))
                }
            }
        }
    }
    Ok(())
}

/// `item` phải so được với chính nó (NaN/kiểu chưa thứ tự ⇒ lỗi rõ, kể cả `xs` rỗng).
fn kiem_muc_tieu(ten: &str, item: &Value, nhan: &str) -> Result<(), String> {
    if item.cmp_value(item).is_none() {
        Err(loi_sap_xep(
            ten,
            format!("{nhan} không so được (NaN hoặc kiểu chưa có thứ tự)"),
        ))
    } else {
        Ok(())
    }
}

/// Biên dưới của `item` trong `xs` đã sắp tăng (vị trí chèn đầu tiên có phần tử `>= item`).
fn vi_tri_chen(ten: &str, xs: &[Value], item: &Value) -> Result<usize, String> {
    let (mut lo, mut hi) = (0usize, xs.len());
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        match xs[mid].cmp_value(item) {
            Some(Ordering::Less) => lo = mid + 1,
            Some(_) => hi = mid,
            None => {
                return Err(loi_sap_xep(
                    ten,
                    format!(
                        "không so được phần tử tại chỉ số {mid} với giá trị mục tiêu (NaN hoặc kiểu chưa có thứ tự)"
                    ),
                ))
            }
        }
    }
    Ok(lo)
}

fn chen(ten: &str, xs: &[Value], item: &Value) -> Result<Vec<Value>, String> {
    kiem_sap_tang(ten, xs)?;
    kiem_muc_tieu(ten, item, "giá trị cần chèn")?;
    let tong = xs.len().saturating_add(1);
    if tong > MAX_LIST_ELEMS {
        return Err(loi_sap_xep(
            ten,
            format!("kết quả quá lớn ({tong} phần tử > {MAX_LIST_ELEMS})"),
        ));
    }
    let pos = vi_tri_chen(ten, xs, item)?;
    let mut out = Vec::with_capacity(tong);
    out.extend_from_slice(&xs[..pos]);
    out.push(item.clone());
    out.extend_from_slice(&xs[pos..]);
    Ok(out)
}

fn xoa(ten: &str, xs: &[Value], item: &Value) -> Result<Vec<Value>, String> {
    kiem_sap_tang(ten, xs)?;
    kiem_muc_tieu(ten, item, "giá trị cần xoá")?;
    let pos = vi_tri_chen(ten, xs, item)?;
    let mut out = Vec::with_capacity(xs.len());
    if pos < xs.len() && xs[pos].cmp_value(item) == Some(Ordering::Equal) {
        out.extend_from_slice(&xs[..pos]);
        out.extend_from_slice(&xs[pos + 1..]);
    } else {
        out.extend_from_slice(xs);
    }
    Ok(out)
}

fn tron(ten: &str, a: &[Value], b: &[Value]) -> Result<Vec<Value>, String> {
    kiem_sap_tang(ten, a)?;
    kiem_sap_tang(ten, b)?;
    let tong = a.len().saturating_add(b.len());
    if tong > MAX_LIST_ELEMS {
        return Err(loi_sap_xep(
            ten,
            format!("kết quả quá lớn ({tong} phần tử > {MAX_LIST_ELEMS})"),
        ));
    }
    let mut out = Vec::with_capacity(tong);
    let (mut i, mut j) = (0usize, 0usize);
    while i < a.len() && j < b.len() {
        match a[i].cmp_value(&b[j]) {
            // Ổn định: bằng nhau lấy phần tử của `a` trước.
            Some(Ordering::Greater) => {
                out.push(b[j].clone());
                j += 1;
            }
            Some(_) => {
                out.push(a[i].clone());
                i += 1;
            }
            None => {
                return Err(loi_sap_xep(
                    ten,
                    format!(
                        "không so được phần tử a[{i}] với b[{j}] (NaN hoặc kiểu chưa có thứ tự)"
                    ),
                ))
            }
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    Ok(out)
}

/// Xoay trái `n` bước (modulo độ dài); `n` âm xoay phải.
fn xoay_trai(xs: &[Value], n: i64) -> Vec<Value> {
    let len = xs.len();
    if len == 0 {
        return Vec::new();
    }
    let k = i128::from(n).rem_euclid(len as i128) as usize;
    let mut out = Vec::with_capacity(len);
    out.extend_from_slice(&xs[k..]);
    out.extend_from_slice(&xs[..k]);
    out
}

/// Xoay phải `n` bước (modulo độ dài); `n` âm xoay trái.
fn xoay_phai(xs: &[Value], n: i64) -> Vec<Value> {
    let len = xs.len();
    if len == 0 {
        return Vec::new();
    }
    let k = i128::from(n).rem_euclid(len as i128) as usize;
    let cat = len - k;
    let mut out = Vec::with_capacity(len);
    out.extend_from_slice(&xs[cat..]);
    out.extend_from_slice(&xs[..cat]);
    out
}

fn boc_list(name: &str, r: Result<Vec<Value>, String>) -> Value {
    match r {
        Ok(xs) => Value::ok(Value::list(xs)),
        Err(m) => err_std(name, m),
    }
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        StdId::CollSortedInsert => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            Ok(boc_list(name, chen(name, xs, &args[1])))
        }
        StdId::CollSortedRemove => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            Ok(boc_list(name, xoa(name, xs, &args[1])))
        }
        StdId::CollMergeSorted => {
            let a = danh_sach(name, &args[0], 0, span)?;
            let b = danh_sach(name, &args[1], 1, span)?;
            Ok(boc_list(name, tron(name, a, b)))
        }
        StdId::CollRotateLeft => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            Ok(Value::list(xoay_trai(xs, n)))
        }
        StdId::CollRotateRight => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            Ok(Value::list(xoay_phai(xs, n)))
        }
        _ => unreachable!("dispatch::coll::goi chỉ nhận StdId::Coll*"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ds(ns: &[i64]) -> Vec<Value> {
        ns.iter().copied().map(Value::Int).collect()
    }

    fn hien(xs: &[Value]) -> String {
        Value::list(xs.to_vec()).show()
    }

    fn la_err(v: &Value) -> bool {
        matches!(v.as_enum(), Some((e, var, _)) if e == "Result" && var == "Err")
    }

    fn la_ok(v: &Value) -> bool {
        matches!(v.as_enum(), Some((e, var, _)) if e == "Result" && var == "Ok")
    }

    fn goi_ok(id: StdId, args: &[Value]) -> Vec<Value> {
        let v = goi(id, args, Span::default()).expect("không trap");
        assert!(la_ok(&v), "phải Ok, được {}", v.show());
        match v.as_enum() {
            Some((_, var, _)) => {
                assert_eq!(var.as_str(), "Ok");
                match v {
                    Value::Enum(e) => match e.args.as_slice() {
                        [Value::List(xs)] => xs.to_vec(),
                        other => panic!("Ok phải bọc list, được {other:?}"),
                    },
                    _ => panic!("không phải Result"),
                }
            }
            _ => panic!("không phải Result"),
        }
    }

    #[test]
    fn chen_dung_bien_duoi_va_khong_doi_goc() {
        let base = ds(&[1, 3, 5, 7]);
        let got = chen("coll.sorted_insert", &base, &Value::Int(4)).expect("hợp lệ");
        assert_eq!(hien(&got), "[1, 3, 4, 5, 7]");
        assert_eq!(hien(&base), "[1, 3, 5, 7]", "tham số gốc không đổi");
        for x in [-1, 0, 1, 3, 8, 9] {
            let got = chen("coll.sorted_insert", &base, &Value::Int(x)).expect("hợp lệ");
            assert_eq!(got.len(), 5);
        }
        assert_eq!(
            hien(&chen("coll.sorted_insert", &[], &Value::Int(9)).unwrap()),
            "[9]"
        );
        // Biên dưới: 1 và 1.0 so bằng nhau ⇒ phần tử mới chèn TRƯỚC phần tử cũ.
        let mixed = vec![Value::Float(1.0), Value::Int(2)];
        let got = chen("coll.sorted_insert", &mixed, &Value::Int(1)).unwrap();
        assert!(matches!(got[0], Value::Int(1)), "Int(1) phải đứng trước");
        assert!(matches!(got[1], Value::Float(_)));
        // Trùng lặp vẫn giữ đủ bản.
        let dup = ds(&[1, 2, 2, 3]);
        assert_eq!(
            hien(&chen("coll.sorted_insert", &dup, &Value::Int(2)).unwrap()),
            "[1, 2, 2, 2, 3]"
        );
    }

    #[test]
    fn chen_tu_choi_nan_va_khong_sap() {
        let nan = Value::Float(f64::NAN);
        assert!(chen("coll.sorted_insert", &ds(&[1, 2]), &nan).is_err());
        assert!(chen("coll.sorted_insert", &[nan], &Value::Int(1)).is_err());
        assert!(chen("coll.sorted_insert", &ds(&[2, 1]), &Value::Int(3)).is_err());
        // Không so được kiểu chưa thứ tự.
        let nest = Value::list(vec![Value::Int(1)]);
        assert!(chen("coll.sorted_insert", &ds(&[1]), &nest).is_err());
        assert!(chen("coll.sorted_insert", &[nest], &Value::Int(1)).is_err());
    }

    #[test]
    fn xoa_lan_dau_va_khong_co_tra_nguyen() {
        let base = ds(&[1, 2, 2, 2, 3]);
        assert_eq!(
            hien(&xoa("coll.sorted_remove", &base, &Value::Int(2)).unwrap()),
            "[1, 2, 2, 3]"
        );
        assert_eq!(
            hien(&xoa("coll.sorted_remove", &base, &Value::Int(9)).unwrap()),
            "[1, 2, 2, 2, 3]"
        );
        assert_eq!(
            hien(&xoa("coll.sorted_remove", &[], &Value::Int(9)).unwrap()),
            "[]"
        );
        assert!(xoa("coll.sorted_remove", &ds(&[3, 1]), &Value::Int(3)).is_err());
        assert!(xoa("coll.sorted_remove", &ds(&[1]), &Value::Float(f64::NAN)).is_err());
        // int 1 so bằng float 1.0 theo cmp_value: xoá phần tử trùng đầu tiên.
        let mixed = vec![Value::Float(1.0), Value::Int(1), Value::Int(2)];
        let got = xoa("coll.sorted_remove", &mixed, &Value::Int(1)).unwrap();
        assert_eq!(got.len(), 2);
        assert!(matches!(got[0], Value::Int(1)));
    }

    #[test]
    fn tron_on_dinh_va_bien() {
        let a = ds(&[1, 3, 3, 7]);
        let b = ds(&[0, 3, 4]);
        let got = tron("coll.merge_sorted", &a, &b).unwrap();
        assert_eq!(hien(&got), "[0, 1, 3, 3, 3, 4, 7]");
        assert_eq!(
            hien(&tron("coll.merge_sorted", &[], &b).unwrap()),
            "[0, 3, 4]"
        );
        assert_eq!(
            hien(&tron("coll.merge_sorted", &a, &[]).unwrap()),
            "[1, 3, 3, 7]"
        );
        assert_eq!(hien(&tron("coll.merge_sorted", &[], &[]).unwrap()), "[]");
        // Bằng nhau lấy từ `a` trước: phân biệt bằng kiểu Int/Float.
        let a2 = vec![Value::Int(1), Value::Int(5)];
        let b2 = vec![Value::Float(1.0), Value::Int(2)];
        let got = tron("coll.merge_sorted", &a2, &b2).unwrap();
        assert!(matches!(got[0], Value::Int(1)));
        assert!(matches!(got[1], Value::Float(_)));
        // Lỗi dữ liệu khi một bên không sắp / NaN / khác kiểu so được.
        assert!(tron("coll.merge_sorted", &ds(&[2, 1]), &ds(&[3])).is_err());
        assert!(tron("coll.merge_sorted", &ds(&[1]), &[Value::Float(f64::NAN)]).is_err());
        let s = vec![Value::Str("x".into())];
        assert!(tron("coll.merge_sorted", &ds(&[1]), &s).is_err());
    }

    #[test]
    fn xoay_vong_bien_va_n_am() {
        let base = ds(&[1, 2, 3, 4, 5]);
        assert_eq!(hien(&xoay_trai(&base, 0)), "[1, 2, 3, 4, 5]");
        assert_eq!(hien(&xoay_trai(&base, 2)), "[3, 4, 5, 1, 2]");
        assert_eq!(hien(&xoay_trai(&base, 5)), "[1, 2, 3, 4, 5]");
        assert_eq!(hien(&xoay_trai(&base, 7)), "[3, 4, 5, 1, 2]");
        assert_eq!(hien(&xoay_trai(&base, -2)), "[4, 5, 1, 2, 3]");
        assert_eq!(hien(&xoay_trai(&base, i64::MIN)), "[3, 4, 5, 1, 2]");
        assert!(xoay_trai(&[], 3).is_empty());
        assert_eq!(hien(&xoay_trai(&[Value::Int(7)], -99)), "[7]");
        assert_eq!(hien(&xoay_phai(&base, 0)), "[1, 2, 3, 4, 5]");
        assert_eq!(hien(&xoay_phai(&base, 2)), "[4, 5, 1, 2, 3]");
        assert_eq!(hien(&xoay_phai(&base, -2)), "[3, 4, 5, 1, 2]");
        assert_eq!(hien(&xoay_phai(&base, i64::MIN)), "[4, 5, 1, 2, 3]");
        assert!(xoay_phai(&[], -3).is_empty());
        assert_eq!(hien(&base), "[1, 2, 3, 4, 5]");
    }

    #[test]
    fn goi_tra_result_dung_va_khong_trap_du_lieu() {
        let ok = goi(
            StdId::CollSortedInsert,
            &[Value::list(ds(&[1, 3])), Value::Int(2)],
            Span::default(),
        )
        .expect("ok");
        assert!(la_ok(&ok));
        assert_eq!(ok.show(), "Ok([1, 2, 3])");
        let err = goi(
            StdId::CollSortedInsert,
            &[Value::list(ds(&[3, 1])), Value::Int(2)],
            Span::default(),
        )
        .expect("không trap");
        assert!(la_err(&err));
        let rot = goi(
            StdId::CollRotateRight,
            &[Value::list(ds(&[1, 2, 3])), Value::Int(1)],
            Span::default(),
        )
        .expect("ok");
        assert_eq!(rot.show(), "[3, 1, 2]");
        let _ = goi_ok(
            StdId::CollMergeSorted,
            &[Value::list(ds(&[1, 3])), Value::list(ds(&[2]))],
        );
    }
}
