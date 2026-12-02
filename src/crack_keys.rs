use std::time::{SystemTime, UNIX_EPOCH};
use num_bigint::BigUint;

mod calculate_keys;
use crate::calculate_keys::store;
// use calculate_keys::store;
use rust_rsa::math_helpers::{naive_factor, pollard_rho};
use rust_rsa::rw_arquivo::{leitura_texto,escrita_texto};



pub fn main(){
    let mut df = 0u128;
    let mut mf = 0u128;
    let mut bits = 4;
    let mut prnt = String::from("bits, time\n");
    
    while df <= 10000000000 && bits <= 1024 {
        // println!("Started prime gen for {}", bits);
        store(bits);
        // println!("Finished prime gen for {}", bits);
        let public_arquivo: String = "./files/public_key.txt".to_string();
        match leitura_texto(public_arquivo) {
            Ok(s) => {
                for i_ in 1..5 {
                let x = s.split('\n');
                let pk = x.collect::<Vec<&str>>();
                
                let n: BigUint = BigUint::parse_bytes(pk[0].as_bytes(),10).unwrap();
                // let e: BigUint = BigUint::parse_bytes(pk[1].as_bytes(),10).unwrap();

                let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                let (_p1,_p2) = naive_factor(n);
                let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
                mf += (end-start).as_nanos();    
            }
            println!("Finished run {} in {}s", bits, (mf as f64)/1e9);
            prnt += format!("{},{}\n",bits,(mf as f64) / 5.0).as_str();
            df = mf;
            mf = 0;
            }           
            Err(e) => {
                println!("Erro leitura public key: {}",e);
            }
        }
        bits += 1;
    }
    escrita_texto("./files/report_naive.txt".to_string(), &prnt);

}