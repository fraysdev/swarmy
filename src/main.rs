use clap::{Parser, Subcommand};

mod commands;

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

    /// Generate UUIDs
    Uuid(commands::uuid::UuidArgs),
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Hello => {
            println!("Hello, world!");
            Ok(())
        }
        Commands::Uuid(args) => commands::uuid::run(args),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
