mod rw_arquivo;
use rw_arquivo::leitura_texto;
use rust_rsa::math_helpers::mod_exp;

use num_bigint::{BigUint};

fn encrypt(msg: BigUint, n: BigUint, e: BigUint) -> BigUint {
    return mod_exp(msg.clone(), e.clone(), n.clone());
}

fn main() {
    let public_arquivo: String = "./files/public_key.txt".to_string();
    let msg_arquivo: String = "./files/teste2.txt".to_string();

    match leitura_texto(public_arquivo) {
        Ok(s) => {
            let mut x = s.split('\n');
            let pk = x.collect::<Vec<&str>>();
            //talvez tentar usar o from_str
            let n: BigUint = BigUint::parse_bytes(pk[0].as_bytes(),10).unwrap();
            let e: BigUint = BigUint::parse_bytes(pk[1].as_bytes(),10).unwrap();

            println!("n: {} \n e: {}",n,e);

            match leitura_texto(msg_arquivo) {
                Ok(t) => {
//                    let x = t.chars().collect::<Vec<char>>()[0].to_digit(36).unwrap();
//                    let b = t.chars().map(|c| c.to_digit(36).unwrap() as u8).collect::<Vec<u8>>();
//                    let b = t.chars().map(|c| c.to_digit(36).unwrap() as u8).collect::<Vec<u8>>();
                    let b = t.as_bytes();
                    let x: BigUint = BigUint::from_bytes_be(&b);

                    println!("Mensagem como número: {}",x);

                    let cypher = encrypt(x, n, e);

                    println!("Cifra: {}",cypher);
                },
                Err(e) => {
                    println!("Erro leitura mensagem: {}",e);
                }
            }
        },
        Err(e) => {
            println!("Erro leitura public key: {}",e);
        }
    }
}
