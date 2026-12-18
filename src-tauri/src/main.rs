// Không mở thêm cửa sổ console khi chạy bản phát hành.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    tai_nghe_lib::run()
}
