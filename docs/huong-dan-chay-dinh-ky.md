<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn: chạy việc định kỳ (scheduler) đúng cách

ViScript không có scheduler trong thư viện chuẩn. Có hai cách chạy việc định kỳ, chọn theo mục
đích:

| Cách | Khi dùng | Điểm mạnh | Điểm yếu |
|---|---|---|---|
| Vòng lặp trong một tiến trình | việc nhẹ, cần giữ trạng thái/DB mở | đơn giản, một tiến trình | chết là mất lịch; phải tự chống chạy chồng |
| `systemd` timer / `cron` gọi chương trình | production, việc rời rạc | sống lại sau reboot, log tập trung | mỗi lần một tiến trình, không giữ state |

Bài này chốt cả hai, kèm **fixed-delay vs fixed-rate**, **khoá chống chạy chồng** bằng `fs.mkdir`
(nguyên tử) và các bẫy hay gặp. Liên quan: [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) (UTC,
`duration`), [`xu-ly-tep.md`](xu-ly-tep.md) (`fs.*`, `cap[Dir]`).

## 1. Vòng lặp fixed-delay tối thiểu

Fixed-delay: nghỉ **60 s sau khi việc xong**. Chu kỳ thật = thời gian việc + 60 s, nên sẽ trôi
dần (drift) — chấp nhận được cho job quét thư mục, không phù hợp khi cần đúng mốc phút.

```python
use std/io
use std/time

fn canh_bao(s: str):
    match io.eprintln(s):
        Ok(_): ()
        Err(_): ()

fn main():
    loop:
        # ... việc cần chạy ...
        match time.sleep_ms(60_000):
            Ok(_): ()
            Err(e): canh_bao("sleep: " + e.message)
```

- `sleep_ms(60_000)` nghỉ **sau khi** việc xong ⇒ chu kỳ = việc + 60 s (đúng fixed-delay).
- `time.monotonic_ms()` không nhảy khi NTP chỉnh giờ; dùng nó để đo, không dùng `now_ms`.
- `sleep_ms` chỉ chạy đồng bộ; trong frame `async` trả `Err` thay vì chặn scheduler.
- **Một `await`/`spawn` trong `main` biến cả `main` thành frame async** ⇒ mọi `sleep_ms` trong
  `main` trả `Err`, kể cả lệnh trước `await`; giữ scheduler ở `main` đồng bộ.
- Việc lâu hơn 60 s ⇒ chu kỳ dài hơn; cần đúng nhịp thì dùng fixed-rate ở §2.

## 2. Fixed-rate: giữ mốc, bù trễ có trần

Fixed-rate: mốc kế tiếp = mốc trước + chu kỳ, nhờ đó sai số không cộng dồn. Nếu trễ quá một chu
kỳ, **bỏ mốc cũ** thay vì chạy bù liên tiếp (tránh bão việc sau khi máy ngủ/treo).

```python
use std/time

fn main():
    let chu_ky = 60_000
    var moc = time.monotonic_ms()
    loop:
        # ... việc ...
        moc = moc + chu_ky
        let con = moc - time.monotonic_ms()
        if con > 0:
            match time.sleep_ms(con):
                Ok(_): ()
                Err(e): print("sleep: " + e.message)
        else:
            # trễ hơn một chu kỳ: đồng bộ lại mốc, không dồn
            moc = time.monotonic_ms()
```

**Đừng** đặt `moc = moc + chu_ky` trong vòng `while` mà không có nhánh `else` đồng bộ lại: sau
một lần trễ dài, `con` luôn âm và vòng lặp quay nóng 100% CPU.

## 3. Chống chạy chồng bằng khoá `fs.mkdir`

`fs.mkdir` là **nguyên tử**: hai tiến trình cùng gọi, đúng một tiến trình thắng, tiến trình kia
nhận `Err`. Dùng thư mục khoá thay vì tệp khoá (API hiện tại không có `O_EXCL` cho tệp).

```python
use std/fs
use std/io
use std/proc

fn canh_bao(s: str):
    match io.eprintln(s):
        Ok(_): ()
        Err(_): ()

# Giữ khoá `p`; `false` nghĩa là tiến trình khác đang chạy.
fn giu_khoa(p: str) -> bool:
    match fs.mkdir(p):
        Ok(_): true
        Err(_): false

fn main():
    let khoa = "/tmp/vis-job.lock"
    if not giu_khoa(khoa):
        canh_bao("bỏ lượt: tiến trình khác đang chạy")
        proc.exit(0)
    # ... việc; lỗi giữa chừng vẫn phải mở khoá ...
    match fs.remove_dir(khoa):
        Ok(_): ()
        Err(e): canh_bao("mở khoá: " + e.message)
```

- Khoá là thư mục trong `/tmp`: reboot xoá sạch; đừng đặt trong thư mục dữ liệu lâu dài.
- **Không tự phá khoá theo mtime**: hai tiến trình có thể cùng thấy "cũ", cùng phá rồi cùng chạy;
  và lệnh mở khoá cuối job có thể xoá khoá của tiến trình khác vừa tạo. Tiến trình `trap` để lại
  khoá thì xoá tay (`rmdir`) hoặc dùng `flock`/systemd (§4) — cơ chế có ownership.
- Cần `cap[Dir]` cho `/tmp` (quyền ghi) khi chạy strict-caps: `cap[Dir] @ p"/tmp" (write)`.
- Cần timeout cứng cho job (đồng hồ trong chương trình) — khoá không tự hết hạn.

## 4. Ưu tiên systemd timer / cron cho production

Với job rời rạc (sao lưu, đồng bộ, gửi báo cáo), để hệ điều hành gọi chương trình mỗi lần: không
giữ tiến trình, không tự viết lịch, sống lại sau reboot.

`systemd` timer (`OnCalendar` hiểu múi giờ hệ thống; thêm hậu tố ` UTC` khi cần cố định):

```ini
# ~/.config/systemd/user/vis-bao-cao.service
[Unit]
Description=Báo cáo ViScript

[Service]
Type=oneshot
ExecStart=%h/bin/vis run %h/job/bao-cao.vis
```

```ini
# ~/.config/systemd/user/vis-bao-cao.timer
[Unit]
Description=Chạy báo cáo mỗi ngày 01:00 UTC

[Timer]
OnCalendar=*-*-* 01:00:00 UTC
Persistent=true

[Install]
WantedBy=timers.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now vis-bao-cao.timer
systemctl --user list-timers vis-bao-cao.timer
journalctl --user -u vis-bao-cao.service -n 50
```

- `Persistent=true`: máy tắt đúng giờ chạy thì lần bật sau **chạy bù một lần**.
- `Type=oneshot` + service không `Restart=always` — sai lịch là do timer, không do service.
- Nếu strict-caps bật, khai đủ `cap[...]` trong mã (`cap[Dir]` cho thư mục, `cap[Net]` cho mạng…);
  systemd không có terminal để hỏi quyền.
- `cron` tương đương, nhớ `flock` để chống chồng khi job lâu hơn chu kỳ:

```text
0 1 * * * flock -n /tmp/bao-cao.lock /home/vis/bin/vis run /home/vis/job/bao-cao.vis >> /home/vis/log/bao-cao.log 2>&1
```

- Cron chạy theo múi giờ hệ thống; nhiều bản cron hỗ trợ `CRON_TZ=UTC` — kiểm bằng
  `date` trong log trước khi tin, hoặc tính đổi cố định trong chương trình.
- Log job nên **một dòng một lượt** (thời điểm, kết quả, thời lượng) để `journalctl`/`grep` đọc được.

## 5. Bẫy

- **Dùng `now_ms` để đo thời lượng**: đồng hồ treo tường nhảy khi NTP chỉnh; `monotonic_ms` mới đúng.
- **Tính mốc bằng giờ địa phương**: `time.format_utc`/`parse_utc` là UTC; đừng cộng tay 7 giờ rồi
  lưu — lưu **mili giây UTC** và chỉ đổi khi hiển thị.
- **`sleep_ms` quá 24 h** (`86_400_000` ms): trả `Err`; job dài hơn thì chia nhỏ hoặc dùng
  timer của hệ điều hành.
- **Không kiểm kết quả `sleep_ms`**: lỗi bị nuốt, vòng lặp quay nóng. Luôn `match`.
- **Khoá bằng tệp + `fs.exists`**: có khe hở giữa kiểm và tạo (TOCTOU); `fs.mkdir` mới nguyên tử.
- **Job không idempotent + chạy bù**: `Persistent=true` có thể chạy bù; viết job chịu được chạy
  hai lần (upsert, `INSERT OR IGNORE`, kiểm dấu đã xử lý).
- **Múi giờ DST**: ViScript chỉ có UTC, nên lịch "2 giờ sáng giờ địa phương" phải tính đổi và tự
  xử lý ngày DST — đơn giản nhất là đặt lịch theo UTC.
- **`fs.mkdir_all` không phải khoá**: đích đã tồn tại vẫn `Ok` (idempotent); chỉ `fs.mkdir` mới
  nguyên tử và trả `Err` khi đã có.
- **Phá khoá theo `fs.modified`**: không nguyên tử — hai worker cùng thấy khoá "cũ" sẽ cùng chạy;
  chỉ dùng mtime để **cảnh báo** cho người vận hành, không dùng để quyết định phá.
- **`/tmp` dùng chung**: đặt khoá trong thư mục riêng của user (`env.temp_dir()` + tên), đừng dùng
  đường dẫn cố định ai cũng đoán được.
- **systemd**: đặt `WorkingDirectory=` nếu chương trình dùng đường dẫn tương đối; `AccuracySec=1s`
  khi cần đúng giây; user timer chỉ chạy khi đăng nhập trừ khi `loginctl enable-linger <user>`.
- **`flock -n` mặc định exit 1 khi bận**: thêm `-E 0` nếu muốn tranh khoá cũng là thành công.
- **cron không chạy bù** lượt lỡ (máy tắt); cần chạy bù dùng `systemd` `Persistent=true`.

## 6. Kiểm thử

Với vòng lặp, tách **phần việc** thành hàm thuần trả `Result[(), str]` (đừng dựng `Error` nominal:
nó cần `message`/`source`/`span`) và đặt trong **module riêng** (`lib.vis`, `pub fn`); tệp test
`use ./lib` (gọi `lib.fn()`, hoặc `from ./lib use fn`) và chỉ có `test fn` — tệp có `main` không được có `test fn` (`VS0302`). Đừng test
`loop` vô hạn. Với khoá:

```bash
# lượt 1 giữ khoá, lượt 2 phải thoát 0 và không chạy việc
mkdir -p /tmp/vis-job.lock
vis run --no-strict-caps job.vis   # in "bỏ lượt"
rmdir /tmp/vis-job.lock
```

## 7. Bài tập

1. Đổi fixed-delay thành fixed-rate và đo drift sau 10 lượt bằng `monotonic_ms`.
2. Ghi PID vào tệp `owner` trong thư mục khoá để log; giải thích vì sao không tự phá khoá theo mtime.
3. Ghi mỗi lượt một dòng ndjson `{luc, ok, ms}` bằng `fs.append` + `json.encode`.
4. Viết unit `systemd` cho job và kiểm `systemctl --user list-timers`.
