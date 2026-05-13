use anyhow::{Result, bail};
use clap::Args;

const ROMAN_VALUE: &[(u16, &str)] = &[
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

/// Convert number from/to roman numeral
#[derive(Args)]
pub struct RomanArgs {
    /// A number to convert.
    /// If the value is an unsigned integer, it will convert to Roman number.
    /// Otherwise, it will convert to an integer.
    pub value: String,
}

pub fn run(args: RomanArgs) -> Result<()> {
    let value = args.value.parse::<u16>();
    match value {
        Ok(number) => println!("{}", convert_to_roman(number)?),
        Err(_) => println!("{}", convert_from_roman(args.value)?),
    }

    Ok(())
}

pub fn convert_to_roman(val: u16) -> Result<String> {
    if val == 0 {
        bail!("value must be greater than 0");
    }
    if val >= 4000 {
        bail!("value cannot be larger than 3999");
    }

    let mut roman = String::new();
    let mut value = val;

    for &(val, sym) in ROMAN_VALUE {
        while value >= val {
            roman.push_str(sym);
            value -= val;
        }
    }

    Ok(roman)
}

pub fn convert_from_roman(val: String) -> Result<u16> {
    let mut value: u16 = 0;
    let mut last_number: u16 = 1;

    for c in val.chars().rev() {
        let number = ROMAN_VALUE
            .iter()
            .find(|&(_, s)| s.len() == 1 && s.chars().nth(0) == Some(c));

        match number {
            Some(&(n, _)) => {
                if n < last_number {
                    value -= n;
                } else {
                    value += n;
                    last_number = n;
                }
            }
            None => bail!("Illegal characther {}", c),
        }
    }

    Ok(value)
}
