pub mod math_helpers {
    use num_bigint::{BigUint, BigInt, Sign, ToBigUint};

    pub fn gcd(a: BigUint, b: BigUint) -> (BigUint, BigInt, BigInt) {
        if b == BigUint::ZERO {
            return (a, BigInt::ONE, BigInt::ZERO);
        }

        let (g,x,y) = gcd(b.clone(), a.clone()%b.clone());
        return (g.clone(), y.clone(), x.clone() - y.clone() * (BigInt::from_biguint(Sign::Plus,a.clone())/BigInt::from_biguint(Sign::Plus,b.clone())));
    }

    pub fn mod_exp(mut a : BigUint,mut b : BigUint, md : BigUint) -> BigUint {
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

    pub fn naive_factor(mut a : BigUint) -> (BigUint,BigUint){
        let mut x =  BigUint::from(2u32);
        // for _i in 2..1023{
        //     x = x*BigUint::from(2u32);
        // }
        while a.clone() % x.clone() != BigUint::ZERO {
            x = x+BigUint::ONE;
        }
        return (x.clone(),a.clone()/x.clone());
    }

    pub fn pollard_rho(mut a : BigUint) -> (BigUint,BigUint){


        
        return (BigUint::ONE,BigUint::ONE);
    }

}
