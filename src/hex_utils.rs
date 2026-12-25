use hex;
use sha2::{Digest, Sha256};
use crate::raw_utils;


pub fn calculate_txid(data: &[u8]) -> String {
    let first_hash = Sha256::digest(data);
    let second_hash = Sha256::digest(first_hash);
    let mut txid_rev = second_hash.to_vec();
    txid_rev.reverse();

    hex::encode(txid_rev)
}

pub fn find_output_type(script: &[u8]) -> String {
    let script_hex = hex::encode(script);
    match script_hex {
    _s if script_hex.len() == 50
            && script_hex.starts_with("76a914")
            && script_hex.ends_with("88ac") => "P2PKH".to_string(),

        _s if script_hex.len() == 46
            && script_hex.starts_with("a914")
            && script_hex.ends_with("87") => "P2SH".to_string(),

        _ => "UNKNOWN".to_string()
    }
}

pub fn calculate_total_value(outputs: &[raw_utils::TxOutput]) -> u64 {
    let mut total_sats: u64 = 0;
    for output in outputs {
        total_sats += output.value;
    }

    total_sats
}
