use num_bigint::{BigUint, ToBigUint};
use rust_rsa::math_helpers::gcd;
mod gen_key;
use gen_key::gen_pair;
mod rw_arquivo;
use rw_arquivo::escrita_texto;


fn lcm(a: BigUint, b: BigUint) -> BigUint {
    let (g,_x,_y) = gcd(a.clone(),b.clone());
    a.clone() / g.clone() * b.clone()
}

fn main() {
    let (p,q) = gen_pair();
    let n = p.clone()*q.clone();
    let l = lcm(p.clone()-BigUint::ONE,q.clone()-BigUint::ONE);
    let e = 65537.to_biguint().unwrap();
    let (g,d,_y) = gcd(e.clone(),l.clone());
    assert!(g == BigUint::ONE);
    // g é 1
    // d * e + _ * l = 1
    // d * e = 1 - _ * l
    // d * e === 1 (mod l)
    // d é inverso de e mod l
    let public_key: String = n.to_string() + "\n" + &e.to_string();
    let private_key: String = d.to_string();

    let public_arq: String = "./files/public_key.txt".to_string();
    let private_arq: String = "./files/private_key.txt".to_string();

    match escrita_texto(public_arq.clone(), &public_key) {
        Ok(()) => {
            println!("Escreveu chave pública em {}.",public_arq);
        },
        Err(e) => {
            println!("Erro escrita chave pública: {}",e);
        }
    };
    match escrita_texto(private_arq.clone(), &private_key) {
        Ok(()) => {
            println!("Escreveu chave privada em {}.",private_arq);
        },
        Err(e) => {
            println!("Erro escrita chave privada: {}",e);
        }
    };

}
