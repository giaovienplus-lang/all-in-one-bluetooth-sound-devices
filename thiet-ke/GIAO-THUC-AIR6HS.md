# SoundPEATS Air6 HS — ghi chú giao thức (đo trên S14, 18/12/2026)

## Kết nối
- MAC `28:52:E0:xx:xx:xx`, firmware `S14_20250815_v0.4.3` (mã mẫu S14).
- Hồ sơ SDP: A2DP (110B), AVRCP (110C/110E), HFP (111E, RFCOMM kênh 2), **SPP (1101, RFCOMM kênh 1)**.
- Không có dịch vụ BLE nào được Windows ghép; điều khiển hoàn toàn qua SPP, không cần bắt tay/đăng nhập.
- Python: `socket.socket(AF_BLUETOOTH, SOCK_STREAM, BTPROTO_RFCOMM).connect(("28:52:E0:xx:xx:xx", 1))`.

## Khung lệnh (theo tài liệu PairFree, đã kiểm trên máy thật)
`FF 04 00 <len> 00 0A <op> <feature> [payload]` — big-endian, không checksum.
- op `03` = GET/SET, trả lời `83`. Trả lời GET: `[status=00, value]`.
- EQ ghi dùng vendor `00 1D` (lệnh `0E 01` hoặc `0E 02`) — **chưa xác nhận cho S14**.

## Kết quả GET thực tế
| Lệnh | Ý nghĩa | Trả lời | Giá trị |
|---|---|---|---|
| 03 09 | firmware | ASCII | S14_20250815_v0.4.3 |
| 03 06 / 07 / 23 | pin trái / phải / hộp | 00 64 / 00 64 / 00 35 | 100% / 100% / 53% |
| 03 0E (SET 0F) | game mode | 00 00 | tắt |
| 03 14 (SET 15) | multipoint (2 thiết bị) | 00 00 | tắt |
| 03 38 (SET 39) | LDAC | 00 00 | tắt |
| 03 12 (SET 13) | khóa cảm ứng | 00 00 | không khóa |
| 03 31 (SET 32) | dynamic EQ | 00 01 | bật |
| 03 57 (SET 58) | spatial audio | 00 00 | tắt |
| 03 19 (SET 20) | âm lượng giọng báo | 00 24 | 36 (thang chưa rõ) |
| 03 AA (SET AB) | phím cảm ứng | 01 00 02 00 … 08 00 | 8 cử chỉ, action 00 (chưa rõ "none" hay "mặc định"; không có byte status) |
| 03 10 | ANC | không trả lời | máy không có ANC |
| 03 0C | cảm biến đeo tai | không trả lời | không hỗ trợ |

## Lệnh ghi đã kiểm (18/12/2026)
- SET game mode: `FF 04 00 01 00 0A 03 0F 01` (bật) / `... 03 0F 00` (tắt). Đọc lại bằng `03 0E` khớp (0 → 1 → 0); đã trả về tắt như ban đầu.
- Tai nghe **không gửi trả lời cho SET**; phải GET lại để xác nhận.
- Khi bật game mode, tai nghe tự gửi `83 27 00 00` (mã 27 chưa rõ nghĩa) và `83 57 00 00` (spatial = tắt): game mode và spatial audio loại trừ nhau.
- Khi tắt game mode thì không gửi gì thêm.

## Thử qua app (18/12/2026 chiều)
- Âm thanh vòm `03 58`: chạy. Khi BẬT, GET `03 57` trả 3 byte `83 57 00 01 01` (thêm byte chế độ, 01 = nhạc). Đổi vòm làm tai nghe tự gửi `83 57`, `83 0E`, `83 27`.
- Tự bù âm `03 32`, khóa cảm ứng `03 13`: chạy, đọc lại khớp.
- Phím cảm ứng `03 AB 05 01`: tai nghe xác nhận `83 AB 00 01`, GET `03 AA` thấy cặp `05 01`; trả `05 00` cũng chạy. Nghĩa thật của 00 vẫn chưa thử bằng tay.
- Nối 2 máy `03 15 01`: kênh đóng sau ~2,8 s, app tự nối lại sau ~3,3 s, đọc ra 1. `03 15 00`: kênh đóng và tai nghe BỎ HẲN laptop (giữ điện thoại) → người dùng phải bấm Kết nối trong Cài đặt Bluetooth.
- Pin tai báo `FF` khi tai nằm trong hộp; ra khỏi hộp thì báo % bình thường.
- EQ S14 (chưa thử): xem `KE-HOACH-V0.2.md` và `eq-s14.json`.

## Bản 0.2 (18/12/2026 tối)
- EQ `FF 04 00 0A 00 1D 0E 02` × 16 band: tai nghe KHÔNG gửi xác nhận, kênh vẫn giữ. Không đọc lại được → chỉ kiểm bằng tai.
- **LDAC và Nối 2 máy loại trừ nhau**: bật LDAC (`03 39 01`) → Nối 2 máy về 0; tắt LDAC → Nối 2 máy tự bật. Mỗi lần đổi, kênh đóng ~4 s rồi nối lại.
- Đã trả về: LDAC bật, Nối 2 máy tắt (như lúc nối lại chiều 18/12).

## Lệnh tìm tai nghe (chưa thử)
SET `03 3A` (trái) / `03 3B` (phải): 01 kêu, 00 dừng.

## KHÔNG gửi
- `03 05` factory reset, `03 16` reboot, mọi lệnh OTA/firmware.

## Chưa biết, cần bắt gói từ app chính hãng (HCI snoop trên S24)
- Lệnh EQ của S14 (`0E 01`/`0E 02`), số band, tần số, Q, master gain, đường cong preset.
- Ý nghĩa action 00 của phím cảm ứng; thang âm lượng giọng báo.

Nguồn: PairFree `docs/soundpeats/PROTOCOL.md` (GPL-3.0, chỉ dùng thông tin giao thức, không chép code).
