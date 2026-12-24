use qrcode::QrCode;
use image::Luma;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let start: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let count: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(10);
    fs::create_dir_all("output").unwrap();
    for i in start..start + count {
        let code = format!("ZC2026{:06}", i);
        let url = format!("http://127.0.0.1:5173/asset/{}", code);
        let qr = QrCode::new(url.as_bytes()).unwrap();
        let img = qr.render::<Luma<u8>>().min_dimensions(400, 400).build();
        img.save(format!("output/{}.png", code)).unwrap();
        println!("生成 {}", code);
    }
    println!("完成，{} 张在 output 文件夹", count);
}