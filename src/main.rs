use clap::{Parser, ValueEnum};
use cyberchef_cli::{
    decode_base64, decode_hex, decode_url, encode_base64, encode_hex, encode_url, entropy,
    extract_emails, extract_ips, extract_urls, hash_md5, hash_sha1, hash_sha256, rot13,
    text_stats, xor_bytes,
};
use std::fs;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Operation {
    Base64Encode,
    Base64Decode,
    HexEncode,
    HexDecode,
    UrlEncode,
    UrlDecode,
    Rot13,
    Xor,
    Md5,
    Sha1,
    Sha256,
    ExtractUrls,
    ExtractEmails,
    ExtractIps,
    Stats,
    Entropy,
}

#[derive(Debug, Parser)]
#[command(name = "cyberchef_cli")]
#[command(about = "A CyberChef-inspired command-line tool for common text operations")]
struct Cli {
    #[arg(value_enum)]
    operation: Operation,
    #[arg(long, value_name = "TEXT")]
    text: Option<String>,
    #[arg(long, value_name = "FILE")]
    file: Option<String>,
    #[arg(long, value_name = "KEY")]
    key: Option<String>,
}

fn main() {
    let cli = Cli::parse();
    let input = match read_input(&cli) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    };

    let result = match cli.operation {
        Operation::Base64Encode => encode_base64(&input).unwrap_or_else(|e| e),
        Operation::Base64Decode => decode_base64(&input).unwrap_or_else(|e| e),
        Operation::HexEncode => encode_hex(&input),
        Operation::HexDecode => decode_hex(&input).unwrap_or_else(|e| e),
        Operation::UrlEncode => encode_url(&input),
        Operation::UrlDecode => decode_url(&input).unwrap_or_else(|e| e),
        Operation::Rot13 => rot13(&input),
        Operation::Xor => xor_bytes(&input, cli.key.as_deref().unwrap_or("key"))
            .unwrap_or_else(|e| e),
        Operation::Md5 => hash_md5(&input),
        Operation::Sha1 => hash_sha1(&input),
        Operation::Sha256 => hash_sha256(&input),
        Operation::ExtractUrls => extract_urls(&input).join("\n"),
        Operation::ExtractEmails => extract_emails(&input).join("\n"),
        Operation::ExtractIps => extract_ips(&input).join("\n"),
        Operation::Stats => text_stats(&input),
        Operation::Entropy => format!("{:.6}", entropy(&input)),
    };

    println!("{result}");
}

fn read_input(cli: &Cli) -> Result<String, String> {
    if let Some(text) = &cli.text {
        return Ok(text.clone());
    }
    if let Some(path) = &cli.file {
        return fs::read_to_string(path).map_err(|e| format!("failed to read file '{path}': {e}"));
    }
    Err("provide either --text or --file".to_string())
}
