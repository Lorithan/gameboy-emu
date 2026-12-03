//! #102 G4b: the clock save footer codec (decision 3). Written ahead of
//! implementation. The layout is the one BGB and VBA-M write and mGBA reads:
//! five live registers (S, M, H, DL, DH) and then five latched ones, each a
//! little-endian u32, then the UNIX time of the save as a little-endian u64.
//! A 44-byte footer has a 32-bit timestamp. Checked against mGBA 134f589
//! (`struct GBMBCRTCSaveBuffer`, include/mgba/internal/gb/mbc.h; it reads
//! files 4 bytes short) and VBA-M f513a53 (`struct mapperMBC3`,
//! src/core/gb/gbMemory.h, saved with a -4 tolerance in src/core/gb/gb.cpp).
//! The expected bytes below are written out by hand.

use super::mbc1::Random;
use crate::memory::{ClockFooter, ClockRegisters, ClockState};

fn regs([seconds, minutes, hours, days_low, days_high]: [u8; 5]) -> ClockRegisters {
    ClockRegisters {
        seconds,
        minutes,
        hours,
        days_low,
        days_high,
    }
}

fn footer(live: [u8; 5], latched: [u8; 5], timestamp: u64) -> ClockFooter {
    ClockFooter {
        state: ClockState {
            live: regs(live),
            latched: regs(latched),
        },
        timestamp,
    }
}

/// live 01 02 03 04 C1, latched 05 06 07 08 40, 2025-01-01T00:00:00Z.
fn example() -> ClockFooter {
    footer(
        [0x01, 0x02, 0x03, 0x04, 0xC1],
        [0x05, 0x06, 0x07, 0x08, 0x40],
        1_735_689_600, // 0x6774_8580
    )
}

#[rustfmt::skip]
const EXAMPLE_BYTES: [u8; 48] = [
    0x01, 0, 0, 0,  0x02, 0, 0, 0,  0x03, 0, 0, 0,  0x04, 0, 0, 0,  0xC1, 0, 0, 0,
    0x05, 0, 0, 0,  0x06, 0, 0, 0,  0x07, 0, 0, 0,  0x08, 0, 0, 0,  0x40, 0, 0, 0,
    0x80, 0x85, 0x74, 0x67, 0, 0, 0, 0,
];

#[test]
fn the_lengths_are_48_and_44() {
    assert_eq!(ClockFooter::LEN, 48);
    assert_eq!(ClockFooter::LEGACY_LEN, 44);
}

#[test]
fn a_footer_encodes_to_the_shared_layout() {
    assert_eq!(example().to_bytes(), EXAMPLE_BYTES);

    // A timestamp using all eight bytes.
    let mut wide = example();
    wide.timestamp = 0x0102_0304_0506_0708;
    let bytes = wide.to_bytes();
    assert_eq!(
        bytes[40..],
        [0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]
    );
    assert_eq!(bytes[..40], EXAMPLE_BYTES[..40]);
}

#[test]
fn a_48_byte_footer_decodes() {
    assert_eq!(ClockFooter::from_bytes(&EXAMPLE_BYTES), Some(example()));

    let mut bytes = EXAMPLE_BYTES;
    bytes[40..].copy_from_slice(&[0x08, 0x07, 0x06, 0x05, 0x04, 0x03, 0x02, 0x01]);
    assert_eq!(
        ClockFooter::from_bytes(&bytes).map(|f| f.timestamp),
        Some(0x0102_0304_0506_0708)
    );
}

#[test]
fn a_44_byte_footer_has_a_32_bit_timestamp() {
    assert_eq!(
        ClockFooter::from_bytes(&EXAMPLE_BYTES[..44]),
        Some(example())
    );

    let mut bytes = [0u8; 44];
    bytes[40..].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
    assert_eq!(
        ClockFooter::from_bytes(&bytes).map(|f| f.timestamp),
        Some(0xFFFF_FFFF),
        "unsigned, not sign-extended"
    );
}

#[test]
fn other_lengths_are_refused() {
    for length in [0, 1, 4, 40, 43, 45, 46, 47, 49, 52, 88, 92, 96] {
        let bytes = vec![0u8; length];
        assert_eq!(ClockFooter::from_bytes(&bytes), None, "{length} bytes");
    }
}

#[test]
fn decoding_keeps_the_low_byte_of_each_field_unmasked() {
    // VBA-M keeps the whole day count in its days field, so upper bytes can be
    // set. The codec takes the low byte as it is; `load_clock` masks.
    let mut bytes = [0u8; 48];
    let fields: [u32; 10] = [
        0xFFFF_FF3B, // S 3B
        0x0000_00FF, // M FF, not masked here
        0x1234_5617, // H 17
        0x0000_01C8, // DL C8 (VBA-M's 9-bit day 456)
        0x0000_00C1, // DH C1
        0x0000_0100, // latched S 00
        0x0000_0001,
        0x8000_0002,
        0x0000_FF03,
        0x0000_0041,
    ];
    for (index, field) in fields.iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&field.to_le_bytes());
    }
    assert_eq!(
        ClockFooter::from_bytes(&bytes),
        Some(footer(
            [0x3B, 0xFF, 0x17, 0xC8, 0xC1],
            [0x00, 0x01, 0x02, 0x03, 0x41],
            0
        ))
    );
}

#[test]
fn random_footers_round_trip_with_zero_upper_bytes() {
    let mut random = Random(0xA409_3822_299F_31D0);
    for case in 0..500 {
        let mut values = [0u8; 10];
        for value in &mut values {
            *value = random.next() as u8;
        }
        let timestamp = match random.below(3) {
            0 => random.next(),
            1 => random.below(1 << 32),
            _ => u64::MAX - random.below(4),
        };
        let original = footer(
            values[..5].try_into().unwrap(),
            values[5..].try_into().unwrap(),
            timestamp,
        );
        let bytes = original.to_bytes();
        assert_eq!(
            ClockFooter::from_bytes(&bytes),
            Some(original),
            "case {case}"
        );
        for (index, &value) in values.iter().enumerate() {
            assert_eq!(
                bytes[index * 4..index * 4 + 4],
                [value, 0, 0, 0],
                "case {case}, field {index}"
            );
        }
        assert_eq!(bytes[40..], timestamp.to_le_bytes(), "case {case}");
        if timestamp < 1 << 32 {
            assert_eq!(
                ClockFooter::from_bytes(&bytes[..44]),
                Some(original),
                "case {case}: 44 bytes"
            );
        }
    }
}
