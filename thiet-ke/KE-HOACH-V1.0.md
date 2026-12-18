# Kế hoạch 1.0: All In One Bluetooth Sound Devices (18/12/2026, thầy đã duyệt)

**Đã đọc:** CLAUDE.md dự án, KE-HOACH-V0.2.md, GIAO-THUC-*.md, code `src-tauri/src` (hang/, dieu_khien, am_thanh), `src/modules`, nhật ký phiên 18/12.
**Đã kiểm trên máy:** card Bluetooth Intel chỉ phát ra **một** tai nghe mỗi lúc (tai thứ hai báo `0x8889000F` khi tai kia đang phát); chưa cài Equalizer APO; git và gh đã đăng nhập.

## Thầy đã quyết (18/12)
- Phát cùng lúc: **1 Bluetooth + thiết bị dây/USB** (loa laptop, jack 3.5mm, USB), có chỉnh độ trễ.
- EQ jack 3.5mm và loa không có EQ riêng: **Equalizer APO**.
- Giấy phép: **GPL-3.0**, bản quyền "Thuận Thân Thiện" (kênh TikTok, YouTube).
- Báo cáo thiết bị: **cả GitHub Issue điền sẵn và Google Form** (form do thầy tạo bằng tài khoản Google của thầy).

## Kết luận
Làm, nhưng **chia 7 giai đoạn, mỗi giai đoạn dùng được ngay**. Hai mục khó nhất có giới hạn phần cứng/hệ điều hành: "phát nhiều tai nghe Bluetooth cùng lúc" không làm được trên máy này nếu không thêm USB Bluetooth; "EQ cho jack 3.5mm" cần một bộ xử lý âm thanh của Windows (Equalizer APO, miễn phí) cài một lần.

## Thứ tự làm
| # | Việc | Cỡ | Kiểm xong khi |
|---|---|---|---|
| 1 | Đổi tên, bản quyền Thuận Thân Thiện (mục Giới thiệu), giấy phép, `git init` trên máy; chọn giao diện Sáng / Tối / Theo Windows; icon mới (ChatGPT web vẽ, `npx tauri icon` cắt cỡ) | Nhỏ | App mang tên mới, đổi được giao diện, icon khay và cửa sổ mới |
| 2 | "Mọi thiết bị âm thanh": danh sách đầu ra (tai nghe, loa Bluetooth, jack 3.5mm, loa laptop, USB), chọn làm loa, âm lượng, pin Windows báo. Bộ điều khiển riêng theo hãng là phần thêm | Vừa | Loa soundcore Boom 3i và jack 3.5mm hiện và chọn được |
| 3 | Báo cáo thiết bị: nút "Gửi thông tin thiết bị này" thu tên, hãng, dịch vụ Bluetooth (SDP), mã phần cứng, pin, 10 giây nghe kênh điều khiển (**không gửi lệnh**), che địa chỉ MAC; người dùng xem trước rồi mới gửi | Vừa | Gửi thử 1 báo cáo của Galaxy, đọc được đủ để viết bộ điều khiển |
| 4 | EQ phần mềm cho mọi thiết bị (jack 3.5mm, loa, tai nghe không có EQ riêng) qua Equalizer APO; dùng lại giao diện 8 dải và kiểu đã lưu | Lớn | Nghe rõ khác biệt EQ qua jack 3.5mm. **18/12: BỎ** (thầy chốt: không làm EQ cần cài Equalizer APO; giữ màn theo đầu ra, chỉ âm lượng) |
| 5 | **(18/12 thầy đổi)** Chạy portable một file exe không cần cài, mở cùng Windows (chạy ẩn ở khay), tự cập nhật bản mới có chữ ký số | Vừa | Bản 0.1.0 tự tải và thay sang 0.1.1, công tắc Mở cùng Windows ghi/xóa đúng khóa Run |
| 5b | (hoãn) Phát cùng lúc nhiều thiết bị: chép tiếng từ loa chính phát thêm ra thiết bị phụ, chỉnh độ trễ từng thiết bị cho khớp | Lớn | 1 tai nghe Bluetooth + loa laptop phát cùng lúc, lệch dưới mức nghe ra (thầy nghe thử) |
| 6 | Thêm hãng theo báo cáo, ưu tiên hãng có tài liệu mở: Galaxy Buds khác, Soundcore, SoundPEATS/QCY/EarFun, Sony, Huawei/Honor, Nothing. Thiết bị chưa ai thử: chỉ đọc (pin, trạng thái); lệnh đổi cài đặt mở khi có người thử thật | Liên tục | Mỗi hãng: test giao thức + 1 lần thử máy thật |
| 7 | Đưa lên GitHub: README Việt/Anh, mẫu báo cáo thiết bị, GitHub Actions build bộ cài. **Push và phát hành chỉ khi thầy duyệt** | Vừa | Trang GitHub công khai, bộ cài tải được |

**Giai đoạn 1 xong 18/12/2026**: tên mới, giấy phép GPL-3.0, git, chọn Sáng/Tối/Theo Windows (nút ba chấm trên thanh tiêu đề, `src/modules/cai-dat-app/`), mục Giới thiệu, icon ChatGPT vẽ (`thiet-ke/icon-1024.png`, bộ icon tạo bằng `npx tauri icon`).

**Giai đoạn 2 (18/12/2026, phần đã làm)**: thẻ Âm lượng ở màn chính (đầu ra Windows đang phát, tắt tiếng) + hộp "Bộ trộn âm lượng" (từng đầu ra, từng ứng dụng), `src-tauri/src/am_luong.rs` + `src/modules/am-luong/`; hộp "Chọn thiết bị phát" có cả loa máy tính, jack, USB (lệnh `dat_loa_mac_dinh`); nhận ra loa Bluetooth theo lớp thiết bị (`la_loa`) để vẽ hình loa; nút Sáng/Tối trên thanh tiêu đề; chân trang có nút YouTube, TikTok (lệnh `mo_kenh`, chỉ nhận 2 kênh). Đã thử thật: đọc và chỉnh âm lượng loa máy tính, âm lượng ứng dụng. **Chưa thử**: loa soundcore Boom 3i, jack 3.5mm cắm tai nghe, bấm chuyển sang loa máy tính (sẽ phát ra loa ngoài khi đang có nhạc).

**Giai đoạn 3 xong (18/12/2026)**: nút "Gửi thông tin thiết bị" (Cài đặt khác → Thông tin, và màn thiết bị chưa hỗ trợ). `src-tauri/src/bao_cao/` thu: tên, loại, lớp Bluetooth, địa chỉ che (giữ 3 byte đầu), pin, mã phần cứng Windows, bản ghi SDP (giải UUID, kênh RFCOMM, tên, PnP), nghe tối đa 3 kênh RFCOMM (SPP + dịch vụ riêng của hãng) tổng 10 giây **chỉ đọc**; thiết bị app đang điều khiển thì lấy 20 khung gần đây. Che MAC ở mọi dạng (có ":", liền, byte cách nhau hai chiều, 4 chữ số cuối trong tên). Gửi: "Gửi qua GitHub" mở `github.com/giaovienplus-lang/all-in-one-bluetooth-sound-devices/issues/new` điền sẵn (link tối đa 7000 ký tự, dài quá thì bớt và nhắc dán bản đầy đủ), "Sao chép". **Còn thiếu**: kho GitHub (giai đoạn 7), Google Form (thầy tạo rồi đưa link). Mở link đổi sang ShellExecute (không qua cmd).

**Giai đoạn 5 (18/12/2026)**: thầy chọn "tự tải, bấm để thay", "ký số, khóa cất KHOA-BAO-MAT", dữ liệu vẫn ở AppData.
- Portable: `npx tauri build --no-bundle` ra một file exe (giao diện nhúng sẵn, cần WebView2 có sẵn trên Windows 10/11). Bộ cài NSIS vẫn giữ trong cấu hình nhưng không dùng.
- Mở cùng Windows: `src-tauri/src/khoi_dong.rs`, giá trị `AllInOneBluetoothSoundDevices` trong `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` = `"<exe>" --an`; mỗi lần mở app tự sửa đường dẫn nếu exe bị chuyển chỗ. `--an` = mở ẩn ở khay (cửa sổ tạo ẩn `visible: false`, setup mới hiện).
- Tự cập nhật: `src-tauri/src/cap_nhat.rs`. Kiểm `latest.json` (GitHub Releases) sau 15 s rồi 6 giờ/lần → tải exe về `%LOCALAPPDATA%\com.thuanthanthien.aiobluetooth\cap-nhat` → kiểm SHA-256 + chữ ký ECDSA P-256 (CNG của Windows, không thêm thư viện) → dải "Có bản mới" + mục Cập nhật trong Cài đặt app. Bấm "Cập nhật ngay" hoặc lần mở sau tự thay: đổi tên exe cũ `.cu`, chép bản mới, mở với `--cho-pid`, bản mới xóa `.cu`.
- Khóa: `scripts/tao-khoa.ps1` (thầy chạy một lần) ghi khóa bí mật vào `D:\KHOA-BAO-MAT\all-in-one-bluetooth\khoa-cap-nhat.txt`, khóa công khai vào `src-tauri/khoa-cap-nhat.pub` (commit). Chưa có khóa (toàn số 0) thì app không nhận bản nào. `scripts/phat-hanh.ps1` build + ký + ghi `phat-hanh/<bản>/` (exe + latest.json), không tải lên đâu.

**Giai đoạn 6, đợt 1 (18/12/2026, chưa thử máy thật các mẫu mới)**: không cần lớp kết nối mới. SoundPEATS nhận mẫu theo mã firmware, dò tính năng theo câu trả lời; Galaxy Buds thêm 11 mẫu (chỉ đọc trừ Buds Pro); Soundcore 7 họ mẫu (chỉ đọc). Chi tiết: mục "Đợt 1 thêm hãng" trong `CLAUDE.md`. Đã thử thật: Air6 HS vẫn đủ tính năng, không trả lời chống ồn/cảm biến đeo. Còn chờ: Buds Pro thử lại, người có máy Soundcore/Galaxy đời mới gửi báo cáo. Loa Bluetooth (Soundcore Boom 3i, LG PL5): đang nghiên cứu, **thầy chốt để sau khi phát hành xong bản tai nghe chạy ổn định**.

Giai đoạn 1–3 làm trong tuần này (còn gói Claude). Giai đoạn 4–7 Codex làm tiếp sau 25/12, kế hoạch và ghi chú đã đủ để tiếp nối.

## Rủi ro
| Rủi ro | Khả năng | Hậu quả | Cách giảm |
|---|---|---|---|
| Phát nhiều tai nghe Bluetooth cùng lúc | Chắc chắn (đã đo) | Không làm được trên máy 1 card Bluetooth | Ghi rõ trong app: 1 Bluetooth + thiết bị dây/USB; nhiều Bluetooth cần thêm USB Bluetooth (sẽ thử khi có) |
| Lệch tiếng giữa các thiết bị (Bluetooth trễ hơn dây, đoán 150–300 ms) | Cao | Nghe như vọng | Thanh chỉnh trễ từng thiết bị, nút "Tự khớp" để sau |
| Gửi lệnh sai cho tai nghe chưa thử | Vừa | Đổi nhầm cài đặt, treo kết nối | Danh sách trắng theo hãng; chưa thử thật thì chỉ đọc; cấm khôi phục gốc, OTA |
| Equalizer APO phải cài riêng, cần quyền quản trị, có thể đụng Dolby/Realtek (đoán) | Vừa | Người dùng ngại cài, EQ không ăn | Hướng dẫn từng bước trong app, nút tắt EQ, phát hiện chưa cài |
| Báo cáo lộ thông tin cá nhân | Thấp | Mất lòng tin | Chỉ gửi thứ người dùng xem trước được, che MAC, không tên máy/tên người |
| Một người bảo trì, gói Claude hết 25/12 | Cao | Dở dang | Giai đoạn nhỏ, ghi chú CLAUDE.md + HANDOFF sau mỗi giai đoạn |

## Dữ liệu và quay lại
- Đổi `identifier` làm đổi thư mục dữ liệu app: EQ đã lưu của bản thử mất (chưa phát hành nên chấp nhận). Kiểu EQ riêng nằm trong localStorage, cũng mất.
- `git init` ngay ở giai đoạn 1, mỗi giai đoạn một commit; hỏng thì lùi commit. Không push khi thầy chưa duyệt.

## Kiểm thử
`npm run build`, `cd src-tauri && cargo test` (31 test hiện có) phải qua; test mới cho mỗi giao thức và cho phần gom báo cáo; thử tay với Air6 HS, Galaxy Buds Pro, soundcore Boom 3i, jack 3.5mm.

## Chưa biết
- Loa soundcore Boom 3i và các loa đã ghép có kênh điều khiển (SPP) không: kiểm ở giai đoạn 2–3.
- Equalizer APO có cho app ghi cấu hình không cần quyền quản trị không.
- Độ trễ thật của tai nghe Bluetooth trên máy này.
