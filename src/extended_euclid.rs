use num_bigint::{BigUint, BigInt, Sign};

pub fn gcd(a: BigUint, b: BigUint) -> (BigUint, BigInt, BigInt) {
    if b == BigUint::ZERO {
        return (a, BigInt::ONE, BigInt::ZERO);
    }

    let (g,x,y) = gcd(b.clone(), a.clone()%b.clone());
    return (g.clone(), y.clone(), x.clone() - y.clone() * (BigInt::from_biguint(Sign::Plus,a.clone())/BigInt::from_biguint(Sign::Plus,b.clone())));
}
