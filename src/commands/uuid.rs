use anyhow::{Result, bail};
use clap::{Args, Subcommand, ValueEnum};
use uuid::Uuid;

/// Generate Universally Unique Identifier (UUID)s
#[derive(Args)]
pub struct UuidArgs {
    #[command(subcommand)]
    pub command: UuidCommands,
}

#[derive(Subcommand)]
pub enum UuidCommands {
    /// Generate UUID(s)
    Generate(UuidGenerateArgs),
}

#[derive(Args)]
pub struct UuidGenerateArgs {
    /// UUID version to generate
    #[arg(short, long, default_value = "v4")]
    pub version: UuidVersion,

    /// How many UUIDs to generate
    #[arg(short = 'n', long, default_value = "1")]
    pub count: u8,

    /// Set every bits of UUID is zero (0)
    #[arg(short = '0', long)]
    pub nil: bool,

    /// Set every bits of UUID is zero (0)
    #[arg(short = 'm', long)]
    pub max: bool,

    /// Format UUID
    #[arg(short = 'f', long, default_value = "hyphenated")]
    pub format: UuidFormat,

    /// Set UUID uppercase instead
    #[arg(short = 'u', long)]
    pub uppercase: bool,
}

#[derive(ValueEnum, Clone, Debug)]
#[value(rename_all = "lowercase")]
pub enum UuidVersion {
    V4,
    V7,
}

#[derive(ValueEnum, Clone, Debug)]
#[value(rename_all = "lowercase")]
pub enum UuidFormat {
    /// Standard 8-4-4-4-12 with hyphens (default)
    Hyphenated,
    /// 32 hex chars with no hyphens
    Simple,
    /// Hyphenated with 'urn:uuid:' prefix
    Urn,
    /// Hyphenated inside braces (Microsoft-style)
    Braces,
}

pub fn run(args: UuidArgs) -> Result<()> {
    match args.command {
        UuidCommands::Generate(args) => generate(args),
    }
}

fn generate(args: UuidGenerateArgs) -> Result<()> {
    if args.count == 0 {
        bail!("count must be at least 1");
    }
    if args.count > 100 {
        bail!("count is capped at 100 to avoid accidental flooding");
    }

    for _ in 0..args.count {
        let uuid = create_uuid(&args)?;
        println!("{}", format_uuid(uuid, &args.format, args.uppercase));
    }

    Ok(())
}

fn create_uuid(args: &UuidGenerateArgs) -> Result<Uuid> {
    if args.nil {
        Ok(Uuid::nil())
    } else if args.max {
        Ok(Uuid::max())
    } else {
        match args.version {
            UuidVersion::V4 => Ok(Uuid::new_v4()),
            UuidVersion::V7 => Ok(Uuid::now_v7()),
        }
    }
}

fn format_uuid(id: Uuid, format: &UuidFormat, upper: bool) -> String {
    let formatted = match format {
        UuidFormat::Hyphenated => id.hyphenated().to_string(),
        UuidFormat::Simple => id.simple().to_string(),
        UuidFormat::Urn => id.urn().to_string(),
        UuidFormat::Braces => id.braced().to_string(),
    };

    if upper {
        formatted.to_uppercase()
    } else {
        formatted
    }
}
