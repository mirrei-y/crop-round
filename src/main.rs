use image::{DynamicImage, GenericImageView, Rgba, RgbaImage};
use std::env;
use std::path::{Path, PathBuf};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("使い方: {} <入力画像>", args[0]);
        return;
    }

    let input_path = &args[1];
    let output_path = &format!("{}.rounded.png", PathBuf::from(input_path).file_stem().unwrap().to_os_string().to_str().expect("不正な文字コードです"));

    let img = image::open(input_path).expect("画像の読み込みに失敗しました");

    let cropped_circle = crop_circle_center(&img);
    cropped_circle
        .save(Path::new(output_path))
        .expect("画像の保存に失敗しました");

    println!("保存しました: {}", output_path);
}

fn crop_circle_center(img: &DynamicImage) -> RgbaImage {
    let (width, height) = img.dimensions();
    let size = width.min(height);

    let center_x = width / 2;
    let center_y = height / 2;

    let left = center_x - size / 2;
    let top = center_y - size / 2;

    let mut output = RgbaImage::new(size, size);

    for y in 0..size {
        for x in 0..size {
            let dx = x as i32 - (size as i32 / 2);
            let dy = y as i32 - (size as i32 / 2);
            let distance_squared = dx * dx + dy * dy;
            let radius = size as i32 / 2;

            let px = img.get_pixel(x + left, y + top);
            if distance_squared <= radius * radius {
                output.put_pixel(x, y, px);
            } else {
                let mut color = px.0.clone();
                color[3] = 0;
                output.put_pixel(x, y, Rgba(color));
            }
        }
    }

    output
}
