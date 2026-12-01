use num_bigint::{BigUint, ToBigUint};
mod extended_euclid;
use extended_euclid::gcd;
mod gen_key;
use gen_key::gen_pair;
mod rw_arquivo;
use rw_arquivo::escrita_texto;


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
    let public_key: String = l.to_string() + "\n" + &e.to_string() + "\n";
    let private_key: String = d.to_string() + "\n";

    let public_arq: String = "./files/public_key.txt".to_string();
    let private_arq: String = "./files/private_key.txt".to_string();

    match escrita_texto(public_arq, &public_key) {
        Ok(()) => {
            println!("ok public");
        },
        Err(e) => {
            println!("erro public {}",e);
        }
    };
    match escrita_texto(private_arq, &private_key) {
        Ok(()) => {
            println!("ok private");
        },
        Err(e) => {
            println!("erro private {}",e);
        }
    };

}
