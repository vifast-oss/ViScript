// SPDX-License-Identifier: MIT OR Apache-2.0
use super::super::str::split::strsplit;
use super::super::*;

/// **ST-897** — chặn kết quả `str.replace*` vượt trần trước khi cấp phát.
fn kiem_ket_thay(name: &str, s: &str, from: &str, to: &str, lan: usize, span: Span) -> R<()> {
    let giam = lan.saturating_mul(from.len());
    let tang = lan.saturating_mul(to.len());
    let tong = s.len().saturating_sub(giam).saturating_add(tang);
    if tong > MAX_STR_BYTES {
        return Err(loi(
            format!("`{name}`: kết quả quá lớn ({tong} byte > 10^7)"),
            span,
        ));
    }
    Ok(())
}

pub(crate) fn goi(id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.str -----
        StdId::StrSplit => strsplit::goi(name, args, span),
        // **VD-270 (split-once)**: tách tại **lần xuất hiện đầu** của `sep`, đúng nghĩa Rust
        // `str::split_once`: `split_once("a,b,c", ",")` ⇒ `Some(["a", "b,c"])`; không khớp ⇒
        // `None`; `sep` rỗng ⇒ `Some(["", s])`; `s` rỗng + `sep` khác rỗng ⇒ `None`. `Some`
        // luôn có **đúng 2** phần, không trap; lõi ở `stdlib/strsplitonce.rs`.
        StdId::StrSplitOnce => strsplitonce::goi(name, args, span),
        // **VD-270 (rsplit)**: tách **phải → trái**, trả các phần theo **thứ tự ngược** (phần
        // cuối trước), đúng nghĩa Rust `str::rsplit`: `rsplit("a,b,c", ",")` ⇒ `["c", "b", "a"]`.
        // Không khớp ⇒ `[s]`; `s` rỗng + `sep` khác rỗng ⇒ `[""]`; dấu cuối sinh phần rỗng
        // **đầu**, dấu đầu sinh phần rỗng **cuối**; chồng lấn không khớp lại (`"aaa"` cắt `"aa"`
        // ⇒ `["", "a"]`); `sep` rỗng theo **đúng** nghĩa Rust (khác `str.split` của VS); lõi ở
        // `stdlib/strrsplit.rs`.
        StdId::StrRsplit => strrsplit::goi(name, args, span),
        // **VD-270 (rsplit-once)**: tách tại **lần xuất hiện cuối** của `sep`, đúng nghĩa Rust
        // `str::rsplit_once`: `rsplit_once("a,b,c", ",")` ⇒ `Some(["a,b", "c"])`; không khớp ⇒
        // `None`; `sep` rỗng ⇒ `Some([s, ""])`; `s` rỗng + `sep` khác rỗng ⇒ `None`. `Some`
        // luôn có **đúng 2** phần, không trap; lõi ở `stdlib/strrsplitonce.rs`.
        StdId::StrRsplitOnce => strrsplitonce::goi(name, args, span),
        // **VD-270 (split-inclusive)**: tách tại mỗi lần xuất hiện **không chồng** của `sep`,
        // **giữ** dấu phân cách ở cuối mỗi phần: `split_inclusive("a,b,c", ",")` ⇒
        // `["a,", "b,", "c"]`; không khớp ⇒ `[s]`; dấu cuối **không** sinh phần rỗng thêm; `sep`
        // rỗng theo **đúng** nghĩa Rust (`"abc"` ⇒ `["", "a", "b", "c"]`); `s` rỗng + `sep` khác
        // rỗng ⇒ `[]` (probe Rust 1.100.0, khác `str.split` của VS); lõi ở
        // `stdlib/strsplitincl.rs`.
        StdId::StrSplitInclusive => strsplitincl::goi(name, args, span),
        // **VD-270 (split-terminator)**: như `str.split` nhưng **không** sinh phần rỗng cuối
        // khi `s` kết thúc bằng `sep`: `split_terminator("a,b,", ",")` ⇒ `["a", "b"]`;
        // chỉ bỏ **một** phần rỗng cuối (`","` ⇒ `[""]`, `",,"` ⇒ `["", ""]`); `s` rỗng +
        // `sep` khác rỗng ⇒ `[]` (probe Rust 1.100.0); `sep` rỗng theo **đúng** nghĩa Rust
        // (`"abc"` ⇒ `["", "a", "b", "c"]`, `""` ⇒ `[""]`); không đụng
        // `str.split`/`str.splitn`/`str.split_inclusive`; lõi ở `stdlib/strsplitterm.rs`.
        StdId::StrSplitTerminator => strsplitterm::goi(name, args, span),
        // **VD-270 (splitn)**: tối đa `n` phần, tách trái→phải; **phần cuối** giữ nguyên phần
        // còn lại (kể cả dấu phân cách): `splitn("a,b,c", ",", 2)` ⇒ `["a", "b,c"]`.
        // `n == 0` ⇒ `[]`, `n == 1` ⇒ `[s]`, `n > số phần` ⇒ như `str.split`; `sep` rỗng theo
        // **đúng** nghĩa Rust `str::splitn` (khác `str.split` của VS: rỗng ⇒ tách theo scalar,
        // không sinh phần rỗng đầu/cuối). `n < 0` ⇒ trap `VS0501`; lõi ở `stdlib/strsplitn.rs`.
        StdId::StrSplitn => strsplitn::goi(name, args, span),
        // **VD-265**: `lines` theo nghĩa Rust — tách ở `\n`, bỏ `\r` ngay trước `\n`; dấu
        // xuống dòng cuối **không** sinh dòng rỗng. `split_whitespace` tách theo
        // `char::is_whitespace` (Unicode), bỏ khoảng trắng đầu/cuối và gộp nhiều khoảng liền.
        StdId::StrLines => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::list(
                s.lines().map(|x| Value::Str(x.to_string())).collect(),
            ))
        }
        StdId::StrSplitWhitespace => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::list(
                s.split_whitespace()
                    .map(|x| Value::Str(x.to_string()))
                    .collect(),
            ))
        }
        StdId::StrJoin => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let sep = chuoi(name, &args[1], 1, span)?;
            let mut total = sep.len().saturating_mul(xs.len().saturating_sub(1));
            for (i, v) in xs.iter().enumerate() {
                match v {
                    Value::Str(s) => total = total.saturating_add(s.len()),
                    other => {
                        return Err(loi(
                            format!("`{name}`: phần tử {} cần `str`, được `{}`", i, other.show()),
                            span,
                        ))
                    }
                }
            }
            if total > MAX_STR_BYTES {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({total} byte > 10^7)"),
                    span,
                ));
            }
            let mut out = String::with_capacity(total);
            for (i, v) in xs.iter().enumerate() {
                if i > 0 {
                    out.push_str(sep);
                }
                if let Value::Str(s) = v {
                    out.push_str(s);
                }
            }
            Ok(Value::Str(out))
        }
        StdId::StrTrim | StdId::StrTrimStart | StdId::StrTrimEnd => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Str(match name {
                "str.trim" => s.trim().to_string(),
                "str.trim_start" => s.trim_start().to_string(),
                _ => s.trim_end().to_string(),
            }))
        }
        // **ST-1142**: case-fold mở rộng theo byte (ǰ 2B → J+caron 3B) nên kiểm trần sau khi
        // tính, đồng bộ `repeat`/`join`/`replace`.
        StdId::StrUpper | StdId::StrLower => {
            let s = chuoi(name, &args[0], 0, span)?;
            let out = if name == "str.upper" {
                s.to_uppercase()
            } else {
                s.to_lowercase()
            };
            if out.len() > MAX_STR_BYTES {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({} byte > 10^7)", out.len()),
                    span,
                ));
            }
            Ok(Value::Str(out))
        }
        // **VD-270 (str-title)**: hoa **scalar đầu** mỗi từ, thường phần còn lại; biên từ là
        // **khoảng trắng Unicode** (giữ nguyên từng scalar), dấu câu không mở từ mới; `ß` ⇒ `SS`.
        StdId::StrTitle => {
            let s = chuoi(name, &args[0], 0, span)?;
            let out = strtitle::title(s);
            if out.len() > MAX_STR_BYTES {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({} byte > 10^7)", out.len()),
                    span,
                ));
            }
            Ok(Value::Str(out))
        }
        // **VD-270 (strtrim)**: cắt theo **tập** scalar `chars`; rỗng ⇒ giữ nguyên, hết ⇒ `""`.
        StdId::StrTrimMatches | StdId::StrTrimStartMatches | StdId::StrTrimEndMatches => {
            strtrim::goi(name, args, span)
        }
        StdId::StrStartsWith | StdId::StrEndsWith | StdId::StrContains => {
            let s = chuoi(name, &args[0], 0, span)?;
            let p = chuoi(name, &args[1], 1, span)?;
            let ok = match name {
                "str.starts_with" => s.starts_with(p),
                "str.ends_with" => s.ends_with(p),
                _ => s.contains(p),
            };
            Ok(Value::Bool(ok))
        }
        // **VD-270 (strstrip)**: bỏ **đúng một lần** tiền tố/hậu tố ở **đầu/cuối**; khớp ⇒
        // `Some(phần còn lại)`, không khớp ⇒ `None`; affix rỗng ⇒ `Some(s)` (nghĩa Rust
        // `strip_prefix`/`strip_suffix`). Đơn vị khớp theo byte nhưng biên luôn là ranh giới
        // scalar Unicode; lõi ở `stdlib/strstrip.rs`.
        StdId::StrStripPrefix | StdId::StrStripSuffix => {
            let s = chuoi(name, &args[0], 0, span)?;
            let moc = chuoi(name, &args[1], 1, span)?;
            Ok(strstrip::goi(name, s, moc))
        }
        // **ST-560 (VD-641)**: `str.reverse` — đảo **scalar** Unicode (không phải byte/grapheme),
        // khớp `str.chars`; chuỗi rỗng ⇒ `""`, không trap.
        StdId::StrReverse => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(Value::Str(s.chars().rev().collect()))
        }
        // **ST-567 (VD-646)**: `remove_prefix`/`remove_suffix` — **không bao giờ lỗi**:
        // khớp ⇒ phần còn lại; không khớp/tiền tố rỗng ⇒ trả **nguyên** `s`; khác `strip_*`
        // (trả `T?`). Đơn vị byte như Rust `strip_prefix`, khớp `starts_with`/`ends_with`.
        StdId::StrRemovePrefix | StdId::StrRemoveSuffix => {
            let s = chuoi(name, &args[0], 0, span)?;
            let mau = chuoi(name, &args[1], 1, span)?;
            let out = if id == StdId::StrRemovePrefix {
                s.strip_prefix(mau).unwrap_or(s)
            } else {
                s.strip_suffix(mau).unwrap_or(s)
            };
            Ok(Value::Str(out.to_string()))
        }
        StdId::StrRepeat => {
            let s = chuoi(name, &args[0], 0, span)?;
            let n = so(name, &args[1], 1, span)?;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số lần lặp phải ≥ 0, được {n}"),
                    span,
                ));
            }
            // **ST-1251**: rỗng lặp bao nhiêu lần cũng rỗng — trả ngay trước khi đổi/loop
            // (tránh treo `str.repeat("", i64::MAX)` và tránh cast `n as usize` trên wasm32).
            if s.is_empty() {
                return Ok(Value::Str(String::new()));
            }
            // Cap an toàn: 10^7 ký tự (như cap range) — tính bằng u128 để thông điệp giống
            // nhau trên 32-bit/64-bit, rồi mới đổi sang usize (khi đã chắc ≤ trần).
            let tong: u128 = (s.len() as u128).saturating_mul(n as u128);
            if tong > MAX_STR_BYTES as u128 {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({tong} byte > 10^7)"),
                    span,
                ));
            }
            let Ok(n) = usize::try_from(n) else {
                return Err(loi(format!("`{name}`: kết quả quá lớn"), span));
            };
            Ok(Value::Str(s.repeat(n)))
        }
        StdId::StrReplace => {
            let s = chuoi(name, &args[0], 0, span)?;
            let tu = chuoi(name, &args[1], 1, span)?;
            let den = chuoi(name, &args[2], 2, span)?;
            let lan = if tu.is_empty() {
                s.chars().count() + 1
            } else {
                s.match_indices(tu).count()
            };
            kiem_ket_thay(name, s, tu, den, lan, span)?;
            Ok(Value::Str(strreplace::replace(s, tu, den)))
        }
        // **VD-270 (replace-first)**: chỉ thay **lần đầu** (Rust `replacen(…, 1)`), cùng đơn vị
        // scalar Unicode với `str.replace`/`find`; `from` rỗng ⇒ chèn `to` một lần ở đầu;
        // không khớp ⇒ `s` nguyên vẹn. Lõi ở `stdlib/strreplace.rs`.
        StdId::StrReplaceFirst => {
            let s = chuoi(name, &args[0], 0, span)?;
            let tu = chuoi(name, &args[1], 1, span)?;
            let den = chuoi(name, &args[2], 2, span)?;
            let lan = usize::from(tu.is_empty() || s.contains(tu));
            kiem_ket_thay(name, s, tu, den, lan, span)?;
            Ok(Value::Str(strreplace::replace_first(s, tu, den)))
        }
        // **VD-270 (replace-last)**: chỉ thay **lần cuối** (Rust `rfind` + ghép), cùng đơn vị
        // scalar Unicode với `str.replace`/`replace_first`/`rfind`; `from` rỗng ⇒ nối `to`
        // một lần ở cuối; không khớp ⇒ `s` nguyên vẹn. Lõi ở `stdlib/strreplacelast.rs`.
        StdId::StrReplaceLast => {
            let s = chuoi(name, &args[0], 0, span)?;
            let tu = chuoi(name, &args[1], 1, span)?;
            let den = chuoi(name, &args[2], 2, span)?;
            let lan = usize::from(tu.is_empty() || s.contains(tu));
            kiem_ket_thay(name, s, tu, den, lan, span)?;
            Ok(Value::Str(strreplacelast::replace_last(s, tu, den)))
        }
        // **VD-270 (replace-n)**: thay tối đa `n` lần khớp **không chồng** đầu tiên (trái →
        // phải), đúng nghĩa Rust `replacen`; `n == 0` ⇒ `s` nguyên vẹn, `n` quá số lần ⇒ thay
        // tất cả; `from` rỗng ⇒ chèn tại mọi biên scalar theo `n`; `n < 0` ⇒ trap `VS0501`
        // (kiểm **trước** khi thay, cùng mẫu `str.splitn`/`str.repeat`). Lõi ở
        // `stdlib/strreplacen.rs`.
        StdId::StrReplaceN => {
            let s = chuoi(name, &args[0], 0, span)?;
            let tu = chuoi(name, &args[1], 1, span)?;
            let den = chuoi(name, &args[2], 2, span)?;
            let n = so(name, &args[3], 3, span)?;
            if n < 0 {
                return Err(loi(
                    format!("`{name}`: số lần `n` phải ≥ 0, được {n}"),
                    span,
                ));
            }
            // Trên nền 32-bit, `i64` vượt `usize` ⇒ coi như vô hạn (mọi lần khớp).
            let n = usize::try_from(n).unwrap_or(usize::MAX);
            let lan = s.match_indices(tu).take(n).count();
            kiem_ket_thay(name, s, tu, den, lan, span)?;
            Ok(Value::Str(strreplacen::replace_n(s, tu, den, n)))
        }
        // **VD-270 (parse-int)**: chuỗi thập phân **chặt** → `int?`; sai cú pháp/tràn ⇒ `None`.
        StdId::StrParseInt => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(strparse::goi(s))
        }
        // **ST-575 (VD-650)**: `parse_int_or` — cùng cú pháp chặt như `parse_int`;
        // sai/tràn ⇒ giá trị mặc định (không trap).
        StdId::StrParseIntOr => {
            let s = chuoi(name, &args[0], 0, span)?;
            let mac = so(name, &args[1], 1, span)?;
            Ok(Value::Int(strparse::parse_int(s).unwrap_or(mac)))
        }
        // **VD-270 (parse-float)**: cú pháp thập phân Rust (`f64::from_str`: dấu, `.5`/`5.`,
        // mũ) rồi **từ chối non-finite** (`inf`/`NaN`/tràn) ⇒ `None`; underflow `±0.0` vẫn
        // `Some`; sai cú pháp ⇒ `None`, không trap.
        StdId::StrParseFloat => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(strparsefloat::goi(s))
        }
        // **ST-579 (VD-651)**: `parse_float_or` — cùng lọc non-finite như `parse_float`;
        // sai cú pháp/non-finite ⇒ giá trị mặc định (không trap).
        StdId::StrParseFloatOr => {
            let s = chuoi(name, &args[0], 0, span)?;
            let Value::Float(mac) = &args[1] else {
                return Err(loi(format!("`{name}`: tham số 2 phải `float`"), span));
            };
            Ok(Value::Float(strparsefloat::parse_float(s).unwrap_or(*mac)))
        }
        // **Sóng 145 (VD-543)** — `parse_bool` chỉ đúng `true`/`false`; `to_fixed` trả
        // `Result` dữ liệu khi `n` ngoài `0..=17`, không trap.
        StdId::StrParseBool => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(strparsebool::goi(s))
        }
        // **ST-580 (VD-652)**: `parse_bool_or` — chỉ `true`/`false`; khác ⇒ mặc định.
        StdId::StrParseBoolOr => {
            let s = chuoi(name, &args[0], 0, span)?;
            let Value::Bool(mac) = &args[1] else {
                return Err(loi(format!("`{name}`: tham số 2 phải `bool`"), span));
            };
            Ok(Value::Bool(strparsebool::parse_bool(s).unwrap_or(*mac)))
        }
        // **Sóng 151 (VD-549)** — scalar Unicode; `from_chars` đòi đúng 1 scalar/phần tử.
        StdId::StrChars => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(strchars::goi(s))
        }
        StdId::StrFromChars => {
            let xs = danh_sach(name, &args[0], 0, span)?;
            let mut ds = Vec::with_capacity(xs.len());
            for (i, v) in xs.iter().enumerate() {
                let Value::Str(s) = v else {
                    return Ok(Value::err(Value::ban_ghi_error(
                        format!("`{name}`: phần tử {i} phải là `str`, được `{}`", v.show()),
                        None,
                    )));
                };
                ds.push(s.clone());
            }
            match strfromchars::from_chars(&ds) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(m) => Ok(Value::err(Value::ban_ghi_error(m, None))),
            }
        }
        StdId::StrToFixed => {
            let Value::Float(f) = &args[0] else {
                unreachable!("kiem_by_id đã kiểm float")
            };
            let n = so(name, &args[1], 1, span)?;
            match strtofixed::to_fixed(*f, n) {
                Ok(s) => Ok(Value::ok(Value::Str(s))),
                Err(m) => Ok(Value::err(Value::ban_ghi_error(m, None))),
            }
        }
        // **VD-270 (strfind)**: offset scalar Unicode; `find`/`rfind` ⇒ `int?`, `count` ⇒ `int`.
        StdId::StrFind | StdId::StrRfind | StdId::StrCount => {
            let s = chuoi(name, &args[0], 0, span)?;
            let needle = chuoi(name, &args[1], 1, span)?;
            Ok(strfind::goi(name, s, needle))
        }
        // **VD-270 (matches)**: **các chuỗi con** khớp `pat` theo đúng `str::matches` của Rust —
        // khớp **không chồng**, trái → phải, `pat` rỗng khớp tại mọi biên scalar; không trap;
        // lõi ở `stdlib/strmatches.rs`.
        StdId::StrMatches => strmatches::goi(name, args, span),
        // **VD-269**: đệm theo **scalar** Unicode; `fill` rỗng ⇒ trap; `center` dư bên phải.
        StdId::StrPadLeft | StdId::StrPadRight | StdId::StrCenter => {
            let s = chuoi(name, &args[0], 0, span)?;
            let rong = so(name, &args[1], 1, span)?;
            let fill = chuoi(name, &args[2], 2, span)?;
            Ok(Value::Str(strpad::dem(name, s, rong, fill, span)?))
        }
        // **ST-759a (VD-793)**: `str.escape_html` — thoát 5 ký tự `& < > " '` khi ghép HTML;
        // không phải sanitizer, không idempotent; văn bản không có ký tự đặc biệt ⇒ bản sao.
        StdId::StrEscapeHtml => {
            let s = chuoi(name, &args[0], 0, span)?;
            let out = stresc::escape_html(s);
            // **ST-1155**: escape mở rộng tối đa 6× (vd `&` → `&amp;`), nên kiểm trần sau khi tính.
            if out.len() > MAX_STR_BYTES {
                return Err(loi(
                    format!("`{name}`: kết quả quá lớn ({} byte > 10^7)", out.len()),
                    span,
                ));
            }
            Ok(Value::Str(out))
        }
        // **VD-270 (strlen)**: độ dài **byte UTF-8** (`str::len`), số **scalar Unicode**
        // (`chars().count()` — không phải grapheme), và rỗng. Không cấp phát.
        StdId::StrByteLen | StdId::StrCharCount | StdId::StrIsEmpty => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(strlen::goi(name, s))
        }
        // **VD-270 (str-is-ascii)**: `true` ⇔ **mọi byte** thuộc `0x00..=0x7F`; rỗng ⇒
        // `true`, scalar non-ASCII ⇒ `false`; không trap, O(độ dài byte). Lõi ở
        // `stdlib/strascii.rs`.
        StdId::StrIsAscii => {
            let s = chuoi(name, &args[0], 0, span)?;
            Ok(strascii::goi(s))
        }
        // **VD-270 (ascii-preds)**: bốn vị từ ASCII — `true` ⇔ `s` **không rỗng** và **mọi
        // scalar** là ASCII thuộc nhóm (`char::is_ascii_*`); rỗng ⇒ `false` (khác
        // `str.is_ascii("")` ⇒ `true`); không trap, O(số scalar). Lõi ở
        // `stdlib/strasciipreds.rs`.
        StdId::StrIsAsciiDigit => Ok(strasciipreds::goi(
            strasciipreds::Nhom::Digit,
            chuoi(name, &args[0], 0, span)?,
        )),
        StdId::StrIsAsciiAlphabetic => Ok(strasciipreds::goi(
            strasciipreds::Nhom::Alphabetic,
            chuoi(name, &args[0], 0, span)?,
        )),
        StdId::StrIsAsciiAlphanumeric => Ok(strasciipreds::goi(
            strasciipreds::Nhom::Alphanumeric,
            chuoi(name, &args[0], 0, span)?,
        )),
        StdId::StrIsAsciiWhitespace => Ok(strasciipreds::goi(
            strasciipreds::Nhom::Whitespace,
            chuoi(name, &args[0], 0, span)?,
        )),
        StdId::StrIsAlphabetic => Ok(strasciipreds::goi(
            strasciipreds::Nhom::UnicodeAlphabetic,
            chuoi(name, &args[0], 0, span)?,
        )),
        // **VD-270 (char-at)**: scalar Unicode thứ `i` (zero-based); âm/quá dài/rỗng ⇒ `None`.
        StdId::StrCharAt => strcharat::goi(name, args, span),
        // **ST-518a (VD-611)** — cắt chuỗi theo **scalar Unicode** (không theo byte), nửa mở
        // `[start, end)`; chỉ số âm tính từ cuối, clamp `0..=char_count`; `start >= end` ⇒ `""`.
        // Cùng chính sách với `bytes.slice`, **khác** `list.take/drop` (trap khi âm — VD-582).
        StdId::StrSlice => {
            let s = chuoi(name, &args[0], 0, span)?;
            let raw_start = so(name, &args[1], 1, span)?;
            let raw_end = so(name, &args[2], 2, span)?;
            // **ST-520a (VD-613)** — đường nhanh cho chỉ số không âm: quét `chars()` **một
            // lượt tới `end`**, không đếm cả chuỗi trước như bản cũ (tiền tố dừng sớm; hậu tố
            // một lượt thay vì `count()` + `skip`). Nhánh âm giữ `chuan_hoa_chi_so`.
            let (start, end) = if raw_start >= 0 && raw_end >= 0 {
                (
                    usize::try_from(raw_start).unwrap_or(usize::MAX),
                    usize::try_from(raw_end).unwrap_or(usize::MAX),
                )
            } else {
                let n = s.chars().count();
                (chuan_hoa_chi_so(raw_start, n), chuan_hoa_chi_so(raw_end, n))
            };
            if start >= end {
                return Ok(Value::Str(String::new()));
            }
            // **ST-522a (VD-615)** — fast-path ASCII: tiền tố tới `end` toàn byte ASCII thì mọi
            // scalar trong đó là 1 byte ⇒ chỉ số scalar = chỉ số byte, cắt `&str` một lần
            // (memcpy) thay vì giải mã từng `char`. Có byte `>= 0x80` ⇒ rơi về vòng dưới.
            let end_b = end.min(s.len());
            if s.as_bytes().get(..end_b).is_some_and(|b| b.is_ascii()) {
                let start_b = start.min(s.len());
                return Ok(Value::Str(s.get(start_b..end_b).unwrap_or("").to_string()));
            }
            // Cấp phát cận dưới: không vượt quá số byte còn lại sau `start` (với Unicode có
            // thể realloc nhỏ) và không vượt quá `end - start` scalar.
            let cap = s.len().saturating_sub(start).min(end.saturating_sub(start));
            let mut out = String::with_capacity(cap);
            for (i, ch) in s.chars().enumerate() {
                if i >= end {
                    break;
                }
                if i >= start {
                    out.push(ch);
                }
            }
            Ok(Value::Str(out))
        }
        // **VD-270 (is-blank)**: rỗng hoặc **mọi scalar** `char::is_whitespace` ⇒ `true`.
        StdId::StrIsBlank => Ok(strisblank::goi(chuoi(name, &args[0], 0, span)?)),
        _ => unreachable!("dispatch::str::goi chỉ nhận StdId::Str*"),
    }
}

#[cfg(test)]
mod tests_st1142 {
    use super::*;

    #[test]
    fn st1142_upper_lower_title_kiem_tran() {
        let exact = "a".repeat(MAX_STR_BYTES);
        assert!(goi(StdId::StrUpper, &[Value::Str(exact)], Span::new(0, 0)).is_ok());
        let over = "a".repeat(MAX_STR_BYTES + 1);
        let e = goi(StdId::StrUpper, &[Value::Str(over)], Span::new(0, 0)).unwrap_err();
        assert!(format!("{e:?}").contains("quá lớn"), "{e:?}");
        let mo = "ǰ".repeat(4_000_000);
        let e = goi(StdId::StrUpper, &[Value::Str(mo.clone())], Span::new(0, 0)).unwrap_err();
        assert!(format!("{e:?}").contains("quá lớn"), "{e:?}");
        let tieu_de = "ǰ ".repeat(3_000_000);
        let e = goi(StdId::StrTitle, &[Value::Str(tieu_de)], Span::new(0, 0)).unwrap_err();
        assert!(format!("{e:?}").contains("quá lớn"), "{e:?}");
        let ok = goi(
            StdId::StrLower,
            &[Value::Str("ABC".into())],
            Span::new(0, 0),
        )
        .unwrap();
        assert!(matches!(ok, Value::Str(ref s) if s == "abc"));
        // **ST-1155**: escape_html vượt trần byte (2.5M `<` → 10.000.004 byte) phải trả lỗi.
        let lon = "<".repeat(2_500_001);
        let e = goi(StdId::StrEscapeHtml, &[Value::Str(lon)], Span::new(0, 0)).unwrap_err();
        assert!(format!("{e:?}").contains("quá lớn"), "{e:?}");
        let vua = "<".repeat(2_500_000);
        assert!(goi(StdId::StrEscapeHtml, &[Value::Str(vua)], Span::new(0, 0)).is_ok());
    }
}

#[cfg(test)]
mod tests_st1245 {
    use super::*;

    #[test]
    fn st1245_from_chars_phan_tu_sai_kieu_la_err() {
        let v = goi(
            StdId::StrFromChars,
            &[Value::list(vec![Value::Str("a".into()), Value::Int(7)])],
            Span::default(),
        )
        .unwrap();
        match v {
            Value::Enum(e) if e.variant == "Err" => {
                let msg = e.args[0].show();
                assert!(
                    msg.contains("phần tử 1") && msg.contains("phải là `str`"),
                    "{msg}"
                );
            }
            other => panic!("cần Err dữ liệu, được {other:?}"),
        }
    }
}
