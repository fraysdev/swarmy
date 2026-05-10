use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "swarmy", about = "A Swiss Army Knife version for developers")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Say hello world
    Hello,
}

fn main() {
    let cli = Cli::parse();
    let result: Result<(), String> = match cli.command {
        Commands::Hello => {
            println!("Hello, world!");
            Ok(())
        }
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
