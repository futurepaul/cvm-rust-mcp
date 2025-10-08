use anyhow::{Context, Result};
use std::env;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        anyhow::bail!("Usage: adder-cli <number1> <number2>");
    }

    let a: f64 = args[1]
        .parse()
        .context("Failed to parse first number")?;
    let b: f64 = args[2]
        .parse()
        .context("Failed to parse second number")?;

    let result = add(a, b);
    println!("{}", result);

    Ok(())
}

pub fn add(a: f64, b: f64) -> f64 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2.0, 3.0), 5.0);
        assert_eq!(add(-1.0, 1.0), 0.0);
        assert_eq!(add(0.0, 0.0), 0.0);
    }
}
