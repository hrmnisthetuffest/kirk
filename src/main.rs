fn main() {
    let target = image::open("assets/target.png").expect("Failed to load target image");

    let reference =
        image::open("assets/kirk_reference.png").expect("Failed to load reference image");

    println!("Both images loaded successfully!");

    println!("Target: {}x{}", target.width(), target.height());

    println!("Reference: {}x{}", reference.width(), reference.height());
}
