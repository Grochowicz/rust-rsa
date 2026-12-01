use rand::{SeedableRng, rngs::SmallRng};
use num_bigint::{BigUint, ToBigUint, BigRng010};

use rust_rsa::math_helpers::mod_exp;

fn miller_rabin_primality_test(n:BigUint, rng: &mut SmallRng) -> bool{
    if n.clone() <= BigUint::ONE {return false}
    else if n.clone()== BigUint::ONE+BigUint::ONE {return true}
    else if n.clone()%2.to_biguint().unwrap()== BigUint::ZERO {return false}
    else {  
        let k = 128;
        let mut d = n.clone();
        d = d - BigUint::ONE;
        let mut s = 0u32;
        while d.clone()%2.to_biguint().unwrap()==BigUint::ZERO {
            s += 1;
            d = d/2.to_biguint().unwrap();
        }
        for _i in 0..k {
            let a = rng.random_biguint_range(&2.to_biguint().unwrap(), &(n.clone()-BigUint::ONE));

            let mut x = mod_exp(a, d.clone(), n.clone());

            for _j in 0..s {
                let y = x.clone()*x.clone()%n.clone();
                if y==BigUint::ONE && x != BigUint::ONE && x != n.clone()-BigUint::ONE {
                    return false;
                }
                x = y;
            }
            if x!=BigUint::ONE{
                return false;
            }
        }
        return true;
    }
}

fn random_prime(rng: &mut SmallRng, bits: u32) -> BigUint {
    let mut val = BigUint::ONE;
    for _i in 0..bits {
        val = val*2.to_biguint().unwrap();
    }
    let mut sml = val.clone()/BigUint::from(2u32);
    val = val-BigUint::ONE;
    let mut x = rng.random_biguint_range(&sml,&val);
    while !miller_rabin_primality_test(x.clone(),rng){
        x = rng.random_biguint_range(&sml,&val);
    }
//    println!("Range do primo: {} - {}",sml,val);
    assert!(x >= sml && x <= val, "Primo fora do range esperado.");
    return x;
}

pub fn gen_pair(mut bits: u32) -> (BigUint,BigUint) {
    let mut rng = SmallRng::seed_from_u64(42);
    let p1 = random_prime(&mut rng, bits);
    let mut p2 = random_prime(&mut rng, bits);
    while p1==p2{
        p2 = random_prime(&mut rng, bits);
    }
    return (p1,p2);
}
