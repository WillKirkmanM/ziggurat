use rand::rng;
use rand_distr::{Normal, Distribution};

fn main() {
    // Create a normal distribution with mean 0.0 and std.dev. 1.0
    let normal = Normal::new(0.0, 1.0).unwrap();
    
    // Get a thread-local random number generator
    let mut rng = rng();

    println!("Generating 10 standard normal random numbers:");
    for _ in 0..10 {
        let v = normal.sample(&mut rng);
        println!("{}", v);
    }

    // Showcasing other distributions
    let normal_custom = Normal::new(10.0, 2.5).unwrap();
    let val = normal_custom.sample(&mut rng);
    println!("\nCustom N(10.0, 2.5) sample: {}", val);
}