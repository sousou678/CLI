use cyberchef_cli::{
    decode_base64, decode_hex, decode_url, encode_base64, encode_hex, encode_url, entropy,
    extract_emails, extract_ips, extract_urls, hash_md5, hash_sha1, hash_sha256, rot13,
    text_stats, xor_bytes,
};

#[test]
fn base64_round_trip_works() {
    let input = "hello world";
    let encoded = encode_base64(input).unwrap();
    let decoded = decode_base64(&encoded).unwrap();
    assert_eq!(decoded, input);
}

#[test]
fn hex_round_trip_works() {
    let input = "Rust CLI";
    let encoded = encode_hex(input);
    let decoded = decode_hex(&encoded).unwrap();
    assert_eq!(decoded, input);
}

#[test]
fn url_round_trip_works() {
    let input = "hello world/space?x=1";
    let encoded = encode_url(input);
    let decoded = decode_url(&encoded).unwrap();
    assert_eq!(decoded, input);
}

#[test]
fn rot13_transforms_text() {
    assert_eq!(rot13("abc"), "nop");
    assert_eq!(rot13("HELLO"), "URYYB");
}

#[test]
fn xor_works_with_key() {
    let encoded = xor_bytes("secret", "key").unwrap();
    let decoded_hex = xor_bytes(&encoded, "key").unwrap();
    let decoded = decode_hex(&decoded_hex).unwrap();
    assert_eq!(decoded, "secret");
}

#[test]
fn hashes_are_stable() {
    assert_eq!(hash_md5("abc"), "900150983cd24fb0d6963f7d28e17f72");
    assert_eq!(hash_sha1("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    assert_eq!(hash_sha256("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn extraction_helpers_find_expected_values() {
    let text = "Visit https://example.com and email me at user@example.com, plus 192.168.0.1";
    assert_eq!(extract_urls(text), vec!["https://example.com"]);
    assert_eq!(extract_emails(text), vec!["user@example.com"]);
    assert_eq!(extract_ips(text), vec!["192.168.0.1"]);
}

#[test]
fn stats_and_entropy_are_reported() {
    let report = text_stats("one two\nthree");
    assert!(report.contains("words"));
    assert!(report.contains("lines"));
    assert_eq!(entropy("aaaa"), 0.0);
}
