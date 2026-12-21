// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-296a** — binary gộp miền: Mạng HTTP + registry/package (`vis pkg`).
//!
//! Các tệp ca gốc nằm trong thư mục cùng tên; `#[path]` giữ nguyên nội dung, không copy test.
//! Tổng số ca/assertion không đổi — chỉ đổi crate test binary.

#[path = "net_pkg_it/cap_net_audit.rs"]
mod cap_net_audit;
#[path = "net_pkg_it/http.rs"]
mod http;
#[path = "net_pkg_it/http_bytes.rs"]
mod http_bytes;
#[path = "net_pkg_it/http_multipart.rs"]
mod http_multipart;
#[path = "net_pkg_it/http_server.rs"]
mod http_server;
#[path = "net_pkg_it/http_shutdown.rs"]
mod http_shutdown;
#[cfg(unix)]
#[path = "net_pkg_it/http_signal.rs"]
mod http_signal;
#[path = "net_pkg_it/http_sse.rs"]
mod http_sse;
#[path = "net_pkg_it/http_v2.rs"]
mod http_v2;
#[path = "net_pkg_it/lock_parent_walk.rs"]
mod lock_parent_walk;
#[path = "net_pkg_it/net.rs"]
mod net;
#[path = "net_pkg_it/net_server.rs"]
mod net_server;
#[path = "net_pkg_it/pkg.rs"]
mod pkg;
#[path = "net_pkg_it/pkg_lock.rs"]
mod pkg_lock;
#[path = "net_pkg_it/pkg_resolver.rs"]
mod pkg_resolver;
#[path = "net_pkg_it/siet_caps_pkg.rs"]
mod siet_caps_pkg;
#[path = "net_pkg_it/st843_async_http.rs"]
mod st843_async_http;
#[path = "net_pkg_it/udp_dns.rs"]
mod udp_dns;
#[path = "net_pkg_it/vs3_cookie_auth.rs"]
mod vs3_cookie_auth;
#[path = "net_pkg_it/vs3_default.rs"]
mod vs3_default;
#[path = "net_pkg_it/vs3_pkg_gc.rs"]
mod vs3_pkg_gc;
#[path = "net_pkg_it/vs3_pkg_gc_multi.rs"]
mod vs3_pkg_gc_multi;
#[path = "net_pkg_it/vs3_registry.rs"]
mod vs3_registry;

#[path = "net_pkg_it/pkg_v12.rs"]
mod pkg_v12;

#[path = "net_pkg_it/http_v12.rs"]
mod http_v12;

#[path = "net_pkg_it/pkg_v20_migrate.rs"]
mod pkg_v20_migrate;

#[path = "net_pkg_it/dry_run_verify.rs"]
mod dry_run_verify;
#[path = "net_pkg_it/st880_pkg_v2.rs"]
mod st880_pkg_v2;
#[path = "net_pkg_it/st880b_pkg_v2.rs"]
mod st880b_pkg_v2;
#[path = "net_pkg_it/st922_url_sig.rs"]
mod st922_url_sig;
#[path = "net_pkg_it/st949_pkg_split.rs"]
mod st949_pkg_split;
