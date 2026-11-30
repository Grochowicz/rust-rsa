mod extended_euclid;
use extended_euclid::gcd;
use num_bigint::{BigUint, ToBigUint};

fn main() {
    let a: BigUint = 60_u32.to_biguint().unwrap();
    let b: BigUint = 105_u32.to_biguint().unwrap();
    let (g,x,y) = gcd(a,b);
    println!("{} {} {}",g,x,y);
}
