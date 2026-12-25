//! Command-line entry point and legacy Bitcoin transaction parser.
//!
//! The executable reads one hexadecimal transaction from standard input and
//! writes a pretty-printed JSON summary to standard output. Transaction counts
//! are currently interpreted as single bytes; SegWit transactions are not
//! supported.

use hex;
use serde::Serialize;
use std::io::{self, Cursor};

use crate::hex_utils::calculate_total_value;

mod hex_utils;
mod raw_utils;

#[derive(Serialize)]
/// JSON representation of the fields extracted from a raw transaction.
struct BTCTable {
    /// Transaction version, decoded as a little-endian `u32`.
    version: u32,
    /// Parsed transaction inputs in wire order.
    inputs: Vec<raw_utils::TxInput>,
    /// Number of parsed inputs.
    input_count: usize,
    /// Parsed transaction outputs in wire order.
    outputs: Vec<raw_utils::TxOutput>,
    /// Number of parsed outputs.
    output_count: usize,
    /// Sum of output values, measured in satoshis.
    total_output_value: u64,
    /// Unit used by [`Self::total_output_value`].
    total_output_type: String,
    /// Transaction locktime, decoded as a little-endian `u32`.
    locktime: u32,
}

// 010000000242d5c1d6f7308bbe95c0f6e1301dd73a8da77d2155b0773bc297ac47f9cd7380010000006a4730440220771361aae55e84496b9e7b06e0a53dd122a1425f85840af7a52b20fa329816070220221dd92132e82ef9c133cb1a106b64893892a11acf2cfa1adb7698dcdc02f01b0121030077be25dc482e7f4abad60115416881fe4ef98af33c924cd8b20ca4e57e8bd5feffffff75c87cc5f3150eefc1c04c0246e7e0b370e64b17d6226c44b333a6f4ca14b49c000000006b483045022100e0d85fece671d367c8d442a96230954cdda4b9cf95e9edc763616d05d93e944302202330d520408d909575c5f6976cc405b3042673b601f4f2140b2e4d447e671c47012103c43afccd37aae7107f5a43f5b7b223d034e7583b77c8cd1084d86895a7341abffeffffff02ebb10f00000000001976a9144ef88a0b04e3ad6d1888da4be260d6735e0d308488ac508c1e000000000017a91476c0c8f2fc403c5edaea365f6a284317b9cdf7258700000000
//

fn main() {
    let mut tx_input = String::new();
    println!("Enter the transaction hex to be decoded: ");

    // read from stream
    io::stdin().read_line(&mut tx_input).unwrap();

    // convert to bytes and confirm that is a hexadecimal
    let bytes = hex::decode(&tx_input.trim()).expect("invalid hex: {e:?}");

    let parsed_tx = parse_raw_tx(&bytes).expect("Failed to parse transaction");

    println!("{}", serde_json::to_string_pretty(&parsed_tx).unwrap());
}

/// Parses a non-SegWit transaction from its serialized bytes.
///
/// The transaction must contain a four-byte version, one-byte input count,
/// that many inputs, one-byte output count, that many outputs, and a
/// four-byte locktime. Input and output script lengths use Bitcoin CompactSize
/// encoding. Counts encoded with CompactSize marker bytes (`0xfd` and above)
/// are not supported yet.
///
/// # Errors
///
/// Returns an I/O error if the byte slice ends before a required field or
/// script is fully read.
fn parse_raw_tx(data: &[u8]) -> Result<BTCTable, std::io::Error> {
    let mut r = Cursor::new(data);
    let version: u32 = raw_utils::read_version(&mut r)?;

    let input_count: u64 = (raw_utils::read_one_bit(&mut r)?) as u64;

    let mut tx_inputs = Vec::new();
    for _ in 0..input_count {
        tx_inputs.push(raw_utils::parse_input(&mut r)?);
    }

    let output_count: u64 = (raw_utils::read_one_bit(&mut r)?) as u64;

    let mut tx_outputs = Vec::new();
    for _ in 0..output_count {
        tx_outputs.push(raw_utils::parse_output(&mut r)?);
    }

    let locktime = raw_utils::read_version(&mut r)?;
    let input_count: usize = tx_inputs.len();
    let output_count: usize = tx_outputs.len();
    let total_output_value: u64 = calculate_total_value(&tx_outputs);

    let hash_data = BTCTable {
        version,
        inputs: tx_inputs,
        input_count,
        outputs: tx_outputs,
        output_count,
        total_output_value,
        total_output_type: "sats".to_string(),
        locktime: locktime,
    };

    return Ok(hash_data);
}

#[cfg(test)]
mod tests {
    use super::parse_raw_tx;

    #[test]
    fn parses_transaction_with_no_inputs_or_outputs() {
        let tx = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0];

        let parsed = parse_raw_tx(&tx).unwrap();

        assert_eq!(parsed.version, 1);
        assert_eq!(parsed.input_count, 0);
        assert_eq!(parsed.output_count, 0);
        assert_eq!(parsed.total_output_value, 0);
        assert_eq!(parsed.total_output_type, "sats");
        assert_eq!(parsed.locktime, 0);
    }

    #[test]
    fn rejects_transaction_missing_locktime() {
        let tx = [1, 0, 0, 0, 0, 0];

        assert!(parse_raw_tx(&tx).is_err());
    }
}
