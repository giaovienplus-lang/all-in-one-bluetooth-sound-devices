# Nghiên cứu: tai nghe Bluetooth phổ biến ở Việt Nam (500k–1,5 triệu) và giao thức để thêm vào app (18/12/2026)

**Nguồn:** ChatGPT web (6.2 Sol, mức Cao, có tìm web, 4 phút 46 giây) và Gemini web (Hydrogen, có tìm web) cùng nhận một đề bài; em đối chiếu với các trang đã tự đọc: Gadgetbridge (trang 23 hãng, 113 mẫu), PairFree (README, tài liệu SoundPEATS, Soundcore, QCY, Windows), OpenSCQ30, OpenQCY-Desktop, RACE Toolkit (Airoha).
**Độ tin:** số lượt bán (TGDĐ, Metric) lấy từ ChatGPT, em **chưa tự mở từng trang kiểm**. Phần giao thức đã đọc tận nguồn. Dữ liệu nhóm Facebook, TikTok Shop: cả hai AI đều không lấy được số liệu đáng tin.

## Kết luận
1. **PairFree** (github.com/Omega-Destroyer/PairFree, GPL-3.0-or-later, có bản Windows portable) đã ghi tài liệu giao thức cho 27 hãng, 1264 mẫu (55 mẫu có người thử thật). Cùng giấy phép với app mình nên tham khảo được, ghi nguồn đầy đủ. Đây cũng là **đối thủ trực tiếp trên Windows**: app mình phải hơn ở trải nghiệm (tiếng Việt, khay hệ thống, âm lượng và đổi loa, báo cáo thiết bị), không thắng được bằng số mẫu.
2. **Việc rẻ nhất, lợi nhất ngay:** khung lệnh Air6 HS app đang dùng (`FF 04 00 <len> 00 0A 03 xx`) là **khung SPP chung của gần như mọi mẫu SoundPEATS** (Air4 Pro, Air5, Air6 Pro, Air6 Lite, C30, Engine 4, Clear…). Chỉ khác lệnh EQ (`0E 01` hay `0E 02`) và số dải EQ theo chip. → Mở rộng bộ điều khiển SoundPEATS theo mã firmware là được cả họ.
3. **Ba hãng làm trước, không cần lớp kết nối mới (đều RFCOMM):** SoundPEATS (mở rộng), Samsung Galaxy Buds (thêm FE, Core, Buds2, Buds2 Pro, Buds3 vào bộ đang có), Soundcore (khung `08 EE`, đã có OpenSCQ30 viết bằng Rust, GPL-3.0).
4. **Cần lớp BLE GATT** (WinRT) rồi mới làm được: QCY (194 mẫu, phổ biến nhất phân khúc rẻ), JBL Tune 520BT, SoundPEATS Capsule3 Pro.
5. **Khó, để sau:** Xiaomi/Redmi (giao thức MMA có bước xác thực), Baseus, EarFun (đổi giao thức theo phần cứng), OPPO/realme (nhiều họ).

## 25 mẫu phổ biến (gộp hai AI, đã lọc)
Mức giao thức: **A** có người thử đúng mẫu; **B** có mã lệnh đúng mẫu, chưa thử thật; **C** mới có manh mối cùng dòng. Cột "Kênh": RFCOMM (app mình đã có) hay BLE (chưa có).

| # | Mẫu | Giá VN | Dấu hiệu phổ biến (theo ChatGPT/Gemini) | Kênh | Mức | Nguồn giao thức |
|---|---|---|---|---|---|---|
| 1 | Soundcore R60i NC (D1202) | 580–849k | TGDĐ bán 25,9k | RFCOMM | B | PairFree, OpenSCQ30 #217 |
| 2 | Soundcore R50i NC / P30i (A3959) | 440–729k | TGDĐ bán 20,3k, top Shopee | RFCOMM | A | PairFree, OpenSCQ30 |
| 3 | Soundcore P40i (A3955) | ~970k | Anker VN chính hãng | RFCOMM | B | OpenSCQ30, PairFree |
| 4 | Soundcore Q20i (chụp tai, A3004) | ~890k | phân phối chính hãng, review 2025 | RFCOMM | A | OpenSCQ30, soundcore-pc (Windows) |
| 5 | Soundcore Life Q30 / Space One | 1,1–1,6tr | hàng cũ nhiều trên Facebook (Gemini) | RFCOMM | A | OpenSCQ30 |
| 6 | Samsung Galaxy Buds Core (SM-R410) | ~990k | TGDĐ bán 34,5k | RFCOMM | B | GalaxyBudsClient (thêm ở 5.2.0, chưa thử đủ) |
| 7 | Samsung Galaxy Buds FE (SM-R400) | ~1,29tr | Samsung, Shopee | RFCOMM | A | GalaxyBudsClient, Gadgetbridge |
| 8 | Samsung Galaxy Buds2 / Buds2 Pro (cũ) | 0,8–1,6tr | nhóm thanh lý (Gemini) | RFCOMM | A | GalaxyBudsClient, Gadgetbridge |
| 9 | SoundPEATS C30 | 499–678k | Shopee chính hãng, HACOM | RFCOMM | A | PairFree (bản S22) |
| 10 | SoundPEATS Air4 Pro | 950k–1,39tr | 1 listing bán 2.610 (Metric) | RFCOMM | A | PairFree |
| 11 | SoundPEATS Capsule3 Pro | ~1,05tr | Shopee, HACOM | **BLE** (giao thức kiểu QCY) | C | PairFree chưa làm xong |
| 12 | QCY MeloBuds Pro HT08 | 640k–1,39tr | Shopee Mall 3.573 đánh giá | **BLE** | B | PairFree QCY, OpenQCY |
| 13 | QCY MeloBuds ANC HT05 | 890–940k | nhiều listing Lazada | **BLE** | B | PairFree QCY, Quicky |
| 14 | QCY H3 ANC / H3 Pro (chụp tai) | 0,7–1,29tr | Shopee Mall, QCY VN | **BLE** | A (H3 Pro) | PairFree QCY |
| 15 | QCY T13 / T13 ANC | 350–650k | top doanh số 350–600k (Gemini) | **BLE** | A (T13 ANC2) | PairFree QCY |
| 16 | Sony WF-C510 | 790–890k | TGDĐ 1,6–2,5k | RFCOMM | A | Gadgetbridge (Sony MDR) |
| 17 | Sony WH-CH520 (chụp tai) | 790–899k | TGDĐ 12,6k | RFCOMM | A | omarchy-headphones (bắt gói thật) |
| 18 | JBL Wave Beam 2 | ~1,29tr | TGDĐ 12,9k | RFCOMM (Airoha) | A | PairFree JBL |
| 19 | JBL Tune 520BT (chụp tai) | ~820k | TGDĐ 8,8k | **BLE** | B | PairFree JBL |
| 20 | Xiaomi Redmi Buds 6 | ~1,09tr | TGDĐ 10,4k | RFCOMM (MMA, có xác thực) | C | Gadgetbridge (Buds 5 Pro cùng họ), XiaomayEarbudsWin |
| 21 | Xiaomi Redmi Buds 8 Lite | 690–750k | TGDĐ 28k | chưa rõ | C | Gadgetbridge (thử nghiệm) |
| 22 | Huawei FreeBuds 6i / 5i | 1,0–1,35tr | bán lẻ chính hãng, hàng lướt | RFCOMM | A | OpenFreebuds (Windows), Gadgetbridge |
| 23 | OPPO Enco Buds3 Pro | 815–970k | TGDĐ 73,1k (cao nhất bảng) | RFCOMM | B | PairFree OnePlus/OPPO, Gadgetbridge (Enco Air) |
| 24 | Baseus Bass BP1 Pro | 490k–1,08tr | ĐMX 8,2k, Shopee 9k+ | RFCOMM/BLE | B | PairFree Baseus |
| 25 | Edifier W820NB Plus (chụp tai) | 1,29–1,39tr | listing gộp 5.962 (Metric) | chưa rõ | A* | edifier-control (MIT, bản 2025) |

Ngoài bảng, đáng để ý: Nothing Ear (a), CMF Buds 2 Plus / Pro 2 (Gadgetbridge hỗ trợ tốt, chưa rõ lượng dùng ở VN); realme Buds T200 / Air 6 Pro (cùng giao thức OPPO); Haylou S35 ANC; EarFun Free Pro 3 / Air Pro 4 (Gadgetbridge "Highly", chip Qualcomm).

## Giao thức theo hãng (đã đọc tận nguồn)
| Hãng | Kênh | Khung | Nguồn (giấy phép) |
|---|---|---|---|
| SoundPEATS (họ SPP) | RFCOMM SPP `00001101-…` | `FF 04 00 LL 00 0A 03 xx [dữ liệu]`, big-endian, không kiểm tổng; GET `03 xx` trả `83 xx`; EQ dùng `00 1D` + `0E 01`/`0E 02`, mỗi dải một khung | PairFree `docs/soundpeats/PROTOCOL.md` (GPL-3.0) |
| Soundcore | RFCOMM: UUID riêng `0cf12d31-fac3-4553-bd80-d6832e7b<số mẫu>` hoặc SPP | gửi `08 EE 00 00 00 <lệnh 2 byte> <độ dài 2 byte LE, tính cả khung> <dữ liệu> <tổng 8 bit>`; nhận `09 FF 00 00 01 …` | PairFree `docs/soundcore/PROTOCOL.md`, OpenSCQ30 (GPL-3.0, Rust) |
| Samsung | RFCOMM SPP | `FD … DD`, CRC-16/XMODEM (app đã làm cho Buds Pro) | GalaxyBudsClient (GPL-3.0), Gadgetbridge |
| QCY | BLE, dịch vụ `0000A001-…`, ghi `1001`, nhận `1002`, nhận diện qua dữ liệu nhà sản xuất `0x521C` | `FF <độ dài> <mã> <độ dài tham số> <tham số>`; hỏi bằng mã `FE` | OpenQCY-Desktop (MIT, Windows 11), PairFree QCY (194 mẫu: ~99 giao thức QCY, ~95 chip JieLi) |
| JBL | RFCOMM (Airoha) hoặc BLE (địa chỉ BLE xoay vòng) | riêng JBL + Airoha | PairFree JBL, Gadgetbridge (Tune Buds 2) |
| Sony | RFCOMM | MDR | Gadgetbridge, mdr-protocol, omarchy-headphones |
| Huawei/Honor | RFCOMM | riêng Huawei | OpenFreebuds (GPL-3.0, Windows), Gadgetbridge |
| Xiaomi/Redmi | RFCOMM | MMA, **có bước xác thực** | Gadgetbridge, XiaomayEarbudsWin |
| OPPO/realme/OnePlus | RFCOMM hoặc BLE tùy mẫu | họ OPPO (realme dùng chung) | Gadgetbridge, PairFree |
| Chip Airoha (nhiều hãng) | BLE GATT / RFCOMM | RACE | RACE Toolkit (ERNW). **Chỉ đọc nhận diện; cấm mọi lệnh đọc/ghi RAM, flash** (lỗ hổng CVE-2025-20702) |

Lưu ý: cùng hãng có thể nhiều giao thức (SoundPEATS Capsule3 Pro khác hẳn họ SPP); cùng chip vẫn có thể khác lệnh. Gadgetbridge là AGPL-3.0: chỉ đọc giao thức, không chép code.

## Đề xuất lộ trình
| Đợt | Việc | Cỡ | Thử thật được ngay? |
|---|---|---|---|
| 1a | **SoundPEATS mở rộng:** nhận mẫu theo mã firmware (`03 09`, phần đầu như `S14`, `S22`, `S2`), hồ sơ khả năng từng mẫu (số dải EQ, `0E 01`/`0E 02`, có LDAC, đeo-tự-dừng, mức chống ồn…). Thêm lệnh còn thiếu: cảm biến đeo `03 0C/0D`, tự tắt `03 6E/6F` (thử trên Air6 HS); mức chống ồn `03 24/25`, mức xuyên âm `03 4C/4D` cho mẫu có ANC (Air6 HS không có ANC). Bảng lệnh PairFree đã khớp mọi mã đo trên Air6 HS (`GIAO-THUC-AIR6HS.md`) | Vừa | Air6 HS có; mẫu khác chỉ đọc |
| 1b | **Galaxy Buds mở rộng:** bảng vị trí byte theo từng mẫu (FE, Core, Buds2, Buds2 Pro, Buds3, Live), nhận diện theo tên + firmware | Vừa | Buds Pro có; mẫu khác chỉ đọc |
| 1c | **Soundcore:** file `hang/soundcore.rs` (khung `08 EE`, tổng 8 bit), nhận mẫu theo UUID dịch vụ `…7b<số mẫu>`; ưu tiên R50i NC, R60i NC, Q20i, P40i | Vừa | Cần người có máy |
| 2 | **Lớp BLE GATT** (WinRT trong crate `windows`) + **QCY** (HT05, HT08, T13, H3) + JBL Tune 520BT | Lớn | Cần người có máy |
| 3 | Sony (MDR), Huawei, OPPO/realme, Nothing/CMF, Edifier, Xiaomi (có xác thực), Baseus | Lớn, dần dần | Theo báo cáo người dùng |

Nguyên tắc chung (xem `BAI-HOC-THEM-HANG.md`): mẫu chưa ai thử thật thì **chỉ đọc** (pin, firmware, trạng thái); lệnh ghi mở khi có người thử. Nút "Gửi thông tin thiết bị" là kênh thu dữ liệu.

## Hai AI khác nhau ở đâu
- ChatGPT có số lượt bán thật (TGDĐ, Metric), chia mức A/B/C, tìm ra PairFree, OpenPeats, edifier-control, XiaomayEarbudsWin. Ghi rõ chỗ chưa chắc. Tin hơn.
- Gemini nêu thêm Huawei SE 2/SE 4, Galaxy Buds2, Haylou, realme, nhưng có chỗ sai so với nguồn: bảo SoundPEATS và QCY "chưa có dự án mã nguồn mở" (thực tế PairFree có 88 mẫu SoundPEATS, 194 mẫu QCY), bảo OpenFreebuds hỗ trợ SE 2/SE 4 (em chưa tìm thấy bằng chứng).

## Chưa biết
- Số lượt bán trên TGDĐ/Metric: chưa tự kiểm từng trang.
- Air6 HS (firmware S14) trong PairFree đang "cần báo cáo thiết bị"; tài liệu còn tự mâu thuẫn chip (Bluetrum hay chưa rõ). App mình đã thử thật Air6 HS: có thể đóng góp ngược khi lên GitHub (giai đoạn 7, cần thầy duyệt).
- Vị trí byte pin/trạng thái của từng mẫu Galaxy khác Buds Pro.
- Lớp BLE trên Windows 10 (PairFree cần 1809+, OpenQCY chỉ Windows 11).

## Link chính
- PairFree: https://github.com/Omega-Destroyer/PairFree (tài liệu: `docs/<hãng>/PROTOCOL.md`, `docs/devices/<hãng>.md`, `docs/WINDOWS.md`)
- OpenSCQ30: https://github.com/Oppzippy/OpenSCQ30 · soundcore-pc: https://github.com/Kayos-h/soundcore-pc
- GalaxyBudsClient: https://github.com/timschneeb/GalaxyBudsClient
- OpenQCY-Desktop: https://github.com/GiorgioRafael/OpenQCY-Desktop · Quicky: https://github.com/hui1601/Quicky
- OpenPeats (SoundPEATS H3): https://github.com/Wasabules/OpenPeats
- OpenFreebuds: https://github.com/melianmiko/OpenFreebuds
- Gadgetbridge tai nghe: https://gadgetbridge.org/gadgets/headphones/
- XiaomayEarbudsWin: https://github.com/Apechi/XiaomayEarbudsWin · edifier-control: https://github.com/mechanig/edifier-control
- Sony WH-CH520: https://github.com/ncr/omarchy-headphones/blob/main/PROTOCOL.md
- RACE Toolkit (Airoha): https://github.com/auracast-research/race-toolkit
- Cuộc trò chuyện gốc: ChatGPT "Nghiên cứu tai nghe Bluetooth", Gemini "Tai nghe Bluetooth OSS" (trong tài khoản của thầy).

## Phụ lục: bảng lệnh SoundPEATS họ SPP (theo PairFree, đối chiếu `GIAO-THUC-AIR6HS.md` trước khi dùng)
GET / SET: firmware `03 09` (ASCII, phần đầu là mã mẫu); pin trái `03 06`, phải `03 07`, hộp `03 23`; chống ồn `03 10`/`03 11` (0 tắt, 1 ANC, 2 xuyên âm, 3 thích ứng, 4 nhẹ); mức chống ồn `03 24`/`03 25` (cảnh `11`–`16` hoặc `01`–`05`); mức xuyên âm `03 4C`/`03 4D` (1 giọng nói, 2 chuẩn); game `03 0E`/`03 0F`; nối 2 máy `03 14`/`03 15`; LDAC `03 38`/`03 39`; LE Audio `03 35`/`03 34`; cảm biến đeo `03 0C`/`03 0D`; tắt cảm ứng `03 12`/`03 13`; phím `03 AA`/`03 AB` (cử chỉ 1–8, hành động 0–8), đặt lại phím `03 AC`; tìm tai trái/phải GET `03 4A`/`03 4B`, SET `03 3A`/`03 3B`; tự tắt `03 6E`/`03 6F` (phút 5/10/30/60/120, 0 = không); âm báo `03 19`/`03 20`; âm thanh không gian `03 57`/`03 58` (kiểu `03 59`). **Cấm:** `03 16` khởi động lại, `03 05` khôi phục gốc.
EQ (vendor `00 1D`, lệnh `0E 01` Qualcomm hoặc `0E 02` WUQI/JieLi/Bluetrum/BES/Actions): 9 byte mỗi dải: [số dải<<4 | thứ tự] (hoặc 2 byte với `0E 02`), tăng tổng dB×60, tần số Hz×3, tăng dải dB×60, Q×4096. Chỉ ghi, không đọc lại được.
