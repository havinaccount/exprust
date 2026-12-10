use exprust::{CalculateError, calculate};

fn main() -> Result<(), CalculateError> {
    // let result = Parser::new(tokenize("1 + 2 * (3 + 4)").unwrap()).parse()?;

    // println!("{}", evaluate(&result).unwrap());
    // Ok(())

    println!("{}", calculate("1 + 2 * (3 + 4)")?);
    Ok(())
}
