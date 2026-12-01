use rust_rsa::math_helpers::{naive_factor, pollard_rho};
use num_bigint::{BigUint};



fn main() {
    let n = BigUint::from(999999999767u128*999999999847u128);
    // let (a,b) = naive_factor(n.clone());
    // println!("{} {}", a, b);
    let (c,d) = pollard_rho(n);
    println!("{} {}", c, d);
    
}

