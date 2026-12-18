# Samsung Galaxy Buds Pro (SM-R190) — giao thức (theo mã nguồn GalaxyBudsClient, CHƯA thử máy thật)

Nguồn: github.com/timschneeb/GalaxyBudsClient (GPL-3.0): `Message/SppMessage.cs`, `Message/SppMessageEnums.cs`, `Utils/Crc16.cs`, `Model/Specifications/BudsProDeviceSpec.cs`, `Message/Decoder/ExtendedStatusUpdateDecoder.cs`, `Message/Encoder/*`. Chỉ dùng thông tin giao thức, không chép code.

## Kết nối
- SPP chuẩn `00001101-0000-1000-8000-00805F9B34FB` (giống SoundPEATS → dùng lại `ket_noi.rs`).
- Nhận diện: tên Bluetooth chứa "Galaxy Buds Pro"; firmware dạng `R190...`.

## Khung
`FD | len_lo len_hi | MsgId | payload | crc_lo crc_hi | DD`
- Header 16 bit little-endian: 10 bit thấp = Size = 1 (MsgId) + len(payload) + 2 (CRC). Bit 0x1000 = loại (máy gửi đi: tắt; tai nghe trả: bật — tên enum trong code ngược, cần kiểm), bit 0x2000 = mảnh (không dùng).
- CRC-16/XMODEM (đa thức 0x1021, init 0, không đảo, không XOR cuối) trên `[MsgId] + payload`, ghi little-endian.
- Ví dụ tự tính (cần kiểm bằng test): khóa toàn bộ cảm ứng `FD 08 00 90 00 00 00 00 00 8E A8 DD`.

## Mã lệnh
| Tên | Mã | Payload |
|---|---|---|
| STATUS_UPDATED (tai nghe gửi) | 0x60 | [0] rev, [1] pin L, [2] pin R, [3] coupled, [4] main, [5] vị trí (nibble cao L, thấp R: 0 ngắt, 1 đeo, 2 nghỉ, 3 trong hộp, 4 hộp đóng, 100 sạc), [6] pin hộp |
| EXTENDED_STATUS_UPDATED (tai nghe gửi) | 0x61 | [2] pin L, [3] pin R, [6] vị trí, [7] pin hộp, [9] EQ, [10] khóa cảm ứng, [11] chạm-giữ (nibble cao L, thấp R), [12] chống ồn (0 tắt, 1 ANC, 2 xuyên âm, 3 thích ứng), [13] gọi trợ lý, [23] mức xuyên âm (tối đa 3), [24] mức ANC, [26] phát hiện nói chuyện |
| NOISE_CONTROLS | 0x78 | CHƯA RÕ (đoán 1 byte chế độ) — phải đọc thêm code hoặc thử |
| NOISE_REDUCTION_LEVEL | 0x83 | 1 byte: 0 thấp, 1 cao. Đọc ở 0x61[24]. Đã thử thật 18/12: `42: 83 <mức>` |
| AMBIENT_VOLUME | 0x84 | 1 byte 0–3 (Buds Pro tối đa 3). Đọc ở 0x61[23]. Đã thử thật 18/12 cả 4 mức: `42: 84 <mức>` |
| EQUALIZER | 0x86 | 1 byte: 0 tắt; 1 Bass Boost, 2 Soft, 3 Dynamic, 4 Clear, 5 Treble Boost. Không có EQ tùy chỉnh ở lệnh này |
| MANAGER_INFO | 0x88 | `[1, 1, 34]` (loại Samsung, SDK 34). Chưa rõ có bắt buộc gửi lúc nối |
| LOCK_TOUCHPAD | 0x90 | 5 byte `[!khóa_hết, chạm, chạm 2, chạm 3, giữ]` (chiều 0/1 khi đọc ở 0x61[10] có thể ngược — cần thử) |
| SET_TOUCHPAD_OPTION | 0x92 | `[trái, phải]`: 1 trợ lý giọng nói, 2 chống ồn, 3 âm lượng, 4 Spotify, 5/6 khác |
| FIND_MY_EARBUDS_START / STOP | 0xA0 / 0xA1 | CHƯA RÕ (đoán payload rỗng) |
| MUTE_EARBUD | 0xA2 | `[tắt tiếng L, tắt tiếng R]` (dùng kèm tìm tai nghe) |
| GAME_MODE | 0x87 | CHƯA RÕ |

Trước khi gửi lệnh nào: thử nhận 0x61 khi vừa nối (in log), xác nhận vị trí byte pin bằng số pin trên điện thoại.

## Đo trên máy thật (18/12/2026, chỉ nghe, không gửi gì) — địa chỉ 64:03:7F:xx:xx:xx
- SDP: bản ghi "GEARMANAGER" = SPP, kênh RFCOMM 1, UUID lưu dạng 128 bit. Có thêm SAMSUNGDEVICE (kênh 2), SPPSERVICE3/4, BTIS, và SMEP `f8620674-...`.
- Mở kênh là tai nghe tự gửi khung, không cần bắt tay: 26 khung / 10 giây, **tất cả đúng CRC-16/XMODEM** (trên [id]+payload, ghi little-endian), FD…DD.
- Header u16 LE: 10 bit thấp = size; bit 14–15 đổi như bộ đếm vòng (0x0000/4000/8000/C000), bit 0x1000 lúc có lúc không → bỏ qua khi kiểm.
- 0x61 thật (38 byte): `0A 02 64 64 01 00 22 39 00 00 01 22 00 00 2B 01 2B 01 03 00 03 66 00 01 00 00 00 01 00 10 00 00 00 00 11 02 01 00`
  → pin L 100, R 100, hộp 57 (0x39); vị trí 0x22 (cả hai tai ngoài hộp, không đeo); EQ 0 (tắt); byte [10] = 01 khi cảm ứng KHÔNG khóa (1 = cho chạm); chạm-giữ 0x22 (hai bên = chống ồn); chống ồn 0 (tắt); màu 0x012B = 299 (Silver, khớp bảng) → vị trí byte đúng.
- Khung khác thấy được: 0x63 (VERSION_INFO), 0xF2 (gỡ lỗi), 0x40, 0x2E, 0x2F, 0x74, 0x9C, 0xC2. Không thấy 0x60 trong 10 giây; 0x61 lặp lại vài giây một lần.

## Thử lệnh qua app (18/12/2026)
- Mọi lệnh được tai nghe trả **khung xác nhận 0x42** = `[mã lệnh, giá trị vừa đặt…]`; tai nghe KHÔNG gửi lại 0x61 sau khi đổi → app đọc lại bằng 0x42.
  - EQ `86 01` → `42: 86 01`; khóa cảm ứng `90 00 00 00 00 00` → `42: 90 00 00 00 00 00`; chạm giữ `92 03 02` → `42: 92 03 02`; tìm `A0`/`A1` → `42: A0` / `42: A1`.
  - Chống ồn `78 <chế độ>`: `42: 78 <chế độ thật đang dùng>`. Đang đeo (vị trí 0x11): `78 01` → `42: 78 01`, `78 02` → `42: 78 02`, `78 00` → `42: 78 00` (đã thử 18/12). Không đeo (vị trí 0x22): tai nghe từ chối, luôn trả `42: 78 00` → app đọc lại từ 0x42 và báo "đeo tai nghe rồi thử lại".
  - Chạm giữ đổi chống ồn trên tai nghe → tai nghe gửi 0x77 `[chế độ, ?, 0…]`, ví dụ `77 01 11 00 00 00 00 00` (byte [1] 0x10→0x11 chưa rõ).
- Đã thử và trả về như cũ: EQ preset, khóa cảm ứng, chạm giữ trái = âm lượng, tìm tai nghe 3 giây.
- 0x60 cũng được gửi định kỳ: `00 57 58 01 00 22 65` = pin L 87, R 88, vị trí 0x22, hộp 0x65 (101 → không rõ, hiện "—").
