fn main() {
    // tauri-build không theo dõi thư mục icon: đổi icon mà không có dòng này thì exe vẫn mang icon cũ
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
