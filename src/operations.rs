use crate::cli::{Cli, Commands};
use crate::utils::read_input;
use anyhow::{anyhow, Result};
use base64::{engine::general_purpose, Engine as _};
use regex::Regex;
use sha2::{Digest, Sha256};

pub fn run(cli: Cli) -> Result<String> {
    match cli.command {
        Commands::Base64Encode { input, file } => {
            let text = read_input(input, file)?;
            Ok(base64_encode(&text))
        }
        Commands::Base64Decode { input } => base64_decode(&input),
        Commands::HexEncode { input } => Ok(hex_encode(&input)),
        Commands::HexDecode { input } => hex_decode(&input),
        Commands::UrlEncode { input } => Ok(url_encode(&input)),
        Commands::UrlDecode { input } => url_decode(&input),
        Commands::Sha256 { input } => Ok(sha256_hash(&input)),
        Commands::Md5 { input } => Ok(md5_hash(&input)),
        Commands::Rot13 { input } => Ok(rot13(&input)),
        Commands::Xor { input, key } => xor(&input, &key),
        Commands::ExtractIp { input } => extract_ip(&input),
        Commands::ExtractEmail { input } => extract_email(&input),
        Commands::ExtractUrl { input } => extract_url(&input),
        Commands::TextStats { input } => Ok(text_stats(&input)),
        Commands::Entropy { input } => Ok(format!("{:.4}", entropy(&input))),
    }
}

pub fn base64_encode(input: &str) -> String {
    general_purpose::STANDARD.encode(input)
}

pub fn base64_decode(input: &str) -> Result<String> {
    let bytes = general_purpose::STANDARD
        .decode(input)
        .map_err(|_| anyhow!("Invalid Base64 input"))?;

    String::from_utf8(bytes).map_err(|_| anyhow!("Decoded data is not valid UTF-8"))
}

pub fn hex_encode(input: &str) -> String {
    hex::encode(input)
}

pub fn hex_decode(input: &str) -> Result<String> {
    let bytes = hex::decode(input).map_err(|_| anyhow!("Invalid Hex input"))?;
    String::from_utf8(bytes).map_err(|_| anyhow!("Decoded data is not valid UTF-8"))
}

pub fn url_encode(input: &str) -> String {
    urlencoding::encode(input).to_string()
}

pub fn url_decode(input: &str) -> Result<String> {
    urlencoding::decode(input)
        .map(|s| s.to_string())
        .map_err(|_| anyhow!("Invalid URL encoding"))
}

pub fn sha256_hash(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn md5_hash(input: &str) -> String {
    format!("{:x}", md5::compute(input))
}

pub fn rot13(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

pub fn xor(input: &str, key: &str) -> Result<String> {
    if key.is_empty() {
        return Err(anyhow!("XOR key cannot be empty"));
    }

    let result: Vec<u8> = input
        .bytes()
        .zip(key.bytes().cycle())
        .map(|(a, b)| a ^ b)
        .collect();

    Ok(hex::encode(result))
}

pub fn extract_ip(input: &str) -> Result<String> {
    let re = Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")?;
    Ok(join_matches(re, input))
}

pub fn extract_email(input: &str) -> Result<String> {
    let re = Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")?;
    Ok(join_matches(re, input))
}

pub fn extract_url(input: &str) -> Result<String> {
    let re = Regex::new(r"https?://[^\s]+")?;
    Ok(join_matches(re, input))
}

fn join_matches(re: Regex, input: &str) -> String {
    let results: Vec<&str> = re.find_iter(input).map(|m| m.as_str()).collect();

    if results.is_empty() {
        "No matches found".to_string()
    } else {
        results.join("\n")
    }
}

pub fn text_stats(input: &str) -> String {
    let characters = input.chars().count();
    let words = input.split_whitespace().count();
    let lines = input.lines().count();
    let bytes = input.len();

    format!("characters: {characters}\nwords: {words}\nlines: {lines}\nbytes: {bytes}")
}

pub fn entropy(input: &str) -> f64 {
    if input.is_empty() {
        return 0.0;
    }

    let mut counts = std::collections::HashMap::new();

    for byte in input.bytes() {
        *counts.entry(byte).or_insert(0usize) += 1;
    }

    let len = input.len() as f64;

    counts
        .values()
        .map(|&count| {
            let p = count as f64 / len;
            -p * p.log2()
        })
        .sum()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base64_encode() {
        assert_eq!(base64_encode("hello"), "aGVsbG8=");
    }

    #[test]
    fn test_base64_decode() {
        assert_eq!(base64_decode("aGVsbG8=").unwrap(), "hello");
    }

    #[test]
    fn test_hex_encode() {
        assert_eq!(hex_encode("hello"), "68656c6c6f");
    }

    #[test]
    fn test_hex_decode() {
        assert_eq!(hex_decode("68656c6c6f").unwrap(), "hello");
    }

    #[test]
    fn test_url_encode() {
        assert_eq!(url_encode("hello world"), "hello%20world");
    }

    #[test]
    fn test_url_decode() {
        assert_eq!(url_decode("hello%20world").unwrap(), "hello world");
    }

    #[test]
    fn test_sha256() {
        assert_eq!(
            sha256_hash("hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn test_md5() {
        assert_eq!(md5_hash("hello"), "5d41402abc4b2a76b9719d911017c592");
    }

    #[test]
    fn test_rot13() {
        assert_eq!(rot13("hello"), "uryyb");
    }

    #[test]
    fn test_xor() {
        assert_eq!(xor("hello", "key").unwrap(), "030015070a");
    }

    #[test]
    fn test_extract_ip() {
        assert_eq!(
            extract_ip("IP 192.168.1.1 and 10.0.0.5").unwrap(),
            "192.168.1.1\n10.0.0.5"
        );
    }

    #[test]
    fn test_extract_email() {
        assert_eq!(
            extract_email("Contact alice@test.com").unwrap(),
            "alice@test.com"
        );
    }

    #[test]
    fn test_extract_url() {
        assert_eq!(
            extract_url("Visit https://example.com").unwrap(),
            "https://example.com"
        );
    }

    #[test]
    fn test_text_stats() {
        assert_eq!(
            text_stats("hello world"),
            "characters: 11\nwords: 2\nlines: 1\nbytes: 11"
        );
    }

    #[test]
    fn test_entropy() {
        assert!(entropy("hello") > 0.0);
    }
}
