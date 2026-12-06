mod token;

fn main() {
    println!("{:?}", token::tokenize("1/-2").unwrap())
}
