// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-420a (VD-503)** — test hồi quy cho đường gọi `std.*` mới: tra chữ ký O(1)
//! (`kiem_by_id`) và dispatch trên lát mượn (`call_std_slice`) phải cho **cùng kết quả**
//! với cửa sở hữu cũ (`call`), kể cả thông điệp lỗi.

use std::cell::RefCell;

use vis_core::host::KetQua;
use vis_core::trap::{Abort, R};
use vis_core::value::Value;
use vis_hir::stdlib::{StdId, FUNCS};
use vis_syntax::Span;

use super::*;
use crate::builtin::Host;
use crate::rt::Scheduler;

struct EnvGia {
    vars: Vec<(String, String)>,
    os: String,
    arch: String,
    home: Option<String>,
    temp: Result<String, String>,
}

impl vis_core::host::EnvHost for EnvGia {
    fn get(&mut self, name: &str) -> Option<String> {
        self.vars
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }
    fn has(&mut self, name: &str) -> bool {
        self.vars.iter().any(|(k, _)| k == name)
    }
    fn vars(&mut self) -> Vec<(String, String)> {
        self.vars.clone()
    }
    fn os(&mut self) -> String {
        self.os.clone()
    }
    fn arch(&mut self) -> String {
        self.arch.clone()
    }
    fn home_dir(&mut self) -> Option<String> {
        self.home.clone()
    }
    fn temp_dir(&mut self) -> Result<String, String> {
        self.temp.clone()
    }
}

#[derive(Default)]
struct IoGia {
    err: String,
    tty: bool,
    fail: bool,
    stdin: String,
}

impl vis_core::host::IoHost for IoGia {
    fn eprint(&mut self, s: &str) -> Result<(), String> {
        if self.fail {
            return Err("stderr hỏng".to_string());
        }
        self.err.push_str(s);
        Ok(())
    }
    fn eprintln(&mut self, s: &str) -> Result<(), String> {
        self.eprint(s)?;
        self.err.push('\n');
        Ok(())
    }
    fn is_tty(&mut self) -> bool {
        self.tty
    }
    fn read_stdin(&mut self) -> Result<String, String> {
        if self.fail {
            return Err("stdin hỏng".to_string());
        }
        Ok(self.stdin.clone())
    }
    fn read_line(&mut self) -> Result<String, String> {
        if self.fail {
            return Err("stdin hỏng".to_string());
        }
        if self.stdin.is_empty() {
            return Ok(String::new());
        }
        match self.stdin.find('\n') {
            Some(i) => {
                let line: String = self.stdin.drain(..=i).collect();
                Ok(line.trim_end_matches(['\n', '\r']).to_string())
            }
            None => Ok(std::mem::take(&mut self.stdin)),
        }
    }
}

struct RandGia {
    state: u64,
}

impl vis_core::host::RandHost for RandGia {
    fn seed(&mut self, seed: u64) {
        self.state = seed;
    }
    fn next_u64(&mut self) -> u64 {
        // SplitMix64 — đủ tất định cho test, cùng thuật toán với native.
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}

pub(crate) struct HostGia {
    out: String,
    pub(crate) sched: RefCell<Scheduler>,
    env: Option<EnvGia>,
    io: Option<IoGia>,
    rand: Option<RandGia>,
}

impl HostGia {
    pub(crate) fn new() -> Self {
        Self {
            out: String::new(),
            sched: RefCell::new(Scheduler::default()),
            env: None,
            io: None,
            rand: None,
        }
    }
}

impl Host for HostGia {
    fn out(&mut self) -> &mut String {
        &mut self.out
    }

    fn call(&mut self, _: &Value, _: Vec<Value>, _: Span) -> R<Value> {
        panic!("test không gọi hàm người dùng")
    }

    fn sched(&self) -> &RefCell<Scheduler> {
        &self.sched
    }

    fn env(&mut self) -> Option<&mut dyn vis_core::host::EnvHost> {
        self.env
            .as_mut()
            .map(|e| e as &mut dyn vis_core::host::EnvHost)
    }

    fn io(&mut self) -> Option<&mut dyn vis_core::host::IoHost> {
        self.io
            .as_mut()
            .map(|i| i as &mut dyn vis_core::host::IoHost)
    }

    fn rand(&mut self) -> Option<&mut dyn vis_core::host::RandHost> {
        self.rand
            .as_mut()
            .map(|r| r as &mut dyn vis_core::host::RandHost)
    }

    /// **Sóng 126 (VD-523)** — mock chạy tiến trình cho `std.proc.run`.
    fn ngoai_day_du(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        span: Span,
    ) -> Option<Result<KetQua, Abort>> {
        match ten {
            "mock-ok" => Some(Ok(KetQua {
                stdout: format!("{stdin}|{}", args.join(",")),
                stderr: "e".to_string(),
                code: 0,
            })),
            "mock-exit7" => Some(Ok(KetQua {
                stdout: String::new(),
                stderr: "bad".to_string(),
                code: 7,
            })),
            "mock-err" => Some(Err(Abort::Trap(vis_core::trap::Trap::new(
                &vis_diag::COMMAND_CODES[0],
                "host hỏng".to_string(),
                span,
            )))),
            _ => None,
        }
    }

    fn ngoai_day_du_with(
        &mut self,
        ten: &str,
        args: &[String],
        stdin: &str,
        cwd: Option<&str>,
        env: &[(String, String)],
        span: Span,
    ) -> Option<Result<KetQua, Abort>> {
        match ten {
            "mock-with" => Some(Ok(KetQua {
                stdout: format!(
                    "{}|{}|{}",
                    cwd.unwrap_or(""),
                    env.iter()
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect::<Vec<_>>()
                        .join(","),
                    stdin
                ),
                stderr: String::new(),
                code: 0,
            })),
            _ => self.ngoai_day_du(ten, args, stdin, span),
        }
    }

    fn goi_than(&mut self, _: u32, _: Vec<Value>, _: Span) -> R<Value> {
        panic!("test không gọi thân hàm")
    }

    fn spawn_task(&mut self, _: u32, _: Vec<Value>, _: String, _: Span) -> R<Value> {
        panic!("test không spawn")
    }

    fn await_task(&mut self, _: &std::rc::Rc<crate::rt::Task>, _: Span) -> R<Value> {
        panic!("test không await")
    }

    fn join_tasks(&mut self) -> R<()> {
        Ok(())
    }
}

fn goi_lat(id: StdId, args: &[Value]) -> R<Value> {
    let mut h = HostGia::new();
    call_std_slice(&mut h, id, args, Span::default())
}

fn goi_so_huu(id: StdId, args: Vec<Value>) -> R<Value> {
    let mut h = HostGia::new();
    call(&mut h, id.as_str(), args, Span::default())
}

fn loi_msg(e: Abort) -> String {
    match e {
        Abort::Trap(t) => t.msg,
        other => panic!("chờ Trap, được {other:?}"),
    }
}

fn loi_trap(e: Abort) -> vis_core::trap::Trap {
    match e {
        Abort::Trap(t) => t,
        other => panic!("chờ Trap, được {other:?}"),
    }
}

/// Bảng `FUNCS` dựng đúng thứ tự `StdId::index()` ⇒ tra O(1) phải trỏ đúng chữ ký của tên.
/// Nếu macro registry đổi thứ tự, test này bắt ngay thay vì lỗi kiểu lúc chạy.
#[test]
fn funcs_dung_thu_tu_stdid_index() {
    for id in StdId::ALL {
        let f = &FUNCS[id.index()];
        assert_eq!(
            f.name,
            id.as_str(),
            "FUNCS[{}] phải là `{}`",
            id.index(),
            id.as_str()
        );
    }
}

/// Mọi id đều đi qua `kiem_by_id` không panic. Sai số đối số ⇒ thông điệp **giống hệt** cửa
/// `call` cũ (chỉ khác cách tra bảng).
#[test]
fn kiem_by_id_cung_thong_diep_voi_call() {
    for id in StdId::ALL {
        let so = FUNCS[id.index()].params.len();
        let thua = vec![Value::Unit; so + 1];
        let a = chung::kiem_by_id(id, &thua, Span::default()).expect_err("thừa đối số phải lỗi");
        let b = goi_so_huu(id, thua).expect_err("thừa đối số phải lỗi");
        assert_eq!(loi_msg(a), loi_msg(b), "`{}`", id.as_str());
    }
}

/// **ST-984** — hai điểm funnel của `kiem_sig` mang đúng `MsgId`/args (st955 gắn, st973-T1 chỉ ra
/// chưa ca nào assert): arity dùng mẫu `Arity` sẵn có; sai kiểu dùng `ArgTypeMismatch`.
#[test]
fn kiem_sig_gan_msgid_va_args() {
    let e = chung::kiem_by_id(
        StdId::StrUpper,
        &[Value::Str("a".into()), Value::Int(1)],
        Span::default(),
    )
    .unwrap_err();
    let t = loi_trap(e);
    assert_eq!(t.msg_id, Some(vis_diag::MsgId::Arity));
    assert_eq!(
        t.args,
        vec!["str.upper".to_string(), "1".to_string(), "2".to_string()]
    );
    let e = chung::kiem_by_id(StdId::StrUpper, &[Value::Int(1)], Span::default()).unwrap_err();
    let t = loi_trap(e);
    assert_eq!(t.msg_id, Some(vis_diag::MsgId::ArgTypeMismatch));
    assert_eq!(
        t.args,
        vec![
            "str.upper".to_string(),
            "1".to_string(),
            "str".to_string(),
            "1".to_string()
        ]
    );
    assert!(t.msg.contains("đối số 1 cần `str`, được `1`"), "{}", t.msg);
}

/// Hàm thuần chỉ-đọc: lát mượn và Vec sở hữu phải cho **cùng giá trị**.
#[test]
fn call_std_slice_khop_call_cho_ham_thuan() {
    let cases: &[(StdId, Vec<Value>)] = &[
        (StdId::StrCharCount, vec![Value::Str("đ😀x".into())]),
        (StdId::StrUpper, vec![Value::Str("Việt".into())]),
        (StdId::StrTrim, vec![Value::Str("  a b  ".into())]),
        (
            StdId::StrSplit,
            vec![Value::Str("a-b-c".into()), Value::Str("-".into())],
        ),
        (
            StdId::ListSum,
            vec![Value::list(vec![
                Value::Int(1),
                Value::Int(2),
                Value::Int(3),
            ])],
        ),
        (StdId::MapIsEmpty, vec![Value::map(vec![])]),
        (
            StdId::JsonEncode,
            vec![Value::map(vec![(
                Value::Str("k".into()),
                Value::Float(1.5),
            )])],
        ),
    ];
    for (id, args) in cases {
        let a = goi_lat(*id, args).unwrap_or_else(|e| panic!("`{}` lát lỗi: {e:?}", id.as_str()));
        let b = goi_so_huu(*id, args.clone())
            .unwrap_or_else(|e| panic!("`{}` sở hữu lỗi: {e:?}", id.as_str()));
        assert!(
            a.eq_value(&b),
            "`{}`: lát {:?} ≠ sở hữu {:?}",
            id.as_str(),
            a.show(),
            b.show()
        );
    }
}

/// `map.remove`/`map.merge`/`map.insert` cần quyền sở hữu: `std_can_slice` phải loại đúng ba
/// hàm và cửa lát mượn phải trả lỗi rõ ràng thay vì panic.
#[test]
fn chi_map_remove_merge_khong_di_lat_muon() {
    for id in StdId::ALL {
        let mong = !matches!(id, StdId::MapRemove | StdId::MapMerge | StdId::MapInsert);
        assert_eq!(std_can_slice(id), mong, "`{}`", id.as_str());
    }
    let e = goi_lat(
        StdId::MapRemove,
        &[
            Value::map(vec![(Value::Str("a".into()), Value::Int(1))]),
            Value::Str("a".into()),
        ],
    )
    .expect_err("phải từ chối");
    assert!(
        loi_msg(e).contains("quyền sở hữu"),
        "thông điệp phải nêu lý do"
    );
}

/// **Sóng 118 (VD-515)** — `std.env`/`std.io` qua host đầy đủ: `vars` sắp tên, `get`/`has`
/// phân biệt biến rỗng, `temp_dir` lỗi ⇒ `Err(Error)` (không trap), `eprintln` thêm xuống dòng.
#[test]
fn env_io_voi_host_day_du() {
    let mut h = HostGia::new();
    h.env = Some(EnvGia {
        vars: vec![
            ("B".to_string(), "2".to_string()),
            ("A".to_string(), "1".to_string()),
            ("EMPTY".to_string(), String::new()),
        ],
        os: "linux".to_string(),
        arch: "x86_64".to_string(),
        home: Some("/home/vis".to_string()),
        temp: Ok("/tmp".to_string()),
    });
    h.io = Some(IoGia {
        tty: true,
        ..IoGia::default()
    });
    let goi =
        |h: &mut HostGia, id: StdId, args: &[Value]| call_std_slice(h, id, args, Span::default());

    assert!(matches!(
        goi(&mut h, StdId::EnvGet, &[Value::Str("A".into())]).unwrap(),
        Value::Enum(e) if e.variant == "Some" && matches!(&e.args[0], Value::Str(s) if s == "1")
    ));
    assert!(matches!(
        goi(&mut h, StdId::EnvGet, &[Value::Str("KHONG_CO".into())]).unwrap(),
        Value::Enum(e) if e.variant == "None"
    ));
    assert!(matches!(
        goi(&mut h, StdId::EnvHas, &[Value::Str("EMPTY".into())]).unwrap(),
        Value::Bool(true)
    ));
    let vars = goi(&mut h, StdId::EnvVars, &[]).unwrap();
    let Value::Map(m) = &vars else {
        panic!("env.vars phải trả map")
    };
    let keys: Vec<&str> = m
        .keys()
        .map(|k| match k {
            Value::Str(s) => s.as_str(),
            _ => panic!("khoá phải str"),
        })
        .collect();
    assert_eq!(keys, ["A", "B", "EMPTY"], "vars phải sắp theo tên");

    assert!(matches!(
        goi(&mut h, StdId::EnvHomeDir, &[]).unwrap(),
        Value::Enum(e) if e.variant == "Some"
    ));
    assert!(matches!(
        goi(&mut h, StdId::EnvOs, &[]).unwrap(),
        Value::Str(s) if s == "linux"
    ));
    assert!(matches!(
        goi(&mut h, StdId::EnvArch, &[]).unwrap(),
        Value::Str(s) if s == "x86_64"
    ));

    assert!(matches!(
        goi(
            &mut h,
            StdId::IoEprint,
            &[Value::Str("a".into())]
        )
        .unwrap(),
        Value::Enum(e) if e.variant == "Ok"
    ));
    assert!(matches!(
        goi(
            &mut h,
            StdId::IoEprintln,
            &[Value::Str("b".into())]
        )
        .unwrap(),
        Value::Enum(e) if e.variant == "Ok"
    ));
    assert_eq!(h.io.as_ref().unwrap().err, "ab\n");
    assert!(matches!(
        goi(&mut h, StdId::IoIsTty, &[]).unwrap(),
        Value::Bool(true)
    ));
}

/// **Sóng 118 (VD-515)** — không host ⇒ `VS0604`; host trả lỗi ⇒ `Err(Error)` không trap.
#[test]
fn env_io_thieu_host_va_loi_du_lieu() {
    let mut h = HostGia::new();
    for (id, args) in [
        (StdId::EnvGet, vec![Value::Str("A".into())]),
        (StdId::EnvHas, vec![Value::Str("A".into())]),
        (StdId::EnvVars, vec![]),
        (StdId::EnvOs, vec![]),
        (StdId::EnvArch, vec![]),
        (StdId::EnvHomeDir, vec![]),
        (StdId::EnvTempDir, vec![]),
        (StdId::IoEprint, vec![Value::Str("x".into())]),
        (StdId::IoEprintln, vec![Value::Str("x".into())]),
        (StdId::IoIsTty, vec![]),
    ] {
        let e = call_std_slice(&mut h, id, &args, Span::default()).expect_err("phải trap");
        assert!(loi_msg(e).contains("chưa hỗ trợ"), "{}", id.as_str());
    }

    h.env = Some(EnvGia {
        vars: vec![],
        os: "linux".into(),
        arch: "x86_64".into(),
        home: None,
        temp: Err("không có thư mục tạm".into()),
    });
    h.io = Some(IoGia {
        fail: true,
        ..IoGia::default()
    });
    let err = call_std_slice(&mut h, StdId::EnvTempDir, &[], Span::default()).unwrap();
    assert!(matches!(err, Value::Enum(e) if e.variant == "Err"));
    let err = call_std_slice(
        &mut h,
        StdId::IoEprint,
        &[Value::Str("x".into())],
        Span::default(),
    )
    .unwrap();
    assert!(matches!(err, Value::Enum(e) if e.variant == "Err"));
}

/// **Sóng 120 (VD-517)** — `std.rand` với host đầy đủ: seed cố định, biên `int`, uuid format,
/// choice/shuffle; thiếu host ⇒ `VS0604`.
#[test]
fn rand_voi_host_va_thieu_host() {
    let mut h = HostGia::new();
    h.rand = Some(RandGia { state: 0 });
    let goi =
        |h: &mut HostGia, id: StdId, args: &[Value]| call_std_slice(h, id, args, Span::default());
    assert!(matches!(
        goi(&mut h, StdId::RandSeeded, &[Value::Int(7)]).unwrap(),
        Value::Enum(e) if e.variant == "Ok"
    ));
    assert!(matches!(
        goi(&mut h, StdId::RandInt, &[Value::Int(5), Value::Int(5)]).unwrap(),
        Value::Int(5)
    ));
    let x = goi(&mut h, StdId::RandInt, &[Value::Int(-3), Value::Int(3)]).unwrap();
    assert!(matches!(x, Value::Int(v) if (-3..=3).contains(&v)));
    let full = goi(
        &mut h,
        StdId::RandInt,
        &[Value::Int(i64::MIN), Value::Int(i64::MAX)],
    )
    .unwrap();
    assert!(
        matches!(full, Value::Int(_)),
        "dải đầy đủ phải chạy, không tràn"
    );
    assert!(
        goi(&mut h, StdId::RandInt, &[Value::Int(2), Value::Int(1)]).is_err(),
        "min > max phải trap"
    );
    let f = goi(&mut h, StdId::RandFloat, &[]).unwrap();
    assert!(matches!(f, Value::Float(v) if (0.0..1.0).contains(&v)));
    assert!(matches!(
        goi(&mut h, StdId::RandBool, &[]).unwrap(),
        Value::Bool(_)
    ));
    let b = goi(&mut h, StdId::RandBytes, &[Value::Int(7)]).unwrap();
    let ok_bytes = matches!(&b, Value::List(xs) if xs.len() == 7
        && xs
            .iter()
            .all(|x| matches!(x, Value::Int(n) if (0..=255).contains(n))));
    assert!(ok_bytes);
    let u = goi(&mut h, StdId::RandUuid, &[]).unwrap();
    assert!(
        matches!(&u, Value::Str(s) if s.len() == 36 && s.as_bytes()[14] == b'4' && matches!(s.as_bytes()[19], b'8' | b'9' | b'a' | b'b'))
    );
    let c = goi(
        &mut h,
        StdId::RandChoice,
        &[Value::list(vec![
            Value::Str("a".into()),
            Value::Str("b".into()),
        ])],
    )
    .unwrap()
    .into_some()
    .expect("rand.choice phải trả Some");
    assert!(matches!(&c, Value::Str(s) if s == "a" || s == "b"));
    let rong = goi(&mut h, StdId::RandChoice, &[Value::list(vec![])]).unwrap();
    assert!(rong.is_none(), "rand.choice([]) phải None");
    let sh = goi(
        &mut h,
        StdId::RandShuffle,
        &[Value::list(vec![
            Value::Int(1),
            Value::Int(2),
            Value::Int(3),
        ])],
    )
    .unwrap();
    let mut xs: Vec<i64> = match sh {
        Value::List(v) => v
            .iter()
            .map(|x| match x {
                Value::Int(n) => *n,
                _ => panic!("shuffle phải list[int]"),
            })
            .collect(),
        _ => panic!("shuffle phải list"),
    };
    xs.sort_unstable();
    assert_eq!(xs, [1, 2, 3]);

    let mut h2 = HostGia::new();
    for (id, args) in [
        (StdId::RandSeeded, vec![Value::Int(1)]),
        (StdId::RandInt, vec![Value::Int(0), Value::Int(1)]),
        (StdId::RandFloat, vec![]),
        (StdId::RandBool, vec![]),
        (StdId::RandBytes, vec![Value::Int(1)]),
        (StdId::RandUuid, vec![]),
        (StdId::RandChoice, vec![Value::list(vec![Value::Int(1)])]),
        (StdId::RandShuffle, vec![Value::list(vec![Value::Int(1)])]),
    ] {
        let e = call_std_slice(&mut h2, id, &args, Span::default()).expect_err("phải trap");
        assert!(loi_msg(e).contains("chưa hỗ trợ"), "{}", id.as_str());
    }
}

/// **Sóng 121 (VD-518)** — `time.sleep_ms` sync-only + `io.read_stdin` qua host; validate
/// âm/trần, frame async trả `Err` rõ, thiếu host ⇒ `VS0604`.
#[test]
fn sleep_va_read_stdin() {
    let mut h = HostGia::new();
    h.io = Some(IoGia {
        stdin: "xin chào\n".to_string(),
        ..IoGia::default()
    });
    let goi =
        |h: &mut HostGia, id: StdId, args: &[Value]| call_std_slice(h, id, args, Span::default());

    // sleep 0: Ok ngay.
    assert!(matches!(
        goi(&mut h, StdId::TimeSleepMs, &[Value::Int(0)]).unwrap(),
        Value::Enum(e) if e.variant == "Ok"
    ));
    // sleep 20 ms: đo biên lỏng, không assert đẳng thức.
    let t0 = std::time::Instant::now();
    assert!(matches!(
        goi(&mut h, StdId::TimeSleepMs, &[Value::Int(20)]).unwrap(),
        Value::Enum(e) if e.variant == "Ok"
    ));
    assert!(t0.elapsed().as_millis() >= 15, "sleep phải thật sự chờ");
    // Âm và vượt trần: Err dữ liệu (Result.Err), không trap/panic.
    for ms in [-1, 86_400_001] {
        assert!(matches!(
            goi(&mut h, StdId::TimeSleepMs, &[Value::Int(ms)]).unwrap(),
            Value::Enum(e) if e.variant == "Err"
        ));
    }

    // read_stdin trả nguyên văn (UTF-8 lossy ở native; mock đã là str).
    assert!(matches!(
        goi(&mut h, StdId::IoReadStdin, &[]).unwrap(),
        Value::Enum(e) if e.variant == "Ok" && matches!(&e.args[0], Value::Str(s) if s == "xin chào\n")
    ));

    // read_line: từng dòng một, hết dữ liệu trả chuỗi rỗng.
    assert!(matches!(
        goi(&mut h, StdId::IoReadLine, &[]).unwrap(),
        Value::Enum(e) if e.variant == "Ok" && matches!(&e.args[0], Value::Str(s) if s == "xin chào")
    ));
    assert!(matches!(
        goi(&mut h, StdId::IoReadLine, &[]).unwrap(),
        Value::Enum(e) if e.variant == "Ok" && matches!(&e.args[0], Value::Str(s) if s.is_empty())
    ));

    // Host I/O lỗi ⇒ Err dữ liệu.
    h.io.as_mut().unwrap().fail = true;
    assert!(matches!(
        goi(&mut h, StdId::IoReadStdin, &[]).unwrap(),
        Value::Enum(e) if e.variant == "Err"
    ));
    h.io.as_mut().unwrap().fail = false;

    // Frame async bật (ST-843/ADR-021): sleep 0 trả Ok ngay; sleep > 0 trả Pending (timer
    // hợp tác) chứ không block/không Err. `io.read_stdin` vẫn Err vì không có đường hợp tác.
    h.sched.borrow_mut().frame.enabled = true;
    assert!(matches!(
        goi(&mut h, StdId::TimeSleepMs, &[Value::Int(0)]).unwrap(),
        Value::Enum(e) if e.variant == "Ok"
    ));
    assert!(matches!(
        goi(&mut h, StdId::TimeSleepMs, &[Value::Int(20)]),
        Err(Abort::Pending(_))
    ));
    assert!(matches!(
        goi(&mut h, StdId::IoReadStdin, &[]).unwrap(),
        Value::Enum(e) if e.variant == "Err"
    ));
    h.sched.borrow_mut().frame.enabled = false;

    // Thiếu host I/O ⇒ VS0604.
    let mut h2 = HostGia::new();
    let e = call_std_slice(&mut h2, StdId::IoReadStdin, &[], Span::default()).unwrap_err();
    assert!(loi_msg(e).contains("chưa hỗ trợ"));
}

/// **ST-843 (ADR-021)** — timer hợp tác: đăng ký Pending, event fire đánh thức frame, retry
/// trả `Ok` và dọn sạch reg/event (không rò).
#[test]
fn frame_sleep_timer_dang_ky_wake_va_don_sach() {
    use crate::rt::Waiter;
    use vis_core::value::Wait;

    let span = Span::default();
    let mut s = Scheduler::new();
    s.frame_enable_for_test(vec![], vec![]);
    s.frame.current = 1;
    assert!(matches!(
        s.frame_reactor_sleep(10, span),
        Err(Abort::Pending(_))
    ));
    assert_eq!(s.frame.reactor.regs.len(), 1);
    let key = s.frame.reactor.regs[0].key;
    s.frame_register(Waiter {
        frame: 1,
        wait: Wait::Reactor { key, gen: 0 },
        gen: 0,
    });
    // Đường fake: frame_idle fire event timer ngay (tất định).
    assert_eq!(s.frame_next(), Some(1), "timer phải đánh thức frame 1");
    assert!(matches!(
        s.frame_reactor_sleep(10, span),
        Ok(Value::Enum(e)) if e.variant == "Ok"
    ));
    assert!(s.frame.reactor.regs.is_empty(), "reg phải được dọn");
    assert!(s.frame.reactor.events.is_empty(), "event phải được dọn");
}

/// **ST-1237** — 5 helper `chuoi/so/danh_sach/ban_do/ban_do_so_huu` gắn `ArgTypeMismatch`
/// (câu Vi giữ nguyên; bản dịch dùng mẫu sẵn có của `kiem_sig`).
#[test]
fn st1237_helper_arg_type_mismatch_gan_msgid() {
    use crate::stdlib::helper::chung;
    let span = Span::new(0, 0);
    let loi = |e: Abort, want: &str, shown: &str| match e {
        Abort::Trap(t) => {
            assert_eq!(t.msg_id, Some(vis_diag::MsgId::ArgTypeMismatch), "{t:?}");
            assert_eq!(
                t.args,
                [
                    "f".to_string(),
                    "2".to_string(),
                    want.to_string(),
                    shown.to_string()
                ]
            );
            let en =
                vis_diag::render_chi_tiet(t.code, t.msg_id, &t.args, vis_diag::Lang::En, &t.msg);
            assert!(en.contains("must be"), "{en}");
            assert!(en.contains(want), "{en}");
            assert!(!en.contains("cần"), "{en}");
            assert!(t.msg.contains("đối số 2"), "Vi giữ nguyên: {}", t.msg);
        }
        other => panic!("phải trap, được {other:?}"),
    };
    loi(
        chung::chuoi("f", &Value::Int(5), 1, span).unwrap_err(),
        "str",
        "5",
    );
    loi(
        chung::so("f", &Value::Str("x".to_string()), 1, span).unwrap_err(),
        "int",
        "x",
    );
    loi(
        chung::danh_sach("f", &Value::Int(5), 1, span).unwrap_err(),
        "list",
        "5",
    );
    loi(
        chung::ban_do("f", &Value::Int(5), 1, span).unwrap_err(),
        "map",
        "5",
    );
    let mut v = Value::Int(5);
    loi(
        chung::ban_do_so_huu("f", &mut v, 1, span).unwrap_err(),
        "map",
        "5",
    );
}
