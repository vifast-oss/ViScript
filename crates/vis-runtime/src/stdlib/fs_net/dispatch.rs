// SPDX-License-Identifier: MIT OR Apache-2.0
//! **ST-310a (VD-285)** — dispatch `std.fs.*` + `std.net.*` (chỉ qua `Host`), tách khỏi
//! `stdlib.rs` để giữ tệp dưới 1.150 dòng. Chuyển **nguyên văn**, không đổi ngữ nghĩa.

use super::super::*;
use vis_hir::stdlib::StdId;

/// Gọi một hàm `fs.*`/`net.*` theo tên đầy đủ.
pub(crate) fn goi(host: &mut dyn Host, id: StdId, args: &[Value], span: Span) -> R<Value> {
    let name = id.as_str();
    match id {
        // ----- std.fs (ST-33) — **chỉ qua `Host`**, không OS trong crate này -----
        StdId::FsRead => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.read(p).map(Value::Str), span)
        }
        StdId::FsWrite => {
            let p = duong(name, &args[0], 0, span)?;
            let v = chuoi(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.write(p, v).map(|()| Value::Unit), span)
        }
        // **ST-877 (VD-901)** — thư mục/tệp tạm độc quyền (0700/0600 trên Unix).
        StdId::FsTempDir | StdId::FsTempFile => {
            let prefix = chuoi(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let r = if id == StdId::FsTempDir {
                host.temp_dir(prefix)
            } else {
                host.temp_file(prefix)
            };
            hop_nhat_fs_ten(name, r.map(Value::Str), span)
        }
        // **Sóng 150 (VD-548)** — đọc/ghi JSON qua tệp: `read_json` strict (cùng cửa
        // `decode_strict_boc`), `write_json` compact (cùng `json_strict`, từ chối NaN/inf).
        // Lỗi cú pháp/mã hoá/IO đều là `Err(Error)` dữ liệu; thiếu host ⇒ `VS0604`.
        StdId::FsReadJson => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let s = match host.read(p) {
                Ok(s) => s,
                Err(e) => return hop_nhat_fs_ten(name, Err(e), span),
            };
            match vis_core::json::decode_strict_boc(&s) {
                Ok(v) => Ok(Value::ok(v)),
                Err(e) => Ok(err_std(name, e)),
            }
        }
        StdId::FsWriteJson => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let s = match vis_core::json::json_strict(&args[1], false) {
                Ok(s) => s,
                Err(e) => {
                    return Ok(err_std(name, e.to_string()));
                }
            };
            hop_nhat_fs_ten(name, host.write(p, &s).map(|()| Value::Unit), span)
        }
        StdId::FsExists => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            // **ST-83**: `exists` trả **bool** (không phải Result) nhưng vẫn **trap `VS0604`** khi
            // ngoài quyền — không còn `false` im lặng.
            match host.exists_quyen(p) {
                Ok(b) => Ok(Value::Bool(b)),
                Err(e) => match e.strip_prefix(DAU_QUYEN) {
                    Some(msg) => Err(Abort::Trap(Trap::new(
                        &COMMAND_CODES[3],
                        msg.to_string(),
                        span,
                    ))),
                    None => Ok(Value::Bool(false)),
                },
            }
        }
        StdId::FsList => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.list(p)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-266**: bốn helper thực dụng — cùng mẫu `std.fs` (host ⇒ `VS0604`; lỗi dữ liệu ⇒
        // `Err(Error)`), không OS trong crate này.
        StdId::FsReadLines => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.read_lines(p)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **ST-583 (VD-654)**: đối xứng `read_lines`; mỗi dòng một `\n`, dòng rỗng giữ;
        // phần tử chứa `\n`/`\r` ⇒ `Err` (không thể roundtrip).
        StdId::FsWriteLines => {
            let p = duong(name, &args[0], 0, span)?;
            let lines = danh_sach(name, &args[1], 1, span)?;
            let mut noi_dung = String::new();
            for (i, x) in lines.iter().enumerate() {
                let Value::Str(s) = x else {
                    return Ok(err_std(
                        name,
                        format!("`{name}`: phần tử {i} cần `str`, được `{}`", x.show()),
                    ));
                };
                if s.contains('\n') || s.contains('\r') {
                    return Ok(err_std(
                        name,
                        format!("`{name}`: phần tử {i} chứa xuống dòng"),
                    ));
                }
                noi_dung.push_str(s);
                noi_dung.push('\n');
            }
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.write(p, &noi_dung).map(|()| Value::Unit), span)
        }
        StdId::FsAppend => {
            let p = duong(name, &args[0], 0, span)?;
            let v = chuoi(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.append(p, v).map(|()| Value::Unit), span)
        }
        StdId::FsMkdir | StdId::FsMkdirAll => fsmkdirall::goi(host, id, args, span),
        StdId::FsRemove => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.remove(p).map(|()| Value::Unit), span)
        }
        // **ST-557 (VD-637)**: xoá thư mục rỗng / đệ quy; lỗi dữ liệu ⇒ `Err(Error)`.
        StdId::FsRemoveDir | StdId::FsRemoveAll => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let kq = match id {
                StdId::FsRemoveDir => host.remove_dir(p),
                _ => host.remove_all(p),
            };
            hop_nhat_fs_ten(name, kq.map(|()| Value::Unit), span)
        }
        // **VD-269**: sao chép/đổi tên tệp — thiếu host ⇒ `VS0604`; lỗi dữ liệu (nguồn thiếu,
        // đích đã tồn tại, thư mục/symlink) ⇒ `Err(Error)`, không trap.
        StdId::FsCopy => {
            let tu = duong(name, &args[0], 0, span)?;
            let den = duong(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.copy(tu, den).map(|()| Value::Unit), span)
        }
        // **ST-594 (VD-663)**: chép tệp **hoặc cả cây thư mục**; đích đã tồn tại ⇒ `Err`
        // (không ghi đè, như `fs.copy`); symlink trong cây bị `walk` bỏ qua.
        StdId::FsCopyAll => {
            let tu = duong(name, &args[0], 0, span)?;
            let den = duong(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let kq = (|| -> Result<(), String> {
                if !host.is_dir(tu)? {
                    return host.copy(tu, den);
                }
                if host.exists(den) {
                    return Err(format!("`{name}`: đích `{den}` đã tồn tại"));
                }
                host.mkdir_all(den)?;
                let goc = den.trim_end_matches('/');
                let goc = if goc.is_empty() { "/" } else { goc };
                let nguon = tu.trim_end_matches('/');
                for p in host.walk(tu)? {
                    let dich = format!("{goc}/{p}");
                    if p.ends_with('/') {
                        host.mkdir_all(dich.trim_end_matches('/'))?;
                    } else {
                        host.copy(&format!("{nguon}/{p}"), &dich)?;
                    }
                }
                Ok(())
            })();
            hop_nhat_fs_ten(name, kq.map(|()| Value::Unit), span)
        }
        StdId::FsRename => {
            let tu = duong(name, &args[0], 0, span)?;
            let den = duong(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.rename(tu, den).map(|()| Value::Unit), span)
        }
        // **ST-762a (VD-796)**: `fs.replace` — như `rename` nhưng **ghi đè** đích đã có
        // (Unix nguyên tử; Windows xoá-rồi-đổi-tên). Đích là thư mục/symlink ⇒ `Err`.
        StdId::FsReplace => {
            let tu = duong(name, &args[0], 0, span)?;
            let den = duong(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.replace(tu, den).map(|()| Value::Unit), span)
        }
        // **VD-268**: duyệt đệ quy — đường dẫn tương đối, thư mục kèm `/`; thiếu host ⇒ `VS0604`,
        // lỗi dữ liệu ⇒ `Err(Error)` (cùng `hop_nhat_fs`).
        StdId::FsWalk => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.walk(p)
                    .map(|xs| Value::list(xs.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **VD-268**: `glob` = **lọc** kết quả `walk` bằng bộ khớp **thuần** (không thêm method
        // host ⇒ host thật, `--fs-mock`, interp và VM khớp byte). `walk` vẫn đi qua `FsGuard`
        // trước, nên root ngoài `cap[Dir]` ⇒ `VS0604` và symlink vẫn bị bỏ. Mẫu sai ⇒
        // `Err(Error)` dữ liệu, không trap.
        StdId::FsGlob => {
            let goc = duong(name, &args[0], 0, span)?;
            let mau = chuoi(name, &args[1], 1, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let muc = match host.walk(goc) {
                Ok(xs) => xs,
                Err(e) => return hop_nhat_fs_ten(name, Err(e), span),
            };
            match vis_core::host::fs::loc_glob(&muc, mau) {
                Ok(xs) => Ok(Value::ok(Value::list(
                    xs.into_iter().map(Value::Str).collect(),
                ))),
                Err(e) => Ok(err_std(name, e)),
            }
        }
        // **VD-270**: metadata **chỉ đọc** — `symlink_metadata` (không theo symlink); thiếu path ⇒
        // `size` `Err(Error)`, predicate `Ok(false)`; ngoài cap ⇒ `VS0604` qua `FsGuard`.
        StdId::FsSize | StdId::FsIsFile | StdId::FsIsDir | StdId::FsModified => {
            let p = duong(name, &args[0], 0, span)?;
            let host = host.fs().ok_or_else(|| khong_host(name, span))?;
            let op = match id {
                StdId::FsSize => vis_core::host::MetadataOp::Size,
                StdId::FsIsFile => vis_core::host::MetadataOp::IsFile,
                StdId::FsIsDir => vis_core::host::MetadataOp::IsDir,
                StdId::FsModified => vis_core::host::MetadataOp::Modified,
                _ => unreachable!("nhóm metadata chỉ nhận 4 biến thể trên"),
            };
            hop_nhat_fs_ten(name, vis_core::host::goi_metadata(host, op, p), span)
        }
        // **VD-270 (fs-is-symlink)**: `true` ⇔ **chính** `p` là symlink (theo `symlink_metadata`,
        // **không** đi theo): symlink tới tệp/thư mục/**đích thiếu** ⇒ `true` (khác `exists`);
        // tệp/thư mục thường, path thiếu ⇒ `false`; lỗi metadata khác ⇒ `Err(Error)`.
        StdId::FsIsSymlink => fsissymlink::goi(host, name, args, span),

        // **VD-270 (fs-read-link)**: đọc **đích** symlink, **không** đi theo link (dangling vẫn
        // `Ok`); tệp/thư mục/thiếu/lỗi khác ⇒ `Err(Error)` dữ liệu, không trap.
        StdId::FsReadLink => fsreadlink::goi(host, name, args, span),
        // **VD-270 (fs-canonicalize)**: đường dẫn tuyệt đối đã phân giải symlink/`..` bằng
        // `std::fs::canonicalize` (**chạm đĩa** + đọc `cwd`, khác `path.normalize`); `p` phải tồn
        // tại, thiếu/rỗng/lỗi ⇒ `Err(Error)` dữ liệu, không trap; ngoài cap ⇒ `VS0604`.
        StdId::FsCanonicalize => fscanonicalize::goi(host, name, args, span),
        // **VD-270 (fs-current-dir)**: `() -> Result[str, Error]` — cwd **tuyệt đối** + UTF-8,
        // đọc môi trường; **không** có path người dùng nên **không** kiểm `cap`/`FsGuard`; cwd
        // xoá/không truy cập/không UTF-8 ⇒ `Err(Error)` dữ liệu, không trap.
        StdId::FsCurrentDir => fscurrentdir::goi(host, name, args, span),
        // **VD-270 (fsbytes)**: byte thô `list[int]` — helper riêng (R1), cùng một ngữ nghĩa cho
        // interp ↔ VM; lỗi dữ liệu ⇒ `Err(Error)`, ngoài cap ⇒ `VS0604` qua `FsGuard`.
        StdId::FsReadBytes | StdId::FsWriteBytes | StdId::FsReadRaw | StdId::FsWriteRaw => {
            fsbytes::goi(host, id, args, span)
        }
        // ----- std.net (ST-63, VD-100/VD-105) — **chỉ qua `Host::net`**, không OS trong crate này.
        // Thiếu host ⇒ `VS0604`; lỗi mạng ⇒ `Err(str)` (dữ liệu, **không** trap). -----
        StdId::NetConnect | StdId::NetConnectTimeout => {
            let dia_chi = chuoi(name, &args[0], 0, span)?;
            let timeout = if args.len() == 2 {
                so(name, &args[1], 1, span)?
            } else {
                // Mặc định 1 s — đủ rộng cho loopback, không treo chương trình.
                1_000
            };
            // ST-277/VD-256: đường frame có adapter thật ⇒ connect nonblocking. Handle
            // `N:<addr>` chỉ là khoá core; adapter khởi tạo connect, đăng ký WRITABLE,
            // và CHỈ trả tay khi readiness kèm kiểm tra kết quả nối thực tế (SO_ERROR).
            // Deadline/token/gen/cleanup là của `frame_reactor_poll_io` (không đổi rt.rs).
            if host.sched().borrow().frame.enabled && host.sched().borrow().frame.backend.is_some()
            {
                let khoa = format!("{FRAME_NET_CONNECT}{dia_chi}");
                return host.sched().borrow_mut().frame_reactor_poll_io(
                    ReactorOp::Read,
                    &khoa,
                    0,
                    timeout,
                    span,
                );
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            let r = host.connect(dia_chi, timeout.max(0) as u64);
            hop_nhat_fs_ten(name, r.map(Value::Str), span)
        }
        StdId::NetRead => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let toi_da = so(name, &args[1], 1, span)?;
            let timeout = so(name, &args[2], 2, span)?;
            // ST-268/VD-252 (Lát 2): đường frame test dùng reactor giả — KHÔNG đọc socket
            // thật, KHÔNG busy-poll. Runtime mặc định (frame.enabled == false) đi nguyên văn.
            if host.sched().borrow().frame.enabled {
                let n = match gioi_han_net_read(toi_da) {
                    Ok(n) => n,
                    Err(e) => return Ok(err_std(name, e)),
                };
                let _ = n; // trần `NET_READ_CAP` đã kiểm; reactor giả không cấp phát byte.
                return host.sched().borrow_mut().frame_reactor_poll_io(
                    ReactorOp::Read,
                    tay,
                    n,
                    timeout,
                    span,
                );
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            // **ST-238 / VD-242 (nợ #167)**: `so()` đã chặn sai kiểu; ở đây chặn âm/overflow/cap
            // trước khi host cấp phát. Mọi trường hợp invalid ⇒ `Result.Err`, không abort.
            let n = match gioi_han_net_read(toi_da) {
                Ok(n) => n,
                Err(e) => return Ok(err_std(name, e)),
            };
            let r = host.read(tay, n, timeout.max(0) as u64);
            // Body là **byte**; ngôn ngữ chỉ có `str` ⇒ giải mã **lossy** (không cắt giữa ký tự).
            // `Ok(vec![])` = EOF ⇒ `""` (không phải lỗi). Nợ: API byte thật cho tới khi có `buf`.
            hop_nhat_fs_ten(
                name,
                r.map(|b| Value::Str(String::from_utf8_lossy(&b).into_owned())),
                span,
            )
        }
        StdId::NetWrite => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let du = chuoi(name, &args[1], 1, span)?;
            // ST-277/VD-256: đường frame có adapter thật ⇒ partial-write có offset.
            // Resume gọi lại builtin với ĐỐI SỐ ĐÃ CACHE (xem `Redispatch`/`frame.rs`),
            // nên bytes được ghi lại đúng từ registry/offset của adapter — KHÔNG gửi lại
            // phần đã gửi. Hạn write là một deadline monotonic duy nhất, không reset.
            if host.sched().borrow().frame.enabled && host.sched().borrow().frame.backend.is_some()
            {
                let khoa = format!("{FRAME_NET_WRITE}{tay}");
                frame_net_set_write(&khoa, du.as_bytes());
                let han = frame_net_write_timeout();
                let r = host.sched().borrow_mut().frame_reactor_poll_io(
                    ReactorOp::Read,
                    &khoa,
                    du.len(),
                    han,
                    span,
                );
                frame_net_take_write(&khoa); // dọn phần adapter chưa kịp take
                return r.map(frame_unit_result);
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.write(tay, du.as_bytes()).map(|()| Value::Unit),
                span,
            )
        }
        StdId::NetClose => {
            let tay = chuoi(name, &args[0], 0, span)?;
            // Lát 3: trên đường frame có adapter thật ⇒ đóng socket + vô hiệu mọi
            // đăng ký/stale event của tay này, không cần host mạng mặc định.
            let backend = host.sched().borrow().frame.backend.clone();
            if let Some(b) = backend {
                host.sched().borrow_mut().frame_reactor_cancel_handle(tay);
                // ST-277: một `net.write` đang treo đăng ký dưới khoá `W:<tay>` — phải
                // huỷ cả khoá đó thì lần retry mới thấy tay đã đóng (Err đúng một lần),
                // không đợi tới deadline rồi trả timeout muộn.
                let wk = format!("{FRAME_NET_WRITE}{tay}");
                host.sched().borrow_mut().frame_reactor_cancel_handle(&wk);
                return hop_nhat_fs_ten(
                    name,
                    b.borrow_mut().close(tay).map(|()| Value::Unit),
                    span,
                );
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.close(tay).map(|()| Value::Unit), span)
        }
        // **ST-65 (VD-100/VD-105)**: server TCP — `listen`/`local_addr`/`accept(_timeout)`/
        // `close_listen`; host giữ listener thật; thiếu host ⇒ `VS0604`; `accept` không timeout = chặn.
        StdId::NetListen => {
            let dia_chi = chuoi(name, &args[0], 0, span)?;
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.listen(dia_chi).map(Value::Str), span)
        }
        StdId::NetLocalAddr => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.local_addr(tay).map(Value::Str), span)
        }
        StdId::NetAccept | StdId::NetAcceptTimeout => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let timeout = if args.len() == 2 {
                so(name, &args[1], 1, span)?
            } else {
                0
            };
            // ST-268/VD-252 (Lát 2): accept trên đường frame test = reactor giả.
            if host.sched().borrow().frame.enabled {
                return host.sched().borrow_mut().frame_reactor_poll_io(
                    ReactorOp::Accept,
                    tay,
                    0,
                    timeout,
                    span,
                );
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.accept(tay, timeout.max(0) as u64).map(Value::Str),
                span,
            )
        }
        StdId::NetCloseListen => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.close(tay).map(|()| Value::Unit), span)
        }
        // **ST-1379 (ADR-039, 0.13-5b)**: UDP + DNS thật qua `NetHost`. Lỗi dữ liệu ⇒ `Err(Error)`;
        // thiếu host ⇒ `VS0604`; vi phạm cap ⇒ trap `VS0604` từ `NetGuard`. Đường async frame trả
        // `Err` rõ thay vì gọi host chặn (không treo scheduler — ADR-039).
        StdId::NetUdpBind => {
            let dia_chi = chuoi(name, &args[0], 0, span)?;
            if host.sched().borrow().frame.enabled {
                return Ok(err_std(
                    name,
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                ));
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.udp_bind(dia_chi).map(Value::Str), span)
        }
        StdId::NetUdpLocalAddr => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.udp_local_addr(tay).map(Value::Str), span)
        }
        StdId::NetUdpSendTo => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let dia_chi = chuoi(name, &args[1], 1, span)?;
            let du_lieu = chuoi(name, &args[2], 2, span)?;
            if host.sched().borrow().frame.enabled {
                return Ok(err_std(
                    name,
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                ));
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            const UDP_MAX: usize = 65_507;
            if du_lieu.len() > UDP_MAX {
                return Ok(err_std(
                    name,
                    format!(
                        "`{name}`: dữ liệu {} byte vượt trần UDP {UDP_MAX} byte",
                        du_lieu.len()
                    ),
                ));
            }
            hop_nhat_fs_ten(
                name,
                host.udp_send_to(tay, dia_chi, du_lieu.as_bytes())
                    .map(|n| Value::Int(n as i64)),
                span,
            )
        }
        StdId::NetUdpRecvFrom => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let toi_da = so(name, &args[1], 1, span)?;
            let timeout = so(name, &args[2], 2, span)?;
            if host.sched().borrow().frame.enabled {
                return Ok(err_std(
                    name,
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                ));
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            const UDP_MAX: i64 = 65_507;
            if !(1..=UDP_MAX).contains(&toi_da) {
                return Ok(err_std(
                    name,
                    format!("`{name}`: max_bytes phải trong 1..={UDP_MAX}, được {toi_da}"),
                ));
            }
            if timeout < 0 {
                return Ok(err_std(
                    name,
                    format!("`{name}`: timeout_ms không được âm, được {timeout}"),
                ));
            }
            match host.udp_recv_from(tay, toi_da as usize, timeout as u64) {
                Ok((bytes, from)) => {
                    let n = bytes.len();
                    let data = match String::from_utf8(bytes) {
                        Ok(s) => s,
                        Err(e) => {
                            let vi_tri = e.utf8_error().valid_up_to();
                            return Ok(err_std(name, format!(
                                    "`{name}`: dữ liệu UDP không phải UTF-8 hợp lệ ({n} byte, lỗi tại byte {vi_tri})"
                                )));
                        }
                    };
                    let map = Value::map(vec![
                        (Value::Str("data".to_string()), Value::Str(data)),
                        (Value::Str("from".to_string()), Value::Str(from)),
                        (Value::Str("bytes".to_string()), Value::Str(n.to_string())),
                    ]);
                    Ok(Value::ok(map))
                }
                Err(e) => hop_nhat_fs_ten(name, Err(e), span),
            }
        }
        StdId::NetUdpClose => {
            let tay = chuoi(name, &args[0], 0, span)?;
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(name, host.udp_close(tay).map(|()| Value::Unit), span)
        }
        StdId::NetResolve => {
            let hostname = chuoi(name, &args[0], 0, span)?;
            if host.sched().borrow().frame.enabled {
                return Ok(err_std(
                    name,
                    format!("`{name}`: chưa hỗ trợ trong frame async (không fallback blocking)"),
                ));
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            hop_nhat_fs_ten(
                name,
                host.resolve(hostname)
                    .map(|ds| Value::list(ds.into_iter().map(Value::Str).collect())),
                span,
            )
        }
        // **ST-64 (VD-100/VD-105)**: giao thức HTTP **trong crate này** (`net.rs`), socket qua host.
        // Lỗi HTTP/mạng là `Err(str)` (dữ liệu); thiếu host ⇒ `VS0604`. Mặc định 5000 ms.
        StdId::HttpGet | StdId::HttpGetTimeout => http_get_value(host, args, span, name),
        StdId::HttpGetBytes | StdId::HttpGetBytesTimeout => {
            http_get_bytes_value(host, args, span, name)
        }
        StdId::HttpGetRespBytes | StdId::HttpGetRespBytesTimeout => {
            http_get_resp_bytes_value(host, args, span, name)
        }
        StdId::HttpGetRespBytesRedirect | StdId::HttpGetRespBytesRedirectTimeout => {
            http_get_resp_bytes_redirect_value(host, args, span, name)
        }
        StdId::HttpRequestBytes | StdId::HttpRequestBytesTimeout => {
            http_request_bytes_value(host, args, span, name)
        }
        // **ST-601 (VD-668)**: `http.get_json` đi **đúng** đường `http.get` (sync/async) rồi
        // decode thân bằng cùng cửa `json.decode`; lỗi HTTP giữ nguyên, lỗi JSON ⇒ `Err`.
        StdId::HttpGetJson | StdId::HttpGetJsonTimeout => {
            let r = http_get_value(host, args, span, name)?;
            Ok(http_json_tu_ket_qua(r, name))
        }
        // **ST-109**: `http.head` — chỉ header, không đọc thân; không theo redirect.
        StdId::HttpHead | StdId::HttpHeadTimeout => {
            let url = chuoi(name, &args[0], 0, span)?;
            let timeout = if args.len() == 2 {
                so(name, &args[1], 1, span)?
            } else {
                5_000
            };
            if host.sched().borrow().frame.enabled {
                if host.sched().borrow().frame.backend.is_some() {
                    return crate::net::http_head_async(host, url, timeout.max(0) as u64, span);
                }
                return Ok(err_std(
                    name,
                    "async HTTP cần reactor backend thật (không fallback blocking)",
                ));
            }
            let host = host.net().ok_or_else(|| khong_host(name, span))?;
            let kq = vis_http::http_head(host, url, timeout.max(0) as u64).map(|(st, hs)| {
                let headers = Value::map(
                    hs.into_iter()
                        .map(|(k, v)| (Value::Str(k), Value::Str(v)))
                        .collect(),
                );
                Value::map(vec![
                    (Value::Str("status".to_string()), Value::Int(st as i64)),
                    (Value::Str("headers".to_string()), headers),
                ])
            });
            hop_nhat_fs_ten(name, kq, span)
        }
        // ----- std.http v2 (Sóng 119, VD-516) -----
        StdId::HttpGetResp | StdId::HttpGetRespTimeout => {
            let url = chuoi(name, &args[0], 0, span)?;
            let timeout = if args.len() == 2 {
                so(name, &args[1], 1, span)?
            } else {
                5_000
            };
            if host.sched().borrow().frame.enabled {
                if host.sched().borrow().frame.backend.is_some() {
                    return crate::net::http_request_async(
                        host,
                        "GET",
                        url,
                        &[],
                        "",
                        timeout.max(0) as u64,
                        span,
                    );
                }
                return Ok(err_std(
                    name,
                    "async HTTP cần reactor backend thật (không fallback blocking)",
                ));
            }
            let net = host.net().ok_or_else(|| khong_host(name, span))?;
            let kq = vis_http::http_request(net, "GET", url, &[], "", timeout.max(0) as u64);
            hop_nhat_fs_ten(name, kq.map(phan_hoi_value), span)
        }
        StdId::HttpRequest
        | StdId::HttpRequestTimeout
        | StdId::HttpPost
        | StdId::HttpPostJson
        | StdId::HttpPut
        | StdId::HttpPatch
        | StdId::HttpDelete => {
            let (method, url, body, hs, timeout) = match id {
                StdId::HttpRequest | StdId::HttpRequestTimeout => {
                    let method = chuoi(name, &args[0], 0, span)?.to_ascii_uppercase();
                    let url = chuoi(name, &args[1], 1, span)?;
                    let body = chuoi(name, &args[2], 2, span)?;
                    let m = ban_do(name, &args[3], 3, span)?;
                    let hs = match headers_tu(m) {
                        Ok(v) => v,
                        Err(e) => return Ok(err_std(name, format!("`{name}`: {e}"))),
                    };
                    let timeout = if id == StdId::HttpRequestTimeout {
                        so(name, &args[4], 4, span)?
                    } else {
                        5_000
                    };
                    (method, url, body, hs, timeout)
                }
                StdId::HttpPost => (
                    "POST".to_string(),
                    chuoi(name, &args[0], 0, span)?,
                    chuoi(name, &args[1], 1, span)?,
                    Vec::new(),
                    5_000,
                ),
                StdId::HttpPostJson => (
                    "POST".to_string(),
                    chuoi(name, &args[0], 0, span)?,
                    chuoi(name, &args[1], 1, span)?,
                    vec![("content-type".to_string(), "application/json".to_string())],
                    5_000,
                ),
                StdId::HttpPut => (
                    "PUT".to_string(),
                    chuoi(name, &args[0], 0, span)?,
                    chuoi(name, &args[1], 1, span)?,
                    Vec::new(),
                    5_000,
                ),
                StdId::HttpPatch => (
                    "PATCH".to_string(),
                    chuoi(name, &args[0], 0, span)?,
                    chuoi(name, &args[1], 1, span)?,
                    Vec::new(),
                    5_000,
                ),
                _ => (
                    "DELETE".to_string(),
                    chuoi(name, &args[0], 0, span)?,
                    "",
                    Vec::new(),
                    5_000,
                ),
            };
            if host.sched().borrow().frame.enabled {
                if host.sched().borrow().frame.backend.is_some() {
                    return crate::net::http_request_async(
                        host,
                        &method,
                        url,
                        &hs,
                        body,
                        timeout.max(0) as u64,
                        span,
                    );
                }
                return Ok(err_std(
                    name,
                    "async HTTP cần reactor backend thật (không fallback blocking)",
                ));
            }
            let net = host.net().ok_or_else(|| khong_host(name, span))?;
            let kq = vis_http::http_request(net, &method, url, &hs, body, timeout.max(0) as u64);
            hop_nhat_fs_ten(name, kq.map(phan_hoi_value), span)
        }
        _ => unreachable!("fs_net::dispatch::goi chỉ nhận StdId::Fs*/Net*/Http*"),
    }
}

/// **Sóng 119 (VD-516)** — map `{status, headers, body}` cho `std.http.request`/`get_resp`.
fn phan_hoi_value(p: vis_http::PhanHoiHttp) -> Value {
    let headers = Value::map(
        p.headers
            .into_iter()
            .map(|(k, v)| (Value::Str(k), Value::Str(v)))
            .collect(),
    );
    Value::map(vec![
        (
            Value::Str("status".to_string()),
            Value::Int(p.status as i64),
        ),
        (Value::Str("headers".to_string()), headers),
        (Value::Str("body".to_string()), Value::Str(p.body)),
    ])
}

/// **Sóng 119 (VD-516)** + **ST-1245** — map người dùng → `Vec<(String, String)>`;
/// lỗi khoá/giá trị trả chuỗi để `http.request*` (`Result`) phát `Err` dữ liệu thay trap.
fn headers_tu(m: &vis_core::value::VisMap) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::with_capacity(m.len());
    for (k, val) in m.iter() {
        match (k, val) {
            (Value::Str(k), Value::Str(v)) => out.push((k.clone(), v.clone())),
            _ => return Err("header phải là `map[str, str]`".to_string()),
        }
    }
    Ok(out)
}

/// Thân `http.get`/`http.get_timeout` — tách cho `http.get_json` tái dùng (**ST-601**, VD-668).
fn http_get_value(host: &mut dyn Host, args: &[Value], span: Span, name: &str) -> R<Value> {
    let url = chuoi(name, &args[0], 0, span)?;
    let timeout = if args.len() == 2 {
        so(name, &args[1], 1, span)?
    } else {
        5_000
    };
    // **VS3-1d/W1f-HTTP**: chương trình async chạy state machine reactor, không gọi
    // host blocking giữa request. Không backend ⇒ lỗi rõ, không fallback chặn.
    if host.sched().borrow().frame.enabled {
        if host.sched().borrow().frame.backend.is_some() {
            return crate::net::http_get_async(host, url, timeout.max(0) as u64, span);
        }
        return Ok(err_std(
            name,
            "async HTTP cần reactor backend thật (không fallback blocking)",
        ));
    }
    let host = host.net().ok_or_else(|| khong_host(name, span))?;
    hop_nhat_fs_ten(
        name,
        vis_http::http_get(host, url, timeout.max(0) as u64).map(Value::Str),
        span,
    )
}

/// **ST-1452 (0.16-2/VD-1045)** — thân `http.get_bytes`/`http.get_bytes_timeout`: GET nhị phân
/// qua `vis_http::http_get_bytes` (theo redirect tối đa 5, cookie jar, gzip, trần 8 MiB), chỉ 2xx
/// ⇒ `Ok(bytes)`; lỗi HTTP/mạng/cap là `Err(Error)`/trap `VS0604` như `http.get`. Trong frame
/// async: `ST-1453` chạy hợp tác trên cùng state machine reactor (`HinhDang::ThanBytes`), kiểm
/// `cap[Net]` fail-closed, không fallback blocking.
fn http_get_bytes_value(host: &mut dyn Host, args: &[Value], span: Span, name: &str) -> R<Value> {
    let url = chuoi(name, &args[0], 0, span)?;
    let timeout = if args.len() == 2 {
        so(name, &args[1], 1, span)?
    } else {
        5_000
    };
    if host.sched().borrow().frame.enabled {
        if host.sched().borrow().frame.backend.is_some() {
            return crate::net::http_get_bytes_async(host, url, timeout.max(0) as u64, span)
                .map(|v| wrap_bytes_error(name, v));
        }
        return Ok(err_std(
            name,
            "async HTTP cần reactor backend thật (không fallback blocking)",
        ));
    }
    let net = host.net().ok_or_else(|| khong_host(name, span))?;
    // **ST-1456**: thông điệp lỗi sync giữ nguyên như `http_get_bytes`/`http.get` (không thêm
    // tiền tố tên hàm) để sync ≡ frame async; `kind`/`code` vẫn do `hop_nhat_fs_ten` gắn.
    let kq = match vis_http::http_get_bytes(net, url, &[], timeout.max(0) as u64) {
        Ok(r) if (200..300).contains(&r.status) => Ok(Value::Bytes(r.body)),
        Ok(r) => Err(format!("HTTP {}", r.status)),
        Err(e) => Err(e),
    };
    hop_nhat_fs_ten(name, kq, span)
}

/// **ST-1485 (0.18-1/VD-1060/ADR-049)** — thân `http.get_resp_bytes`/`http.get_resp_bytes_timeout`:
/// GET nhị phân, trả `Ok(map {status, headers, body: bytes})` cho **mọi mã HTTP**, không tự theo
/// redirect, gzip 2xx, cookie jar; sync H1/H2 + frame async `DayDuBytes` cap fail-closed. Dùng
/// chung đường `http_request_bytes("GET", url, &[], &[])` để ngữ nghĩa đồng nhất với
/// `http.request_bytes` (và `http.get_resp` cho bản `str`).
fn http_get_resp_bytes_value(
    host: &mut dyn Host,
    args: &[Value],
    span: Span,
    name: &str,
) -> R<Value> {
    let url = chuoi(name, &args[0], 0, span)?;
    let timeout = if args.len() == 2 {
        so(name, &args[1], 1, span)?
    } else {
        5_000
    };
    if host.sched().borrow().frame.enabled {
        if host.sched().borrow().frame.backend.is_some() {
            return crate::net::http_request_bytes_async(
                host,
                "GET",
                url,
                &[],
                &[],
                timeout.max(0) as u64,
                span,
            )
            .map(|v| wrap_bytes_error(name, v));
        }
        return Ok(err_std(
            name,
            "async HTTP cần reactor backend thật (không fallback blocking)",
        ));
    }
    let net = host.net().ok_or_else(|| khong_host(name, span))?;
    let kq = vis_http::http_request_bytes(net, "GET", url, &[], &[], timeout.max(0) as u64)
        .map(phan_hoi_bytes_value);
    hop_nhat_fs_ten(name, kq, span)
}

/// **ST-1708 (v0.91.0, VD-1208)** — GET nhị phân **theo redirect** trả map `{status, headers,
/// body: bytes}` của mã cuối (kể cả 4xx/5xx/304), gzip 2xx, H1+H2 sync + frame async
/// `DayDuBytes.theo_huong`, cap fail-closed.
fn http_get_resp_bytes_redirect_value(
    host: &mut dyn Host,
    args: &[Value],
    span: Span,
    name: &str,
) -> R<Value> {
    let url = chuoi(name, &args[0], 0, span)?;
    let timeout = if args.len() == 2 {
        so(name, &args[1], 1, span)?
    } else {
        5_000
    };
    if host.sched().borrow().frame.enabled {
        if host.sched().borrow().frame.backend.is_some() {
            return crate::net::http_get_resp_bytes_redirect_async(
                host,
                url,
                timeout.max(0) as u64,
                span,
            )
            .map(|v| wrap_bytes_error(name, v));
        }
        return Ok(err_std(
            name,
            "async HTTP cần reactor backend thật (không fallback blocking)",
        ));
    }
    let net = host.net().ok_or_else(|| khong_host(name, span))?;
    let kq = vis_http::http_get_resp_bytes_follow(net, url, timeout.max(0) as u64)
        .map(phan_hoi_bytes_value);
    hop_nhat_fs_ten(name, kq, span)
}

/// **ST-1482 (0.17-1/VD-1058)** — thân `http.request_bytes`/`http.request_bytes_timeout`:
/// `(method, url, body: bytes, headers[, timeout_ms])`; trả `Ok(map {status, headers, body: bytes})`
/// cho **mọi mã HTTP** (không theo redirect); lỗi URL/method/header/mạng/cap ⇒ `Err(Error)`
/// `kind="network"`/`code=<tên hàm>` hoặc trap `VS0604`. Frame async chạy state machine reactor
/// `HinhDang::DayDuBytes` (H1/H2, cap fail-closed, không fallback blocking).
fn http_request_bytes_value(
    host: &mut dyn Host,
    args: &[Value],
    span: Span,
    name: &str,
) -> R<Value> {
    let method = chuoi(name, &args[0], 0, span)?.to_ascii_uppercase();
    let url = chuoi(name, &args[1], 1, span)?;
    let body = match &args[2] {
        Value::Bytes(b) => b,
        other => {
            return Ok(err_std(
                name,
                format!(
                    "`{name}`: thân request cần `bytes`, được `{}`",
                    other.show()
                ),
            ))
        }
    };
    let m = ban_do(name, &args[3], 3, span)?;
    let hs = match headers_tu(m) {
        Ok(v) => v,
        Err(e) => return Ok(err_std(name, format!("`{name}`: {e}"))),
    };
    let timeout = if args.len() == 5 {
        so(name, &args[4], 4, span)?
    } else {
        5_000
    };
    if host.sched().borrow().frame.enabled {
        if host.sched().borrow().frame.backend.is_some() {
            return crate::net::http_request_bytes_async(
                host,
                &method,
                url,
                &hs,
                body,
                timeout.max(0) as u64,
                span,
            )
            .map(|v| wrap_bytes_error(name, v));
        }
        return Ok(err_std(
            name,
            "async HTTP cần reactor backend thật (không fallback blocking)",
        ));
    }
    let net = host.net().ok_or_else(|| khong_host(name, span))?;
    let kq = vis_http::http_request_bytes(net, &method, url, &hs, body, timeout.max(0) as u64)
        .map(phan_hoi_bytes_value);
    hop_nhat_fs_ten(name, kq, span)
}

/// **ST-1482** — map `{status, headers, body: bytes}` từ `PhanHoiBytes`.
fn phan_hoi_bytes_value(p: vis_http::PhanHoiBytes) -> Value {
    let headers = Value::map(
        p.headers
            .into_iter()
            .map(|(k, v)| (Value::Str(k), Value::Str(v)))
            .collect(),
    );
    Value::map(vec![
        (
            Value::Str("status".to_string()),
            Value::Int(p.status as i64),
        ),
        (Value::Str("headers".to_string()), headers),
        (Value::Str("body".to_string()), Value::Bytes(p.body)),
    ])
}

/// **ST-1453** — giữ `kind="network"`/`code=name` cho `Err(Error)` trả từ state machine async
/// (sync đã có `hop_nhat_fs_ten`/`err_std`); `Ok(bytes)` giữ nguyên.
fn wrap_bytes_error(name: &str, v: Value) -> Value {
    if let Some((ea, va, ag)) = v.as_enum() {
        if ea == "Result" && va == "Err" {
            if let Some(Value::Record(rec)) = ag.first() {
                if rec.name == "Error" {
                    if let Some((_, Value::Str(msg))) =
                        rec.fields.iter().find(|(k, _)| k == "message")
                    {
                        return err_std(name, msg.clone());
                    }
                }
            }
        }
    }
    v
}

/// `Result[Str, Error]` của `http.get` → `Result[Json, Error]`: `Ok` ⇒ `decode_strict_boc`,
/// `Err` giữ nguyên (lỗi HTTP/mạng là dữ liệu). **ST-601**, VD-668.
fn http_json_tu_ket_qua(r: Value, name: &str) -> Value {
    match r {
        Value::Enum(e) if e.enum_name == "Result" && e.variant == "Ok" && e.args.len() == 1 => {
            match &e.args[0] {
                Value::Str(s) => match vis_core::json::decode_strict_boc(s) {
                    Ok(v) => Value::ok(v),
                    Err(err) => err_std(name, format!("`{name}`: JSON không hợp lệ: {err}")),
                },
                _ => err_std(name, format!("`{name}`: thân HTTP không phải chuỗi")),
            }
        }
        other => other,
    }
}

#[cfg(test)]
mod tests_st1245 {
    use super::*;

    #[test]
    fn st1245_headers_sai_kieu_la_err_du_lieu() {
        for m in [
            vec![(Value::Int(1), Value::Str("v".into()))],
            vec![(Value::Str("k".into()), Value::Int(2))],
        ] {
            let v = Value::map(m);
            let Value::Map(m) = &v else {
                panic!("Value::map phải là Map")
            };
            let e = headers_tu(m).unwrap_err();
            assert_eq!(e, "header phải là `map[str, str]`", "{e}");
        }
    }
}
