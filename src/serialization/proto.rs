use std::{fs, path::PathBuf};

use clap::Args;
use serde::Serialize;
use tracing::{error, info};

///
/// Proto二进制数据解析工具
/// 1. 解析protobuf二进制数据
/// 2. 支持十六进制展示
/// 3. 支持wire format解析
/// 4. 支持文件和输入字符串
#[derive(Debug, Args)]
#[command(version, about, long_about = None)]
pub struct ProtoArgs {
    #[arg(short, long, help = "parse proto binary from hex string")]
    hex: Option<String>,

    #[arg(short, long, help = "parse proto binary from base64 string")]
    base64: Option<String>,

    #[arg(long = "hf", help = "parse proto binary from hex file")]
    hex_file: Option<PathBuf>,

    #[arg(long = "bf", help = "parse proto binary from base64 file")]
    base64_file: Option<PathBuf>,

    #[arg(short, long, help = "parse proto binary file directly")]
    file: Option<PathBuf>,

    #[arg(long, help = "show as hex only (without parsing)")]
    show_hex: bool,
}

impl ProtoArgs {
    pub fn execute(&self) {
        if let Some(hex) = self.hex.as_ref() {
            match self.parse_hex_string(hex) {
                Ok(data) => self.process(&data),
                Err(err) => error!("Failed to parse hex string: {}", err),
            }
            return;
        }

        if let Some(base64) = self.base64.as_ref() {
            match self.parse_base64_string(base64) {
                Ok(data) => self.process(&data),
                Err(err) => error!("Failed to parse base64 string: {}", err),
            }
            return;
        }

        if let Some(file) = self.hex_file.as_ref() {
            match self.read_hex_file(file) {
                Ok(data) => self.process(&data),
                Err(err) => error!("Failed to read hex file: {}", err),
            }
            return;
        }

        if let Some(file) = self.base64_file.as_ref() {
            match self.read_base64_file(file) {
                Ok(data) => self.process(&data),
                Err(err) => error!("Failed to read base64 file: {}", err),
            }
            return;
        }

        if let Some(file) = self.file.as_ref() {
            match self.read_binary_file(file) {
                Ok(data) => self.process(&data),
                Err(err) => error!("Failed to read binary file: {}", err),
            }
            return;
        }

        info!("Please provide input data via --hex, --base64, --file, --hex-file, or --base64-file");
    }

    fn process(&self, data: &[u8]) {
        if self.show_hex {
            self.show_hex_only(data);
        } else {
            match self.parse_proto(data) {
                Ok(parsed) => info!("{}", serde_json::to_string_pretty(&parsed).unwrap()),
                Err(err) => error!("Failed to parse proto: {}", err),
            }
        }
    }

    fn show_hex_only(&self, data: &[u8]) {
        let hex: String = data
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<Vec<String>>()
            .join(" ");
        info!("Hex ({} bytes): {}", data.len(), hex);
    }

    fn parse_hex_string(&self, hex: &str) -> Result<Vec<u8>, String> {
        let hex = hex.trim().replace(' ', "").replace('\n', "");
        if hex.len() % 2 != 0 {
            return Err("Hex string must have even length".to_string());
        }
        (0..hex.len())
            .step_by(2)
            .map(|i| {
                u8::from_str_radix(&hex[i..i + 2], 16)
                    .map_err(|e| format!("Invalid hex at position {}: {}", i, e))
            })
            .collect()
    }

    fn parse_base64_string(&self, base64: &str) -> Result<Vec<u8>, String> {
        use base64::{Engine, prelude::BASE64_STANDARD};
        BASE64_STANDARD
            .decode(base64.trim())
            .map_err(|e| format!("Invalid base64: {}", e))
    }

    fn read_hex_file(&self, path: &PathBuf) -> Result<Vec<u8>, String> {
        let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;
        self.parse_hex_string(&content)
    }

    fn read_base64_file(&self, path: &PathBuf) -> Result<Vec<u8>, String> {
        let content = fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;
        self.parse_base64_string(&content)
    }

    fn read_binary_file(&self, path: &PathBuf) -> Result<Vec<u8>, String> {
        fs::read(path).map_err(|e| format!("Failed to read file: {}", e))
    }

    fn parse_proto(&self, data: &[u8]) -> Result<Vec<ProtoField>, String> {
        let mut fields = Vec::new();
        let mut offset = 0;

        while offset < data.len() {
            let (tag, new_offset) = self
                .parse_varint(data, offset)
                .map_err(|e| format!("Failed to parse tag at offset {}: {}", offset, e))?;

            let field_number = tag >> 3;
            let wire_type = tag & 0x07;

            let (value, next_offset) = match wire_type {
                0 => {
                    // Varint
                    let (value, off) = self
                        .parse_varint(data, new_offset)
                        .map_err(|e| format!("Failed to parse varint at offset {}: {}", new_offset, e))?;
                    (ProtoValue::Varint(value), off)
                }
                1 => {
                    // 64-bit
                    if new_offset + 8 > data.len() {
                        return Err(format!("Not enough data for 64-bit value at offset {}", new_offset));
                    }
                    let value = u64::from_le_bytes([
                        data[new_offset],
                        data[new_offset + 1],
                        data[new_offset + 2],
                        data[new_offset + 3],
                        data[new_offset + 4],
                        data[new_offset + 5],
                        data[new_offset + 6],
                        data[new_offset + 7],
                    ]);
                    (ProtoValue::Fixed64(value), new_offset + 8)
                }
                2 => {
                    // Length-delimited
                    let (len, off) = self
                        .parse_varint(data, new_offset)
                        .map_err(|e| format!("Failed to parse length at offset {}: {}", new_offset, e))?;
                    let len = len as usize;
                    if off + len > data.len() {
                        return Err(format!(
                            "Not enough data for length-delimited value at offset {}",
                            off
                        ));
                    }
                    let bytes = data[off..off + len].to_vec();
                    (ProtoValue::LengthDelimited(bytes), off + len)
                }
                5 => {
                    // 32-bit
                    if new_offset + 4 > data.len() {
                        return Err(format!("Not enough data for 32-bit value at offset {}", new_offset));
                    }
                    let value = u32::from_le_bytes([
                        data[new_offset],
                        data[new_offset + 1],
                        data[new_offset + 2],
                        data[new_offset + 3],
                    ]);
                    (ProtoValue::Fixed32(value), new_offset + 4)
                }
                _ => {
                    return Err(format!("Unknown wire type: {} at offset {}", wire_type, new_offset));
                }
            };

            fields.push(ProtoField {
                field_number,
                wire_type: match wire_type {
                    0 => WireType::Varint,
                    1 => WireType::Fixed64,
                    2 => WireType::LengthDelimited,
                    5 => WireType::Fixed32,
                    _ => WireType::Unknown,
                },
                value,
            });

            offset = next_offset;
        }

        Ok(fields)
    }

    fn parse_varint(&self, data: &[u8], offset: usize) -> Result<(u64, usize), String> {
        let mut result: u64 = 0;
        let mut shift = 0;
        let mut i = offset;

        loop {
            if i >= data.len() {
                return Err("Unexpected end of data while parsing varint".to_string());
            }

            let byte = data[i];
            result |= ((byte & 0x7F) as u64) << shift;
            i += 1;

            if byte & 0x80 == 0 {
                break;
            }

            shift += 7;
            if shift >= 64 {
                return Err("Varint too long".to_string());
            }
        }

        Ok((result, i))
    }
}

#[derive(Debug, Serialize)]
struct ProtoField {
    field_number: u64,
    wire_type: WireType,
    value: ProtoValue,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum WireType {
    Varint,
    Fixed64,
    LengthDelimited,
    Fixed32,
    Unknown,
}

#[derive(Debug, Serialize)]
#[serde(untagged)]
enum ProtoValue {
    Varint(u64),
    Fixed64(u64),
    Fixed32(u32),
    LengthDelimited(Vec<u8>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_varint() {
        let proto = ProtoArgs {
            hex: None,
            base64: None,
            hex_file: None,
            base64_file: None,
            file: None,
            show_hex: false,
        };

        // Test single byte varint
        let data = vec![0x96, 0x01]; // 150 in varint encoding
        let (value, offset) = proto.parse_varint(&data, 0).unwrap();
        assert_eq!(value, 150);
        assert_eq!(offset, 2);

        // Test multi byte varint
        let data = vec![0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01];
        let (value, offset) = proto.parse_varint(&data, 0).unwrap();
        assert_eq!(value, u64::MAX);
        assert_eq!(offset, 10);
    }

    #[test]
    fn test_parse_proto_field() {
        let proto = ProtoArgs {
            hex: None,
            base64: None,
            hex_file: None,
            base64_file: None,
            file: None,
            show_hex: false,
        };

        // Test data: field 1, wire type 0 (varint), value 150
        // Tag: (1 << 3) | 0 = 0x08
        // Value: 150 = 0x96 0x01
        let data = vec![0x08, 0x96, 0x01];
        let fields = proto.parse_proto(&data).unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].field_number, 1);
        assert!(matches!(fields[0].wire_type, WireType::Varint));
        assert!(matches!(fields[0].value, ProtoValue::Varint(150)));
    }

    #[test]
    fn test_parse_length_delimited() {
        let proto = ProtoArgs {
            hex: None,
            base64: None,
            hex_file: None,
            base64_file: None,
            file: None,
            show_hex: false,
        };

        // Test data: field 2, wire type 2 (length-delimited), length 3, data "abc"
        // Tag: (2 << 3) | 2 = 0x12
        // Length: 3 = 0x03
        // Data: 0x61 0x62 0x63
        let data = vec![0x12, 0x03, 0x61, 0x62, 0x63];
        let fields = proto.parse_proto(&data).unwrap();
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].field_number, 2);
        assert!(matches!(fields[0].wire_type, WireType::LengthDelimited));
        assert!(matches!(
            &fields[0].value,
            ProtoValue::LengthDelimited(bytes) if bytes == b"abc"
        ));
    }

    #[test]
    fn test_parse_hex_string() {
        let proto = ProtoArgs {
            hex: None,
            base64: None,
            hex_file: None,
            base64_file: None,
            file: None,
            show_hex: false,
        };

        let result = proto.parse_hex_string("089601").unwrap();
        assert_eq!(result, vec![0x08, 0x96, 0x01]);

        let result = proto.parse_hex_string("08 96 01").unwrap();
        assert_eq!(result, vec![0x08, 0x96, 0x01]);

        let result = proto.parse_hex_string("0\n8 9\n6 0\n1").unwrap();
        assert_eq!(result, vec![0x08, 0x96, 0x01]);
    }
}
