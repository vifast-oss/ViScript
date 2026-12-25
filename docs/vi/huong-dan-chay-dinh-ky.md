<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# Hướng dẫn lập lịch chạy định kỳ trong ViScript

## Mục tiêu

Tài liệu này trình bày cách tổ chức công việc chạy định kỳ trong ViScript v0.24.0 một cách đúng đắn về mặt ngữ nghĩa thời gian, an toàn khi có nhiều tiến trình, và phù hợp với môi trường vận hành thực tế. Mục tiêu trọng tâm là giúp người lập trình lựa chọn được mô hình lập lịch thích hợp, triển khai vòng lặp hoặc bộ hẹn giờ của hệ điều hành với mã `std/*` đúng, đồng thời tránh các lỗi thường gặp liên quan đến trôi thời gian, chạy chồng lượt, và xử lý lỗi bị bỏ sót.

## Phạm vi

Tài liệu bao gồm hai hướng tiếp cận chính:

| Hướng tiếp cận | Bối cảnh sử dụng | Ưu điểm | Hạn chế |
|---|---|---|---|
| Vòng lặp trong một tiến trình | Công việc nhẹ, cần giữ trạng thái hoặc kết nối/tệp đang mở | Triển khai đơn giản, một tiến trình duy nhất | Tiến trình kết thúc thì lịch dừng; cần tự chống chạy chồng và tự xử lý lỗi |
| Bộ hẹn giờ `systemd` / `cron` gọi chương trình | Môi trường production, công việc rời rạc | Hệ điều hành chịu trách nhiệm kích hoạt; có cơ chế sống lại sau khởi động lại; nhật ký tập trung | Mỗi lần chạy là một tiến trình mới, không giữ trạng thái trong bộ nhớ |

Ngoài hai hướng trên, tài liệu còn trình bày: phân biệt `fixed-delay` và `fixed-rate`, cơ chế khóa chống chạy chồng bằng `fs.mkdir` (nguyên tử), các bẫy vận hành, và cách kiểm thử phần logic có thể kiểm thử.

Tài liệu **không** bao gồm một bộ lập lịch (scheduler) tích hợp trong thư viện chuẩn, vì ViScript v0.24.0 không cung cấp thành phần này.

## Điều kiện tiên quyết

Người đọc cần nắm các điều kiện sau trước khi áp dụng:

- Môi trường có ViScript v0.24.0 và các mô-đun thư viện chuẩn liên quan: `std/io`, `std/time`, `std/fs`, `std/proc`.
- Hiểu mô hình quyền truy cập tài nguyên (capability). Khi chạy ở chế độ strict-caps, chương trình cần khai báo đủ `cap[...]` cho tài nguyên sử dụng (ví dụ `cap[Dir]` cho thư mục cần ghi).
- Phân biệt đồng hồ đơn điệu và đồng hồ tường: `time.monotonic_ms()` dùng để đo khoảng thời gian; `time.now_ms()` phản ánh thời điểm tường và có thể nhảy khi NTP hiệu chỉnh.
- Nắm quy ước mô-đun kiểm thử của ViScript: tệp có `main` không được có `test fn` (`VS0302`); nên đặt logic cần kiểm thử trong mô-đun riêng (`lib.vis`, `pub fn`) và tệp kiểm thử dùng `use ./lib`.
- Tài liệu liên quan nên đọc kèm: [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) (UTC, `duration`) và [`xu-ly-tep.md`](xu-ly-tep.md) (`fs.*`, `cap[Dir]`).

## Mô hình lập lịch/thiết kế

### 1. Lựa chọn hướng tiếp cận

Quyết định thiết kế đầu tiên là chọn nơi đặt trách nhiệm lập lịch:

- **Trong tiến trình**: phù hợp khi công việc cần chia sẻ trạng thái bộ nhớ, giữ kết nối hoặc tệp mở, và chi phí khởi động tiến trình là đáng kể. Đổi lại, tiến trình phải tự chịu trách nhiệm về vòng đời, nhật ký, phục hồi sau lỗi, và chống chạy chồng.
- **Ngoài tiến trình (systemd/cron)**: phù hợp khi công việc rời rạc, có thể thực thi như một lần chạy độc lập. Hệ điều hành cung cấp lịch, nhật ký, và (với `systemd` timer có `Persistent=true`) khả năng chạy bù một lần sau khi bỏ lỡ thời điểm kích hoạt. Đây là lựa chọn ưu tiên cho môi trường production.

### 2. Fixed-delay và fixed-rate

Hai mô hình thời gian cho vòng lặp trong tiến trình có ngữ nghĩa khác nhau:

- **Fixed-delay**: nghỉ một khoảng cố định *sau khi* công việc kết thúc. Chu kỳ thực tế bằng thời gian thực thi công việc cộng với khoảng nghỉ, do đó mốc thời gian sẽ trôi dần (drift). Mô hình này chấp nhận được cho tác vụ quét định kỳ, nhưng không phù hợp khi cần bám mốc phút/giờ.
- **Fixed-rate**: mốc lần chạy kế tiếp được tính bằng mốc trước cộng với chu kỳ cố định, nhờ đó sai số không bị cộng dồn. Khi tiến trình bị trễ quá một chu kỳ (ví dụ máy ngủ/treo), cần bỏ các mốc cũ và đồng bộ lại mốc thay vì chạy bù liên tiếp, nhằm tránh bão công việc.

Trong cả hai mô hình, phép đo thời lượng và tính mốc phải dựa trên `time.monotonic_ms()` để không bị ảnh hưởng bởi việc điều chỉnh đồng hồ tường.

### 3. Chống chạy chồng

Khi một lượt chạy có thể kéo dài hơn chu kỳ, hoặc khi nhiều tiến trình có thể cùng kích hoạt công việc, cần cơ chế loại trừ tương hỗ. Với API hiện tại, `fs.mkdir` là phép tạo thư mục nguyên tử: hai tiến trình cùng gọi, chỉ một tiến trình thành công, tiến trình còn lại nhận `Err`. Vì vậy, thư mục khóa là lựa chọn phù hợp; tệp khóa theo kiểu kiểm tra rồi tạo (`fs.exists` rồi tạo) có khe hở TOCTOU và không được khuyến nghị.

Khóa dựa trên thư mục chỉ là tín hiệu loại trừ đơn giản, không mang quyền sở hữu (ownership) như `flock`. Do đó không nên tự phá khóa theo mtime; việc phá khóa cần do người vận hành thực hiện có chủ đích (ví dụ `rmdir`) hoặc dùng cơ chế có ownership (`flock`/systemd).

### 4. Nguyên tắc thời gian và múi giờ

- Lưu mốc thời gian dưới dạng mili giây UTC; chỉ chuyển đổi khi hiển thị.
- Không tính mốc bằng giờ địa phương rồi cộng bù thủ công. ViScript chỉ cung cấp UTC (`time.format_utc`/`parse_utc`); lịch theo giờ địa phương (đặc biệt khi có DST) nên được quy đổi và quản lý cẩn thận, hoặc đơn giản hơn là đặt lịch theo UTC.

## Triển khai

### 1. Vòng lặp fixed-delay tối thiểu

Ví dụ sau ngủ 60 giây *sau khi* công việc kết thúc, nên chu kỳ thực tế bằng thời gian công việc cộng 60 giây:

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

Các điểm cần lưu ý khi triển khai:

- `time.sleep_ms(60_000)` nghỉ sau khi công việc xong, đúng ngữ nghĩa fixed-delay.
- `time.monotonic_ms()` không nhảy khi NTP chỉnh giờ; dùng hàm này để đo thời lượng, không dùng `now_ms`.
- `sleep_ms` chạy đồng bộ ngoài frame async; trong frame async được bật, `sleep_ms` nhường lịch hợp tác theo timer (không chặn worker). Với vòng lặp scheduler đơn giản, giữ `main` đồng bộ vẫn là cách dễ kiểm soát hơn.
- **Một `await`/`spawn` trong `main` biến `main` thành ngữ cảnh async frame**. Khi chọn cách này, cần thiết kế vòng lặp theo mô hình async rõ ràng (không trộn giả định đồng bộ).
- Nếu công việc kéo dài hơn 60 giây, chu kỳ thực tế sẽ dài hơn; khi cần giữ nhịp mốc, dùng fixed-rate ở mục tiếp theo.

### 2. Fixed-rate: giữ mốc, bù trễ có trần

Ví dụ sau giữ mốc kế tiếp bằng `moc trước + chu kỳ`. Khi bị trễ quá một chu kỳ, mã đồng bộ lại mốc thay vì dồn chạy bù:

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

Lưu ý thiết kế quan trọng: **không** đặt `moc = moc + chu_ky` trong một vòng `while` mà không có nhánh `else` đồng bộ lại mốc. Sau một lần trễ dài, `con` sẽ luôn âm và vòng lặp quay nóng, tiêu thụ 100% CPU.

### 3. Chống chạy chồng bằng khóa `fs.mkdir`

`fs.mkdir` là thao tác nguyên tử ở mức tạo thư mục: hai tiến trình cùng gọi, chỉ một tiến trình thắng, tiến trình còn lại nhận `Err`. Mẫu sau dùng thư mục khóa:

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

Các ràng buộc khi dùng mẫu này:

- Khóa là thư mục trong `/tmp`: khởi động lại máy sẽ xóa sạch; không đặt khóa trong thư mục dữ liệu lâu dài.
- **Không tự phá khóa theo mtime**: hai tiến trình có thể cùng quan sát thấy khóa "cũ", cùng phá rồi cùng chạy; đồng thời lệnh mở khóa cuối lượt có thể xóa nhầm khóa của tiến trình khác vừa tạo. Nếu tiến trình bị dừng đột ngột để lại khóa, cần `rmdir` thủ công hoặc dùng cơ chế có ownership như `flock`/systemd (xem mục 4).
- Khi chạy strict-caps, cần `cap[Dir]` cho `/tmp` (quyền ghi), ví dụ: `cap[Dir] @ p"/tmp" (write)`.
- Cần cơ chế timeout cứng cho công việc ở mức chương trình; bản thân khóa thư mục không tự hết hạn.

### 4. Triển khai bằng `systemd` timer hoặc `cron`

Với công việc rời rạc (sao lưu, đồng bộ, gửi báo cáo), nên để hệ điều hành kích hoạt chương trình theo lịch. Cách này tránh duy trì tiến trình thường trực và tránh tự cài đặt logic lịch.

#### 4.1. `systemd` timer

`OnCalendar` hiểu múi giờ hệ thống; có thể thêm hậu tố ` UTC` khi cần cố định múi giờ:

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

Ghi chú vận hành:

- `Persistent=true`: nếu máy tắt đúng thời điểm chạy, lần bật sau sẽ chạy bù một lần.
- `Type=oneshot` và không đặt `Restart=always` cho service dạng này; lỗi lịch cần kiểm tra ở timer, không phải ở cơ chế restart của service.
- Nếu strict-caps bật, mã chương trình phải khai đủ `cap[...]` (`cap[Dir]` cho thư mục, `cap[Net]` cho mạng, ...); systemd không có terminal để hỏi quyền.
- Cân nhắc đặt `WorkingDirectory=` nếu chương trình dùng đường dẫn tương đối.
- Dùng `AccuracySec=1s` khi cần độ chính xác giây.
- User timer chỉ chạy khi người dùng đã đăng nhập, trừ khi đã bật `loginctl enable-linger <user>`.

#### 4.2. `cron`

`cron` là lựa chọn tương đương. Khi công việc có thể chạy lâu hơn chu kỳ, nên dùng `flock` để chống chồng:

```text
0 1 * * * flock -n /tmp/bao-cao.lock /home/vis/bin/vis run /home/vis/job/bao-cao.vis >> /home/vis/log/bao-cao.log 2>&1
```

Ghi chú vận hành:

- Cron chạy theo múi giờ hệ thống; một số bản cron hỗ trợ `CRON_TZ=UTC`. Cần kiểm chứng bằng lệnh `date` trong nhật ký trước khi tin vào cấu hình, hoặc tính đổi múi giờ cố định ngay trong chương trình.
- `flock -n` mặc định thoát mã 1 khi bận; thêm `-E 0` nếu muốn trường hợp tranh khóa cũng được xem là thành công.
- Cron không chạy bù lượt bị lỡ (ví dụ máy tắt); nếu cần chạy bù, dùng `systemd` timer với `Persistent=true`.
- Nhật ký công việc nên ghi **một dòng một lượt** (thời điểm, kết quả, thời lượng) để dễ truy vấn bằng `journalctl`/`grep`.

## Kiểm thử/vận hành

### 1. Kiểm thử logic công việc

Với vòng lặp, không kiểm thử trực tiếp `loop` vô hạn. Thay vào đó, tách **phần việc** thành hàm thuần trả về `Result[(), str]` (không dựng kiểu lỗi nominal `Error` trong ngữ cảnh này, vì kiểu đó cần `message`/`source`/`span`), đặt trong mô-đun riêng (`lib.vis`, `pub fn`). Tệp kiểm thử dùng `use ./lib` (gọi `lib.fn()`, hoặc `from ./lib use fn`) và chỉ chứa `test fn`; tệp có `main` không được có `test fn` (`VS0302`).

### 2. Kiểm thử khóa chống chạy chồng

Có thể kiểm tra hành vi khóa thư mục bằng kịch bản thủ công:

```bash
# lượt 1 giữ khoá, lượt 2 phải thoát 0 và không chạy việc
mkdir -p /tmp/vis-job.lock
vis run --no-strict-caps job.vis   # in "bỏ lượt"
rmdir /tmp/vis-job.lock
```

### 3. Quan sát vận hành

- Ghi nhật ký mỗi lượt một dòng, gồm tối thiểu thời điểm, trạng thái thành công/thất bại, và thời lượng thực thi.
- Với systemd, kiểm tra lịch và kết quả chạy bằng `systemctl --user list-timers` và `journalctl --user -u <service>`.
- Với cron, xác minh múi giờ thực tế bằng dữ liệu trong nhật ký, không suy đoán từ cấu hình.

### 4. Bài tập đề xuất

1. Đổi fixed-delay thành fixed-rate và đo drift sau 10 lượt bằng `monotonic_ms`.
2. Ghi PID vào tệp `owner` trong thư mục khóa để phục vụ nhật ký; giải thích vì sao không nên tự phá khóa theo mtime.
3. Ghi mỗi lượt một dòng ndjson `{luc, ok, ms}` bằng `fs.append` + `json.encode`.
4. Viết unit `systemd` cho công việc và kiểm tra bằng `systemctl --user list-timers`.

## Giới hạn và lưu ý an toàn

- **Không có scheduler trong std**: mọi lịch phải do vòng lặp tự quản hoặc do hệ điều hành quản.
- **Đo thời lượng bằng đồng hồ tường**: `now_ms` có thể nhảy khi NTP hiệu chỉnh; dùng `monotonic_ms` để đo và tính mốc.
- **Tính mốc bằng giờ địa phương**: `time.format_utc`/`parse_utc` là UTC; không cộng tay offset rồi lưu như mốc chuẩn. Lưu mili giây UTC và chỉ đổi khi hiển thị.
- **Giới hạn `sleep_ms`**: `sleep_ms` quá 24 giờ (`86_400_000` ms) trả `Err`. Công việc dài hơn cần chia nhỏ hoặc dùng timer của hệ điều hành.
- **Không kiểm tra kết quả `sleep_ms`**: lỗi bị nuốt có thể khiến vòng lặp quay nóng. Luôn `match` kết quả.
- **Hành vi `sleep_ms` trong async**: ngoài frame async `sleep_ms` chặn luồng hiện tại; trong frame async được bật, `sleep_ms` nhường lịch hợp tác theo timer. Một `await`/`spawn` trong `main` đưa `main` vào ngữ cảnh async frame, nên cần chọn mô hình điều phối phù hợp.
- **Khóa bằng tệp + `fs.exists`**: có khe hở TOCTOU giữa kiểm tra và tạo; `fs.mkdir` mới là thao tác nguyên tử phù hợp trong mô hình này.
- **`fs.mkdir_all` không phải khóa**: khi đích đã tồn tại, `fs.mkdir_all` vẫn `Ok` (idempotent); chỉ `fs.mkdir` mới trả `Err` khi đã có và do đó phù hợp làm khóa.
- **Không phá khóa theo `fs.modified`**: quan sát mtime không nguyên tử; hai worker có thể cùng thấy khóa "cũ" rồi cùng chạy. Chỉ dùng mtime để cảnh báo cho người vận hành, không dùng để quyết định phá khóa.
- **Khóa bị bỏ lại sau sự cố**: tiến trình bị `trap` có thể để lại khóa. Không tự xóa mù; xử lý bằng `rmdir` thủ công hoặc dùng cơ chế có ownership (`flock`/systemd).
- **Thư mục `/tmp` dùng chung**: không nên dùng đường dẫn cố định mà ai cũng đoán được. Nên đặt khóa trong thư mục riêng của người dùng (ví dụ dựa trên `env.temp_dir()` cộng tên khóa).
- **Công việc không idempotent với chạy bù**: `Persistent=true` của systemd có thể chạy bù một lần. Công việc cần chịu được chạy hai lần (upsert, `INSERT OR IGNORE`, hoặc kiểm dấu đã xử lý).
- **Múi giờ/DST**: ViScript chỉ có UTC; lịch "2 giờ sáng giờ địa phương" phải được quy đổi cẩn thận và tự xử lý ngày DST. Đơn giản nhất là đặt lịch theo UTC.
- **Vòng fixed-rate không có nhánh đồng bộ lại**: sau khi trễ dài, nếu không đặt lại mốc, vòng lặp có thể quay nóng 100% CPU.
- **Cấu hình systemd**: cần `WorkingDirectory=` khi chương trình dùng đường dẫn tương đối; `AccuracySec=1s` khi cần đúng giây; user timer cần `loginctl enable-linger <user>` nếu muốn chạy khi chưa đăng nhập.
- **Hành vi `flock -n`**: mặc định trả mã thoát 1 khi bận; thêm `-E 0` nếu muốn coi trạng thái bận là thành công.
- **Hạn chế của cron**: cron không chạy bù lượt lỡ; nếu yêu cầu này quan trọng, ưu tiên systemd timer.

## Tài liệu liên quan

- [`xu-ly-thoi-gian.md`](xu-ly-thoi-gian.md) — xử lý thời gian UTC và `duration`.
- [`xu-ly-tep.md`](xu-ly-tep.md) — thao tác tệp/thư mục (`fs.*`) và quyền `cap[Dir]`.
- [`../agent/DECISIONS.md`](../../agent/DECISIONS.md) — quyết định thiết kế/ngữ nghĩa của dự án (khi cần tra cứu căn cứ).
