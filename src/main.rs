use image::Pixel;

fn main() {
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
