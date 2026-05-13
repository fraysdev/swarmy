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
    Hello(commands::hello::HelloArgs),
    Hash(commands::hash::HashArgs),
    Ulid(commands::ulid::UlidArgs),
    Uuid(commands::uuid::UuidArgs),
    Roman(commands::roman::RomanArgs),
}

fn main() {
    let cli = Cli::parse();
    let result = match cli.command {
        Commands::Hello(args) => commands::hello::run(args),
        Commands::Hash(args) => commands::hash::run(args),
        Commands::Ulid(args) => commands::ulid::run(args),
        Commands::Uuid(args) => commands::uuid::run(args),
        Commands::Roman(args) => commands::roman::run(args),
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
