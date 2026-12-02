mod calculate_keys;
use std::time::{SystemTime, UNIX_EPOCH};

use calculate_keys::store;
mod rw_arquivo;
use num_bigint::BigUint;
use rust_rsa::math_helpers::naive_factor;
use rw_arquivo::{leitura_texto,escrita_texto};

pub fn main(){
    let mut df = 0u128;
    let bits = 2;
    let mut prnt = String::from("bits, time\n");
    
    while df <= 10000 && bits <= 1024 {
        store(bits);
        let public_arquivo: String = "./files/public_key.txt".to_string();
        match leitura_texto(public_arquivo) {
            Ok(s) => {
                let x = s.split('\n');
                let pk = x.collect::<Vec<&str>>();
                
                let n: BigUint = BigUint::parse_bytes(pk[0].as_bytes(),10).unwrap();
                // let e: BigUint = BigUint::parse_bytes(pk[1].as_bytes(),10).unwrap();

                let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                let (_p1,_p2) = naive_factor(n);
                let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                df = (end-start).as_millis();    
                prnt += format!("{},{}\n",bits,df).as_str();
            }           
            Err(e) => {
                println!("Erro leitura public key: {}",e);
            }
        }
    }
    escrita_texto("./files/report_naive.txt".to_string(), &prnt);

}