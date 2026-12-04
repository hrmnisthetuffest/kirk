fn main() {
    let target = image::open("assets/target.jpg").expect("Failed to load target image");

    let reference = image::open("assets/reference.png").expect("Failed to load reference image");

    println!("Both images loaded successfully!");

    println!("Target: {}x{}", target.width(), target.height());

    println!("Reference: {}x{}", reference.width(), reference.height());

    let target = target.to_rgb8();
    let reference = reference.to_rgb8();

    let pixel = target.get_pixel(0, 0);

    println!("Pixel: {:?}", pixel);

    let target = target.to_rgb8();
}
