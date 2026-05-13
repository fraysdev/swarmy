use anyhow::Result;
use clap::Args;

/// Print hello to world or your name
#[derive(Args)]
pub struct HelloArgs {
    /// Name to shout out
    pub name: Option<String>,
}

pub fn run(args: HelloArgs) -> Result<()> {
    println!("Hello, {}!", &args.name.unwrap_or(String::from("world")));
    Ok(())
}
