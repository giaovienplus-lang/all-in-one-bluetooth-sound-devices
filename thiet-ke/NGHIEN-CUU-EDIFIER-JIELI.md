# Nghiên cứu: Edifier Zero Air Pro và thiết bị chip Jieli (18/12/2026)

Việc chỉ đọc và nghiên cứu, chưa viết code app. Có một lần thử thật **chỉ đọc** trên Zero Air Pro (mục 3).

## Kết luận
1. **Zero Air Pro là tai nghe Edifier thật**: dòng 漫步者・花再 (Huazai) Zero Air Pro, bán ở Trung Quốc, cùng dòng với 花再 Evo Pro mà HyperEars đã giải mã. Tên Bluetooth chỉ là "Zero Air Pro" (không có chữ EDIFIER). Chip Jieli (VID `05D6`), Bluetooth 6.0 (LMP 14).
2. **Điều khiển bằng giao thức riêng của Edifier, không phải Jieli RCSP.** Dịch vụ "JL_SPP" UUID `EDF00000-EDFE-DFED-FEDF-EDFEDFEDFEDF` là UUID **của Edifier** ("EDF" = EDiFier), dùng cho mọi mẫu Edifier bất kể chip BES, Qualcomm hay Jieli (bảng sản phẩm của app Edifier, mục 2). Tên "JL_SPP" chỉ là tên mặc định của SDK Jieli.
3. **Đã thử thật, đọc được ngay:** pin tai trái 86 %, phải 75 % (Windows chỉ báo một số 100 %), firmware 1.0.0, bảng tính năng, chế độ game, kiểu EQ. Khung `AA EC …` (Edifier "v2"), **không mã hóa XOR**, tổng kiểm đúng cả 6 câu trả lời. RCSP của Jieli không trả lời. Mẫu này **không có chống ồn** (bảng tính năng báo 0, câu hỏi chống ồn không trả lời).
4. **Một "module Jieli" không phủ được APORO T28, NEX-FX9 Plus, BT-Speaker.** Cả ba đều **không có kênh SPP nào** trong SDP (chỉ A2DP, AVRCP; T28 có thêm HFP). Chip giống nhau không có nghĩa giao thức giống nhau: giao thức do hãng viết trong firmware. Nếu ba máy này điều khiển được thì chỉ qua BLE (mục 5), app chưa có lớp BLE.
5. **Đề xuất: làm module `edifier`** (cho cả họ Edifier), bắt đầu bằng phần chỉ đọc. Để Jieli RCSP qua BLE về sau (mục 7).

## Đã làm (18/12/2026 tối, bản gọn: bước 1–3 của mục 7)
- `src-tauri/src/tai_nghe/hang/edifier.rs`: khung v1 và v2 (có/không XOR), đọc pin trái/phải/hộp, firmware, chế độ game; ghi chỉ `09` (chế độ game), chỉ mở cho Zero Air Pro. 10 test dùng khung thật của Zero Air Pro, mEDIFIER, HyperEars.
- Nhận Edifier theo UUID `EDF00000-…` trong bộ đệm SDP ở Registry (`ket_noi::sdp_co_uuid`), không theo tên.
- **Hỏi dồn thì tai nghe trả lời lẫn:** gửi 5 câu cách 50 ms (nhịp chung của app), Zero Air Pro trả `C6` (firmware) cho cả câu hỏi `F2` và `D0`. Cách 300 ms thì đúng cả 4 câu → thêm `BoDieuKhien::cach_ghi()`, Edifier 300 ms.
- **Ghi chế độ game đã thử thật** (qua script, rồi qua giao diện bản dev): gửi `AA EC 09 00 01 01 A1` → tai nghe tự gửi `BB EC 08 00 02 01 00 B2` (trạng thái mới) rồi `BB EC 09 00 02 01 A1 54` (xác nhận: giá trị và tổng của khung gửi). Đọc lại `08` = `01`. Tắt (`09 00`) tương tự, đã trả về tắt.
- Kiểm: `cargo test --offline` 96 test qua; `cargo test that_chi_doc -- --ignored --nocapture` qua trên máy thật; `npm run build` qua.

## 1. Thiết bị Jieli trên máy thầy (đọc cache SDP trong Registry, không phát sóng)
Cách đọc: `BAI-HOC-THEM-HANG.md` mục "Đọc UUID dịch vụ…". Cả bốn máy cùng `VID 05D6 / PID 000A` (PID chung của SDK, không phân biệt được mẫu).

| Thiết bị | Bluetooth (LMP) | Dịch vụ trong SDP | Kênh RFCOMM điều khiển |
|---|---|---|---|
| Zero Air Pro (`C8:24:78:…`) | 6.0 (14) | A2DP "JL_A2DP", AVRCP, HFP "JL_HFP" (kênh 4), SPP `1101` "JL_SPP", `EDF00000-…` "JL_SPP" | **kênh 2** (SPP và UUID Edifier cùng kênh) |
| APORO T28 | 5.1 (10) | A2DP, AVRCP, HFP (kênh 4) | không có |
| NEX-FX9 Plus | 4.2 (8) | A2DP, AVRCP | không có |
| BT-Speaker | 4.2 (8) | A2DP, AVRCP | không có |

## 2. Giao thức Edifier (đọc tận nguồn)
| Nguồn | Giấy phép | Đọc file |
|---|---|---|
| [mEDIFIER](https://github.com/wh201906/mEDIFIER) `10056b51ce` | MIT | `doc/KnownCommands/W820NB_Double_Gold.txt` (khung thật gửi/nhận, ghi UUID `EDF00000-…`), `Qt/comms/comm.cpp` (khung v1, tổng kiểm), `Qt/devices/basedevice.cpp` (mã lệnh) |
| [remEDIFIER](https://github.com/TheAirBlow/remEDIFIER) `6c4b99f20b` | MPL-2.0 | `DOCS.md`, `remEDIFIER/Protocol/Packet.cs` (v1, v2, XOR), `PacketType.cs`, `Packets/SupportData.cs` (bảng tính năng `D8`), `Device/LowEnergyInfo.cs`, `Values/EqualizerValue.cs`, `Assets/products.json` (66 mẫu, giải từ app Edifier) |
| [EncoDeck](https://github.com/TIANLI0/EncoDeck) `930b42bd78` | GPL-3.0, app Windows | `src/EncoDeck.Protocol/Brands/Edifier/` (`EdifierConstants.cs`, `EdifierFrameCodec.cs`, `EdifierDeviceController.cs`, `EdifierProfiles.Tws.cs`), `docs/PROTOCOL_FINDINGS.md` §14, `docs/COMPATIBILITY.md` mục 漫步者 |
| [HyperEars](https://github.com/silverpoetry/HyperEars) `c5737a6313` | GPL-3.0 | `docs/edifier-bes-protocol.md` (khung thật W860NB PRO, 花再 Evo Pro, FitBuds Turbo) |

Theo luật trong `BAI-HOC-THEM-HANG.md`: chỉ lấy mã lệnh và vị trí byte, tự viết lại bằng Rust, không chép code.

### Khung
| | v1 (mẫu cũ, ví dụ W820NB) | v2 (mẫu mới; **Zero Air Pro dùng loại này**) |
|---|---|---|
| Gửi | `AA <độ dài> <lệnh> [dữ liệu] <tổng hi> <tổng lo>` | `AA EC <lệnh> <độ dài hi> <độ dài lo> [dữ liệu] <tổng>` |
| Nhận | đầu `BB` (một số lệnh ghi trả đầu `CC`) | đầu `BB` (cũ `CC`), byte 2 là `EC` |
| Độ dài | 1 byte = 1 + số byte dữ liệu | 2 byte big-endian = số byte dữ liệu |
| Tổng kiểm | 16 bit = `0x2019` (8217) + tổng mọi byte trước | 8 bit = tổng mọi byte trước & 0xFF |
| Mã hóa | không | dữ liệu XOR `0xA5` cả hai chiều ở nhiều mẫu (W860NB PRO, Evo Pro); **không XOR** ở FitBuds Turbo và Zero Air Pro |

- Chọn v1/v2 và XOR: app hãng đọc từ quảng bá BLE (mã hãng `0x07E0`, 2 byte cuối là phiên bản và kiểu mã hóa; `LowEnergyInfo.cs`). Trên Windows qua SPP thì dò bằng **câu hỏi chỉ-đọc, dữ liệu rỗng** (khung giống nhau dù có XOR hay không): hỏi v2 trước, đọc byte đầu câu trả lời `F2` (1–3 là không XOR, `A4/A7/A6` là có XOR) hoặc `D0` (≤ 100 là không XOR); không trả lời mới thử v1 (cách của EncoDeck, `StartSessionAsync`, `Decrypt`).
- Một câu hỏi một lúc, chờ trả lời rồi mới gửi câu sau: remEDIFIER ghi gửi dồn làm tai nghe ngắt kết nối (`EdifierClient.cs`, `SenderThread`). EncoDeck chờ 2 s mỗi câu.

### Mã lệnh (v1 và v2 dùng chung mã)
| Mã | Việc | Loại | Ghi chú nguồn |
|---|---|---|---|
| `D8` | bảng tính năng (mỗi byte một nhóm, xem mục 3) | đọc | remEDIFIER `SupportData.cs` |
| `F2` | trạng thái TWS: `[peer][trái][phải][hộp][cờ]…` (peer 1 chỉ trái, 2 chỉ phải, 3 cả hai; 0 = không nối, 255 = không có; cờ 3 = hộp không báo) | đọc | EncoDeck `ParseTwsBattery`, HyperEars |
| `D0` | pin (một số) | đọc | mEDIFIER, HyperEars |
| `C6` | firmware (thường 3 byte) | đọc | mEDIFIER |
| `C9` | tên thiết bị | đọc | mEDIFIER |
| `08` / `09` | chế độ game (độ trễ thấp): đọc / ghi `[0|1]` | đọc / **ghi** | mEDIFIER, HyperEars (FitBuds Turbo) |
| `D5` / `C4` | kiểu EQ có sẵn: đọc / ghi `[số thứ tự]` | đọc / **ghi** | mEDIFIER, remEDIFIER `EqualizerValue.cs` |
| `CC` / `C1` | chống ồn: đọc / ghi (v1 `[chế độ]`, v2 `[ô][giá trị]`) | đọc / **ghi** | mEDIFIER, HyperEars, EncoDeck |
| `05` / `06` | âm lượng tiếng nhắc | đọc / **ghi** | mEDIFIER |
| `D3` / `D1` / `D2` | hẹn giờ tắt: đọc / đặt `[phút hi][phút lo]` / bỏ hẹn | đọc / **ghi** | mEDIFIER, EncoDeck |
| `F0 0A` / `F1 0A` | phím chuyển chế độ (tai chụp W820NB) | đọc / **ghi** | mEDIFIER |
| `FB` / `FC` | cảm biến đeo (X5 Pro, chưa có mẫu trả lời) | đọc / ghi | EncoDeck |
| `C2` | điều khiển nhạc (phát, dừng, tăng giảm tiếng, bài) | ghi | mEDIFIER |
| `48` / `49` | LDAC (tai chụp; đổi làm tai nghe ghép lại) | đọc / ghi | mEDIFIER |

## 3. Thử thật trên Zero Air Pro (18/12/2026 khoảng 20:10, chỉ đọc)
Điều kiện: thầy đã tắt app; Windows báo tai nghe đang nối (`BluetoothGetDeviceInfo`); Python mở RFCOMM kênh 2, gửi đúng các khung dưới (danh sách trắng cứng trong script, không có lệnh ghi), rồi đóng kênh. Sau khi thử tai nghe vẫn nối. Mở kênh xong tai nghe **im lặng** (không tự gửi khung trong 2 s).

| Gửi | Nhận | Nghĩa |
|---|---|---|
| `AA EC D8 00 00 6E` | `BB EC D8 00 17 C0 01 01 02 01 01 01 01 00 01 01 01 00 3D 01 00 0E 70 00 50 00 80 20 0D` | bảng tính năng 23 byte (giải bên dưới) |
| `AA EC F2 00 00 88` | `BB EC F2 00 06 03 56 4B 00 03 00 46` | cả hai tai nối; **trái 86 %, phải 75 %**; hộp 0, cờ 3 = hộp không báo |
| `AA EC D0 00 00 66` | `BB EC D0 00 01 64 DC` | 100 (trùng số Windows báo; **chưa rõ** là pin gì) |
| `AA EC C6 00 00 5C` | `BB EC C6 00 03 01 00 00 71` | firmware **1.0.0** |
| `AA EC 08 00 00 9E` | `BB EC 08 00 02 00 00 B1` | game **tắt**; trả 2 byte (FitBuds Turbo trả 1 byte), byte 2 chưa rõ |
| `AA EC D5 00 00 6B` | `BB EC D5 00 01 01 7E` | EQ đang ở kiểu số **1** |
| `FE DC BA C0 03 00 06 01 00 00 00 20 00 EF` (RCSP hỏi firmware) | không trả lời | RCSP không chạy trên kênh này |
| `AA EC CC 00 00 62` (hỏi chống ồn, gửi cuối cùng) | không trả lời | không có chống ồn; không làm rớt kết nối |

Giải bảng tính năng `D8` theo `SupportData.cs` của remEDIFIER (đọc theo app hãng, chưa ai kiểm trên mẫu này):
- byte 0 = `C0`: chống ồn = 0 (không có), bit 6 nối 2 tai, bit 7 TWS.
- byte 1–11 = có: hiện pin, đọc tên, đổi tên (tối đa 30 byte), đọc MAC, đọc firmware, ngắt, ghép lại; byte 8 = 0 (không tự tắt khi im 20 phút); byte 9 = 1 hẹn giờ tắt (10/20/30/60/90 phút); byte 10 tắt nguồn bằng lệnh; byte 11 có sách hướng dẫn.
- byte 12 = 0: không bật cờ OTA nào.
- byte 13 = `3D`: kiểu EQ mã 0x3D, **không có trong bảng remEDIFIER** (bảng chỉ tới 0x23) → chưa biết tên và số kiểu.
- byte 16 = `0E` (khác 0): có chỉnh phím chạm; định dạng chưa rõ.
- byte 17 = `70`: âm lượng tiếng nhắc, khôi phục gốc, **chế độ game**.
- byte 19 = `50`: bit 6 cảm ứng (touch); bit 4 bật nghĩa là **không** có thông tin bài hát.
- byte 21 = `80`, byte 22 = `20`: bit chưa có trong remEDIFIER.

## 4. Đọc được, ghi được, phải cấm (cho Zero Air Pro)
- **Đọc ngay (đã thử):** pin trái/phải (`F2`), firmware (`C6`), tính năng (`D8`), game (`08`), kiểu EQ (`D5`). Hộp sạc: `F2` có ô nhưng lúc thử báo "không có"; cần thử lúc tai nằm trong hộp mở nắp.
- **Đọc thêm, an toàn, chưa thử:** tên `C9`, hẹn giờ tắt `D3`, âm lượng tiếng nhắc `05`.
- **Ghi, mở sau khi thầy thử từng lệnh** (gửi, đọc lại, trả về như cũ, theo bước 6 của `BAI-HOC-THEM-HANG.md`):
  1. Chế độ game `09 [0|1]` (1 byte): **đã thử, đã làm** (mục "Đã làm").
  2. Kiểu EQ `C4 [số thứ tự]`: chưa biết tên các kiểu của mã 0x3D → đối chiếu app 漫步者 trên điện thoại hoặc nghe bằng tai rồi đặt tên.
  3. Âm lượng tiếng nhắc `06`, hẹn giờ tắt `D1`/`D2` (để sau, ít người cần).
- **Cấm vĩnh viễn** (không đưa mã vào danh sách trắng): `07` khôi phục gốc; `CE` tắt nguồn; `CD` ngắt Bluetooth (app đã có Ngắt riêng); `CF` vào chế độ ghép; `CA` đổi tên; `D1` với 0 phút (tắt máy ngay, EncoDeck ghi rõ); mọi lệnh OTA và mọi khung RCSP (`FE DC BA …`).
- **Không gửi `CC` khi `D8` báo không có chống ồn**: FitClip Ultra rớt kết nối khi nhận `CC` (EncoDeck §14). Không gửi khung v1 cho mẫu đã trả lời v2: W830NB ngắt cả liên kết Bluetooth khoảng 2 s sau khi nhận v1 (EncoDeck §14).

## 5. Jieli RCSP (cho máy Jieli dùng app chung của Jieli hoặc hãng xây trên SDK Jieli)
Nguồn: PairFree `1efa952096` (GPL-3.0) `docs/kz/PROTOCOL.md`, `docs/qcy/PROTOCOL.md` mục 6, `android/protocol/.../qcy/RcspFrame.kt`; SDK chính thức [Jieli-Tech/Android-JL_Bluetooth](https://github.com/Jieli-Tech/Android-JL_Bluetooth) `6293873b64` (Apache-2.0) `doc/JieLi_Home_SDK_V4.2.0_html_en/.../development/import.rst.txt`.
- **Khung:** `FE DC BA <cờ> <opcode> <độ dài hi lo> <tham số> EF`, **không có tổng kiểm**. Cờ bit 7 = lệnh, bit 6 = cần trả lời. Tham số của lệnh bắt đầu bằng số thứ tự; của câu trả lời bắt đầu bằng trạng thái (0 = được) rồi số thứ tự. Thuộc tính dạng `[độ dài][kiểu][giá trị]`.
- **Đường truyền:** mặc định BLE GATT dịch vụ `0000AE00-…`, ghi `AE01`, nhận `AE02`; hoặc SPP `00001101-…` (`BluetoothOption.PREFER_BLE` là mặc định). QCY dùng dịch vụ riêng `0000A002-…` và chỉ đi BLE.
- **Xác thực:** tùy firmware (`setUseDeviceAuth`, SDK ghi "hỏi kỹ sư firmware"). KZ cần (`RcspAuth`, gửi `02 70 61 73 73` rồi thuật toán trong thư viện native `libjl_enc.so`); QCY thì không. Máy nào cần xác thực thì không làm được nếu không chép thuật toán của hãng → bỏ.
- **Opcode đọc:** `03` thông tin máy (thuộc tính 5 = firmware), `07` thông tin hệ thống (0 pin, 4 EQ, 13 chế độ chống ồn), `C1` thông tin quảng bá (0 = pin trái/phải/hộp, bit 7 = đang sạc). **Ghi:** `08`, `C0`, `19` tìm tai nghe, `FF` lệnh riêng của hãng.
- **Cấm:** `E7` khởi động lại / tắt, `C5` thao tác hệ thống (có khôi phục gốc), `0E`, OTA `E1`–`E8`, thao tác tệp `1F`, `22`, `23`; lệnh riêng `FF` chứa `03 05` (khôi phục gốc của KZ).
- Trên máy thầy: Zero Air Pro không trả lời RCSP ở kênh 2; ba máy còn lại không có kênh RFCOMM để thử.

## 6. Một module Jieli có phủ cả APORO T28, NEX-FX9 Plus không?
**Không.** Lý do:
- Giao thức nằm ở firmware của hãng: Edifier viết giao thức của mình cho cả chip Jieli, BES, Qualcomm (bảng `products.json`: X3 Pro, X5 Lite, W160T, A6… là Jieli, vẫn UUID `EDF00000-…`). QCY dùng RCSP + lệnh riêng qua BLE; KZ dùng RCSP có xác thực. Cùng chip Jieli, ba kiểu khác nhau.
- APORO T28, NEX-FX9 Plus, BT-Speaker không có dịch vụ điều khiển qua Bluetooth thường. Nhiều khả năng không có app điều khiển; nếu có thì qua BLE, phải quét BLE mới biết (nRF Connect trên điện thoại: tìm dịch vụ `AE00`, `A002`, hoặc dữ liệu hãng `JLAISDK`).
- Nhận diện nên theo **UUID dịch vụ trong SDP**, không theo VID: `05D6:000A` là mã chung của SDK Jieli, cả 4 máy giống hệt nhau.

## 7. Đề xuất thứ tự
| Bước | Việc | Cỡ | Thử thật? |
|---|---|---|---|
| 1 | `hang/edifier_khung.rs`: dựng/tách khung v1 và v2 (có/không XOR), test bằng đúng các khung ở mục 3 và khung mẫu của mEDIFIER, HyperEars | 1–2 giờ | không cần |
| 2 | `hang/edifier.rs` chỉ đọc: pin trái/phải/hộp (`F2`), firmware (`C6`), `D8` → `KhaNang` (pin TWS, game, EQ), game và EQ chỉ hiện. Nhận diện: **thêm nhận theo UUID** `EDF00000-…` từ `bao_cao::uuid_dich_vu` (hiện `hang::nhan_dien` chỉ nhận theo tên, mà tên "Zero Air Pro" không có chữ Edifier), tên chứa "edifier"/"漫步者" làm dự phòng; dò v2 trước, v1 sau | 2–3 giờ | Zero Air Pro có sẵn |
| 3 | Ghi game `09`, EQ `C4` trên Zero Air Pro (thầy thử, đọc lại, trả về như cũ), thêm vào danh sách trắng | 1 giờ | cần thầy |
| 4 | Mẫu Edifier khác (W820NB, X5 Pro, Lolli, NeoBuds…): chỉ đọc; chống ồn theo ô (`10`, `17`, `1B`) chỉ mở khi có người thử | nhỏ, theo báo cáo | theo người dùng |
| 5 | Jieli RCSP qua BLE: chỉ sau khi làm lớp BLE (giai đoạn 2 trong `NGHIEN-CUU-TAI-NGHE-VN.md`) và có thiết bị thật quảng bá dịch vụ RCSP | lớn | chưa có máy |

Nên làm bước 1–2 trước: rẻ (khoảng nửa buổi), có máy thật để thử ngay, và mở được cả họ Edifier (EncoDeck liệt kê hơn 35 mẫu tai nghe Edifier dùng cùng khung). Pin từng bên là lợi ích rõ nhất: Windows chỉ báo 100 % trong lúc tai phải còn 75 %.

## Chưa biết
- `D0` = 100 là pin gì (trùng số Windows báo; hai tai là 86/75).
- Thứ tự trái/phải trong `F2` lấy theo EncoDeck/HyperEars, chưa đối chiếu app hãng (cách kiểm: cất một tai vào hộp, peer phải đổi thành 1 hoặc 2).
- Tên các kiểu EQ của mã 0x3D; định dạng phím chạm (byte 16 = `0E`); ý nghĩa byte 2 của `08`.
- App hãng nào điều khiển Zero Air Pro (mẫu không có trong bảng 66 mẫu của remEDIFIER, cũng không có trong danh sách EncoDeck lấy từ Edifier Connect 8.5.3); có thể là app 漫步者 bản Trung Quốc.
