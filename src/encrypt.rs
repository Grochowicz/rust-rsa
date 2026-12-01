mod rw_arquivo;
use rw_arquivo::leitura_texto;
use rust_rsa::math_helpers::mod_exp;

use num_bigint::{BigUint};

fn encrypt(msg: BigUint, n: BigUint, e: BigUint) -> BigUint {
    return mod_exp(msg.clone(), e.clone(), n.clone());
}

fn main() {
    let public_arquivo: String = "./files/public_key.txt".to_string();
    match leitura_texto(public_arquivo) {
        Ok(s) => {
            println!("{}",s);
        },
        Err(e) => {
            println!("Erro leitura public key: {}",e);
        }
    }
}
