use image::Pixel;
use rand::Rng;

use opencv::{core::Size, imgcodecs, objdetect, prelude::*};

fn main() {
    let target_mat = imgcodecs::imread("assets/target.png", imgcodecs::IMREAD_COLOR)
        .expect("Failed to load image with OpenCV");

    let mut detector = objdetect::FaceDetectorYN::create_def(
        "models/face_detection_yunet.onnx",
        "",
        Size::new(target_mat.cols(), target_mat.rows()),
    )
    .expect("Failed to initialize YuNet");

    let mut faces = opencv::core::Mat::default();

    detector
        .detect(&target_mat, &mut faces)
        .expect("Face detection failed");

    println!("Faces detected: {}", faces.rows());

    if faces.rows() > 0 {
        let x = *faces.at_2d::<f32>(0, 0).unwrap();
        let y = *faces.at_2d::<f32>(0, 1).unwrap();
        let width = *faces.at_2d::<f32>(0, 2).unwrap();
        let height = *faces.at_2d::<f32>(0, 3).unwrap();

        println!("Face: {x}, {y}, {width}, {height}");
    }

    println!("Dimensions: {}x{}", target_mat.cols(), target_mat.rows());

    let target = image::open("assets/target.jpg").expect("Failed to load target image");

    let reference = image::open("assets/reference.png").expect("Failed to load reference image");

    println!("Both images loaded successfully!");

    println!("Target: {}x{}", target.width(), target.height());

    println!("Reference: {}x{}", reference.width(), reference.height());

    let mut target = target.to_rgb8();
    let reference = reference.to_rgb8();

    let reference = image::imageops::resize(
        &reference,
        target.width(),
        target.height(),
        image::imageops::FilterType::Lanczos3,
    );

    let pixel = target.get_pixel(0, 0);

    println!("Pixel: {:?}", pixel);

    let pixel_a = *target.get_pixel(0, 0);
    let pixel_b = *target.get_pixel(1, 0);

    target.put_pixel(0, 0, pixel_b);
    target.put_pixel(1, 0, pixel_a);

    target
        .save("assets/swapped.png")
        .expect("Failed to save image");

    let reference_pixel = *reference.get_pixel(0, 0);

    let difference = pixel_difference(pixel_a, reference_pixel);

    println!("Pixel difference: {difference}");

    let total_diffrence = image_difference(&target, &reference);
    let average_diffrence: f64 = total_diffrence as f64 / (target.width() * target.height()) as f64;

    println!("the diffrence is {average_diffrence}")
}

fn pixel_difference(a: image::Rgb<u8>, b: image::Rgb<u8>) -> u16 {
    a[0].abs_diff(b[0]) as u16 + a[1].abs_diff(b[1]) as u16 + a[2].abs_diff(b[2]) as u16
}

fn image_difference(a: &image::RgbImage, b: &image::RgbImage) -> u64 {
    a.pixels()
        .zip(b.pixels())
        .map(|(p1, p2)| pixel_difference(*p1, *p2) as u64)
        .sum()
}
