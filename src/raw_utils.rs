use std::io::{self, Cursor, Read};
use byteorder::{LittleEndian, ReadBytesExt};
use serde::Serialize;
use crate::hex_utils;


#[derive(Serialize)]
pub struct TxInput {
    tx_id_raw: [u8; 32],
    tx_id_hex: String,
    vout: u32,
    script_len: u64,
    script: Vec<u8>,
    sequence: u32
}

#[derive(Serialize)]
pub struct TxOutput {
    pub value: u64,
    value_type: String,
    script_len: u64,
    script: Vec<u8>,
    output_type: String
}

pub fn read_version(cursor: &mut Cursor<&[u8]>) -> Result<u32, std::io::Error> {
    Ok(cursor.read_u32::<LittleEndian>()?)
}

pub fn read_one_bit(cursor: &mut Cursor<&[u8]>) -> Result<u8, std::io::Error> {
    Ok(cursor.read_u8()?)
}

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
        sequence: sequence
    };

    Ok(tx_data)
}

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
        output_type: output_type
    };
    
    Ok(tx_data)
}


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


