use anyhow::{Result, bail};
use clap::{Args, Subcommand, ValueEnum};
use rand::RngExt;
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
    #[command(subcommand)]
    pub version: Option<UuidVersion>,

    /// How many UUIDs to generate
    #[arg(short = 'n', long, global = true, default_value = "1")]
    pub count: u8,

    /// Set every bits of UUID to zero (0)
    #[arg(short = '0', long, global = true)]
    pub nil: bool,

    /// Set every bits of UUID to one (1)
    #[arg(short = '1', long, global = true)]
    pub max: bool,

    /// UUID format output
    #[arg(short = 'f', long, global = true, default_value = "hyphenated")]
    pub format: UuidFormat,

    /// Set UUID uppercase instead
    #[arg(short = 'u', long, global = true)]
    pub uppercase: bool,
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

#[derive(Subcommand)]
pub enum UuidVersion {
    /// Time-based + node ID (v1)
    V1(NodeArgs),

    /// MD5 hash of namespace + name (v3, deterministic)
    V3(NamespaceArgs),

    /// Random (v4) — same as omitting the version
    V4,

    /// SHA-1 hash of namespace + name (v5, deterministic)
    V5(NamespaceArgs),

    /// Like v1 but time-sortable (v6)
    V6(NodeArgs),

    /// Time-sorted + random, best for DB keys (v7)
    V7,
}

/// Args shared by UUIDv1 and UUIDv6
#[derive(Args, Clone)]
pub struct NodeArgs {
    /// Node ID bytes, e.g. "01:02:03:04:05:06".
    /// Defaults to randomly generated
    #[arg(long)]
    pub node: Option<String>,
}

/// Args shared by UUIDv3 and UUIDv5
#[derive(Args, Clone)]
pub struct NamespaceArgs {
    /// Name to hash into the UUID
    pub name: String,

    /// Namespace UUID.
    /// Presets: dns (default), url, oid, x500, or any UUID string
    #[arg(long, default_value = "dns")]
    pub namespace: String,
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
        match &args.version {
            None => Ok(Uuid::new_v4()),
            Some(UuidVersion::V1(node_args)) => {
                let node = parse_node(&node_args.node)?;
                Ok(Uuid::now_v1(&node))
            }
            Some(UuidVersion::V3(namespace_args)) => {
                let namespace = parse_namespace(&namespace_args.namespace)?;
                let name = &namespace_args.name;
                Ok(Uuid::new_v3(&namespace, &name.as_bytes()))
            }
            Some(UuidVersion::V4) => Ok(Uuid::new_v4()),
            Some(UuidVersion::V5(namespace_args)) => {
                let namespace = parse_namespace(&namespace_args.namespace)?;
                let name = &namespace_args.name;
                Ok(Uuid::new_v5(&namespace, &name.as_bytes()))
            }
            Some(UuidVersion::V6(node_args)) => {
                let node = parse_node(&node_args.node)?;
                Ok(Uuid::now_v1(&node))
            }
            Some(UuidVersion::V7) => Ok(Uuid::now_v7()),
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

/// `TAG:GENERATED`
///
/// Resolve a namespace string to a Uuid.
/// Accepts built-in names ("dns", "url", "oid", "x500") or any UUID string.
fn parse_namespace(s: &str) -> Result<Uuid> {
    match s.to_lowercase().as_str() {
        "dns" => Ok(Uuid::NAMESPACE_DNS),
        "url" => Ok(Uuid::NAMESPACE_URL),
        "oid" => Ok(Uuid::NAMESPACE_OID),
        "x500" => Ok(Uuid::NAMESPACE_X500),
        other => Uuid::parse_str(other).map_err(|_| {
            anyhow::anyhow!(
                "unknown namespace '{}' — use dns/url/oid/x500 or a valid UUID",
                other
            )
        }),
    }
}

/// `TAG:GENERATED`
///
/// Parse a node ID string like "01:02:03:04:05:06" into [u8; 6].
/// Falls back to a fixed demo node if --node is not provided.
fn parse_node(node: &Option<String>) -> Result<[u8; 6]> {
    match node {
        None => {
            let mut nd = [0u8; 6];
            rand::rng().fill(&mut nd);
            Ok(nd)
        }
        Some(s) => {
            // Accept colon-separated or plain hex: "01:02:03:04:05:06" or "010203040506"
            let clean: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
            if clean.len() != 12 {
                bail!("--node must be 6 hex bytes, e.g. '01:02:03:04:05:06'");
            }
            let bytes: Vec<u8> = (0..6)
                .map(|i| u8::from_str_radix(&clean[i * 2..i * 2 + 2], 16))
                .collect::<Result<_, _>>()?;
            Ok(bytes.try_into().unwrap()) // safe: we know len is 6
        }
    }
}
