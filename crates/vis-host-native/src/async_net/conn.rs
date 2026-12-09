// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-286 (R0c)** — quản lý kết nối của [`super::AsyncNet`]: cấp/thu hồi handle
//! `C<n>`/`L<n>`, connect `N:<addr>`, write `W:<tay>`, và toàn bộ kênh TLS (`T:<addr>`,
//! handshake rustls nonblocking, đọc/ghi plaintext cho host đồng bộ).
//!
//! Tách khỏi `async_net.rs` để giữ luật R1 (≤ 1500 dòng/tệp). Đây là module con nên vẫn
//! truy cập được field private của `AsyncNet`; method dùng từ module cha/sibling đánh dấu
//! `pub(super)`. **0 đổi hành vi** — chỉ di chuyển mã nguyên văn (ST-286).

use super::*;

#[cfg(feature = "tls")]
#[path = "conn/tls.rs"]
mod tls;

impl AsyncNet {
    /// **Sóng 161 (VD-559)** — trả `Err` thay vì panic khi tài nguyên OS cạn (`Poll`/`Waker`
    /// cần fd; `ulimit -n` thấp làm `mio` trả `TooManyOpenFiles`). CLI/host dùng hàm này để in
    /// thông điệp user-facing + exit khác 101; embedder cũ dùng [`Self::new`].
    pub fn try_new(giai_thich: bool) -> std::io::Result<Self> {
        let poll = Poll::new()?;
        let waker = Waker::new(poll.registry(), Token(usize::MAX))?;
        #[cfg(feature = "tls")]
        let host_poll = Poll::new()?;
        Ok(Self {
            streams: HashMap::new(),
            listeners: HashMap::new(),
            #[cfg(feature = "tls")]
            tls: HashMap::new(),
            #[cfg(feature = "tls")]
            tls_connects: HashMap::new(),
            #[cfg(feature = "tls")]
            cau_hinh_tls: None,
            #[cfg(feature = "async-h2")]
            h2: HashMap::new(),
            #[cfg(feature = "async-h2")]
            h2_users: HashMap::new(),
            #[cfg(feature = "async-h2")]
            h2_theo_authority: HashMap::new(),
            #[cfg(feature = "async-h2")]
            tls_alias: HashMap::new(),
            #[cfg(feature = "async-h2")]
            h1_authority: HashSet::new(),
            #[cfg(feature = "async-h2")]
            h2_idle: HashMap::new(),
            #[cfg(feature = "async-h2")]
            next_h2: 0,
            http1_idle: HashMap::new(),
            poll,
            events: Events::with_capacity(128),
            waker,
            wake_nguon: HashSet::new(),
            #[cfg(feature = "tls")]
            host_poll,
            #[cfg(feature = "tls")]
            host_events: Events::with_capacity(16),
            tokens: HashMap::new(),
            token_nguon: HashMap::new(),
            nguon_tokens: HashMap::new(),
            poll_token: HashMap::new(),
            poll_nguon: HashMap::new(),
            token_wants: HashMap::new(),
            next_poll: 0,
            connects: HashSet::new(),
            writes: HashMap::new(),
            frame_tay: HashMap::new(),
            frame_h2: HashMap::new(),
            next_conn: 0,
            next_listen: 0,
            giai_thich,
        })
    }

    /// **Sóng 161 (VD-559)** — giữ chữ ký cũ `new(bool) -> Self` cho embedder (source-compatible
    /// từ trước S159). CLI dùng [`Self::try_new`]; panic chỉ xảy ra khi môi trường cạn fd — như
    /// hành vi trước S159.
    pub fn new(giai_thich: bool) -> Self {
        Self::try_new(giai_thich).expect("khởi tạo reactor mạng (kiểm `ulimit -n`)")
    }

    pub(super) fn nhat_ky(&self, thao_tac: &str, p: &str) {
        if self.giai_thich {
            eprintln!("NET {thao_tac} {p}");
        }
    }

    pub(super) fn target_of(h: &str) -> &str {
        if let Some(x) = h.strip_prefix(FRAME_NET_WRITE) {
            x
        } else {
            h
        }
    }

    /// Khoá connect của HTTP async có hậu tố `|frame` để hai task cùng host không chung state.
    pub(super) fn dia_chi_cua_khoa_noi<'a>(key: &'a str, tien_to: &str) -> &'a str {
        let raw = key.strip_prefix(tien_to).unwrap_or(key);
        raw.split_once('|').map(|(a, _)| a).unwrap_or(raw)
    }

    pub(super) fn dat_c(&mut self, s: MioStream) -> String {
        self.next_conn += 1;
        let h = format!("C{}", self.next_conn);
        self.streams.insert(h.clone(), s);
        h
    }

    pub(super) fn dat_l(&mut self, l: MioListener) -> String {
        self.next_listen += 1;
        let h = format!("L{}", self.next_listen);
        self.listeners.insert(h.clone(), l);
        h
    }

    #[cfg(feature = "tls")]
    pub(super) fn dat_tls(&mut self, t: TlsChan) -> String {
        self.next_conn += 1;
        let h = format!("C{}", self.next_conn);
        self.tls.insert(h.clone(), t);
        h
    }

    /// **VS3-W2** — khoá thực để tra fd/state: alias `T:…|frame` → canonical trong lúc handshake.
    pub(super) fn khoa_thuc(&self, key: &str) -> String {
        #[cfg(feature = "async-h2")]
        if key.starts_with('H') {
            return Self::h2_base(key).to_string();
        }
        #[cfg(feature = "async-h2")]
        if key.starts_with(FRAME_TLS_CONNECT) {
            if let Some(c) = self.tls_alias.get(key) {
                return c.clone();
            }
            return self.khoa_tls_canonical(key);
        }
        key.to_string()
    }

    pub(super) fn try_connect(&mut self, key: &str) -> ReactorIoOutcome {
        let addr_text = Self::dia_chi_cua_khoa_noi(key, FRAME_NET_CONNECT);
        let addr = match loopback_addr(addr_text) {
            Ok(a) => a,
            Err(e) => return ReactorIoOutcome::Err(e),
        };
        if !self.connects.contains(key) {
            let s = match mio::net::TcpStream::connect(addr) {
                Ok(s) => s,
                Err(e) => {
                    return ReactorIoOutcome::Err(format!("nối tới `{addr_text}` thất bại: {e}"))
                }
            };
            self.streams.insert(key.to_string(), s);
            self.connects.insert(key.to_string());
            return ReactorIoOutcome::WouldBlock;
        }
        let Some(s) = self.streams.get(key) else {
            self.connects.remove(key);
            return ReactorIoOutcome::Err(format!("tay nối `{addr_text}` đã đóng"));
        };
        match s.take_error() {
            Ok(Some(e)) => {
                self.streams.remove(key);
                self.connects.remove(key);
                return ReactorIoOutcome::Err(format!("nối tới `{addr_text}` thất bại: {e}"));
            }
            Err(e) => {
                self.streams.remove(key);
                self.connects.remove(key);
                return ReactorIoOutcome::Err(format!("lỗi kiểm tra nối `{addr_text}`: {e}"));
            }
            Ok(None) => {}
        }
        // take_error() chỉ báo lỗi; phải kiểm peer_addr để chắc đã nối xong.
        match s.peer_addr() {
            Ok(_) => {
                let Some(s) = self.streams.remove(key) else {
                    return ReactorIoOutcome::Err(format!("tay nối `{addr_text}` biến mất"));
                };
                self.connects.remove(key);
                let h = self.dat_c(s);
                self.doi_khoa_nguon(key, &h);
                ReactorIoOutcome::Accepted(h)
            }
            Err(e) if la_would_block(&e) || e.kind() == ErrorKind::NotConnected => {
                ReactorIoOutcome::WouldBlock
            }
            Err(e) => {
                self.streams.remove(key);
                self.connects.remove(key);
                ReactorIoOutcome::Err(format!("nối tới `{addr_text}` thất bại: {e}"))
            }
        }
    }

    pub(super) fn try_write(&mut self, key: &str) -> ReactorIoOutcome {
        #[cfg(feature = "tls")]
        if self.tls.contains_key(Self::target_of(key)) {
            return self.try_write_tls(key);
        }
        if !self.writes.contains_key(key) {
            let Some(data) = vis_core::reactor::frame_net_take_write(key) else {
                return ReactorIoOutcome::Err("buffer write không có (tay đã đóng?)".into());
            };
            self.writes.insert(
                key.to_string(),
                WriteState {
                    tay: Self::target_of(key).to_string(),
                    data,
                    off: 0,
                },
            );
        }
        let (tay, len, off) = {
            let w = self.writes.get(key).expect("write vừa tạo");
            (w.tay.clone(), w.data.len(), w.off)
        };
        let Some(s) = self.streams.get_mut(&tay) else {
            self.writes.remove(key);
            return ReactorIoOutcome::Err(format!("tay `{tay}` không tồn tại (đã đóng)"));
        };
        if off >= len {
            self.writes.remove(key);
            return ReactorIoOutcome::Data(Vec::new());
        }
        let w = self.writes.get_mut(key).expect("write");
        match s.write(&w.data[w.off..]) {
            Ok(0) => {
                self.writes.remove(key);
                ReactorIoOutcome::Err(format!("ghi `{tay}` trả 0 byte"))
            }
            Ok(n) => {
                w.off += n;
                if w.off >= w.data.len() {
                    self.writes.remove(key);
                    ReactorIoOutcome::Data(Vec::new())
                } else {
                    ReactorIoOutcome::WouldBlock
                }
            }
            Err(e) if la_would_block(&e) || e.kind() == ErrorKind::Interrupted => {
                ReactorIoOutcome::WouldBlock
            }
            Err(e) => {
                self.writes.remove(key);
                ReactorIoOutcome::Err(format!("lỗi ghi `{tay}`: {e}"))
            }
        }
    }
}
