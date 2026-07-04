use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rustchef")]
#[command(version = "0.1.0")]
#[command(about = "A small CyberChef-inspired Rust CLI tool")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Base64Encode {
        /// Input text
        input: Option<String>,

        /// Read input from a file
        #[arg(short, long)]
        file: Option<String>,
    },
    Base64Decode {
        input: String,
    },
    HexEncode {
        input: String,
    },
    HexDecode {
        input: String,
    },
    UrlEncode {
        input: String,
    },
    UrlDecode {
        input: String,
    },
    Sha256 {
        input: String,
    },
    Md5 {
        input: String,
    },
    Rot13 {
        input: String,
    },

    Xor {
        input: String,
        key: String,
    },

    ExtractIp {
        input: String,
    },
    ExtractEmail {
        input: String,
    },
    ExtractUrl {
        input: String,
    },
    TextStats {
        input: String,
    },
    Entropy {
        input: String,
    },
}
