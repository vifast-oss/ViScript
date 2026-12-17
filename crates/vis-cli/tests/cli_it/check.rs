// SPDX-License-Identifier: MIT OR Apache-2.0
//! TAP của `vis check` — ST-08 (runner chỉ **kiểm cú pháp**, chưa interpreter).
//!
//! Đây là test **đỏ trước** (D2-05): viết khi `vis check` chưa có ⇒ mọi ca đỏ vì binary chỉ in usage.
//!
//! Giao diện chốt (để ST-09 dùng lại): `vis check <tệp…>` in TAP 13; mỗi tệp `ok`/`not ok`; dưới
//! `not ok` **đúng một** dòng `# VSxxxx <dòng>:<cột> <thông điệp>` (lọc tầng theo VD-38 mục 8);
//! thoát 0 sạch / 1 có tệp hỏng / 2 dùng sai. `.vish` (chế độ lệnh) từ **ST-06** được kiểm bình
//! thường bằng CmdCST — không còn `Bail out!`.

use std::path::PathBuf;
use std::process::{Command, Output};

fn fixture_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../test/check")
}

fn fx(name: &str) -> String {
    fixture_dir().join(name).to_string_lossy().into_owned()
}

/// Chạy `vis check <args…>` (luôn thêm tiểu lệnh `check`).
fn run(args: &[String]) -> Output {
    let mut all = vec!["check".to_string()];
    all.extend(args.iter().cloned());
    Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(all)
        .output()
        .expect("phải chạy được binary `vis`")
}

/// ST-28: cổng "khối mã trong tài liệu **parse** được" (QD §7.4) chạy `--syntax` — `vis check`
/// mặc định nay kiểm **cả kiểu** (đồng bộ `vis run`).
fn run_syntax(files: &[String]) -> Output {
    let mut all = vec!["check".to_string(), "--syntax".to_string()];
    all.extend(files.iter().cloned());
    Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(all)
        .output()
        .expect("phải chạy được binary `vis`")
}

fn run_strs(args: &[&str]) -> Output {
    let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    run(&owned)
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).into_owned()
}

fn lines(o: &Output) -> Vec<String> {
    stdout(o).lines().map(str::to_string).collect()
}

/// **ST-792** — `[diagnostics] lang` trong `vis.toml` là mặc định cấp dự án cho `cause`/`fix`;
/// `VIS_LANG` và `--lang` thắng; giá trị lạ bị parser từ chối ⇒ check rơi về `vi`.
#[test]
fn check_with_help_vis_toml_lang() {
    use std::process::Command;
    let d = tmp_dir("withhelp-toml");
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .expect("ghi vis.toml");
    let p = d.join("a.vis");
    std::fs::write(&p, "const A = 1\n").expect("ghi");
    let chay = |extra: &[&str], env_lang: Option<&str>| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.env_remove("VIS_LANG")
            .args(["check", "--json", "--with-help"])
            .args(extra)
            .arg(&p);
        if let Some(e) = env_lang {
            c.env("VIS_LANG", e);
        }
        c.output().expect("chạy vis")
    };
    let en = chay(&[], None);
    assert_eq!(en.status.code(), Some(1), "{}", stderr(&en));
    assert!(
        stdout(&en).contains("omits the type"),
        "vis.toml [diagnostics] lang=en phải có cause tiếng Anh: {}",
        stdout(&en)
    );
    let ja = chay(&[], Some("ja"));
    assert!(
        stdout(&ja).contains("型"),
        "VIS_LANG=ja phải thắng vis.toml: {}",
        stdout(&ja)
    );
    let vi = chay(&["--lang", "vi"], None);
    assert!(
        stdout(&vi).contains("thiếu kiểu"),
        "`--lang vi` phải thắng vis.toml: {}",
        stdout(&vi)
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// Kiểm một dòng chẩn đoán TAP: `# VSxxxx <dòng>:<cột> <thông điệp>`.
fn assert_chan_doan(line: &str) {
    assert!(
        line.starts_with("# VS"),
        "dòng dưới `not ok` phải là chẩn đoán `# VS…`: {line:?}"
    );
    let rest = line.trim_start_matches("# ");
    let parts: Vec<&str> = rest.splitn(3, ' ').collect();
    assert_eq!(
        parts.len(),
        3,
        "chẩn đoán phải là `<mã> <dòng>:<cột> <thông điệp>`: {line:?}"
    );
    let ma = parts[0];
    assert!(
        ma.len() == 6 && ma.starts_with("VS") && ma.chars().skip(2).all(|c| c.is_ascii_digit()),
        "mã phải là `VS` + đúng 4 chữ số: {line:?}"
    );
    let (l, c) = parts[1]
        .split_once(':')
        .unwrap_or_else(|| panic!("vị trí phải là <dòng>:<cột>: {line:?}"));
    assert!(
        l.parse::<u32>().is_ok() && c.parse::<u32>().is_ok(),
        "dòng/cột phải là số: {line:?}"
    );
    assert!(!parts[2].is_empty(), "thông điệp không được rỗng: {line:?}");
}

#[test]
fn tap_sach_cau_truc_va_exit_0() {
    let files = [
        fx("ok_basic.vis"),
        fx("ok_match.vis"),
        fx("ok_pipeline.vis"),
    ];
    let o = run(&files);
    assert_eq!(
        o.status.code(),
        Some(0),
        "mọi tệp sạch ⇒ exit 0; stdout={}",
        stdout(&o)
    );
    let ls = lines(&o);
    assert_eq!(ls[0], "TAP version 13");
    assert_eq!(ls[1], "1..3");
    for (i, f) in files.iter().enumerate() {
        assert_eq!(ls[2 + i], format!("ok {} - {}", i + 1, f));
    }
    assert_eq!(ls.len(), 5, "TAP sạch chỉ có version + 1..N + N dòng ok");
    assert!(!stdout(&o).contains("not ok"));
}

#[test]
fn not_ok_co_dung_mot_dong_chan_doan_moi_tep() {
    let files = [
        fx("bad_syntax_thieu_ve.vis"),
        fx("bad_syntax_tham_so.vis"),
        fx("bad_lex_chuoi.vis"),
    ];
    let o = run(&files);
    assert_eq!(o.status.code(), Some(1), "có tệp hỏng ⇒ exit 1");
    let ls = lines(&o);
    assert_eq!(ls[0], "TAP version 13");
    assert_eq!(ls[1], "1..3");

    // Mỗi `not ok` theo sau đúng một dòng chẩn đoán, và mỗi tệp chỉ một dòng `# VS…`.
    let mut not_ok = 0usize;
    let mut i = 2usize;
    while i < ls.len() {
        if ls[i].starts_with("not ok ") {
            not_ok += 1;
            assert!(
                i + 1 < ls.len(),
                "`not ok` phải có dòng chẩn đoán ngay dưới: {:?}",
                ls[i]
            );
            assert_chan_doan(&ls[i + 1]);
            i += 2;
        } else {
            assert!(ls[i].starts_with("ok "), "dòng TAP lạ: {:?}", ls[i]);
            i += 1;
        }
    }
    assert_eq!(not_ok, 3);
    assert_eq!(
        ls.iter().filter(|l| l.starts_with("# VS")).count(),
        3,
        "mỗi tệp đúng **1** chẩn đoán (lọc tầng VD-38 mục 8)"
    );
    let out = stdout(&o);
    assert!(
        out.contains("# VS0101"),
        "tệp lỗi từ vựng phải báo VS0101 (không bị VS0201 che): {out}"
    );
    assert!(out.contains("# VS0201"), "tệp lỗi cú pháp phải báo VS0201");
}

#[test]
fn thu_tu_tep_dung_theo_tham_so_truyen_vao() {
    let files = [fx("bad_syntax_thieu_ve.vis"), fx("ok_basic.vis")];
    let o = run(&files);
    assert_eq!(o.status.code(), Some(1));
    let ls = lines(&o);
    assert_eq!(ls[1], "1..2");
    assert!(
        ls[2].starts_with("not ok 1 - "),
        "tệp 1 (hỏng) phải là `not ok 1`: {:?}",
        ls[2]
    );
    assert_eq!(ls[4], format!("ok 2 - {}", files[1]));
}

#[test]
fn vish_duoc_kiem_bang_cmdcst() {
    // ST-06: `.vish` kiểm bằng `Mode::Command` — ca **chỉ đúng ở chế độ lệnh** phải `ok`, tệp lỗi
    // phải `not ok` + đúng 1 chẩn đoán.
    // **SỬA KÈM LÝ DO (ST-18)**: từ ST-18 `vis check *.vish` **hạ thật** (`cmd_lower`) rồi kiểm kiểu,
    // nên ca cũ `cmd_ok.vish` (dùng `^git`, `ls`, `grep` — **ngoài bảng chữ ký VS0**) nay đúng là
    // `not ok` với `VS0601`/`VS0604`; ca "hợp lệ" mới là `cmd_vs0_ok.vish` chỉ dùng lệnh VS0.
    let ok = fx("cmd_vs0_ok.vish");
    let o = run_strs(&[&ok]);
    assert_eq!(o.status.code(), Some(0), "tệp .vish hợp lệ ⇒ exit 0");
    let out = stdout(&o);
    assert_eq!(out.lines().nth(1), Some("1..1"));
    assert!(
        out.contains(&format!("ok 1 - {ok}")),
        "phải `ok` thật (CmdCST): {out}"
    );
    assert!(!out.contains("Bail out!"), "không còn bail out: {out}");

    // Ca cũ (lệnh ngoài bảng VS0) — vẫn **không** Bail out, mà `not ok` + đúng 1 chẩn đoán `VS06xx`.
    let cu = fx("cmd_ok.vish");
    let o = run_strs(&[&cu]);
    assert_eq!(o.status.code(), Some(1), "lệnh ngoài bảng VS0 ⇒ exit 1");
    let out = stdout(&o);
    assert!(!out.contains("Bail out!"), "không còn bail out: {out}");

    let bad = fx("cmd_bad.vish");
    let o = run_strs(&[&bad]);
    assert_eq!(o.status.code(), Some(1), "tệp .vish lỗi ⇒ exit 1");
    let ls = lines(&o);
    assert!(ls[2].starts_with("not ok 1 - "), "{ls:?}");
    assert_chan_doan(&ls[3]);
    assert_eq!(
        ls.iter().filter(|l| l.starts_with("# VS")).count(),
        1,
        "đúng 1 chẩn đoán: {ls:?}"
    );
}

#[test]
fn hai_khoi_vish_session_qua_cli_deu_ok() {
    // DoD ST-06: 2 khối ```vish-session của tài liệu (trích tự động) phải `vis check` xanh.
    let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/ViScript-thiet-ke.md");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()));
    let mut bodies = Vec::new();
    let mut it = text.lines();
    while let Some(line) = it.next() {
        if line.trim_end() == "```vish-session" {
            let mut body = String::new();
            for l in it.by_ref() {
                if l.trim_end() == "```" {
                    break;
                }
                body.push_str(l);
                body.push('\n');
            }
            bodies.push(body);
        }
    }
    assert_eq!(bodies.len(), 2, "tài liệu phải có 2 khối vish-session");
    let dir = std::env::temp_dir().join(format!("vis-check-vish-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("thư mục tạm");
    let mut files = Vec::new();
    for (i, b) in bodies.iter().enumerate() {
        let p = dir.join(format!("s{i}.vish"));
        std::fs::write(&p, b).expect("ghi khối");
        files.push(p.to_string_lossy().into_owned());
    }
    // **SỬA KÈM LÝ DO (ST-37)**: hai khối ```vish-session của tài liệu dùng lệnh **VS1** (`ls`,
    // `where`, `sort_by`, `each`, …). Từ VS1c các lệnh **lạ** là **chương trình ngoài** (§9.3) và khe
    // ống nay chọn theo **khả năng nhận** (VD-69) ⇒ `vis check` **không còn** chẩn đoán cho hai khối
    // này: TAP đủ 2 dòng, **2 ok**, exit 0. Bất biến giữ nguyên: `vis check` chạy **hết** hai tệp,
    // không Bail out, không im lặng bỏ tệp.
    let o = run(&files);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(0), "khối dùng lệnh ngoài VS0: {out}");
    assert_eq!(lines(&o)[1], "1..2");
    assert_eq!(out.matches("ok ").count(), 2, "{out}");
    assert_eq!(out.matches("not ok ").count(), 0, "{out}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn thieu_tham_so_la_dung_sai_thoat_2() {
    let o = run_strs(&[]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("dùng: vis check"),
        "usage phải ra stderr: {:?}",
        stderr(&o)
    );
    assert_eq!(stdout(&o), "", "không in TAP khi dùng sai");
}

#[test]
fn co_la_la_dung_sai_thoat_2() {
    let o = run_strs(&["--json"]);
    assert_eq!(o.status.code(), Some(2));
    assert!(
        stderr(&o).contains("dùng: vis check"),
        "usage phải ra stderr: {:?}",
        stderr(&o)
    );
}

#[test]
fn khong_doc_duoc_tep_la_not_ok() {
    let missing = fixture_dir()
        .join("khong_ton_tai.vis")
        .to_string_lossy()
        .into_owned();
    let o = run_strs(&[&missing]);
    assert_eq!(o.status.code(), Some(1));
    let ls = lines(&o);
    assert!(ls[2].starts_with("not ok 1 - "));
    assert!(
        ls[3].starts_with("# không đọc được:"),
        "dưới `not ok` phải là lý do không đọc được: {:?}",
        ls[3]
    );
}

/// Trích **tự động** mọi khối ```vis từ tài liệu (kèm dòng bắt đầu) — không chép tay.
fn doc_blocks() -> (usize, Vec<(usize, String)>) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/ViScript-thiet-ke.md");
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("đọc {}: {e}", path.display()));
    let mut total = 0usize;
    let mut blocks = Vec::new();
    let mut it = text.lines().enumerate();
    while let Some((idx, line)) = it.next() {
        if line.trim_end() == "```vis" {
            total += 1;
            let start = idx + 1;
            let mut body = String::new();
            for (_, l) in it.by_ref() {
                if l.trim_end() == "```" {
                    break;
                }
                body.push_str(l);
                body.push('\n');
            }
            blocks.push((start, body));
        }
    }
    (total, blocks)
}

// 6 khối **loại trừ tường minh** theo VD-36 (6 khối `...`); khối `Entry(trường: …)` nay xanh (R11).
// **Một nguồn duy nhất** (nợ #129, ST-158): số dòng + lý do từng khối + cách dịch toạ độ
// (ST-120b: 610→614, 662→666, 737→745, 1412→1420) nằm ở `test/doc_excluded.rs`.
include!("../../../../test/doc_excluded.rs");

fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("vis-check-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tạo thư mục tạm");
    d
}

#[test]
fn fixture_tai_lieu_15_khoi_deu_ok() {
    let (total, all) = doc_blocks();
    assert_eq!(total, 22, "tài liệu phải có đúng 22 khối ```vis (VD-36)");
    let blocks: Vec<&String> = all
        .iter()
        .filter(|(line, _)| !DOC_EXCLUDED.contains(line))
        .map(|(_, body)| body)
        .collect();
    assert_eq!(
        blocks.len(),
        16,
        "16 khối đủ thân (VD-36; R11 thêm khối 1421)"
    );
    let dir = tmp_dir("doc-ok");
    let mut files = Vec::new();
    for (i, body) in blocks.iter().enumerate() {
        let p = dir.join(format!("khoi_{i:02}.vis"));
        std::fs::write(&p, body).expect("ghi khối tạm");
        files.push(p.to_string_lossy().into_owned());
    }
    let o = run_syntax(&files);
    let out = stdout(&o);
    let ls = lines(&o);
    assert_eq!(ls[0], "TAP version 13");
    assert_eq!(ls[1], "1..16");
    assert_eq!(
        ls.iter().filter(|l| l.starts_with("ok ")).count(),
        16,
        "cả 16 khối phải ok; stdout=\n{out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn mixed_lex_va_syntax_phai_bao_vs0101() {
    // Có lỗi **từ vựng** thì báo `01xx` đầu tiên (chuỗi token không còn tin được), **không** báo
    // VS0201 dù vị trí của nó sớm hơn (VD-38 mục 8, review vòng 1).
    let dir = tmp_dir("mixed");
    let cases = [
        ("a.vis", "let a = 1 let b = \"x\n"),
        ("b.vis", "1 2 \"abc\n"),
    ];
    let mut files = Vec::new();
    for (name, src) in cases {
        let p = dir.join(name);
        std::fs::write(&p, src).expect("ghi tệp tạm");
        files.push(p.to_string_lossy().into_owned());
    }
    let o = run(&files);
    assert_eq!(o.status.code(), Some(1));
    let ls = lines(&o);
    assert_eq!(ls[1], "1..2");
    for i in 0..2 {
        assert!(
            ls[2 + i * 2].starts_with(&format!("not ok {}", i + 1)),
            "ca {i}: {:?}",
            ls[2 + i * 2]
        );
        assert!(
            ls[3 + i * 2].starts_with("# VS0101"),
            "ca mixed {i} phải báo VS0101, không bị VS0201 che: {:?}",
            ls[3 + i * 2]
        );
    }
    assert!(
        !stdout(&o).contains("# VS0201"),
        "không được in VS0201 khi có lỗi từ vựng: {}",
        stdout(&o)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn khoi_loai_tru_tai_lieu_bao_not_ok_dung_mot_chan_doan() {
    // 6 khối loại trừ (VD-36) phải `not ok`, exit 1, mỗi khối **đúng 1** dòng `# VS…`.
    let (total, all) = doc_blocks();
    assert_eq!(total, 22);
    let excluded: Vec<&(usize, String)> = all
        .iter()
        .filter(|(line, _)| DOC_EXCLUDED.contains(line))
        .collect();
    assert_eq!(excluded.len(), 6, "đúng 6 khối loại trừ (VD-36)");
    let dir = tmp_dir("doc-excluded");
    let mut files = Vec::new();
    for (i, (_, body)) in excluded.iter().enumerate() {
        let p = dir.join(format!("loai_{i:02}.vis"));
        std::fs::write(&p, body).expect("ghi khối tạm");
        files.push(p.to_string_lossy().into_owned());
    }
    let o = run_syntax(&files);
    assert_eq!(o.status.code(), Some(1), "6 khối loại trừ phải exit 1");
    let ls = lines(&o);
    assert_eq!(ls[0], "TAP version 13");
    assert_eq!(ls[1], "1..6");
    let mut not_ok = 0usize;
    let mut i = 2usize;
    while i < ls.len() {
        if ls[i].starts_with("not ok ") {
            not_ok += 1;
            assert_chan_doan(&ls[i + 1]);
            i += 2;
        } else {
            // **SỬA KÈM LÝ DO (ST-27)**: khối loại trừ thứ 5 (`extern cmd git(…, ...rest: str)`,
            // tài liệu dòng 662) nay **hợp lệ** vì variadic `...rest` đã có — đúng như tài liệu
            // §9.5 khai. Sáu khối còn lại vẫn phải `not ok` với đúng một chẩn đoán.
            assert!(
                ls[i].contains("loai_04.vis"),
                "chỉ khối `extern cmd git(…, ...rest)` được ok (ST-27), thấy: {:?}",
                ls[i]
            );
            i += 1;
        }
    }
    assert_eq!(
        not_ok, 5,
        "5 khối còn lại phải `not ok` (khối variadic đã hợp lệ từ ST-27)"
    );
    assert_eq!(
        ls.iter().filter(|l| l.starts_with("# VS")).count(),
        5,
        "5 khối `not ok` — mỗi khối đúng 1 chẩn đoán (khối variadic đã hợp lệ, ST-27)"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn duong_dan_tuong_doi_in_nguyen_van() {
    // Chạy trong thư mục tạm, truyền đường dẫn **tương đối** ⇒ TAP in nguyên văn đường dẫn đó.
    let dir = tmp_dir("rel");
    std::fs::write(dir.join("r.vis"), "let x = 1\n").expect("ghi tệp");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&dir)
        .args(["check", "r.vis"])
        .output()
        .expect("chạy được vis");
    assert_eq!(o.status.code(), Some(0));
    let ls = lines(&o);
    assert_eq!(ls[0], "TAP version 13");
    assert_eq!(ls[1], "1..1");
    assert_eq!(ls[2], "ok 1 - r.vis", "phải in nguyên văn `r.vis`");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn thu_muc_tep_rong_va_non_utf8() {
    let dir = tmp_dir("weird");
    let empty = dir.join("empty.vis");
    std::fs::write(&empty, "").expect("ghi tệp rỗng");
    let bad = dir.join("bad.vis");
    std::fs::write(&bad, [0xffu8, 0xfe, 0xfd]).expect("ghi tệp non-UTF8");
    // Tệp 0 byte = chương trình rỗng ⇒ `ok`, exit 0; non-UTF8 ⇒ `not ok` + lỗi I/O, không panic.
    let o = run(&[
        empty.to_string_lossy().into_owned(),
        bad.to_string_lossy().into_owned(),
    ]);
    assert_eq!(o.status.code(), Some(1));
    let ls = lines(&o);
    assert_eq!(ls[1], "1..2");
    assert!(ls[2].starts_with("ok 1 - "), "tệp 0 byte phải ok: {ls:?}");
    assert!(
        ls[3].starts_with("not ok 2 - "),
        "non-UTF8 phải not ok: {ls:?}"
    );
    assert!(
        ls[4].starts_with("# không đọc được:"),
        "non-UTF8 là lỗi I/O, không phải `# VS…`: {ls:?}"
    );
    // Thư mục ⇒ lỗi I/O ⇒ `not ok`, exit 1 (không panic).
    let o2 = run(&[dir.to_string_lossy().into_owned()]);
    assert_eq!(o2.status.code(), Some(1));
    let ls2 = lines(&o2);
    assert!(ls2[2].starts_with("not ok 1 - "));
    assert!(ls2[3].starts_with("# không đọc được:"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// **ST-741a (VD-775)** — `check --json` phát `suggestion` có cấu trúc khi chẩn đoán có gợi ý;
/// khoá **vắng mặt** khi không có (đầu ra cũ byte-identical).
#[test]
fn json_co_goi_y_sua_co_cau_truc() {
    let d = tmp_dir("goi-y");
    let p = d.join("a.vis");
    std::fs::write(
        &p,
        "fn main():\n    let s = [1, 2, 3].to_set()\n    print(s.contains(1))\n",
    )
    .expect("ghi tệp");
    let o = run_strs(&["--json", p.to_str().unwrap()]);
    let out = stdout(&o);
    assert_eq!(o.status.code(), Some(1), "{out}");
    assert!(
        out.contains(
            r#""suggestion":{"title":"Thay `contains` bằng `has`","replacement":"has","line":3,"col":13,"end_line":3,"end_col":21}"#
        ),
        "thiếu suggestion đúng toạ độ: {out}"
    );
    let q = d.join("b.vis");
    std::fs::write(&q, "fn main():\n    let x: int = \"a\"\n").expect("ghi tệp");
    let o2 = run_strs(&["--json", q.to_str().unwrap()]);
    let out2 = stdout(&o2);
    assert!(
        !out2.contains("suggestion"),
        "chẩn đoán không có gợi ý thì không được có khoá: {out2}"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-751a (VD-785)** — `check --fix`: `--dry-run` chỉ liệt kê; `--fix` ghi gợi ý `contains`→`has`;
/// CRLF bị từ chối; `--fix --json` là lỗi dùng.
#[test]
fn fix_ap_dung_goi_y_va_dry_run() {
    let d = tmp_dir("fix");
    let p = d.join("a.vis");
    std::fs::write(
        &p,
        "fn main():\n    let s = [1, 2, 3].to_set()\n    print(s.contains(1))\n",
    )
    .expect("ghi tệp");
    let ps = p.to_str().unwrap().to_string();
    let o = run_strs(&["--fix", "--dry-run", ps.as_str()]);
    let err = stderr(&o);
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(err.contains("1 gợi ý sẽ sửa"), "{err}");
    assert!(
        std::fs::read_to_string(&p).unwrap().contains("contains"),
        "dry-run không được ghi"
    );
    let o = run_strs(&["--fix", ps.as_str()]);
    assert_eq!(o.status.code(), Some(0), "{}{}", stdout(&o), stderr(&o));
    let sau = std::fs::read_to_string(&p).unwrap();
    assert!(sau.contains("s.has(1)"), "{sau}");
    assert!(!sau.contains("contains"), "{sau}");
    let c = d.join("crlf.vis");
    std::fs::write(
        &c,
        "fn main():\r\n    let s = [1].to_set()\r\n    print(s.contains(1))\r\n",
    )
    .expect("ghi crlf");
    let o = run_strs(&["--fix", c.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert!(stderr(&o).contains("NFC/LF"), "{}", stderr(&o));
    let o = run_strs(&["--fix", "--json", ps.as_str()]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-754a (VD-788)** — `check --fix` sửa cả module được `use` (không chỉ tệp chính).
#[test]
fn fix_ap_dung_cho_module() {
    let d = tmp_dir("fixmod");
    let phu = d.join("phu.vis");
    std::fs::write(
        &phu,
        "pub fn f(xs: list[int]) -> bool:\n    let s = xs.to_set()\n    s.contains(1)\n",
    )
    .expect("ghi module");
    let m = d.join("main.vis");
    std::fs::write(&m, "from ./phu use f\n\nfn main():\n    print(f([1, 2]))\n").expect("ghi main");
    let o = run_strs(&["--fix", m.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}{}", stdout(&o), stderr(&o));
    let sau = std::fs::read_to_string(&phu).unwrap();
    assert!(sau.contains("s.has(1)"), "{sau}");
    assert!(!sau.contains("contains"), "{sau}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-756a (VD-790)** — `--fix` chèn `use std.<m>` khi `VS0301` báo module chưa `use`; không nhân đôi.
#[test]
fn fix_chen_use_std() {
    let d = tmp_dir("fixuse");
    let p = d.join("a.vis");
    std::fs::write(
        &p,
        "# SPDX-License-Identifier: MIT OR Apache-2.0\n\nfn main():\n    print(json.encode({\"a\": 1}))\n",
    )
    .expect("ghi tệp");
    let o = run_strs(&["--fix", "--dry-run", p.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(stderr(&o).contains("Thêm `use std/json`"), "{}", stderr(&o));
    let o = run_strs(&["--fix", p.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}{}", stdout(&o), stderr(&o));
    let sau = std::fs::read_to_string(&p).unwrap();
    assert!(sau.contains("use std/json"), "{sau}");
    assert_eq!(sau.matches("use std/json").count(), 1, "{sau}");
    // Chèn **sau** khối `use` sẵn có, không chen trước.
    let q = d.join("b.vis");
    std::fs::write(
        &q,
        "use std/http\n\nfn main():\n    print(json.encode({\"a\": 1}))\n",
    )
    .expect("ghi tệp");
    let o = run_strs(&["--fix", q.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(0), "{}{}", stdout(&o), stderr(&o));
    let sau = std::fs::read_to_string(&q).unwrap();
    let i_http = sau.find("use std/http").expect("http");
    let i_json = sau.find("use std/json").expect("json");
    assert!(i_http < i_json, "{sau}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-757a (VD-791)** — module CRLF bị từ chối, không ghi đè; tệp chính vẫn được kiểm.
#[test]
fn fix_tu_choi_module_crlf() {
    let d = tmp_dir("fixmodcrlf");
    let phu = d.join("phu.vis");
    std::fs::write(
        &phu,
        "pub fn f(xs: list[int]) -> bool:\r\n    let s = xs.to_set()\r\n    s.contains(1)\r\n",
    )
    .expect("ghi module");
    let m = d.join("main.vis");
    std::fs::write(&m, "from ./phu use f\n\nfn main():\n    print(f([1]))\n").expect("ghi main");
    let o = run_strs(&["--fix", m.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert!(stderr(&o).contains("NFC/LF"), "{}", stderr(&o));
    assert!(
        std::fs::read_to_string(&phu).unwrap().contains("contains"),
        "module CRLF không được sửa"
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-777a (VD-811) / ST-780a (VD-814)** — `--with-help` thêm `cause`/`fix`; `--lang` chọn ngôn ngữ;
/// không cờ thì JSON **byte-identical**; `--with-help` một mình là lỗi dùng (exit 2).
#[test]
fn check_json_with_help_them_cause_fix() {
    let d = tmp_dir("withhelp");
    let p = d.join("a.vis");
    std::fs::write(&p, "const A = 1\n").expect("ghi");
    let f = p.to_str().unwrap();
    let co = run_strs(&["--json", "--with-help", f]);
    assert_eq!(co.status.code(), Some(1), "{}", stderr(&co));
    let out = stdout(&co);
    assert!(out.contains("\"code\":\"VS0204\""), "{out}");
    assert!(out.contains("\"cause\":\""), "{out}");
    assert!(out.contains("\"fix\":\""), "{out}");
    let en = run_strs(&["--json", "--with-help", "--lang", "en", f]);
    assert_eq!(en.status.code(), Some(1), "{}", stderr(&en));
    let en_out = stdout(&en);
    assert!(en_out.contains("omits the type"), "{en_out}");
    assert!(en_out.contains("\"cause\":\""), "{en_out}");
    // **ST-825**: `--lang` nay dùng **độc lập** (không cần `--with-help`) — dịch `message`
    // theo mẫu khi có `MsgId`, còn mã chưa có mẫu giữ tiếng Việt (fallback).
    let lang_ok = run_strs(&["--json", "--lang", "en", f]);
    assert_eq!(lang_ok.status.code(), Some(1), "{}", stderr(&lang_ok));
    let khong = run_strs(&["--json", f]);
    assert_eq!(khong.status.code(), Some(1), "{}", stderr(&khong));
    assert!(!stdout(&khong).contains("\"cause\""), "{}", stdout(&khong));
    let sai = run_strs(&["--with-help", f]);
    assert_eq!(sai.status.code(), Some(2), "{}", stderr(&sai));
    assert!(stderr(&sai).contains("--json"), "{}", stderr(&sai));
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-785** — `VIS_LANG=vi|en|ja` là mặc định cho cause/fix của `check --with-help` (như
/// `vis explain`); `--lang` thắng env; env lạ rơi về vi.
#[test]
fn check_with_help_vis_lang_env_va_co_flag() {
    use std::process::Command;
    let d = tmp_dir("withhelp-env");
    let p = d.join("a.vis");
    std::fs::write(&p, "const A = 1\n").expect("ghi");
    let chay = |env_lang: &str, extra: &[&str]| {
        let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
        c.env("VIS_LANG", env_lang)
            .args(["check", "--json", "--with-help"])
            .args(extra)
            .arg(&p);
        c.output().expect("chạy vis")
    };
    let en = chay("en", &[]);
    assert_eq!(en.status.code(), Some(1), "{}", stderr(&en));
    let en_out = stdout(&en);
    assert!(en_out.contains("omits the type"), "{en_out}");
    // **SỬA KÈM LÝ DO (ST-870/ADR-025)**: `--lang en` dịch cả `message` theo mã/MsgId, không
    // còn rơi về câu tiếng Việt (`const cần ghi kiểu…`).
    assert!(
        en_out.contains("requires an explicit type") && !en_out.contains("cần ghi kiểu"),
        "message phải được dịch sang tiếng Anh: {en_out}"
    );
    let ja = chay("ja", &[]);
    assert_eq!(ja.status.code(), Some(1), "{}", stderr(&ja));
    assert!(
        stdout(&ja).contains("型") && !stdout(&ja).contains("cần ghi kiểu"),
        "VIS_LANG=ja phải có cause/message tiếng Nhật: {}",
        stdout(&ja)
    );
    let vi = chay("en", &["--lang", "vi"]);
    assert_eq!(vi.status.code(), Some(1), "{}", stderr(&vi));
    assert!(
        stdout(&vi).contains("thiếu kiểu"),
        "`--lang vi` phải thắng VIS_LANG=en: {}",
        stdout(&vi)
    );
    let la = chay("xx", &[]);
    assert_eq!(la.status.code(), Some(1), "{}", stderr(&la));
    assert!(
        stdout(&la).contains("thiếu kiểu"),
        "VIS_LANG lạ phải rơi về vi: {}",
        stdout(&la)
    );
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-800** — HOF lệnh ở chế độ biểu thức thiếu đối số: `check` phải **đỏ** `VS0401` thay vì
/// xanh rồi trap `VS0501` lúc chạy (rà soát langB P3).
#[test]
fn check_hof_lenh_thieu_doi_so_do() {
    let d = tmp_dir("hof-arity");
    for (ten, src) in [
        (
            "sort_by",
            "fn main():\n    let f: str = sort_by()\n    print(f)\n",
        ),
        (
            "where",
            "fn main():\n    let f: str = where(x => x > 1)\n    print(f)\n",
        ),
    ] {
        let p = d.join(format!("{ten}.vis"));
        std::fs::write(&p, src).expect("ghi tệp tạm");
        let o = Command::new(env!("CARGO_BIN_EXE_vis"))
            .arg("check")
            .arg(&p)
            .output()
            .expect("chạy vis check");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        assert_eq!(o.status.code(), Some(1), "{ten}: phải check đỏ: {text}");
        assert!(
            text.contains("VS0401") && text.contains(ten),
            "{ten}: cần VS0401 nêu tên: {text}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-825** — `MsgId` đa ngữ: 7 mã có mẫu `en`/`ja`; mặc định `vi` giữ nguyên câu Việt.
#[test]
fn st825_msgid_en_ja_bay_ma() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "VS0412",
            "fn main():\n    let x: int = \"a\"\n",
            "type mismatch",
            "型の不一致",
        ),
        (
            "VS0401",
            "fn f(a: int, b: int) -> int:\n    a + b\nfn main():\n    print(f(1))\n",
            "expects 2 argument",
            "引数 2 個",
        ),
        (
            "VS0402",
            "enum S:\n    A\n    B\nfn main():\n    let s: S = A\n    match s:\n        A: print(1)\n",
            "is missing arm",
            "足りない分岐",
        ),
        (
            "VS0403",
            "fn main():\n    print(\"a\".zzz())\n",
            "has no field",
            "にフィールド",
        ),
        (
            "VS0405",
            "type U:\n    x: int\nfn main():\n    let u: U = {x: 1}\n    print(u.y)\n",
            "record has no field",
            "レコードにフィールド",
        ),
        (
            "VS0301",
            "fn main():\n    print(foo)\n",
            "name not found",
            "名前が見つからない",
        ),
        (
            "VS0303",
            "fn main():\n    let x: Foo = 1\n    print(x)\n",
            "type not found",
            "型が見つからない",
        ),
    ];
    let d = tmp_dir("st825-lang");
    for (i, (ma, src, en_sub, ja_sub)) in cases.iter().enumerate() {
        let p = d.join(format!("c{i}.vis"));
        std::fs::write(&p, src).expect("ghi");
        let vi = run_strs(&[p.to_str().unwrap()]);
        assert_eq!(vi.status.code(), Some(1), "[{ma}] vi: {}", stderr(&vi));
        let vi_out = stdout(&vi);
        assert!(vi_out.contains(ma), "[{ma}] vi thiếu mã: {vi_out}");
        let en = run_strs(&["--lang", "en", p.to_str().unwrap()]);
        let en_out = format!("{}{}", stdout(&en), stderr(&en));
        assert!(
            en_out.contains(en_sub),
            "[{ma}] en thiếu `{en_sub}`: {en_out}"
        );
        assert!(
            !en_out.contains("không có")
                && !en_out.contains("cần `")
                && !en_out.contains("tên không tồn tại"),
            "[{ma}] en còn câu Việt: {en_out}"
        );
        let ja = run_strs(&["--lang", "ja", p.to_str().unwrap()]);
        let ja_out = format!("{}{}", stdout(&ja), stderr(&ja));
        assert!(
            ja_out.contains(ja_sub),
            "[{ma}] ja thiếu `{ja_sub}`: {ja_out}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-825** — `vis run --lang` dịch chẩn đoán tĩnh; mặc định `vi` byte-identical.
#[test]
fn st825_run_lang_va_mac_dinh_vi() {
    use std::process::Command;
    let d = tmp_dir("st825-run");
    let p = d.join("a.vis");
    std::fs::write(&p, "fn main():\n    let x: int = \"a\"\n").expect("ghi");
    let vi = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", p.to_str().unwrap()])
        .output()
        .expect("chạy vi");
    let vi_err = String::from_utf8_lossy(&vi.stderr);
    assert!(
        vi_err.contains("khai báo `let`: cần `int`, được `str`"),
        "{vi_err}"
    );
    let en = Command::new(env!("CARGO_BIN_EXE_vis"))
        .args(["run", "--lang", "en", p.to_str().unwrap()])
        .output()
        .expect("chạy en");
    let en_err = String::from_utf8_lossy(&en.stderr);
    assert!(
        en_err.contains("type mismatch in let declaration"),
        "{en_err}"
    );
    assert!(!en_err.contains("khai báo"), "{en_err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-825** — `--lang` một mình (không tệp) là dùng sai: exit 2, không in TAP `1..0`.
#[test]
fn st825_lang_khong_tep_la_dung_sai() {
    let o = run_strs(&["--lang", "en"]);
    assert_eq!(o.status.code(), Some(2), "{}", stderr(&o));
    assert!(
        !stdout(&o).contains("1..0"),
        "không được in TAP rỗng: {}",
        stdout(&o)
    );
}

/// **ST-825** — 5 `MsgId` mới + 20 điểm phát mở rộng: en/ja không còn câu Việt ở ca chuẩn.
#[test]
fn st825_msgid_mo_rong_5_mau() {
    let cases: &[(&str, &str, &str, &str)] = &[
        (
            "điều kiện if",
            "fn main():\n    if [1, 2]:\n        print(1)\n",
            "type mismatch in if condition: expected `bool`",
            "型の不一致: `bool`",
        ),
        (
            "None cho int",
            "fn main():\n    let x: int = None\n    print(x)\n",
            "expected `int`, got `None`",
            "型の不一致: `int` が必要、`None`",
        ),
        (
            "so sánh khác kiểu",
            "fn main():\n    print(1 == \"a\")\n",
            "cannot compare types: `int` and `str`",
            "比較できない型: `int` と `str`",
        ),
        (
            "hai nhánh",
            "fn main():\n    let x = if true: 1 else: \"a\"\n    print(x)\n",
            "branches have different types: `int` and `str`",
            "分岐の型が異なる: `int` と `str`",
        ),
        (
            "Some arity",
            "fn main():\n    print(Some())\n",
            "`Some` expects 1 argument(s), got 0",
            "引数 1 個が必要、0 個",
        ),
        (
            "trường trong with",
            "type U:\n    x: int\nfn main():\n    let u: U = U(x: 1)\n    print(u with y: 2)\n",
            "record has no field `y`",
            "フィールド `y` はない",
        ),
        (
            "String",
            "fn main():\n    let x: String = \"a\"\n    print(x)\n",
            "type not found: `String`",
            "型が見つからない: `String`",
        ),
        (
            "method",
            "type U:\n    x: int\nfn main():\n    let u: U = U(x: 1)\n    print(u.zzz())\n",
            "`U` has no method `zzz`",
            "メソッド `zzz` はない",
        ),
    ];
    let d = tmp_dir("st825f");
    for (i, (nhan, src, en_sub, ja_sub)) in cases.iter().enumerate() {
        let p = d.join(format!("c{i}.vis"));
        std::fs::write(&p, src).expect("ghi");
        let vi = run_strs(&[p.to_str().unwrap()]);
        assert_eq!(vi.status.code(), Some(1), "[{nhan}] vi: {}", stderr(&vi));
        let en = run_strs(&["--lang", "en", p.to_str().unwrap()]);
        let en_out = format!("{}{}", stdout(&en), stderr(&en));
        assert!(
            en_out.contains(en_sub),
            "[{nhan}] en thiếu `{en_sub}`: {en_out}"
        );
        assert!(
            !en_out.contains("không có")
                && !en_out.contains("khác kiểu")
                && !en_out.contains("cần `"),
            "[{nhan}] en còn câu Việt: {en_out}"
        );
        let ja = run_strs(&["--lang", "ja", p.to_str().unwrap()]);
        let ja_out = format!("{}{}", stdout(&ja), stderr(&ja));
        assert!(
            ja_out.contains(ja_sub),
            "[{nhan}] ja thiếu `{ja_sub}`: {ja_out}"
        );
        assert!(
            !ja_out.contains("let declaration")
                && !ja_out.contains("if condition")
                && !ja_out.contains("argument"),
            "[{nhan}] ja lẫn tiếng Anh: {ja_out}"
        );
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-825** — `vis run` đọc `[diagnostics] lang` gần tệp script (sau `--lang`/`VIS_LANG`);
/// `--lang vi` thắng cấu hình dự án.
#[test]
fn st825_run_doc_vis_toml_lang() {
    use std::process::Command;
    let d = tmp_dir("st825-run-toml");
    std::fs::write(
        d.join("vis.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n\n[diagnostics]\nlang = \"en\"\n",
    )
    .expect("ghi vis.toml");
    std::fs::write(d.join("a.vis"), "fn main():\n    let x: int = \"a\"\n").expect("ghi a.vis");
    let chay = |extra: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_vis"))
            .current_dir(&d)
            .env_remove("VIS_LANG")
            .args(["run"])
            .args(extra)
            .arg("a.vis")
            .output()
            .expect("chạy vis")
    };
    let en = chay(&[]);
    let en_err = String::from_utf8_lossy(&en.stderr);
    assert!(
        en_err.contains("type mismatch in let declaration"),
        "{en_err}"
    );
    let vi = chay(&["--lang", "vi"]);
    let vi_err = String::from_utf8_lossy(&vi.stderr);
    assert!(vi_err.contains("khai báo `let`"), "{vi_err}");
    let _ = std::fs::remove_dir_all(&d);
}

/// **ST-1254** — tiêu đề gợi ý trong `check --json` theo `--lang` 5 ngữ (mặc định `vi`
/// giữ nguyên byte-identical).
#[test]
fn st1254_json_goi_y_tieu_de_theo_lang() {
    let d = tmp_dir("st1254-goi-y-lang");
    let p = d.join("a.vis");
    std::fs::write(&p, "fn main():\n    print(json.encode({\"a\": 1}))\n").expect("ghi tệp");
    for (lang, want) in [
        ("vi", "Thêm `use std/json`"),
        ("en", "Add `use std/json`"),
        ("ja", "`use std/json` を追加"),
        ("zh", "添加 `use std/json`"),
        ("ko", "`use std/json` 추가"),
    ] {
        let o = run_strs(&["--json", "--lang", lang, p.to_str().unwrap()]);
        let out = stdout(&o);
        assert_eq!(o.status.code(), Some(1), "{lang}: {out}");
        let needle = format!("\"title\":\"{want}\"");
        assert!(out.contains(&needle), "{lang}: thiếu {needle}: {out}");
    }
    // `--fix --dry-run --lang en` cũng dùng tiêu đề đã dịch.
    let o = run_strs(&["--fix", "--dry-run", "--lang", "en", p.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(
        stderr(&o).contains("Add `use std/json`"),
        "dry-run en: {}",
        stderr(&o)
    );
    assert!(
        stderr(&o).contains("suggestion(s) would be applied")
            && !stderr(&o).contains("gợi ý sẽ sửa"),
        "dry-run en scaffold: {}",
        stderr(&o)
    );
    assert!(
        stdout(&o).contains("fix suggestion(s)") && !stdout(&o).contains("gợi ý sửa"),
        "dry-run en TAP: {}",
        stdout(&o)
    );
    let _ = std::fs::remove_dir_all(&d);
}
