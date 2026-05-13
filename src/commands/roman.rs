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

#[derive(Args)]
pub struct RomanArgs {
    /// Numeral value
    pub value: u16,
}

pub fn run(args: RomanArgs) -> Result<()> {
    if args.value == 0 {
        bail!("value must be greater than 0");
    }
    if args.value >= 4000 {
        bail!("value cannot be larger than 3999");
    }

    let mut roman = String::new();
    let mut value = args.value;
    for &(val, sym) in ROMAN_VALUE {
        while value >= val {
            roman.push_str(sym);
            value -= val;
        }
    }

    println!("{}", roman);
    Ok(())
}
