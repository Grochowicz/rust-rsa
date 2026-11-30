use num_bigint::{BigUint, ToBigUint};
mod extended_euclid;
use extended_euclid::gcd;
mod gen_key;
use gen_key::gen_pair;

fn lcm(a: BigUint, b: BigUint) -> BigUint {
    let (g,x,y) = gcd(a,b);
    a / g * b
}

fn main() {
    let (p,q) = gen_pair();
    let n = p*q;
    let l = lcm(p-1,q-1);
    let e = 65537;
    let (g,d,_) = gcd(e,l);
    // g é 1
    // d * e + _ * l = 1
    // d * e = 1 - _ * l
    // d * e === 1 (mod l)
    // d é inverso de e mod l
    let public_key = (l,e);
    let private_key = d;
}
