#![forbid(unsafe_code)]

//! Read-only firmware image utilities and an Intel HEX parser.
//! This crate never writes to a vehicle or ECU.

use std::collections::BTreeMap;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntelHexImage {
    pub data: BTreeMap<u32, u8>,
    pub start_address: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ByteRangeDiff {
    /// Inclusive start offset.
    pub start: usize,
    /// Exclusive end offset.
    pub end: usize,
    pub before: Vec<u8>,
    pub after: Vec<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FirmwareError {
    #[error("Intel HEX input is empty")]
    EmptyInput,
    #[error("invalid Intel HEX record at line {line}")]
    InvalidRecord { line: usize },
    #[error("Intel HEX checksum mismatch at line {line}")]
    ChecksumMismatch { line: usize },
    #[error("Intel HEX EOF record is missing")]
    MissingEof,
    #[error("data appears after the Intel HEX EOF record at line {line}")]
    DataAfterEof { line: usize },
    #[error("unsupported Intel HEX record type 0x{record_type:02X} at line {line}")]
    UnsupportedRecordType { line: usize, record_type: u8 },
    #[error("Intel HEX address overflow at line {line}")]
    AddressOverflow { line: usize },
    #[error("conflicting data overlaps address 0x{address:08X}")]
    ConflictingOverlap { address: u32 },
}

fn decode_hex_byte(input: &str, line: usize) -> Result<u8, FirmwareError> {
    u8::from_str_radix(input, 16).map_err(|_| FirmwareError::InvalidRecord { line })
}

/// Parse Intel HEX records, validating record lengths, checksums and EOF.
/// Sparse addresses are preserved in a sorted map; no implicit padding is added.
pub fn parse_intel_hex(input: &str) -> Result<IntelHexImage, FirmwareError> {
    if input.trim().is_empty() {
        return Err(FirmwareError::EmptyInput);
    }

    let mut data = BTreeMap::new();
    let mut base_address = 0u32;
    let mut start_address = None;
    let mut saw_eof = false;
    let mut saw_record = false;

    for (index, raw_line) in input.lines().enumerate() {
        let line_number = index + 1;
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if saw_eof {
            return Err(FirmwareError::DataAfterEof { line: line_number });
        }
        // Intel HEX records are ASCII. Reject non-ASCII input before byte-indexed
        // slicing so malformed UTF-8 text cannot trigger a string-boundary panic.
        if !line.is_ascii()
            || !line.starts_with(':')
            || line.len() < 11
            || (line.len() - 1) % 2 != 0
        {
            return Err(FirmwareError::InvalidRecord { line: line_number });
        }

        let byte_count = decode_hex_byte(&line[1..3], line_number)? as usize;
        let expected_len = 1 + (byte_count + 5) * 2;
        if line.len() != expected_len {
            return Err(FirmwareError::InvalidRecord { line: line_number });
        }

        let mut record = Vec::with_capacity(byte_count + 5);
        for offset in (1..line.len()).step_by(2) {
            record.push(decode_hex_byte(&line[offset..offset + 2], line_number)?);
        }
        if record.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) != 0 {
            return Err(FirmwareError::ChecksumMismatch { line: line_number });
        }

        let address = u16::from_be_bytes([record[1], record[2]]) as u32;
        let record_type = record[3];
        let payload = &record[4..4 + byte_count];
        saw_record = true;

        match record_type {
            0x00 => {
                let absolute_start = base_address
                    .checked_add(address)
                    .ok_or(FirmwareError::AddressOverflow { line: line_number })?;
                for (offset, value) in payload.iter().enumerate() {
                    let absolute = absolute_start
                        .checked_add(offset as u32)
                        .ok_or(FirmwareError::AddressOverflow { line: line_number })?;
                    if let Some(existing) = data.insert(absolute, *value) {
                        if existing != *value {
                            return Err(FirmwareError::ConflictingOverlap { address: absolute });
                        }
                    }
                }
            }
            0x01 => {
                if byte_count != 0 || address != 0 {
                    return Err(FirmwareError::InvalidRecord { line: line_number });
                }
                saw_eof = true;
            }
            0x02 => {
                if byte_count != 2 || address != 0 {
                    return Err(FirmwareError::InvalidRecord { line: line_number });
                }
                base_address = u16::from_be_bytes([payload[0], payload[1]]) as u32 * 16;
            }
            0x04 => {
                if byte_count != 2 || address != 0 {
                    return Err(FirmwareError::InvalidRecord { line: line_number });
                }
                base_address = u16::from_be_bytes([payload[0], payload[1]]) as u32 * 65_536;
            }
            0x03 => {
                if byte_count != 4 || address != 0 {
                    return Err(FirmwareError::InvalidRecord { line: line_number });
                }
                let cs = u16::from_be_bytes([payload[0], payload[1]]) as u32;
                let ip = u16::from_be_bytes([payload[2], payload[3]]) as u32;
                start_address = Some((cs << 4) + ip);
            }
            0x05 => {
                if byte_count != 4 || address != 0 {
                    return Err(FirmwareError::InvalidRecord { line: line_number });
                }
                start_address = Some(u32::from_be_bytes([
                    payload[0], payload[1], payload[2], payload[3],
                ]));
            }
            other => {
                return Err(FirmwareError::UnsupportedRecordType {
                    line: line_number,
                    record_type: other,
                });
            }
        }
    }

    if !saw_record || !saw_eof {
        return Err(FirmwareError::MissingEof);
    }
    Ok(IntelHexImage {
        data,
        start_address,
    })
}

/// A bounded binary-image comparison. The differing-byte count always covers
/// the complete inputs, even when the returned region list is truncated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoundedImageDiff {
    pub ranges: Vec<ByteRangeDiff>,
    pub differing_bytes: usize,
    pub truncated_regions: bool,
}

/// Return at most max_regions contiguous changed regions without allocating an
/// unbounded result for alternating-byte inputs. The end offset is exclusive.
pub fn diff_images_bounded(
    before: &[u8],
    after: &[u8],
    max_regions: usize,
) -> BoundedImageDiff {
    let max_len = before.len().max(after.len());
    let mut ranges = Vec::with_capacity(max_regions.min(max_len));
    let mut differing_bytes = 0;
    let mut truncated_regions = false;
    let mut start = None;

    for index in 0..max_len {
        let differs = before.get(index) != after.get(index);
        if differs {
            differing_bytes += 1;
        }
        match (start, differs) {
            (None, true) => start = Some(index),
            (Some(begin), false) => {
                if ranges.len() < max_regions {
                    ranges.push(make_diff(before, after, begin, index));
                } else {
                    truncated_regions = true;
                }
                start = None;
            }
            _ => {}
        }
    }
    if let Some(begin) = start {
        if ranges.len() < max_regions {
            ranges.push(make_diff(before, after, begin, max_len));
        } else {
            truncated_regions = true;
        }
    }

    BoundedImageDiff {
        ranges,
        differing_bytes,
        truncated_regions,
    }
}

/// Return all contiguous changed regions. Prefer diff_images_bounded for
/// untrusted or user-supplied images.
pub fn diff_images(before: &[u8], after: &[u8]) -> Vec<ByteRangeDiff> {
    diff_images_bounded(before, after, usize::MAX).ranges
}

fn make_diff(before: &[u8], after: &[u8], start: usize, end: usize) -> ByteRangeDiff {
    ByteRangeDiff {
        start,
        end,
        before: before.get(start..end).unwrap_or(&[]).to_vec(),
        after: after.get(start..end).unwrap_or(&[]).to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_intel_hex_data_and_eof() {
        let input = ":10010000214601360121470136007EFE09D2190140\n:00000001FF";
        let image = parse_intel_hex(input).unwrap();
        assert_eq!(image.data.len(), 16);
        assert_eq!(image.data.get(&0x0100), Some(&0x21));
        assert_eq!(image.data.get(&0x010F), Some(&0x01));
    }

    #[test]
    fn rejects_non_ascii_record_without_panicking() {
        let input = ":0١0000001FF";
        assert_eq!(
            parse_intel_hex(input),
            Err(FirmwareError::InvalidRecord { line: 1 })
        );
    }

    #[test]
    fn rejects_bad_checksum() {
        let input = ":10010000214601360121470136007EFE09D2190141\n:00000001FF";
        assert_eq!(
            parse_intel_hex(input),
            Err(FirmwareError::ChecksumMismatch { line: 1 })
        );
    }

    #[test]
    fn rejects_nonzero_address_on_extended_address_record() {
        let input = ":020001020000FB\n:00000001FF";
        assert_eq!(
            parse_intel_hex(input),
            Err(FirmwareError::InvalidRecord { line: 1 })
        );
    }

    #[test]
    fn requires_eof_record() {
        assert_eq!(
            parse_intel_hex(":0100000001FE"),
            Err(FirmwareError::MissingEof)
        );
    }

    #[test]
    fn bounds_region_count_but_counts_all_differing_bytes() {
        let before = vec![0; 100];
        let after: Vec<u8> = (0..100).map(|index| (index % 2) as u8).collect();
        let diff = diff_images_bounded(&before, &after, 7);
        assert_eq!(diff.ranges.len(), 7);
        assert_eq!(diff.differing_bytes, 50);
        assert!(diff.truncated_regions);
    }

    #[test]
    fn bounded_diff_reports_no_truncation_when_region_count_fits() {
        let diff = diff_images_bounded(&[1, 2, 3], &[1, 9, 3], 1);
        assert_eq!(diff.ranges.len(), 1);
        assert_eq!(diff.differing_bytes, 1);
        assert!(!diff.truncated_regions);
    }

    #[test]
    fn computes_contiguous_binary_differences() {
        let ranges = diff_images(&[1, 2, 3, 4], &[1, 9, 8, 4, 5]);
        assert_eq!(ranges.len(), 2);
        assert_eq!((ranges[0].start, ranges[0].end), (1, 3));
        assert_eq!(ranges[0].before, vec![2, 3]);
        assert_eq!(ranges[0].after, vec![9, 8]);
        assert_eq!((ranges[1].start, ranges[1].end), (4, 5));
        assert!(ranges[1].before.is_empty());
        assert_eq!(ranges[1].after, vec![5]);
    }
}
