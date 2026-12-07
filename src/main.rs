use new_rs::{Parser, tokenize};

fn main() {
    let tokens = tokenize("1 + 2 - 1 * (4 / 2)").unwrap();
    let parser = Parser::new(tokens);

    dbg!(parser.parse().unwrap());
}
