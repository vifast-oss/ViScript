// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test đỏ trước của ST-02b: `vis explain` phải chạy được (DoD "vis explain được").

use std::process::Command;

fn vis(args: &[&str]) -> (i32, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(args)
        .output()
        .expect("chạy được binary vis");
    let code = out.status.code().unwrap_or(-1);
    let mut text = String::from_utf8_lossy(&out.stdout).to_string();
    text.push_str(&String::from_utf8_lossy(&out.stderr));
    (code, text)
}

#[test]
fn explain_mot_ma_co_nghia() {
    let (code, text) = vis(&["explain", "VS0103"]);
    assert_eq!(code, 0, "explain mã có thật phải exit 0, được: {text}");
    assert!(text.contains("VS0103"), "{text}");
    assert!(
        text.contains("ký tự lạ"),
        "phải in nghĩa của VS0103: {text}"
    );
}

#[test]
fn explain_ma_la_thi_do() {
    let (code, text) = vis(&["explain", "VS9999"]);
    assert_eq!(code, 2, "mã lạ là lỗi dùng ⇒ exit 2 (VD-20): {text}");
    assert!(text.contains("không có mã"), "{text}");
}

#[test]
fn explain_khong_tham_so_thi_doi_cach_dung() {
    let (code, text) = vis(&["explain"]);
    assert_eq!(code, 2, "thiếu tham số phải exit 2: {text}");
    assert!(text.contains("dùng:"), "{text}");
}

#[test]
fn list_in_du_10_ma_cua_spec_lex() {
    let (code, text) = vis(&["explain", "--list"]);
    assert_eq!(code, 0, "{text}");
    for n in 101..=110u16 {
        let want = format!("VS{n:04}");
        assert!(text.contains(&want), "bảng thiếu {want}: {text}");
    }
}

#[test]
fn explain_lang_en_va_ja() {
    let (code, text) = vis(&["explain", "--lang", "en", "VS0101"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("unterminated string"), "{text}");
    let (code, text) = vis(&["explain", "--lang", "ja", "VS0202"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains("50pct") && text.contains("パーセント"),
        "{text}"
    );
}

#[test]
fn list_lang_in_du_ba_ngon_ngu_tung_ma() {
    for lang in ["vi", "en", "ja", "zh", "ko"] {
        let (code, text) = vis(&["explain", "--list", "--lang", lang]);
        assert_eq!(code, 0, "{text}");
        for n in 101..=110u16 {
            assert!(
                text.contains(&format!("VS{n:04}")),
                "bảng {lang} thiếu VS{n:04}"
            );
        }
        assert!(text.contains("VS0201") && text.contains("VS0202"), "{text}");
    }
    let (_, en) = vis(&["explain", "--list", "--lang", "en"]);
    assert!(en.contains("unterminated string"), "{en}");
    let (_, ja) = vis(&["explain", "--list", "--lang", "ja"]);
    assert!(ja.contains("文字列が閉じられていません"), "{ja}");
}

/// **ST-680 (VD-730)**: `VIS_LANG` là mặc định của `explain`; `--lang` thắng env; env lạ
/// bỏ qua (không làm hỏng CLI). Chỉ `explain`, không phải chẩn đoán runtime.
#[test]
fn vis_lang_lam_mac_dinh_cho_explain() {
    let chay_env = |env_lang: &str, args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_vis"))
            .env("VIS_LANG", env_lang)
            .args(args)
            .output()
            .expect("chạy được binary vis");
        (
            out.status.code().unwrap_or(-1),
            format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        )
    };
    let (code, text) = chay_env("ja", &["explain", "VS0202"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains("パーセント"),
        "VIS_LANG=ja phải in tiếng Nhật: {text}"
    );
    let (code, text) = chay_env("ja", &["explain", "--lang", "vi", "VS0101"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains("chuỗi chưa đóng"),
        "`--lang vi` phải thắng VIS_LANG=ja: {text}"
    );
    let (code, text) = chay_env("khong-co", &["explain", "VS0101"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains("chuỗi chưa đóng"),
        "VIS_LANG lạ phải rơi về vi: {text}"
    );
}

#[test]
fn explain_lang_sai_hoac_thieu_gia_tri_la_loi_dung() {
    let (code, _) = vis(&["explain", "--lang", "fr", "VS0101"]);
    assert_eq!(code, 2, "ngôn ngữ lạ là lỗi dùng");
    let (code, _) = vis(&["explain", "VS0101", "--lang"]);
    assert_eq!(code, 2, "thiếu giá trị --lang là lỗi dùng");
}

#[test]
fn explain_so_ten_03xx() {
    // ST-11 (VD-42/VD-44 #7): `vis explain` phải tra được **sổ thứ ba** (tên).
    let (code, text) = vis(&["explain", "VS0302"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("VS0302"), "{text}");
    assert!(text.contains("khai báo trùng"), "{text}");
    let (code, text) = vis(&["explain", "--lang", "en", "VS0301"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("name does not exist"), "{text}");
    // `--list` phủ cả 3 sổ; `VS0412` (sổ kiểu) chưa cấp ở ST-11 ⇒ không có trong danh sách.
    let (code, text) = vis(&["explain", "--list"]);
    assert_eq!(code, 0, "{text}");
    for want in ["VS0301", "VS0302"] {
        assert!(text.contains(want), "--list thiếu {want}: {text}");
    }
    // Sửa kỳ vọng cũ kèm lý do: ST-12 cấp `04xx`, ST-13 cấp `05xx`, **ST-18 cấp `06xx`** ⇒
    // `VS0501`/`VS0601` nay có trong danh sách + `explain` exit 0; mã **chưa** cấp là `VS0701`.
    assert!(text.contains("VS0412"), "ST-12 cấp 04xx: {text}");
    assert!(text.contains("VS0501"), "ST-13 cấp 05xx: {text}");
    assert!(text.contains("VS0601"), "ST-18 cấp 06xx: {text}");
    // **SỬA KÈM LÝ DO (ST-25)**: `07xx` đã cấp (module) ⇒ `VS0701` exit 0; mã **chưa** cấp là `VS0801`.
    let (code, text) = vis(&["explain", "VS0701"]);
    assert_eq!(code, 0, "ST-25 đã cấp 07xx: {text}");
    assert!(text.contains("VS0701"), "{text}");
    let (code, _) = vis(&["explain", "VS0801"]);
    assert_eq!(code, 2, "mã chưa cấp (08xx) phải exit 2");
}

#[test]
fn explain_so_kieu_04xx() {
    // ST-12 (VD-42): sổ thứ tư; `04xx` cấp đủ 4 mã.
    // **Sửa kỳ vọng cũ kèm lý do**: ST-13 đã cấp sổ runtime `05xx` ⇒ `VS0501` nay exit 0, không phải 2.
    for (ma, tu) in [
        ("VS0401", "đối số"),
        ("VS0402", "xét hết"),
        ("VS0403", "không tồn tại"),
        ("VS0412", "không khớp"),
    ] {
        let (code, text) = vis(&["explain", ma]);
        assert_eq!(code, 0, "{ma}: {text}");
        assert!(text.contains(ma) && text.contains(tu), "{ma}: {text}");
    }
    let (code, text) = vis(&["explain", "--lang", "en", "VS0412"]);
    assert_eq!(code, 0);
    assert!(text.contains("type mismatch"), "{text}");
    let (code, text) = vis(&["explain", "--list"]);
    assert_eq!(code, 0);
    for want in ["VS0301", "VS0412", "VS0402"] {
        assert!(text.contains(want), "--list thiếu {want}");
    }
    let (code, _) = vis(&["explain", "VS0501"]);
    assert_eq!(code, 0, "ST-13 đã cấp 05xx");
    // **SỬA KÈM LÝ DO (ST-18)**: `06xx` đã cấp ⇒ `VS0601` exit 0; mã chưa cấp là `VS0701`.
    let (code, _) = vis(&["explain", "VS0601"]);
    assert_eq!(code, 0, "ST-18 đã cấp 06xx");
    // **SỬA KÈM LÝ DO (ST-25)**: `07xx` đã cấp cho module ⇒ exit 0; `08xx` chưa cấp.
    let (code, _) = vis(&["explain", "VS0701"]);
    assert_eq!(code, 0, "ST-25 đã cấp 07xx");
    let (code, _) = vis(&["explain", "VS0801"]);
    assert_eq!(code, 2, "08xx chưa cấp");
}

#[test]
fn explain_so_runtime_05xx() {
    // ST-13 (VD-42): sổ thứ năm; đủ 3 mã.
    for (ma, tu) in [
        ("VS0501", "runtime"),
        ("VS0502", "cho 0"),
        ("VS0503", "ngoài phạm vi"),
    ] {
        let (code, text) = vis(&["explain", ma]);
        assert_eq!(code, 0, "{ma}: {text}");
        assert!(text.contains(ma) && text.contains(tu), "{ma}: {text}");
    }
    let (code, text) = vis(&["explain", "--lang", "ja", "VS0503"]);
    assert_eq!(code, 0);
    assert!(text.contains("範囲外"), "{text}");
}

/// **Sóng 165 (VD-563)** — `explain VS0204` phải khớp emitter: `const` **luôn** cần kiểu, kể cả
/// literal; câu cũ "khi vế phải không phải literal" đã lỗi thời (ST-315d).
#[test]
fn explain_vs0204_khop_emitter_moi_ngon_ngu() {
    let (c, vi) = vis(&["explain", "VS0204"]);
    assert_eq!(c, 0, "{vi}");
    assert!(vi.contains("cần ghi kiểu tường minh"), "{vi}");
    assert!(!vi.contains("không phải literal"), "{vi}");

    let (c, en) = vis(&["explain", "--lang", "en", "VS0204"]);
    assert_eq!(c, 0, "{en}");
    assert!(en.contains("explicit type annotation"), "{en}");

    let (c, ja) = vis(&["explain", "--lang", "ja", "VS0204"]);
    assert_eq!(c, 0, "{ja}");
    assert!(ja.contains("型注釈"), "{ja}");
}

/// **ST-631 (VD-697)**: `--lang all` in cùng một mã bằng vi/en/ja (3 dòng); mặc định vẫn
/// đúng một dòng tiếng Việt; `--list --lang all` chia năm khối 59 dòng; `--json` từ chối.
#[test]
fn explain_lang_all_ba_ngon_ngu() {
    let (code, text) = vis(&["explain", "VS0301", "--lang", "all"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("tên không tồn tại"), "{text}");
    assert!(text.contains("name does not exist"), "{text}");
    assert!(text.contains("名前が見つかりません"), "{text}");
    assert!(text.contains("名称不存在"), "{text}");
    assert!(text.contains("이름이 존재하지 않습니다"), "{text}");
    assert_eq!(text.trim_end().lines().count(), 5, "{text:?}");

    let (code, vi) = vis(&["explain", "VS0301"]);
    assert_eq!(code, 0, "{vi}");
    assert_eq!(vi.trim_end().lines().count(), 1, "{vi:?}");
    assert!(!vi.contains("name does not exist"), "{vi}");

    let (code, list) = vis(&["explain", "--list", "--lang", "all"]);
    assert_eq!(code, 0, "{list}");
    assert_eq!(list.trim_end().lines().count(), 5 * 59 + 5 + 4, "{list}");

    let (code, err) = vis(&["explain", "VS0301", "--lang", "all", "--json"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("--lang all"), "{err}");
}

/// **ST-770a (VD-804)** — `--long`: nguyên nhân + cách sửa 3 ngôn ngữ; JSON thêm
/// `cause`/`fix`; mã chưa có mô tả dài thì chỉ có câu ngắn; `--long --list` là lỗi dùng.
#[test]
fn explain_long_co_nguyen_nhan_va_cach_sua() {
    let (code, text) = vis(&["explain", "--long", "VS0301"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.contains("Nguyên nhân:") && text.contains("Cách sửa:"),
        "{text}"
    );
    let (code, en) = vis(&["explain", "--long", "--lang", "en", "VS0301"]);
    assert_eq!(code, 0, "{en}");
    assert!(en.contains("Cause:") && en.contains("Fix:"), "{en}");
    let (code, ja) = vis(&["explain", "--long", "--lang", "ja", "VS0301"]);
    assert_eq!(code, 0, "{ja}");
    assert!(ja.contains("原因:") && ja.contains("修正:"), "{ja}");
    let (code, js) = vis(&["explain", "--long", "--json", "VS0301"]);
    assert_eq!(code, 0, "{js}");
    assert!(js.contains("\"cause\"") && js.contains("\"fix\""), "{js}");
    // **ST-787**: mọi mã trong sổ đều có mô tả dài; mã **ngoài sổ** bị từ chối (exit 2).
    let (code, err) = vis(&["explain", "--long", "--json", "VS9999"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("VS9999"), "{err}");
    let (code, _) = vis(&["explain", "--long", "--list"]);
    assert_eq!(code, 2);
}

/// **ST-771 (VD-805) / ST-787** — `--long` phủ **59 mã**: mọi mã trong sổ phải in được
/// `Nguyên nhân`/`Cách sửa`; JSON có `cause`/`fix`; mã ngoài sổ vẫn chỉ câu ngắn.
#[test]
fn explain_long_phu_du_59_ma() {
    for ma in [
        "VS0101", "VS0102", "VS0103", "VS0104", "VS0105", "VS0106", "VS0107", "VS0108", "VS0109",
        "VS0110", "VS0201", "VS0202", "VS0203", "VS0204", "VS0206", "VS0207", "VS0208", "VS0211",
        "VS0301", "VS0302", "VS0303", "VS0304", "VS0401", "VS0402", "VS0403", "VS0405", "VS0412",
        "VS0413", "VS0414", "VS0415", "VS0416", "VS0417", "VS0418", "VS0501", "VS0502", "VS0503",
        "VS0504", "VS0505", "VS0506", "VS0507", "VS0508", "VS0509", "VS0510", "VS0511", "VS0512",
        "VS0601", "VS0602", "VS0603", "VS0604", "VS0605", "VS0606", "VS0701", "VS0702", "VS0703",
        "VS0704", "VS0705", "VS0706", "VS0707", "VS0708",
    ] {
        let (code, text) = vis(&["explain", "--long", ma]);
        assert_eq!(code, 0, "{ma}: {text}");
        assert!(text.contains("Nguyên nhân:"), "{ma}: {text}");
        assert!(text.contains("Cách sửa:"), "{ma}: {text}");
        let (code, js) = vis(&["explain", "--long", "--json", ma]);
        assert_eq!(code, 0, "{ma}: {js}");
        assert!(js.contains("\"cause\""), "{ma}: {js}");
        assert!(js.contains("\"fix\""), "{ma}: {js}");
        // Năm ngôn ngữ đều có cause/fix (cùng độ phủ).
        for (lang, label) in [
            ("vi", "Nguyên nhân:"),
            ("en", "Cause:"),
            ("ja", "原因:"),
            ("zh", "原因:"),
            ("ko", "원인:"),
        ] {
            let (code, t) = vis(&["explain", "--long", "--lang", lang, ma]);
            assert_eq!(code, 0, "{ma}/{lang}: {t}");
            assert!(t.contains(label), "{ma}/{lang}: {t}");
        }
    }
    let (code, err) = vis(&["explain", "--long", "VS9999"]);
    assert_eq!(code, 2, "{err}");
    assert!(err.contains("VS9999"), "{err}");
}

/// **ST-773a (VD-807)** — `--search <từ khoá>` tìm theo câu mô tả cả vi/en/ja;
/// không khớp ⇒ exit 0 và không in gì; `--search` không đi với mã/`--list`/`--long`;
/// `--json` trả `{"codes":[…]}`; `--lang all` chia ba khối.
#[test]
fn explain_search_theo_tu_khoa() {
    let (code, text) = vis(&["explain", "--search", "chia"]);
    assert_eq!(code, 0, "{text}");
    assert!(text.contains("VS0502"), "{text}");
    let (code, en) = vis(&["explain", "--search", "division", "--lang", "en"]);
    assert_eq!(code, 0, "{en}");
    assert!(
        en.contains("VS0502") && en.contains("division or remainder"),
        "{en}"
    );
    let (code, js) = vis(&["explain", "--search", "chia", "--json"]);
    assert_eq!(code, 0, "{js}");
    assert!(
        js.starts_with("{\"codes\":[") && js.contains("VS0502"),
        "{js}"
    );
    let (code, all) = vis(&["explain", "--search", "chia", "--lang", "all"]);
    assert_eq!(code, 0, "{all}");
    assert!(
        all.contains("# vi")
            && all.contains("# en")
            && all.contains("# ja")
            && all.contains("# zh")
            && all.contains("# ko"),
        "{all}"
    );
    assert_eq!(
        all.matches("VS0502").count(),
        5,
        "mỗi ngôn ngữ đúng một dòng VS0502: {all}"
    );
    let (code, none_all) = vis(&["explain", "--search", "zzzz-khong-co", "--lang", "all"]);
    assert_eq!(code, 0, "{none_all}");
    assert!(
        none_all.is_empty(),
        "không khớp thì không in cả header: {none_all}"
    );
    let (code, ma) = vis(&["explain", "--search", "VS0502"]);
    assert_eq!(code, 0, "tìm theo mã: {ma}");
    assert!(ma.contains("VS0502"), "{ma}");
    let (code, hoa) = vis(&["explain", "--search", "CHIA"]);
    assert_eq!(code, 0, "không phân biệt hoa/thường: {hoa}");
    assert!(hoa.contains("VS0502"), "{hoa}");
    let (code, js0) = vis(&["explain", "--search", "zzzz-khong-co", "--json"]);
    assert_eq!(code, 0, "{js0}");
    assert_eq!(js0.trim(), "{\"codes\":[]}", "{js0}");
    let (code, none) = vis(&["explain", "--search", "zzzz-khong-co"]);
    assert_eq!(code, 0, "không khớp vẫn exit 0: {none}");
    assert!(none.is_empty(), "{none}");
    let (code, _) = vis(&["explain", "--search"]);
    assert_eq!(code, 2);
    let (code, _) = vis(&["explain", "--search", ""]);
    assert_eq!(code, 2);
    let (code, _) = vis(&["explain", "--search", "chia", "--list"]);
    assert_eq!(code, 2);
    let (code, _) = vis(&["explain", "--search", "chia", "VS0502"]);
    assert_eq!(code, 2);
    // **ST-1316 (VD-958)**: nhiều từ khoá là AND.
    let (code, multi) = vis(&["explain", "--search", "chia 0"]);
    assert_eq!(code, 0, "{multi}");
    assert!(multi.contains("VS0502"), "thiếu VS0502: {multi}");
    let (code, and_empty) = vis(&["explain", "--search", "chia zzzz-khong-co"]);
    assert_eq!(code, 0, "{and_empty}");
    assert!(
        and_empty.is_empty(),
        "AND không khớp phải rỗng: {and_empty}"
    );
    let (code, and_json) = vis(&["explain", "--search", "chia zzzz-khong-co", "--json"]);
    assert_eq!(code, 0, "{and_json}");
    assert_eq!(and_json.trim(), "{\"codes\":[]}", "{and_json}");
    let (code, nhieu) = vis(&["explain", "--search", "  chia   0  "]);
    assert_eq!(code, 0, "{nhieu}");
    assert!(nhieu.contains("VS0502"), "bỏ khoảng trắng thừa: {nhieu}");
    // **ST-1318 (VD-959)**: tìm được theo mô tả dài `cause`/`fix` (không có trong câu ngắn).
    let (code, long_fix) = vis(&["explain", "--search", "mẫu số"]);
    assert_eq!(code, 0, "{long_fix}");
    assert!(
        long_fix.contains("VS0502"),
        "thiếu VS0502 từ long_help: {long_fix}"
    );
    let (code, long_cause) = vis(&["explain", "--search", "hai nhánh"]);
    assert_eq!(code, 0, "{long_cause}");
    assert!(
        long_cause.contains("VS0412"),
        "thiếu VS0412 từ cause: {long_cause}"
    );
    let (code, long_en) = vis(&["explain", "--search", "divisor", "--lang", "en"]);
    assert_eq!(code, 0, "{long_en}");
    assert!(long_en.contains("VS0502"), "thiếu long_help en: {long_en}");
}

/// **ST-796** — `[diagnostics] lang` trong `vis.toml` là mặc định của `explain`; `VIS_LANG`
/// và `--lang` thắng; tệp lạ/không có ⇒ `vi`.
#[test]
fn explain_doc_toml_lang() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let d = std::env::temp_dir().join(format!(
        "vis-explain-toml-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|x| x.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .expect("ghi vis.toml");
    let chay = |extra: &[&str], env_lang: Option<&str>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.current_dir(&d)
            .env_remove("VIS_LANG")
            .args(["explain", "--long"])
            .args(extra)
            .arg("VS0204");
        if let Some(e) = env_lang {
            c.env("VIS_LANG", e);
        }
        let o = c.output().expect("chạy vis explain");
        (
            o.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&o.stdout).to_string(),
        )
    };
    let (c, en) = chay(&[], None);
    assert_eq!(c, 0, "{en}");
    assert!(en.contains("omits the type"), "vis.toml lang=en: {en}");
    let (c, ja) = chay(&[], Some("ja"));
    assert_eq!(c, 0, "{ja}");
    assert!(ja.contains("型"), "VIS_LANG=ja phải thắng vis.toml: {ja}");
    let (c, vi) = chay(&["--lang", "vi"], None);
    assert_eq!(c, 0, "{vi}");
    assert!(
        vi.contains("thiếu kiểu"),
        "--lang vi phải thắng vis.toml: {vi}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn explain_list_tu_choi_ma_thua() {
    let (code, text) = vis(&["explain", "--list", "VS0101"]);
    assert_eq!(code, 2, "mã thừa với --list phải exit 2: {text}");
    assert!(text.contains("chỉ đi một mình"), "{text}");
    let (ok_code, _) = vis(&["explain", "--list"]);
    assert_eq!(ok_code, 0);
}
