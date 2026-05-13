use anyhow::{Result, bail};
use clap::Args;
use ulid::Ulid;

/// Generate Universally Unique Lexicographically Sortable Identifier (ULID)s
#[derive(Args)]
pub struct UlidArgs {
    /// How many ULIDs to generate
    #[arg(short = 'n', long, default_value = "1")]
    pub count: u8,
}

pub fn run(args: UlidArgs) -> Result<()> {
    if args.count == 0 {
        bail!("count must be at least 1");
    }
    if args.count > 100 {
        bail!("count is capped at 100 to avoid accidental flooding");
    }

    for _ in 0..args.count {
        let ulid = Ulid::new();
        println!("{}", ulid);
    }

    Ok(())
}
