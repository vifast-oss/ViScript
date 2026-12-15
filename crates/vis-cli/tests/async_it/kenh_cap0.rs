// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-94 (VD-112)** — kênh: `close`/`recv`/`send` sau close, deadlock `VS0505` **không treo**, và
//! **drain task `Moi`** (spawn không await vẫn join cuối, kể cả lỗi). Mọi ca chạy **cả hai đường**,
//! so **byte**.
//!
//! **ST-409f (`ADR-012` Pha 1, `VD-476`)** — `chan[T](0)` **là rendezvous hợp lệ** (không còn bị
//! từ chối lúc tạo): `send` chờ tới khi có `recv` và ngược lại; chương trình có `chan`/`spawn`/`await`
//! được định tuyến qua **frame driver** (`hir_can_frame`), nên khi không còn tác vụ nào chạy được vẫn
//! có `VS0505` tất định thay vì treo/exit 1 im lặng.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

type Kq = (i32, Vec<u8>, String);

fn tam(tag: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static DEM: AtomicUsize = AtomicUsize::new(0);
    let d = std::env::temp_dir().join(format!(
        "vis-kenh94-{tag}-{}-{}",
        std::process::id(),
        DEM.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tmp");
    d
}

fn chay(d: &Path, ten: &str, vm: bool) -> (Kq, Duration) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_vis"));
    c.current_dir(d).arg("run").arg("--no-strict-caps");
    if vm {
        c.arg("--no-cache");
    } else {
        c.arg("--interp");
    }
    let t0 = Instant::now();
    let o = c.arg(ten).output().expect("chạy vis");
    (
        (
            o.status.code().unwrap_or(-1),
            o.stdout,
            String::from_utf8_lossy(&o.stderr).to_string(),
        ),
        t0.elapsed(),
    )
}

/// Ghi + chạy hai đường; khẳng định **byte y hệt**; trả `(kết quả, thời gian chậm nhất)`.
fn ca(d: &Path, ten: &str, src: &str) -> (Kq, Duration) {
    let f = d.join(format!("{ten}.vis"));
    std::fs::write(
        &f,
        format!("# SPDX-License-Identifier: MIT OR Apache-2.0\n{src}"),
    )
    .expect("ghi");
    let (a, ta) = chay(d, &format!("{ten}.vis"), false);
    let (b, tb) = chay(d, &format!("{ten}.vis"), true);
    assert_eq!(a, b, "hai đường lệch ({ten}):\n interp {a:?}\n vm {b:?}");
    (a, ta.max(tb))
}

/// (1) `chan[T](0)` **literal** + `send` không ai nhận ⇒ **deadlock** `VS0505` (rendezvous),
/// exit 101, **không treo** (<5 s).
#[test]
fn chan_0_literal_send_mot_minh_la_deadlock() {
    let d = tam("lit");
    let (a, dt) = ca(
        &d,
        "c0",
        "fn main():\n    let c = chan[int](0)\n    let _ = c.send(1)\n",
    );
    assert_eq!(a.0, 101, "R9/C1: lỗi chạy có mã ⇒ 101: {:?}", a);
    let e = &a.2;
    assert!(
        e.contains("VS0505") && e.contains("rendezvous"),
        "chan(0) phải là deadlock rendezvous: {e}"
    );
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (2) capacity 0 **động** (`let n = 0`) ⇒ `send` một mình vẫn `VS0505`, exit 101, không treo.
#[test]
fn chan_0_dong_runtime_vs0505() {
    let d = tam("dong");
    let (a, dt) = ca(
        &d,
        "cd",
        "fn main():\n    let n = 0\n    let c = chan[int](n)\n    let _ = c.send(1)\n",
    );
    assert_eq!(a.0, 101, "R9/C1: lỗi chạy có mã ⇒ 101: {:?}", a);
    let e = &a.2;
    assert!(
        e.contains("VS0505") && e.contains("rendezvous"),
        "chan(0) phải là deadlock rendezvous: {e}"
    );
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (3) `chan[T](0)` trong **hàm** (không chỉ `main`) **không dùng** ⇒ hợp lệ, exit 0, in `0`.
#[test]
fn chan_0_trong_ham_khong_dung_van_chay() {
    let d = tam("ham");
    let (a, dt) = ca(
        &d,
        "h",
        "fn mo() -> int:\n    let c = chan[int](0)\n    0\n\nfn main():\n    print(mo())\n",
    );
    assert_eq!(a.0, 0, "chan(0) không dùng phải chạy được: {a:?}");
    assert_eq!(a.1, b"0\n");
    assert_eq!(a.2, "", "không được có chẩn đoán: {:?}", a.2);
    assert!(dt < Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&d);
}

/// (4) `chan(0)` không còn treo: đo < 5 s trên cả hai đường.
#[test]
fn chan_0_do_thoi_gian_khong_treo() {
    let d = tam("time");
    let (_, dt) = ca(
        &d,
        "t",
        "fn main():\n    let c = chan[str](0)\n    c.close()\n    print(c.recv())\n",
    );
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (5) `recv` **sau close** ⇒ `None` (cả hai đường, byte y hệt).
#[test]
fn recv_sau_close_none() {
    let d = tam("recv");
    let (a, _) = ca(
        &d,
        "r",
        "fn main():\n    let c = chan[int](1)\n    c.close()\n    print(c.recv())\n    print(c.recv())\n",
    );
    assert_eq!(a.0, 0, "{:?}", a);
    assert_eq!(a.1, b"None\nNone\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (6) `send` **sau close** ⇒ `VS0504`, exit 1 (cả hai đường).
#[test]
fn send_sau_close_vs0504() {
    let d = tam("send");
    let (a, _) = ca(
        &d,
        "s",
        "fn main():\n    let c = chan[int](1)\n    c.close()\n    let _ = c.send(1)\n",
    );
    assert_eq!(a.0, 101, "R9/C1: lỗi chạy có mã ⇒ 101: {:?}", a);
    assert!(a.2.contains("VS0504"));
    let _ = std::fs::remove_dir_all(&d);
}

/// (7) `recv` kênh **rỗng chưa close**, không task ⇒ `VS0505`, **< 5 s**.
#[test]
fn recv_rong_khong_task_vs0505() {
    let d = tam("rong");
    let (a, dt) = ca(
        &d,
        "e",
        "fn main():\n    let c = chan[int](1)\n    print(c.recv())\n",
    );
    assert_eq!(a.0, 101, "R9/C1: lỗi chạy có mã ⇒ 101: {:?}", a);
    assert!(a.2.contains("VS0505"));
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (8) task **spawn không await** vẫn in ra (drain join cuối).
#[test]
fn drain_task_in_khong_await() {
    let d = tam("drain");
    let (a, _) = ca(
        &d,
        "d",
        "async fn in_so(n: int) -> int:\n    print(n)\n    n\n\nlet t = spawn in_so(7)\nprint(\"main\")\n",
    );
    assert_eq!(a.0, 0, "{:?}", a);
    assert_eq!(a.1, b"main\n7\n");
    let _ = std::fs::remove_dir_all(&d);
}

/// (9) task **lỗi** không await ⇒ `VS0506`, exit 1.
#[test]
fn drain_task_loi_vs0506() {
    let d = tam("loi");
    let (a, _) = ca(
        &d,
        "l",
        "async fn hong() -> int:\n    1 // 0\n\nlet t = spawn hong()\nprint(\"main\")\n",
    );
    assert_eq!(a.0, 101, "R9/C1: lỗi chạy có mã ⇒ 101: {:?}", a);
    assert!(a.2.contains("VS0506"));
    let _ = std::fs::remove_dir_all(&d);
}

/// (10) **100 task** spawn không await ⇒ đủ 100 dòng, **thứ tự spawn** (0..99), hai đường byte y hệt.
#[test]
fn drain_100_task_thu_tu_tat_dinh() {
    let d = tam("100");
    let mut src = String::from("async fn in_so(n: int) -> int:\n    print(n)\n    n\n\n");
    src.push_str("var i = 0\nwhile i < 100:\n    let t = spawn in_so(i)\n    i = i + 1\n");
    let (a, _) = ca(&d, "n", &src);
    assert_eq!(a.0, 0, "{:?}", a);
    let out = String::from_utf8(a.1).expect("utf8");
    let dong: Vec<&str> = out.lines().collect();
    assert_eq!(dong.len(), 100, "{out:?}");
    for (i, l) in dong.iter().enumerate() {
        assert_eq!(*l, i.to_string(), "thứ tự spawn: {out:?}");
    }
    let _ = std::fs::remove_dir_all(&d);
}

/// (11) **ST-316b (`#145`) + ST-409f (`ADR-012`)** — `chan(0)` **không** bị tyck chặn (`vis check`
/// xanh) và **không** bị từ chối lúc tạo ở runtime; chỉ `send`/`recv` **một mình** mới là deadlock
/// `VS0505` (exit 101).
#[test]
fn check_khong_chan_runtime_moi_tu_choi() {
    let d = tam("check0");
    let src =
        "# SPDX-License-Identifier: MIT OR Apache-2.0\nfn main():\n    let c = chan[int](0)\n";
    let f = d.join("c0.vis");
    std::fs::write(&f, src).expect("ghi");
    let o = Command::new(env!("CARGO_BIN_EXE_vis"))
        .current_dir(&d)
        .args(["check", "c0.vis"])
        .output()
        .expect("chạy vis check");
    assert_eq!(o.status.code(), Some(0), "tyck KHÔNG được chặn `cap == 0`");
    let out = String::from_utf8_lossy(&o.stdout);
    assert!(out.contains("ok 1"), "{out}");
    assert!(
        !out.contains("VS0505"),
        "VS0505 là lỗi runtime, không phải tĩnh: {out}"
    );
    let (a, dt) = ca(&d, "c0", "fn main():\n    let c = chan[int](0)\n");
    assert_eq!(a.0, 0, "tạo chan(0) không được lỗi: {a:?}");
    assert_eq!(a.2, "", "{a:?}");
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

// ---------- ST-409f: `chan(0)` **rendezvous** chạy thật (không chỉ deadlock) ----------

/// (12) **rendezvous một phát** — task `async` gửi, `main` nhận ⇒ `Some(7)`, exit 0, hai đường byte y hệt.
#[test]
fn rendezvous_mot_phat_hai_duong() {
    let d = tam("rdv1");
    let (a, dt) = ca(
        &d,
        "r1",
        "async fn san(c: chan[int]) -> int:\n    let _ = c.send(7)\n    0\n\nfn main():\n    let c = chan[int](0)\n    let t = spawn san(c)\n    print(c.recv())\n",
    );
    assert_eq!(a.0, 0, "{a:?}");
    assert_eq!(a.1, b"Some(7)\n");
    assert_eq!(a.2, "", "không được có chẩn đoán: {:?}", a.2);
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (13) **ping-pong 20 vòng** — mỗi vòng `main` gửi, task nhận rồi gửi lại ⇒ thứ tự tất định,
/// exit 0, hai đường byte y hệt (`chan(0)` là điểm hẹn, không phải hàng đợi).
#[test]
fn rendezvous_ping_pong_tat_dinh() {
    let d = tam("rdv2");
    let src = concat!(
        "async fn di_ve(c: chan[int]) -> int:\n",
        "    var i = 0\n",
        "    while i < 20:\n",
        "        match c.recv():\n",
        "            Some(x):\n",
        "                let _ = c.send(x)\n",
        "            None:\n",
        "                let _ = 0\n",
        "        i = i + 1\n",
        "    0\n",
        "\n",
        "fn main():\n",
        "    let c = chan[int](0)\n",
        "    let t = spawn di_ve(c)\n",
        "    var i = 0\n",
        "    while i < 20:\n",
        "        let _ = c.send(i)\n",
        "        print(c.recv())\n",
        "        i = i + 1\n",
    );
    let (a, dt) = ca(&d, "r2", src);
    assert_eq!(a.0, 0, "{a:?}");
    let out = String::from_utf8(a.1).expect("utf8");
    let dong: Vec<&str> = out.lines().collect();
    assert_eq!(dong.len(), 20, "{out:?}");
    for (i, l) in dong.iter().enumerate() {
        assert_eq!(*l, format!("Some({i})"), "thứ tự ping-pong: {out:?}");
    }
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (14) **nhiều sender** trên cùng `chan(0)` — hai task cùng gửi, `main` nhận đủ **hai** giá trị
/// theo thứ tự spawn (hàng đợi chờ là **FIFO**), exit 0, hai đường byte y hệt.
#[test]
fn rendezvous_hai_sender_thu_tu_spawn() {
    let d = tam("rdv3");
    let src = concat!(
        "async fn gui(c: chan[int], x: int) -> int:\n",
        "    let _ = c.send(x)\n",
        "    0\n",
        "\n",
        "fn main():\n",
        "    let c = chan[int](0)\n",
        "    let t1 = spawn gui(c, 1)\n",
        "    let t2 = spawn gui(c, 2)\n",
        "    print(c.recv())\n",
        "    print(c.recv())\n",
    );
    let (a, dt) = ca(&d, "r3", src);
    assert_eq!(a.0, 0, "{a:?}");
    assert_eq!(a.1, b"Some(1)\nSome(2)\n", "{:?}", a.1);
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (15) `close` khi **sender đang chờ** rendezvous ⇒ task lỗi `VS0506` bọc `VS0504`, exit 101,
/// **không treo** (<5 s) — cùng byte ở hai đường.
#[test]
fn rendezvous_close_khi_sender_dang_cho() {
    let d = tam("rdv4");
    let src = concat!(
        "async fn gui(c: chan[int]) -> int:\n",
        "    let _ = c.send(1)\n",
        "    0\n",
        "\n",
        "fn main():\n",
        "    let c = chan[int](0)\n",
        "    let t = spawn gui(c)\n",
        "    c.close()\n",
        "    print(\"done\")\n",
    );
    let (a, dt) = ca(&d, "r4", src);
    assert_eq!(a.0, 101, "R9/C1: lỗi chạy có mã ⇒ 101: {a:?}");
    assert_eq!(a.1, b"done\n", "{:?}", a.1);
    assert!(
        a.2.contains("VS0506") && a.2.contains("VS0504"),
        "phải là lỗi task bọc `send` sau close: {:?}",
        a.2
    );
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}

/// (16) **`recv` chờ trước, `send` sau** (đảo thứ tự) — điểm hẹn vẫn khớp, exit 0; chứng minh
/// `chan(0)` không đòi hỏi thứ tự cố định như hàng đợi có capacity.
#[test]
fn rendezvous_recv_truoc_send_sau() {
    let d = tam("rdv5");
    let src = concat!(
        "async fn gui(c: chan[int]) -> int:\n",
        "    let _ = c.send(9)\n",
        "    0\n",
        "\n",
        "fn main():\n",
        "    let c = chan[int](0)\n",
        "    let t = spawn gui(c)\n",
        "    let x = c.recv()\n",
        "    print(x)\n",
    );
    let (a, dt) = ca(&d, "r5", src);
    assert_eq!(a.0, 0, "{a:?}");
    assert_eq!(a.1, b"Some(9)\n");
    assert!(dt < Duration::from_secs(5), "treo {dt:?}");
    let _ = std::fs::remove_dir_all(&d);
}
