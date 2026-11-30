mod gen_key;
use gen_key::gen_pair;
use num_bigint::{BigUint, ToBigUint};

fn main() {
    let (a,b) = gen_pair();
    println!("{} {}", a, b);
}

