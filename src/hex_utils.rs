//! Helpers for transaction hashes, output script labels, and value totals.

use crate::raw_utils;
use hex;
use sha2::{Digest, Sha256};

/// Computes double SHA-256 over `data` and returns the digest in reversed byte
/// order as lowercase hexadecimal.
///
/// This function hashes exactly the provided bytes; callers are responsible
/// for choosing the data that represents the identifier they need.
pub fn calculate_txid(data: &[u8]) -> String {
    let first_hash = Sha256::digest(data);
    let second_hash = Sha256::digest(first_hash);
    let mut txid_rev = second_hash.to_vec();
    txid_rev.reverse();

    hex::encode(txid_rev)
}

/// Returns a short label for a recognized standard output script.
///
/// Recognizes the conventional 25-byte P2PKH and 23-byte P2SH script forms.
/// All other scripts are labeled `UNKNOWN`.
pub fn find_output_type(script: &[u8]) -> String {
    let script_hex = hex::encode(script);
    match script_hex {
        _s if script_hex.len() == 50
            && script_hex.starts_with("76a914")
            && script_hex.ends_with("88ac") =>
        {
            "P2PKH".to_string()
        }

        _s if script_hex.len() == 46
            && script_hex.starts_with("a914")
            && script_hex.ends_with("87") =>
        {
            "P2SH".to_string()
        }

        _ => "UNKNOWN".to_string(),
    }
}

/// Adds the satoshi values of all outputs.
///
/// Returns zero for an empty slice.
pub fn calculate_total_value(outputs: &[raw_utils::TxOutput]) -> u64 {
    let mut total_sats: u64 = 0;
    for output in outputs {
        total_sats += output.value;
    }

    total_sats
}
#[cfg(test)]
mod tests {
    use super::{calculate_txid, find_output_type};

    #[test]
    fn calculates_reversed_double_sha256_of_empty_data() {
        assert_eq!(
            calculate_txid(&[]),
            "56944c5d3f98413ef45cf54545538103cc9f298e0575820ad3591376e2e0f65d"
        );
    }

    #[test]
    fn recognizes_p2pkh_and_p2sh_scripts() {
        let p2pkh = hex::decode("76a914000000000000000000000000000000000000000088ac").unwrap();
        let p2sh = hex::decode("a914000000000000000000000000000000000000000087").unwrap();

        assert_eq!(find_output_type(&p2pkh), "P2PKH");
        assert_eq!(find_output_type(&p2sh), "P2SH");
        assert_eq!(find_output_type(&[]), "UNKNOWN");
    }
}
