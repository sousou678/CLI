use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use regex::Regex;
use sha1::{Digest as Sha1Digest, Sha1};
use sha2::Sha256;
use std::collections::HashMap;

pub fn encode_base64(input: &str) -> Result<String, String> {
    Ok(STANDARD.encode(input.as_bytes()))
}

pub fn decode_base64(input: &str) -> Result<String, String> {
    let bytes = STANDARD.decode(input.trim()).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

pub fn encode_hex(input: &str) -> String {
    hex::encode(input.as_bytes())
}

pub fn decode_hex(input: &str) -> Result<String, String> {
    let bytes = hex::decode(input.trim()).map_err(|e| e.to_string())?;
    String::from_utf8(bytes).map_err(|e| e.to_string())
}

pub fn encode_url(input: &str) -> String {
    urlencoding::encode(input).to_string()
}

pub fn decode_url(input: &str) -> Result<String, String> {
    urlencoding::decode(input).map(|cow| cow.into_owned()).map_err(|e| e.to_string())
}

pub fn rot13(input: &str) -> String {
    input.chars().map(|ch| match ch {
        'a'..='z' => (((ch as u8 - b'a' + 13) % 26) + b'a') as char,
        'A'..='Z' => (((ch as u8 - b'A' + 13) % 26) + b'A') as char,
        _ => ch,
    }).collect()
}

pub fn xor_bytes(input: &str, key: &str) -> Result<String, String> {
    if key.is_empty() {
        return Err("key must not be empty".to_string());
    }

    let input_bytes = if let Ok(decoded) = hex::decode(input.trim()) {
        decoded
    } else {
        input.as_bytes().to_vec()
    };

    let key_bytes = key.as_bytes();
    let mut output = Vec::with_capacity(input_bytes.len());

    for (index, byte) in input_bytes.iter().enumerate() {
        output.push(byte ^ key_bytes[index % key_bytes.len()]);
    }

    Ok(hex::encode(output))
}

pub fn hash_md5(input: &str) -> String {
    let mut hasher = md5::Md5::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn hash_sha1(input: &str) -> String {
    let mut hasher = Sha1::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn hash_sha256(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn extract_urls(input: &str) -> Vec<String> {
    let re = Regex::new(r#"https?://[^\s)\]>'\"]+"#).unwrap();
    re.captures_iter(input).map(|c| c[0].to_string()).collect()
}

pub fn extract_emails(input: &str) -> Vec<String> {
    let re = Regex::new(r#"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b"#).unwrap();
    re.captures_iter(input).map(|c| c[0].to_string()).collect()
}

pub fn extract_ips(input: &str) -> Vec<String> {
    let re = Regex::new(r#"\b(?:\d{1,3}\.){3}\d{1,3}\b"#).unwrap();
    re.captures_iter(input).map(|c| c[0].to_string()).collect()
}

pub fn text_stats(input: &str) -> String {
    let chars = input.chars().count();
    let words = input.split_whitespace().count();
    let lines = input.lines().count();
    let mut frequencies = HashMap::new();
    for word in input.split_whitespace() {
        *frequencies.entry(word.to_lowercase()).or_insert(0usize) += 1;
    }
    let unique_words = frequencies.len();

    format!(
        "characters: {chars}\nwords: {words}\nlines: {lines}\nunique_words: {unique_words}"
    )
}

pub fn entropy(input: &str) -> f64 {
    if input.is_empty() {
        return 0.0;
    }

    let bytes = input.as_bytes();
    let mut counts = HashMap::new();
    for byte in bytes {
        *counts.entry(byte).or_insert(0usize) += 1;
    }

    let len = bytes.len() as f64;
    counts.values().fold(0.0, |acc, count| {
        let probability = *count as f64 / len;
        acc - probability * probability.log2()
    })
}
