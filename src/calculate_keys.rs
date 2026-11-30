use num_bigint::{BigUint, ToBigUint};
mod extended_euclid;
use extended_euclid::gcd;
mod gen_key;
use gen_key::gen_pair;

fn lcm(a: BigUint, b: BigUint) -> BigUint {
    let (g,x,y) = gcd(a.clone(),b.clone());
    a.clone() / g.clone() * b.clone()
}

fn main() {
    let (p,q) = gen_pair();
    let n = p.clone()*q.clone();
    let l = lcm(p.clone()-BigUint::ONE,q.clone()-BigUint::ONE);
    let e = 65537.to_biguint().unwrap();
    let (g,d,_) = gcd(e.clone(),l.clone());
    // g é 1
    // d * e + _ * l = 1
    // d * e = 1 - _ * l
    // d * e === 1 (mod l)
    // d é inverso de e mod l
    let public_key = (l,e);
    let private_key = d;
}
