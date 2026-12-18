# Bài học: thêm nhanh một loại tai nghe mới (18/12/2026)

Rút từ lúc làm SoundPEATS Air6 HS và Galaxy Buds Pro, cộng với các dự án mã nguồn mở đã đọc (Gadgetbridge, OpenSCQ30, GalaxyBudsClient, RACE Toolkit). Đọc file này trước khi viết `src-tauri/src/tai_nghe/hang/<hãng>.rs`.

## Quy trình 7 bước (theo thứ tự, không nhảy bước)

1. **Lấy báo cáo thiết bị trước** (nút "Gửi thông tin thiết bị", `src-tauri/src/bao_cao/`). Báo cáo cho biết:
   - các bản ghi SDP: có SPP `00001101-…` không, hay UUID riêng của hãng, kênh RFCOMM số mấy;
   - mã phần cứng (VID/PID trong PnP) → biết hãng/chip thật kể cả khi tên Bluetooth bị đổi;
   - 10 giây nghe thụ động: tai nghe **tự gửi khung** khi mở kênh (Galaxy: 26 khung/10 s) hay **im lặng chờ hỏi** (SoundPEATS).
   Không có khung nào trên mọi kênh RFCOMM → có thể tai nghe chỉ điều khiển qua **BLE GATT** (JBL Tune Buds 2, nhiều mẫu đời mới): app chưa có đường BLE, phải làm lớp kết nối mới trước.
2. **Tìm giao thức có sẵn, đừng tự dò từ đầu.** Thứ tự tra:
   - Gadgetbridge (codeberg.org/Freeyourgadget/Gadgetbridge, trang `gadgetbridge.org/gadgets/headphones/<hãng>/` ghi mẫu nào chạy, tính năng nào chưa): Xiaomi/Redmi, Realme/OPPO (cùng giao thức), Soundcore, Nothing/CMF, Huawei, Sony, EarFun, Haylou, SoundPEATS Q3 Pro, Baseus, JBL, UGREEN, Moondrop…
   - Theo hãng: OpenSCQ30 (Soundcore, GPL-3.0, viết bằng Rust, có Windows), GalaxyBudsClient (Samsung, GPL-3.0), OpenFreebuds (Huawei/Honor), PairFree (Android, nhiều hãng).
   - Theo chip: Airoha "RACE" (ERNW, RACE Toolkit), JieLi RCSP (SDK chính thức trên Gitee/GitHub của JieLi), Qualcomm GAIA.
   - **Giấy phép:** chỉ lấy thông tin giao thức (mã lệnh, vị trí byte), tự viết lại bằng Rust, ghi nguồn trong `thiet-ke/GIAO-THUC-<HÃNG>.md`. Không chép code (Gadgetbridge là AGPL-3.0).
3. **Viết file giao thức** `thiet-ke/GIAO-THUC-<HÃNG>.md` theo mẫu `GIAO-THUC-GALAXY-BUDS-PRO.md`: khung (byte đầu, độ dài tính những gì, little/big-endian, kiểu kiểm tổng), bảng mã lệnh, chỗ nào "CHƯA RÕ".
4. **Test trước, tai nghe sau.** Lấy khung mẫu trong tài liệu hoặc trong báo cáo thiết bị, viết test tách khung + kiểm tổng (CRC-16/XMODEM, cộng 8 bit, không kiểm…) cho tới khi khớp 100 % khung thật. Sai kiểu kiểm tổng là lỗi hay gặp nhất.
5. **Chỉ đọc trước:** GET pin, firmware, trạng thái. Đối chiếu với app hãng trên điện thoại (cùng lúc) để chắc vị trí byte. Báo cáo chỉ đọc, không gửi lệnh.
6. **Ghi từng lệnh một:** chọn một công tắc vô hại (khóa cảm ứng, chế độ game), gửi, đọc lại, trả về như cũ. Qua thì mới thêm vào **danh sách trắng** của hãng kèm test. Cấm vĩnh viễn: khôi phục gốc, khởi động lại, OTA/nâng firmware, mọi lệnh đọc/ghi RAM/flash (RACE của Airoha có lệnh ghi flash — tuyệt đối không dùng).
7. **Nối vào app:** một file `hang/<hãng>.rs` cài trait `BoDieuKhien` (`uuid`, `get_ban_dau`, `get_pin`, `tach`, `dung_lenh`, `doc_lai`, `kha_nang`), thêm vào `hang::nhan_dien`. Giao diện React vẽ theo `KhaNang` nên tính năng quen thuộc (pin, chống ồn + mức, EQ preset/tự chỉnh, phím, tìm tai nghe, công tắc) **không phải sửa React**. Tính năng kiểu mới (âm thanh không gian, cảm biến đeo, cân bằng trái phải…) thì thêm biến thể chung vào `Lenh` / `SuKien` / `KhaNang`, không viết riêng cho một hãng.

## Những điều đã gặp (đỡ mất công lần sau)

- **Tai nghe không trả lời lệnh SET** (SoundPEATS): sau SET 500 ms tự GET lại (`doc_lai`). **Tai nghe xác nhận mọi lệnh** (Galaxy: khung 0x42 `[mã lệnh, giá trị]`): đọc lại từ chính khung xác nhận.
- **Lệnh chỉ ăn trong điều kiện nhất định:** Galaxy chỉ đổi chống ồn khi đang đeo (không đeo trả 00); LDAC và Nối 2 máy loại trừ nhau (Air6 HS). Ghi điều kiện vào câu báo lỗi cho người dùng.
- **Pin `FF`** khi tai nằm trong hộp → hiện "—", không hiện 255 %.
- **Một kênh SPP chỉ một chương trình giữ được** trên Windows: lúc thử bằng `cargo test -- --ignored` phải tắt app. App hãng trên điện thoại không tranh vì là máy khác.
- **Chỉ nối khi Windows báo tai nghe đang kết nối** (`fConnected`), không tự đánh thức tai nghe; rớt kênh chờ 15 s cho nó tự nối lại.
- **Nhận diện theo tên Bluetooth dễ hỏng:** tên có hậu tố "(FCD6)", người dùng đổi tên được, hàng nhái mang tên thật. Nên ưu tiên VID/PID trong PnP hoặc UUID dịch vụ riêng của hãng trong SDP, tên chỉ để dự phòng.
- **Có hãng cần bắt tay/xác thực khi nối:** Gadgetbridge ghi Redmi Buds "connection and auth"; OPPO Enco Air2/Buds2 cần app hãng cho lần nối đầu. Đọc kỹ phần bắt tay trước khi kết luận "tai nghe không trả lời".
- **Một giao thức dùng cho cả dòng:** Realme = OPPO; Redmi Buds 6/6 Pro = Buds 5 Pro; Nothing Ear (2)/(Stick) = Ear (1); Soundcore Liberty 4 NC = Liberty 3 Pro. Làm một mẫu là mở được cả họ, nhưng **mỗi mẫu vẫn phải có người thử thật** trước khi mở lệnh ghi; chưa ai thử thì chỉ đọc.
- **Thiếu tai nghe để thử:** dùng nhật ký HCI của Android (Tùy chọn nhà phát triển → Bật nhật ký HCI Bluetooth → bấm vài nút trong app hãng → xuất báo cáo lỗi → mở `btsnoop_hci.log` bằng Wireshark, lọc `btrfcomm` hoặc `btatt`). Nhờ người dùng gửi kèm báo cáo thiết bị.
- **Kiểm nhanh không cần giao diện:** viết test `#[ignore]` chỉ gửi GET rồi in khung nhận (`cargo test <tên> -- --ignored --nocapture`), giống `kiem_loa`, `kiem_ks`.

- **Có tai nghe trả lời lẫn khi hỏi dồn** (Edifier Zero Air Pro: 5 câu cách 50 ms thì 2 câu bị trả bằng câu trả lời của câu khác). Thử gửi liền vài câu hỏi rồi so từng câu trả lời; lẫn thì đặt `cach_ghi()` của hãng lớn hơn (Edifier 300 ms).
- **Chip không quyết định giao thức:** Zero Air Pro chip Jieli nhưng nói giao thức của Edifier, không phải RCSP của Jieli; nhiều máy Jieli giá rẻ không có kênh điều khiển nào. Nhận hãng theo UUID riêng trong bộ đệm SDP ở Registry (`ket_noi::sdp_co_uuid`, không phát sóng, gọi thường xuyên được) thay vì VID/PID của chip.

## Ước lượng công sức (theo 2 lần đã làm)
| Trường hợp | Công |
|---|---|
| Hãng đã có giao thức công khai đầy đủ + có tai nghe thật | 1 buổi (đọc giao thức 1 giờ, viết + test 2 giờ, thử thật 1 giờ) |
| Có giao thức công khai, chưa có tai nghe | nửa buổi cho phần chỉ đọc; lệnh ghi chờ người thử |
| Chưa ai giải mã | nhiều buổi: bắt HCI log từ app hãng, dò khung; chỉ làm khi hãng rất phổ biến |
| Chỉ có BLE | thêm lớp kết nối BLE (WinRT GATT) một lần, sau đó như trên |

## Bài học thêm từ đợt nghiên cứu loa (18/12/2026)

- **Đọc UUID dịch vụ của thiết bị đã ghép mà không mở kênh:** Windows lưu cache SDP trong Registry `HKLM\SYSTEM\CurrentControlSet\Services\BTHPORT\Parameters\Devices\<địa chỉ 12 hex thường>\CachedServices` (đọc được không cần quyền quản trị). Mỗi giá trị là một bản ghi SDP dạng hex: tìm `35 11 1C` (UUID 128-bit, 16 byte kế tiếp) và `19 00 03 08 <kênh>` (RFCOMM + số kênh), tên dịch vụ nằm ở cuối. Dùng để biết trước loa/tai nghe có UUID riêng của hãng hay chỉ SPP, trước khi viết một dòng code kết nối. `Get-PnpDeviceProperty` cho VID/PID và địa chỉ; `Get-PnpDevice` không liệt kê UUID riêng.
- **Họ Soundcore dùng chung khung cho cả tai nghe và loa:** `08 EE 00 00 00 <lệnh 2B> <độ dài u16 LE tính cả khung> <body> <tổng 8 bit>`, chỉ khác UUID `0cf12d31-fac3-4553-bd80-d6832e7<mã mẫu>` (loa Boom 3i = `d5100`, Boom Go 3i = `d5103`), vài mẫu cũ (Motion+ A3116) **không kiểm tổng**. Viết một file khung chung rồi mỗi mẫu một hồ sơ (vị trí byte trong gói trạng thái `01 01`). Pin loa Boom 3i là **0–5 bậc**, Boom Go 3i là 0–100 %: đừng giả định đơn vị.
- **Tìm giao thức loa thì tìm theo issue của OpenSCQ30** (`repo:Oppzippy/OpenSCQ30 <tên loa>`): người dùng dán gói trạng thái thật và có khi kèm nhánh fork đã làm xong driver. Test trong fork (mảng byte khung đúng) là nơi kiểm tốt nhất cho khung gửi. Mã mẫu Soundcore khác tên bán (Boom 3i = D5100, không phải A3394): tra trang hỗ trợ Soundcore.
- **Đừng tin AI khi nó nêu tên repo:** ChatGPT gọi "OpenJBL", "JBLControl" làm nguồn mức A cho JBL loa; em tìm không ra repo nào. Gemini nhầm Boom 3i với Boom Go 3i và dùng UUID của Motion+. Luôn mở tận nguồn, nhất là phần mã lệnh và UUID.
- **Loa chưa có tài liệu (LG XBOOM PL5, hầu hết JBL):** thứ tự khảo sát chỉ-đọc: ghép vào S14 → cache SDP trong Registry → báo cáo thiết bị của app (nghe thụ động) → nRF Connect xem BLE → HCI snoop log từ Android khi đổi từng cài đặt trong app hãng. Không lấy lệnh của sản phẩm khác cùng hãng (soundbar LG) thử lên loa.
- **Loa có tính năng "gây hại vật lý nhẹ" (báo động to, Buzz Clean rung đẩy nước của Boom 3i):** không công bố opcode nên cứ giữ danh sách trắng đúng vài lệnh là không thể gửi nhầm; đừng thêm "để thử cho vui".
