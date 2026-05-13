use anyhow::Result;
use clap::{Args, ValueEnum};
use sha2::Digest;

/// Convert a text or message into hash text
#[derive(Args)]
pub struct HashArgs {
    /// Hash functions
    #[arg(short, long = "func", value_delimiter = ',', default_value = "md5")]
    pub function: Vec<HashFunction>,

    /// Message to hash
    pub message: String,
}

#[derive(ValueEnum, Clone, Debug)]
#[value(rename_all = "lowercase")]
pub enum HashFunction {
    Md5,
    Sha224,
    Sha256,
    Sha384,
    Sha512,
    Sha512_224,
    Sha512_256,
}

pub fn run(args: HashArgs) -> Result<()> {
    for hash_func in args.function.iter() {
        match hash_func {
            HashFunction::Md5 => {
                let hash_text = md5::compute(&args.message);
                println!("MD5 = {}", hex::encode(hash_text.0));
            }
            HashFunction::Sha224 => {
                let hash_text = sha2::Sha224::digest(&args.message);
                println!("SHA-224 = {}", hex::encode(hash_text));
            }
            HashFunction::Sha256 => {
                let hash_text = sha2::Sha256::digest(&args.message);
                println!("SHA-256 = {}", hex::encode(hash_text));
            }
            HashFunction::Sha384 => {
                let hash_text = sha2::Sha384::digest(&args.message);
                println!("SHA-384 = {}", hex::encode(hash_text));
            }
            HashFunction::Sha512 => {
                let hash_text = sha2::Sha512::digest(&args.message);
                println!("SHA-512 = {}", hex::encode(hash_text));
            }
            HashFunction::Sha512_224 => {
                let hash_text = sha2::Sha512_224::digest(&args.message);
                println!("SHA-512/224 = {}", hex::encode(hash_text));
            }
            HashFunction::Sha512_256 => {
                let hash_text = sha2::Sha512_256::digest(&args.message);
                println!("SHA-512/256 = {}", hex::encode(hash_text));
            }
        }
    }
    Ok(())
}
