# All In One Bluetooth Sound Devices

App nhỏ chạy ở khay hệ thống Windows, giúp chỉnh tai nghe và loa Bluetooth ngay trên máy tính, không cần mở app điện thoại.

*English below.*

## Tải về

Vào mục [Releases](https://github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/releases/latest), tải `AllInOneBluetoothSoundDevices.exe` rồi mở lên là chạy, không phải cài.

- Chạy trên Windows 11. Windows 10 64-bit có sẵn WebView2 có thể chạy được nhưng chưa ai thử.
- Lần đầu mở, Windows có thể hiện "Windows đã bảo vệ máy tính của bạn", vì file chưa ký bằng chứng thư mua của Microsoft. Bấm **Thông tin thêm → Vẫn chạy**.
- Lần đầu chạy, app tự bật "Mở cùng Windows" (chạy ẩn ở khay). Muốn tắt thì vào Cài đặt → Khởi động.
- Có bản mới thì app tự tải về và kiểm chữ ký số. Bạn bấm Cập nhật ngay, hoặc để lần mở sau app tự thay.

## Làm được gì

| Thiết bị | Mức hỗ trợ |
|---|---|
| SoundPEATS Air6 HS | Đầy đủ: pin, EQ 8 dải, LDAC, Nối 2 máy, chơi game, âm thanh vòm, khóa cảm ứng, đổi phím cảm ứng |
| Samsung Galaxy Buds Pro | Đầy đủ: pin, chống ồn / xuyên âm, EQ có sẵn, khóa cảm ứng, chạm giữ, tìm tai nghe |
| Galaxy Buds khác, Soundcore (tai nghe) | Chỉ xem (pin, trạng thái), chưa ai thử trên máy thật |
| Soundcore Boom 3i (loa) | Đầy đủ: BassUp, 4 kiểu EQ, đèn (bật/tắt, độ sáng, 10 hiệu ứng); pin hiện theo 5 bậc (20% mỗi bậc) |
| Soundcore Boom Go 3i, Motion+ (loa) | Chỉ xem (pin, firmware), chưa ai thử trên máy thật |
| Edifier Zero Air Pro | Pin từng tai, firmware, bật/tắt chế độ chơi game |
| Edifier khác (W820NB, X3, Lolli, NeoBuds…) | Chỉ xem (pin, firmware), chưa ai thử trên máy thật |
| Mọi tai nghe, loa Bluetooth khác | Tên, trạng thái nối, % pin do Windows báo |

Với mọi thiết bị, app còn làm được:
- Chọn thiết bị phát: tai nghe, loa Bluetooth, loa máy tính, jack 3.5 mm, USB.
- Nối hoặc ngắt thiết bị Bluetooth.
- Chỉnh âm lượng từng thiết bị phát và từng ứng dụng.
- Hiện thông báo "Đã kết nối" ở góc màn hình.
- Tạm dừng rồi phát tiếp nhạc khi đổi thiết bị.
- Giao diện sáng hoặc tối.

**Lưu ý:** card Bluetooth của nhiều laptop chỉ phát ra một thiết bị mỗi lúc. Vì vậy khi chuyển sang thiết bị khác, app ngắt hẳn thiết bị Bluetooth cũ để tránh lỗi âm thanh. Muốn dùng lại thì bấm Kết nối.

## Thiết bị của bạn chưa được hỗ trợ?

Mở app, vào phần thông tin thiết bị, bấm **Gửi thông tin**. App chỉ đọc và nghe, không gửi lệnh nào tới thiết bị. Địa chỉ Bluetooth được che trước khi gửi, và bạn xem lại toàn bộ trước khi gửi qua [Issues](https://github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/issues).

## Quyền riêng tư

- App không gửi dữ liệu đi đâu.
- Chỉ có một việc dùng mạng: kiểm bản mới tại trang Releases của kho này.
- Cài đặt lưu trong `%APPDATA%\com.thuanthanthien.aiobluetooth`.

## Tự build

Cần Node.js và Rust (MSVC).

```powershell
npm install
npx tauri dev                 # chạy thử
npx tauri build --no-bundle   # ra src-tauri\target\release\tai-nghe.exe
```

## Bản quyền

© 2026 Thuận Thân Thiện ([YouTube](https://youtube.com/@thuanthanthien), [TikTok](https://tiktok.com/@thuanthanthien98), [web](https://thuanthanthien.pages.dev)). Phát hành theo giấy phép [GPL-3.0](LICENSE).

SoundPEATS, Samsung Galaxy Buds, Soundcore, Edifier là thương hiệu của các hãng tương ứng. App này không liên quan và không được các hãng đó bảo trợ.

---

## English

A small Windows tray app that controls Bluetooth earbuds and speakers from your PC, without the phone app.

- **Download:** get `AllInOneBluetoothSoundDevices.exe` from [Releases](https://github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/releases/latest) and run it. Nothing to install.
  - Tested on Windows 11.
  - SmartScreen may warn because the exe has no paid code-signing certificate: click **More info → Run anyway**.
  - Updates are checked against a digital signature before they install.
- **Full control:**
  - SoundPEATS Air6 HS: EQ, LDAC, multipoint, game mode, touch controls.
  - Samsung Galaxy Buds Pro: ANC / ambient, EQ presets, touch lock, find earbuds.
  - Soundcore Boom 3i speaker: BassUp, 4 EQ presets, light (on/off, brightness, 10 effects); battery shows in 5 steps.
  - Edifier Zero Air Pro: left/right battery, firmware, game mode.
- **Read-only, untested:** other Galaxy Buds models and Soundcore earbuds show battery and status only. Soundcore Boom Go 3i and Motion+ speakers are read-only too (battery, firmware), and so are other Edifier models.
- **Every device:**
  - Pick the output (Bluetooth, laptop speakers, 3.5 mm jack, USB).
  - Connect or disconnect.
  - Set volume per output and per app.
  - See a "Connected" popup.
  - Music pauses and resumes when you switch devices.
- **Unsupported device?** Use **Send info** in the app. It only listens, masks the Bluetooth address, and lets you review the report before opening a GitHub issue.
- **Privacy:** the only network request is the update check against this repository's Releases.
- **License:** GPL-3.0, © 2026 Thuận Thân Thiện. Brand names belong to their owners; this project is not affiliated with them.
