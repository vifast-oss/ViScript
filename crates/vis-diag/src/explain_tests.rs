// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test cho bảng `long_help` (`explain.rs`) — tách khỏi `explain.rs` để giữ R1-mềm < 1.000 dòng.

use crate::books::all_codes;
use crate::codes::Lang;
use crate::explain::long_help;

/// **ST-1182** — mọi mã trong sổ có câu ngắn 5 ngôn ngữ không rỗng; `zh`/`ja`/`ko` không
/// trùng fallback `en`.
#[test]
fn message_ngan_phu_du_moi_ma_nam_ngon_ngu() {
    let ma: Vec<_> = all_codes().collect();
    assert!(!ma.is_empty());
    for c in ma {
        let e = c.message(Lang::En).to_string();
        assert!(!e.is_empty(), "{} EN rỗng", c.short);
        for lang in [Lang::Vi, Lang::Ja, Lang::Zh, Lang::Ko] {
            let m = c.message(lang);
            assert!(!m.is_empty(), "{} {lang:?} rỗng", c.short);
            if lang != Lang::Vi {
                assert_ne!(m, e, "{} {lang:?} trùng EN", c.short);
            }
        }
    }
}

/// **ST-787 / ST-870** — mọi mã trong sổ có **đủ** `cause`/`fix` ở cả 5 ngôn ngữ; thêm mã mới
/// mà quên mô tả dài sẽ đỏ ở đây (đếm động theo `all_codes`, không viết cứng số). `zh`/`ko`
/// phải bản địa, không trùng fallback `en`.
#[test]
fn long_help_phu_du_moi_ma_nam_ngon_ngu() {
    let ma: Vec<_> = all_codes().collect();
    assert!(!ma.is_empty());
    for c in ma {
        for lang in [Lang::Vi, Lang::En, Lang::Ja, Lang::Zh, Lang::Ko] {
            let h = long_help(c.short, lang)
                .unwrap_or_else(|| panic!("{} thiếu long_help {lang:?}", c.short));
            assert!(!h.cause.is_empty(), "{} {lang:?}", c.short);
            assert!(!h.fix.is_empty(), "{} {lang:?}", c.short);
            if matches!(lang, Lang::Zh | Lang::Ko) {
                let en = long_help(c.short, Lang::En).expect("en long_help");
                assert_ne!(h.cause, en.cause, "{} {lang:?} cause trùng EN", c.short);
                assert_ne!(h.fix, en.fix, "{} {lang:?} fix trùng EN", c.short);
            }
        }
    }
}
