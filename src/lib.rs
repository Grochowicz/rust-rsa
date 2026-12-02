pub mod math_helpers {
    

use num_bigint::{BigUint, BigInt, Sign,BigRng010};
    use rand::{SeedableRng, rngs::SmallRng};
    
    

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
            if b.bit(0){
                res = (res*a.clone())%md.clone();
            }
            a = (a.clone()*a.clone())%md.clone();
            b >>= 1; 
        }
        return res;
    }

    pub fn naive_factor(a : BigUint) -> (BigUint,BigUint){
        let mut x =  BigUint::from(3u32);
        if !a.bit(0) {
            return (BigUint::from(2u32),a/BigUint::from(2u32));
        }
        // for _i in 2..1023{
        //     x = x*BigUint::from(2u32);
        // }
        while a.clone() % x.clone() != BigUint::ZERO {
            x = x+BigUint::from(2u32);
        }
        return (x.clone(),a/x.clone());
    }

    fn sqrf(x : BigUint, c : BigUint, md : BigUint) -> BigUint {
        return (x.clone()*x.clone()%md.clone()+c.clone())%md.clone();
    }

    fn rho(n : BigUint, x0 : BigUint, c : BigUint) -> BigUint{
        let mut x = x0.clone();
        let mut y = x0.clone();
        let mut g = BigUint::ONE;
        while g == BigUint::ONE {
            x = sqrf(x.clone(),c.clone(),n.clone());
            y = sqrf(y.clone(),c.clone(),n.clone());
            y = sqrf(y.clone(),c.clone(),n.clone());
            if x>=y {
                g = gcd(x.clone()-y.clone(), n.clone()).0;
            }else{
                g = gcd(y.clone()-x.clone(), n.clone()).0;
            }
        }
        return g;
    }

    pub fn pollard_rho(a : BigUint) -> (BigUint,BigUint){
        let mut rng = SmallRng::seed_from_u64(1023);
        let mut x0 = BigUint::from(2u32);
        let mut c = BigUint::ONE;
        let mut g = rho(a.clone(), x0, c);
        while g == a {
            x0 = rng.random_biguint_range(&BigUint::ONE,&(a.clone()-BigUint::ONE));
            c = rng.random_biguint_range(&BigUint::ONE,&(a.clone()-BigUint::ONE));
            g = rho(a.clone(), x0, c);
        }


        return (g.clone(),a.clone()/g.clone());
    }

}
