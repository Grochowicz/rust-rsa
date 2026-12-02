pub mod math_helpers {
    

    use num_bigint::{BigUint, BigInt, Sign,BigRng010,ToBigUint};
    use rand::{Rng, SeedableRng, rng, rngs::SmallRng};
    
    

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

    fn miller_rabin_primality_test(n:BigUint, rng: &mut SmallRng) -> bool{
        if n.clone() <= BigUint::ONE {return false}
        else if n.clone()== BigUint::ONE+BigUint::ONE {return true}
        else if n.clone()%BigUint::from(2u32)== BigUint::ZERO {return false}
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
        let sml = val.clone()/BigUint::from(2u32);
        val = val-BigUint::ONE;
        let mut x = rng.random_biguint_range(&sml,&val);
        while !miller_rabin_primality_test(x.clone(),rng){
            x = rng.random_biguint_range(&sml,&val);
        }
    //    println!("Range do primo: {} - {}",sml,val);
        assert!(x >= sml && x <= val, "Primo fora do range esperado.");
        return x;
    }

    pub fn gen_pair(bits: u32) -> (BigUint,BigUint) {
        let mut rng = SmallRng::seed_from_u64(rng().next_u64());
        let p1 = random_prime(&mut rng, bits);
        let mut p2 = random_prime(&mut rng, bits);
        while p1==p2{
            p2 = random_prime(&mut rng, bits);
        }
        return (p1,p2);
    }

}


pub mod rw_arquivo{
    use std::fs::File;
    use std::io::{Write};
    use std::io;
    use utf8_read::Reader;
    use std::io::BufWriter;

    pub fn leitura_texto(arq:String) -> io::Result<String> {
        let fs = File::open(arq)?;
        let mut buf = Reader::new(&fs);
        let conteudo = buf.into_iter(); 
        let mut res = String::new();

        for r in conteudo {
            let c = r.expect("leitura_texto:Erro na leitura de arquivo de entrada");
            res.push(c);
        }
        Ok(res)
    }


    pub fn escrita_texto(arq:String, texto:&String) -> io::Result<()> {
        let fs = File::create(arq)?;
        let mut buffer = BufWriter::new(fs);
        buffer.write_all(texto.as_bytes())?;
        buffer.flush()?;
        Ok(())
}
   
}