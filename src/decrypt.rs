// mod rw_arquivo;
use rust_rsa::rw_arquivo::{leitura_texto,escrita_texto};
use rust_rsa::math_helpers::mod_exp;

use num_bigint::{BigUint};

fn decrypt(msg: BigUint, n: BigUint, d: BigUint) -> BigUint {
    return mod_exp(msg.clone(), d.clone(), n.clone());
}

fn main() {
    let public_arquivo: String = "./files/public_key.txt".to_string();
    let private_arquivo: String = "./files/private_key.txt".to_string();
    let cypher_arquivo: String = "./files/cypher.txt".to_string();
    let output_arquivo: String = "./files/out.txt".to_string();

    match leitura_texto(public_arquivo) {
        Ok(s) => {
            let mut x = s.split('\n');
            let pk = x.collect::<Vec<&str>>();
            //talvez tentar usar o from_str
            let n: BigUint = BigUint::parse_bytes(pk[0].as_bytes(),10).unwrap();
            let e: BigUint = BigUint::parse_bytes(pk[1].as_bytes(),10).unwrap();

            println!("n: {} \n e: {}",n,e);

            match leitura_texto(cypher_arquivo) {
                Ok(t) => {
                    let x: BigUint = BigUint::parse_bytes(t.as_bytes(),10).unwrap();

                    match leitura_texto(private_arquivo) {
                        Ok(u) => {
                            println!("u: {}",u);
                            let d: BigUint = BigUint::parse_bytes(u.as_bytes(),10).unwrap();

                            let out: BigUint = decrypt(x, n, d);

                            println!("Output como número: {}",out);

                            let out_txt = String::from_utf8(out.to_bytes_be()).unwrap();

                            match escrita_texto(output_arquivo.clone(), &out_txt) {
                                Ok(()) => {
                                    println!("Escreveu out em {}.",output_arquivo);
                                },
                                Err(e) => {
                                    println!("Erro escrita out: {}",e);
                                }
                            }
                        },
                        Err(e) => {
                            println!("Erro leitura chave privada: {}.",e);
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

