
use std::clone;

use rand::{SeedableRng, rngs::SmallRng};
use num_bigint::{BigUint, ToBigUint, BigRng010};


fn mod_exp(mut a : BigUint,mut b : BigUint, md : BigUint) -> BigUint {
    let mut res = BigUint::ONE;
    while b > BigUint::ZERO {

        if b.clone()%2.to_biguint().unwrap()== BigUint::ONE {
            res = (res*a.clone())%md.clone();
        }
        a = (a.clone()*a.clone())%md.clone();
        b = b/2.to_biguint().unwrap();
    }
    return res;
}

fn miller_rabin_primality_test(n:BigUint) -> bool{
    if n.clone() <= BigUint::ONE {return false}
    else if n.clone()== BigUint::ONE+BigUint::ONE {return true}
    else if n.clone()%2.to_biguint().unwrap()== BigUint::ZERO {return false}
    else {  
        let k = 256;
        let mut d = n.clone();
        d = d - BigUint::ONE;
        let mut s = 0u32;
        while d.clone()%2.to_biguint().unwrap()==BigUint::ZERO {
            s += 1;
            d = d/2.to_biguint().unwrap();
        }
        for _i in 0..k {
            let mut rng = SmallRng::seed_from_u64(42);
            let a = rng.random_biguint_range(&2.to_biguint().unwrap(), &(n.clone()-BigUint::ONE));
            
            let mut x = mod_exp(a, d.clone(), n.clone());
            // let mut x = 0;
            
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

fn random_prime() -> BigUint {
    let mut rng = SmallRng::seed_from_u64(42);
    let mut val = BigUint::ONE;
    for i in 1..1024 {
        val = val*2.to_biguint().unwrap();
    }
    let mut x = rng.random_biguint_range(&2.to_biguint().unwrap(),&val);
    while !miller_rabin_primality_test(x.clone()){
        x = rng.random_biguint_range(&2.to_biguint().unwrap(),&val);
    }
    return x;
}

fn gen_pair() -> (BigUint,BigUint) {
    return (random_prime(),random_prime());
}
