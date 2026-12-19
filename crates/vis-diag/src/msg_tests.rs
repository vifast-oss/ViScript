// SPDX-License-Identifier: MIT OR Apache-2.0
//! Test cho `msg.rs` — tách khỏi `msg.rs` để giữ trần R1-mềm (ST-1227, tiền lệ `explain_tests.rs`).

use super::{render, render_chi_tiet, MsgId, ALL_MSG_IDS};
use crate::codes::Lang;

#[test]
fn vi_tra_fallback_nguyen_van() {
    let fb = "khai báo `let`: cần `int`, được `str`";
    assert_eq!(render(MsgId::TypeMismatch, &[], Lang::Vi, fb), fb);
    // thiếu args ở en/ja cũng phải fallback, không panic/mất câu.
    assert_eq!(render(MsgId::TypeMismatch, &[], Lang::En, fb), fb);
}

#[test]
fn en_ja_dung_tham_so_va_khong_lan_cau_mau() {
    let args = vec!["let declaration".to_string(), "int".into(), "str".into()];
    let en = render(MsgId::TypeMismatch, &args, Lang::En, "x");
    assert!(en.contains("let declaration") && en.contains("int") && en.contains("str"));
    assert!(!en.contains("khai báo"));
    let ja = render(MsgId::TypeMismatch, &args, Lang::Ja, "x");
    assert!(ja.contains("int") && ja.contains("str"));
}

#[test]
fn render_chi_tiet_khong_msg_id_dung_cau_so() {
    let code = &crate::RUNTIME_CODES[1]; // VS0502
    let vi = render_chi_tiet(code, None, &[], Lang::Vi, "chia cho 0");
    assert_eq!(vi, "chia cho 0");
    let en = render_chi_tiet(code, None, &[], Lang::En, "chia cho 0");
    assert!(en.contains("division"), "{en}");
    assert!(!en.contains("chia"), "{en}");
    let ko = render_chi_tiet(code, None, &[], Lang::Ko, "chia cho 0");
    assert!(!ko.contains("chia"), "{ko}");
}

#[test]
fn st1215_all_msg_ids_khop_so_va_taskfailed_giu_chi_tiet() {
    let vi_tri = |id: MsgId| -> usize {
        match id {
            MsgId::TypeMismatch => 0,
            MsgId::Arity => 1,
            MsgId::MatchMissing => 2,
            MsgId::NoMethod => 3,
            MsgId::NoField => 4,
            MsgId::NameNotExist => 5,
            MsgId::TypeNotExist => 6,
            MsgId::BranchMismatch => 7,
            MsgId::CompareMismatch => 8,
            MsgId::TraitBoundMissing => 9,
            MsgId::MatchUndetermined => 10,
            MsgId::MatchGenericUndetermined => 11,
            MsgId::IndexOutOfRange => 12,
            MsgId::KeyNotInMap => 13,
            MsgId::MustUse => 14,
            MsgId::IfLetIrrefutable => 15,
            MsgId::IoReadError => 16,
            MsgId::EnumArgMissing => 17,
            MsgId::NotAField => 18,
            MsgId::IndexNegative => 19,
            MsgId::NotIndexable => 20,
            MsgId::InvalidIndexAssign => 21,
            MsgId::WithOnNonRecord => 22,
            MsgId::OverflowI64 => 23,
            MsgId::ArgTypeMismatch => 24,
            MsgId::DivByZero => 25,
            MsgId::TaskFailed => 26,
            MsgId::SendClosed => 27,
            MsgId::DeadlockKind => 28,
            MsgId::BudgetExceeded => 29,
            MsgId::SafetyFuel => 30,
            MsgId::DeadlineExceeded => 31,
            MsgId::CrossWorkerWrite => 32,
            MsgId::NotSendable => 33,
            MsgId::AssertFailed => 34,
            MsgId::AssertDiff => 35,
            MsgId::NoHost => 36,
            MsgId::NegativeMs => 37,
            MsgId::FrameRequired => 38,
            MsgId::EmptyChanList => 39,
            MsgId::UnsupportedBuiltin => 40,
            MsgId::StreamReentry => 41,
            MsgId::CallbackReturn => 42,
            MsgId::TooManyElements => 43,
            MsgId::PercentOverflow => 44,
            MsgId::Catalog(_) => 45,
        }
    };
    assert_eq!(ALL_MSG_IDS.len(), 45);
    let mut seen = std::collections::HashSet::new();
    for &id in ALL_MSG_IDS {
        let i = vi_tri(id);
        assert!(i < ALL_MSG_IDS.len(), "{id:?}: index vượt sổ");
        assert_eq!(ALL_MSG_IDS[i], id, "{id:?}: thứ tự sổ lệch vi_tri");
        assert!(seen.insert(id), "{id:?}: trùng trong ALL_MSG_IDS");
    }
    assert_eq!(seen.len(), 45);

    // TaskFailed: có chi tiết gốc thì giữ trong lời dịch, không có vẫn chạy.
    let fb = "tác vụ `w` lỗi: VS0502: chia cho 0";
    let co_chi_tiet = vec![
        "w".to_string(),
        "VS0502".to_string(),
        "chia cho 0".to_string(),
    ];
    let en = render(MsgId::TaskFailed, &co_chi_tiet, Lang::En, fb);
    assert!(
        en.contains("VS0502") && en.contains("division or remainder by zero"),
        "{en}"
    );
    assert!(!en.contains("chia cho 0"), "{en}");
    let khong = vec!["w".to_string(), "VS0502".to_string()];
    let ja = render(MsgId::TaskFailed, &khong, Lang::Ja, fb);
    assert!(ja.contains("VS0502") && ja.contains("0 による除算"), "{ja}");
    // Mã lạ mới dùng chi tiết gốc.
    let la = vec![
        "w".to_string(),
        "VS9999".to_string(),
        "chi tiết".to_string(),
    ];
    let zh = render(MsgId::TaskFailed, &la, Lang::Zh, fb);
    assert!(zh.contains("VS9999") && zh.contains("chi tiết"), "{zh}");
}

#[test]
fn match_missing_va_ten() {
    let a = vec!["Square, Empty".to_string()];
    assert!(render(MsgId::MatchMissing, &a, Lang::En, "x").contains("Square, Empty"));
    let b = vec!["foo".to_string()];
    assert_eq!(
        render(MsgId::NameNotExist, &b, Lang::En, "x"),
        "name not found: `foo`"
    );
}

#[test]
fn st963_divbyzero_render_va_fallback() {
    let fb = "chia hoặc lấy dư cho 0";
    let a = vec!["rem".to_string(), "".to_string()];
    assert_eq!(
        render(MsgId::DivByZero, &a, Lang::En, fb),
        "remainder by zero"
    );
    let b = vec!["div".to_string(), "//".to_string()];
    assert!(render(MsgId::DivByZero, &b, Lang::En, fb).contains("(`//0`)"));
    assert_eq!(render(MsgId::DivByZero, &[], Lang::En, fb), fb);
    assert_eq!(render(MsgId::DivByZero, &a, Lang::Vi, fb), fb);
}

#[test]
fn st870_mọi_msgid_du_nam_ngon_ngu_va_vi_giu_byte() {
    let type_args = vec!["let declaration".to_string(), "int".into(), "str".into()];
    let cases: Vec<(MsgId, Vec<String>, &str)> = vec![
        (MsgId::TypeMismatch, type_args, "kiểu"),
        (MsgId::Arity, vec!["f".into(), "2".into(), "1".into()], "f"),
        (MsgId::MatchMissing, vec!["A".into()], "A"),
        (MsgId::NoMethod, vec!["int".into(), "foo".into()], "foo"),
        (MsgId::NoField, vec!["x".into(), "R".into()], "x"),
        (MsgId::NameNotExist, vec!["foo".into()], "foo"),
        (MsgId::TypeNotExist, vec!["Foo".into()], "Foo"),
        (
            MsgId::BranchMismatch,
            vec!["int".into(), "str".into()],
            "int",
        ),
        (
            MsgId::CompareMismatch,
            vec!["int".into(), "str".into()],
            "int",
        ),
        (
            MsgId::TraitBoundMissing,
            vec!["int".into(), "T".into(), "Show".into()],
            "Show",
        ),
        (MsgId::MatchUndetermined, vec![], "match"),
        (MsgId::MatchGenericUndetermined, vec!["T".into()], "T"),
        (MsgId::IndexOutOfRange, vec!["3".into(), "1".into()], "3"),
        (MsgId::KeyNotInMap, vec!["k".into()], "k"),
        (MsgId::MustUse, vec![], "must_use"),
        (MsgId::IfLetIrrefutable, vec![], "if let"),
        (MsgId::IoReadError, vec!["denied".into()], "denied"),
        (MsgId::EnumArgMissing, vec!["2".into()], "2"),
        (MsgId::NotAField, vec!["x".into()], "x"),
        (MsgId::IndexNegative, vec!["-1".into()], "-1"),
        (MsgId::NotIndexable, vec!["5".into(), "\"k\"".into()], "5"),
        (MsgId::InvalidIndexAssign, vec![], "gán chỉ số không hợp lệ"),
        (MsgId::WithOnNonRecord, vec!["int".into()], "int"),
        (MsgId::OverflowI64, vec![], "tràn i64 lúc chạy (VD-43 #2)"),
        (
            MsgId::ArgTypeMismatch,
            vec!["str.trim".into(), "1".into(), "str".into(), "5".into()],
            "str.trim",
        ),
        (
            MsgId::DivByZero,
            vec!["div".into(), "/".into()],
            "chia cho 0 (`/0`)",
        ),
        (
            MsgId::DivByZero,
            vec!["rem".into(), "%".into()],
            "lấy dư cho 0 (`%0`)",
        ),
        (
            MsgId::TaskFailed,
            vec!["worker".into(), "VS0502".into()],
            "worker",
        ),
        (MsgId::SendClosed, vec![], "gửi vào kênh đã đóng"),
        (
            MsgId::DeadlockKind,
            vec!["send_full".into()],
            "deadlock: `send` vào kênh **đầy**",
        ),
        (
            MsgId::DeadlockKind,
            vec!["recv_empty".into()],
            "deadlock: `recv` trên kênh **rỗng**",
        ),
        (
            MsgId::DeadlockKind,
            vec!["rendezvous".into()],
            "deadlock: rendezvous",
        ),
        (
            MsgId::DeadlockKind,
            vec!["stuck".into()],
            "deadlock: scheduler",
        ),
        (
            MsgId::DeadlockKind,
            vec!["await_self".into()],
            "deadlock: await chính mình",
        ),
        (MsgId::DeadlockKind, vec!["chan0".into()], "chan(0)"),
        (
            MsgId::BudgetExceeded,
            vec!["call".into(), "5".into(), "2".into()],
            "vượt ngân sách ngữ nghĩa",
        ),
        (
            MsgId::BudgetExceeded,
            vec!["worker".into(), "0".into(), "0".into()],
            "vượt ngân sách worker",
        ),
        (
            MsgId::SafetyFuel,
            vec!["200000".into()],
            "VM safety fuel cạn",
        ),
        (
            MsgId::DeadlineExceeded,
            vec![],
            "VM hết thời gian chạy tối đa",
        ),
        (
            MsgId::CrossWorkerWrite,
            vec!["counter".into(), "tang".into()],
            "ghi chéo worker (W>1): biến counter (task `tang`)",
        ),
        (
            MsgId::NotSendable,
            vec!["closure".into(), "spawnfn".into(), "".into()],
            "`spawn` closure không Sendable khi `--workers > 1`",
        ),
        (
            MsgId::NotSendable,
            vec!["stream".into(), "send".into(), "".into()],
            "`send`: `stream` không Sendable (VS0508)",
        ),
        (
            MsgId::NotSendable,
            vec!["range".into(), "snapshot_global".into(), "3".into()],
            "global 3 không Sendable (VS0508)",
        ),
        (
            MsgId::NotSendable,
            vec!["closure".into(), "arg".into(), "x".into()],
            "đối số không Sendable: x",
        ),
        (
            MsgId::AssertFailed,
            vec!["assert".into(), "boom".into(), "".into()],
            "assert thất bại: boom",
        ),
        (
            MsgId::AssertFailed,
            vec!["assert_err".into(), "".into(), "3".into()],
            "assert_err thất bại: nhận Ok(3)",
        ),
        (
            MsgId::AssertDiff,
            vec![
                "assert_eq".into(),
                "".into(),
                "".into(),
                "0".into(),
                "2".into(),
                "len".into(),
                "$".into(),
                "3".into(),
                "2".into(),
                "".into(),
                "bytes".into(),
                "$".into(),
                "65".into(),
                "EOF".into(),
                "1".into(),
            ],
            "assert_eq thất bại: trái ≠ phải",
        ),
        (
            MsgId::AssertDiff,
            vec![
                "assert_ne".into(),
                "khac".into(),
                "[1, 2]".into(),
                "0".into(),
                "0".into(),
            ],
            "assert_ne thất bại: khac: trái == phải = [1, 2]",
        ),
        (
            MsgId::NoHost,
            vec!["http.get".into()],
            "`std/http.get` chưa hỗ trợ ở môi trường này (không có host)",
        ),
        (
            MsgId::NegativeMs,
            vec!["send_timeout".into(), "-5".into()],
            "`send_timeout`: `ms` không được âm (nhận -5)",
        ),
        (
            MsgId::FrameRequired,
            vec!["select_recv".into()],
            "`select_recv` cần đường frame test/async",
        ),
        (
            MsgId::EmptyChanList,
            vec!["select_recv".into()],
            "`select_recv`: danh sách kênh **rỗng**",
        ),
        (
            MsgId::UnsupportedBuiltin,
            vec!["khong_co".into()],
            "tên `khong_co` chưa hỗ trợ ở VS0",
        ),
        (
            MsgId::StreamReentry,
            vec![],
            "stream đang được tiêu thụ lồng nhau",
        ),
        (
            MsgId::CallbackReturn,
            vec!["flat_map".into(), "5".into()],
            "`flat_map` cần hàm trả `list`, được `5`",
        ),
        (
            MsgId::CallbackReturn,
            vec!["stream_flat_map".into(), "5".into()],
            "`flat_map` cần hàm trả `list` hoặc `stream`, được `5`",
        ),
        (
            MsgId::CallbackReturn,
            vec!["where_bool".into(), "1".into()],
            "`where`: hàm lọc phải trả `bool`, được `1`",
        ),
        (
            MsgId::TooManyElements,
            vec!["collect".into(), "1000000".into()],
            "`collect`: kết quả quá lớn (> 1000000 phần tử)",
        ),
        (
            MsgId::PercentOverflow,
            vec!["mul".into()],
            "tràn miền biểu diễn khi nhân percent với số (VD-243 #172)",
        ),
    ];
    let mut phu: Vec<MsgId> = Vec::new();
    for (id, _args, _fb) in &cases {
        if !phu.contains(id) {
            phu.push(*id);
        }
    }
    for &id in ALL_MSG_IDS {
        assert!(phu.contains(&id), "{id:?} chưa có ca render 5 ngôn ngữ");
    }
    for (id, args, fb) in cases {
        let vi = render(id, &args, Lang::Vi, fb);
        assert_eq!(vi, fb, "{id:?}: Vi phải trả fallback nguyên văn");
        for lang in [Lang::En, Lang::Ja, Lang::Zh, Lang::Ko] {
            let s = render(id, &args, lang, fb);
            assert!(!s.is_empty(), "{id:?}/{lang:?} rỗng");
            assert!(
                !s.contains("{error}"),
                "{id:?}/{lang:?} còn placeholder: {s}"
            );
            assert!(
                !s.contains("không có") && !s.contains("kiểu không"),
                "{id:?}/{lang:?} lẫn Việt: {s}"
            );
            if lang != Lang::Vi {
                assert_ne!(s, fb, "{id:?}/{lang:?} trùng fallback Việt");
            }
        }
        // Không ngôn ngữ nào rơi về fallback Việt; en/ja/zh/ko phân biệt nhau.
        let en = render(id, &args, Lang::En, fb);
        for lang in [Lang::Ja, Lang::Zh, Lang::Ko] {
            assert_ne!(render(id, &args, lang, fb), en, "{id:?}/{lang:?} trùng EN");
        }
    }
}

#[test]
fn st1234_assertdiff_args_hong_fallback() {
    let fb = "VS0501-fallback";
    let bad: Vec<Vec<String>> = vec![
        vec!["assert_eq".into()], // thiếu slot
        vec![
            "assert_eq".into(),
            "".into(),
            "".into(),
            "x".into(),
            "0".into(),
        ], // truncated lạ
        vec![
            "assert_eq".into(),
            "".into(),
            "".into(),
            "0".into(),
            "9".into(),
        ], // count > 8
        vec![
            "assert_eq".into(),
            "".into(),
            "".into(),
            "0".into(),
            "1".into(),
        ], // lệch độ dài
        vec![
            "assert_ne".into(),
            "".into(),
            "1".into(),
            "0".into(),
            "1".into(),
            "value".into(),
            "$".into(),
            "1".into(),
            "1".into(),
            "".into(),
        ], // ne mà count != 0
        vec![
            "assert_eq".into(),
            "".into(),
            "".into(),
            "0".into(),
            "1".into(),
            "la".into(),
            "$".into(),
            "".into(),
            "".into(),
            "".into(),
        ], // token lạ
        vec![
            "assert_eq".into(),
            "".into(),
            "".into(),
            "0".into(),
            "1".into(),
            "bytes".into(),
            "$".into(),
            "65".into(),
            "66".into(),
            "vi".into(),
        ], // bytes extra không phải số
    ];
    for args in bad {
        for lang in [Lang::En, Lang::Ja, Lang::Zh, Lang::Ko] {
            assert_eq!(
                render(MsgId::AssertDiff, &args, lang, fb),
                fb,
                "args hỏng phải fallback: {args:?} {lang:?}"
            );
        }
    }
    // Ví dụ chuẩn §6.3: en dựng đúng nguyên văn header + 2 dòng.
    let ok: Vec<String> = [
        "assert_eq",
        "",
        "",
        "0",
        "2",
        "len",
        "$",
        "3",
        "2",
        "",
        "only_left",
        "$[2]",
        "3",
        "",
        "",
    ]
    .iter()
    .map(|x| x.to_string())
    .collect();
    assert_eq!(
        render(MsgId::AssertDiff, &ok, Lang::En, fb),
        "assert_eq failed: left ≠ right\n  at $: left length 3 ≠ right length 2\n  at $[2]: only on the left = 3"
    );
}
