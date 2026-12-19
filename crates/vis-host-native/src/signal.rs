// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-1436 (0.15-2C/VD-1032)** — hook tín hiệu OS cho `vis run` (native):
//! Unix `SIGINT`→130 / `SIGTERM`→143, Windows Ctrl-C→130 (qua `tokio::signal` sẵn có).
//!
//! - Khi `http.serve`/`http.serve_once` đang chạy (`vis_core::signal::http_dang_chay()`):
//!   tín hiệu đầu tiên đặt cờ dừng mềm để HTTP server drain (ngừng accept, đóng keep-alive
//!   nhàn rỗi, hoàn tất request đang xử lý); tín hiệu lần hai thoát ngay theo mã tín hiệu.
//! - Khi không có HTTP server: thoát ngay với mã 130/143 như hành vi shell thông thường.
//! - Chỉ bật khi feature `http2` (feature mặc định của `vis-cli` kéo `tokio`); core build
//!   không có feature này giữ nguyên hành vi tín hiệu mặc định của OS.
//!
//! Thread watcher chạy một runtime tokio một luồng riêng, đăng ký xong signal stream rồi mới
//! gửi tín hiệu sẵn sàng cho `cai_dat()` (không đua với lúc chương trình bắt đầu).

use std::sync::mpsc;
use std::sync::OnceLock;
use std::time::Duration;

static MOT_LAN: OnceLock<Result<(), String>> = OnceLock::new();

/// Cài hook tín hiệu một lần cho tiến trình; idempotent và chờ tới khi đăng ký xong.
pub fn cai_dat() -> Result<(), String> {
    MOT_LAN
        .get_or_init(|| {
            let (tx, rx) = mpsc::channel::<Result<(), String>>();
            let spawn = std::thread::Builder::new()
                .name("vis-signal".into())
                .spawn(move || {
                    let rt = match tokio::runtime::Builder::new_current_thread()
                        .enable_all()
                        .build()
                    {
                        Ok(r) => r,
                        Err(e) => {
                            let _ = tx.send(Err(format!("không tạo được runtime tín hiệu: {e}")));
                            return;
                        }
                    };
                    rt.block_on(async move {
                        #[cfg(unix)]
                        {
                            use std::task::Poll;
                            use tokio::signal::unix::{signal, SignalKind};
                            let mut si = match signal(SignalKind::interrupt()) {
                                Ok(s) => s,
                                Err(e) => {
                                    let _ = tx.send(Err(format!("không đăng ký được SIGINT: {e}")));
                                    return;
                                }
                            };
                            let mut st = match signal(SignalKind::terminate()) {
                                Ok(s) => s,
                                Err(e) => {
                                    let _ =
                                        tx.send(Err(format!("không đăng ký được SIGTERM: {e}")));
                                    return;
                                }
                            };
                            let _ = tx.send(Ok(()));
                            loop {
                                let ma = std::future::poll_fn(|cx| {
                                    if si.poll_recv(cx).is_ready() {
                                        return Poll::Ready(130u8);
                                    }
                                    if st.poll_recv(cx).is_ready() {
                                        return Poll::Ready(143u8);
                                    }
                                    Poll::Pending
                                })
                                .await;
                                xu_ly(ma);
                            }
                        }
                        #[cfg(windows)]
                        {
                            let mut cc = match tokio::signal::windows::ctrl_c() {
                                Ok(s) => s,
                                Err(e) => {
                                    let _ = tx.send(Err(format!("không đăng ký được Ctrl-C: {e}")));
                                    return;
                                }
                            };
                            let _ = tx.send(Ok(()));
                            loop {
                                cc.recv().await;
                                xu_ly(130);
                            }
                        }
                        #[cfg(not(any(unix, windows)))]
                        {
                            let _ =
                                tx.send(Err("nền này chưa hỗ trợ hook tín hiệu OS".to_string()));
                        }
                    });
                });
            if let Err(e) = spawn {
                return Err(format!("không spawn được luồng tín hiệu: {e}"));
            }
            match rx.recv_timeout(Duration::from_secs(3)) {
                Ok(kq) => kq,
                Err(e) => Err(format!("không nhận được xác nhận hook tín hiệu: {e}")),
            }
        })
        .clone()
}

/// Xử lý một tín hiệu với mã thoát shell (`130`/`143`).
fn xu_ly(ma: u8) {
    if vis_core::signal::http_dang_chay() {
        if vis_core::signal::da_yeu_cau_dung() {
            // Tín hiệu lần hai: buộc thoát ngay kể cả khi drain chưa xong.
            std::process::exit(ma as i32);
        }
        vis_core::signal::yeu_cau_dung();
    } else {
        std::process::exit(ma as i32);
    }
}
