use rust_rsa::math_helpers::naive_factor;
use num_bigint::{BigUint};



fn main() {
    let n = BigUint::from(113u32*97u32);
    let (a,b) = naive_factor(n);
    println!("{} {}", a, b);
}

