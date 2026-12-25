//! Helpers for reading fields from serialized Bitcoin transaction data.

use crate::hex_utils;
use byteorder::{LittleEndian, ReadBytesExt};
use serde::Serialize;
use std::io::{self, Cursor, Read};

#[derive(Serialize)]
/// A transaction input decoded from the legacy transaction wire format.
pub struct TxInput {
    /// Previous transaction hash bytes in wire order.
    tx_id_raw: [u8; 32],
    /// Display-form hash derived from [`Self::tx_id_raw`].
    tx_id_hex: String,
    /// Index of the previous transaction output spent by this input.
    vout: u32,
    /// Length of [`Self::script`] in bytes.
    script_len: u64,
    /// Unlocking script bytes.
    script: Vec<u8>,
    /// Sequence number of this input.
    sequence: u32,
}

#[derive(Serialize)]
/// A transaction output decoded from the legacy transaction wire format.
pub struct TxOutput {
    /// Output value in satoshis.
    pub value: u64,
    /// Unit used by [`Self::value`].
    value_type: String,
    /// Length of [`Self::script`] in bytes.
    script_len: u64,
    /// Locking script bytes.
    script: Vec<u8>,
    /// Recognized script type, or `UNKNOWN` when not recognized.
    output_type: String,
}

/// Reads a four-byte little-endian integer from `cursor`.
///
/// Used for transaction versions, output indexes, sequences, and locktimes.
///
/// # Errors
///
/// Returns an I/O error if fewer than four bytes remain.
pub fn read_version(cursor: &mut Cursor<&[u8]>) -> Result<u32, std::io::Error> {
    Ok(cursor.read_u32::<LittleEndian>()?)
}

/// Reads one byte from `cursor`.
///
/// The parser currently uses this for transaction input and output counts.
///
/// # Errors
///
/// Returns an I/O error if no byte remains.
pub fn read_one_bit(cursor: &mut Cursor<&[u8]>) -> Result<u8, std::io::Error> {
    Ok(cursor.read_u8()?)
}

/// Reads one transaction input from `cursor`.
///
/// The input consists of a 32-byte previous transaction hash, a little-endian
/// output index, a CompactSize-prefixed unlocking script, and a little-endian
/// sequence number.
///
/// # Errors
///
/// Returns an I/O error if a field is truncated or the script length exceeds
/// the remaining transaction data.
pub fn parse_input(cursor: &mut Cursor<&[u8]>) -> io::Result<TxInput> {
    let mut tx_id = [0u8; 32];
    cursor.read_exact(&mut tx_id)?;

    let vout = read_version(cursor)?;
    let script_len: u64 = read_varint(cursor)?;

    let remaining = cursor.get_ref().len() as u64 - cursor.position();
    if script_len > remaining {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Script length exceeds remaining transaction data",
        ));
    }

    let mut script = vec![0u8; script_len as usize];
    cursor.read_exact(&mut script)?;

    let sequence = read_version(cursor)?;

    let tx_data = TxInput {
        tx_id_raw: tx_id,
        tx_id_hex: hex_utils::calculate_txid(&tx_id),
        vout: vout,
        script_len: script_len,
        script: script,
        sequence: sequence,
    };

    Ok(tx_data)
}

/// Reads one transaction output from `cursor`.
///
/// The output consists of an eight-byte little-endian satoshi value followed
/// by a CompactSize-prefixed locking script.
///
/// # Errors
///
/// Returns an I/O error if a field is truncated or the script length exceeds
/// the remaining transaction data.
pub fn parse_output(cursor: &mut Cursor<&[u8]>) -> io::Result<TxOutput> {
    let value = cursor.read_u64::<LittleEndian>()?;

    let script_len: u64 = read_varint(cursor)?;

    let remaining = cursor.get_ref().len() as u64 - cursor.position();
    if script_len > remaining {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Script length exceeds remaining transaction data",
        ));
    }

    let mut script = vec![0u8; script_len as usize];
    cursor.read_exact(&mut script)?;

    let output_type = hex_utils::find_output_type(&script);

    let tx_data = TxOutput {
        value: value,
        value_type: "sats".to_string(),
        script_len: script_len,
        script: script,
        output_type: output_type,
    };

    Ok(tx_data)
}

/// Reads a Bitcoin CompactSize integer from `r`.
///
/// Values through `0xfc` are stored directly. Prefixes `0xfd`, `0xfe`, and
/// `0xff` are followed by little-endian 16-, 32-, and 64-bit values.
///
/// # Errors
///
/// Returns an I/O error when the prefix or its encoded value is truncated.
pub fn read_varint(r: &mut Cursor<&[u8]>) -> Result<u64, std::io::Error> {
    let first = r.read_u8()?;
    match first {
        0x00..=0xfc => Ok(first as u64),
        0xfd => {
            let v = r.read_u16::<LittleEndian>()?;
            Ok(v as u64)
        }
        0xfe => {
            let v = r.read_u32::<LittleEndian>()?;
            Ok(v as u64)
        }
        0xff => {
            let v = r.read_u64::<LittleEndian>()?;
            Ok(v)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_output, read_varint};
    use std::io::Cursor;

    #[test]
    fn reads_compact_size_values_for_each_prefix() {
        let cases: &[(&[u8], u64)] = &[
            (&[0xfc], 252),
            (&[0xfd, 0xfd, 0x00], 253),
            (&[0xfe, 0x00, 0x01, 0x00, 0x00], 256),
            (&[0xff, 0x00, 0x00, 0x01, 0x00, 0, 0, 0, 0], 65_536),
        ];

        for (bytes, expected) in cases {
            assert_eq!(read_varint(&mut Cursor::new(*bytes)).unwrap(), *expected);
        }
    }

    #[test]
    fn reports_truncated_compact_size_value() {
        assert!(read_varint(&mut Cursor::new(&[0xfd, 0x01])).is_err());
    }

    #[test]
    fn parses_output_value_and_empty_script() {
        let bytes = [42, 0, 0, 0, 0, 0, 0, 0, 0];
        let output = parse_output(&mut Cursor::new(&bytes)).unwrap();

        assert_eq!(output.value, 42);
        assert_eq!(output.value_type, "sats");
        assert_eq!(output.script_len, 0);
        assert_eq!(output.output_type, "UNKNOWN");
    }

    #[test]
    fn rejects_output_with_truncated_script() {
        let bytes = [42, 0, 0, 0, 0, 0, 0, 0, 2, 0xaa];

        assert!(parse_output(&mut Cursor::new(&bytes)).is_err());
    }
}
