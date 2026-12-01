mod rw_arquivo;
use rw_arquivo::{leitura_texto,escrita_texto};
use rust_rsa::math_helpers::mod_exp;

use num_bigint::{BigUint};

fn encrypt(msg: BigUint, n: BigUint, e: BigUint) -> BigUint {
    return mod_exp(msg.clone(), e.clone(), n.clone());
}

fn main() {
    let public_arquivo: String = "./files/public_key.txt".to_string();
    let msg_arquivo: String = "./files/teste2.txt".to_string();
    let cypher_arquivo: String = "./files/cypher.txt".to_string();

    match leitura_texto(public_arquivo) {
        Ok(s) => {
            let x = s.split('\n');
            let pk = x.collect::<Vec<&str>>();
            //talvez tentar usar o from_str
            let n: BigUint = BigUint::parse_bytes(pk[0].as_bytes(),10).unwrap();
            let e: BigUint = BigUint::parse_bytes(pk[1].as_bytes(),10).unwrap();

            println!("n: {} \n e: {}",n,e);
            // Padding (OEAP?)
            match leitura_texto(msg_arquivo) {
                Ok(t) => {
                    let b: &[u8] = t.as_bytes();
                    let x: BigUint = BigUint::from_bytes_be(&b) % n.clone();

                    println!("Mensagem como número: {}",x);

                    let cypher = encrypt(x, n, e);

                    println!("Cifra: {}",cypher);

                    match escrita_texto(cypher_arquivo.clone(), &cypher.to_string()) {
                        Ok(()) => {
                            println!("Escreveu cifra em {}.",cypher_arquivo);
                        },
                        Err(e) => {
                            println!("Erro escrita cifra: {}",e);
                        }
                    }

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
