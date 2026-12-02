
use rust_rsa::math_helpers::gen_pair;


fn main() {
    let (a,b) = gen_pair(100);
    println!("{} {}", a, b);
}

