//! #91 C2: the Bus hands 0000-7FFF and A000-BFFF to the cartridge, and OAM
//! DMA reads its source through the cartridge too (docs/tasks/MBC1.md,
//! "Proposed architecture"). Written ahead of implementation. A second,
//! identically driven `Cartridge` is the reference, so these tests check the
//! routing only; the mapper itself is tested in memory::cartridge::tests.

use super::{Bus, Cartridge};

const OAM: u16 = 0xFE00;
const OAM_LEN: u16 = 0xA0;

/// MBC1 cartridge whose bytes differ between banks; header otherwise zero.
fn image(cartridge_type: u8, rom_code: u8, ram_code: u8) -> Vec<u8> {
    let mut rom: Vec<u8> = (0..0x8000usize << rom_code)
        .map(|index| ((index / 0x4000) as u8).wrapping_mul(0x9D) ^ index as u8)
        .collect();
    rom[0x0100..0x0150].fill(0);
    rom[0x0147] = cartridge_type;
    rom[0x0148] = rom_code;
    rom[0x0149] = ram_code;
    let sum: i32 = rom[0x0134..=0x014C]
        .iter()
        .map(|&byte| i32::from(byte))
        .sum();
    rom[0x014D] = (-sum - 25).rem_euclid(256) as u8;
    rom
}

fn pair(rom: &[u8]) -> (Bus, Cartridge) {
    (
        Bus::new(Cartridge::from_bytes(rom).unwrap()),
        Cartridge::from_bytes(rom).unwrap(),
    )
}

fn cartridge_addresses() -> impl Iterator<Item = u16> {
    (0x0000..=0x7FFF).chain(0xA000..=0xBFFF)
}

fn assert_bus_matches(bus: &Bus, reference: &Cartridge, context: &str) {
    for addr in cartridge_addresses() {
        assert_eq!(
            bus.read(addr),
            reference.read(addr),
            "{context}, {addr:#06X}"
        );
    }
}

#[test]
fn the_bus_routes_register_writes_ram_and_banked_rom_to_the_cartridge() {
    let rom = image(0x03, 0x01, 0x03); // 64 KiB ROM, 32 KiB RAM, battery.
    let (mut bus, mut reference) = pair(&rom);
    assert_bus_matches(&bus, &reference, "at start");
    assert_eq!(bus.read(0x4000), rom[0x4000], "bank 1 at start");

    let writes: [(u16, u8); 9] = [
        (0x2000, 0x03), // BANK1 = 3
        (0x0000, 0x0A), // RAM on
        (0xA000, 0x5A),
        (0xBFFF, 0xA5),
        (0x6000, 0x01), // mode 1
        (0x4000, 0x02), // RAM bank 2
        (0xA000, 0x66),
        (0x3FFF, 0x00), // BANK1 = 0 acts as 1
        (0x1FFF, 0x00), // RAM off
    ];
    for (step, (addr, value)) in writes.into_iter().enumerate() {
        bus.write(addr, value);
        reference.write(addr, value);
        assert_bus_matches(&bus, &reference, &format!("after write {step}"));
    }
    // Spot checks that the reference really moved.
    bus.write(0x0000, 0x0A);
    assert_eq!(bus.read(0xA000), 0x66, "RAM bank 2");
    bus.write(0x4000, 0x00);
    assert_eq!(bus.read(0xA000), 0x5A, "RAM bank 0");
    assert_eq!(bus.read(0xBFFF), 0xA5, "RAM bank 0");
    bus.write(0x2000, 0x03);
    assert_eq!(bus.read(0x4000), rom[0x3 * 0x4000], "ROM bank 3");
}

#[test]
fn a_rom_only_cartridge_keeps_a000_bfff_unmapped_through_the_bus() {
    let mut rom = vec![0; 0x8000];
    rom[0x014D] = 0xE7;
    let mut bus = Bus::new(Cartridge::from_bytes(&rom).unwrap());
    bus.write(0x0000, 0x0A);
    for addr in [0xA000, 0xB123, 0xBFFF] {
        bus.write(addr, 0x5A);
        assert_eq!(bus.read(addr), 0xFF, "{addr:#06X}");
    }
}

/// Bus with the LCD off, so PPU mode locks cannot interfere with OAM.
fn lcd_off(bus: &mut Bus) {
    bus.write(0xFF40, 0x11);
}

fn dma(bus: &mut Bus, page: u8) -> Vec<u8> {
    bus.write(0xFF46, page);
    for _ in 0..162 {
        bus.advance_mcycle();
    }
    (OAM..OAM + OAM_LEN).map(|addr| bus.read(addr)).collect()
}

#[test]
fn oam_dma_copies_cartridge_ram_and_the_selected_rom_bank() {
    let rom = image(0x03, 0x02, 0x02); // 128 KiB ROM, 8 KiB RAM.
    let (mut bus, _) = pair(&rom);
    lcd_off(&mut bus);

    // Disabled RAM reads FF for DMA as for the CPU.
    assert_eq!(dma(&mut bus, 0xA0), vec![0xFF; 160], "RAM disabled");

    bus.write(0x0000, 0x0A);
    let ram: Vec<u8> = (0..OAM_LEN).map(|index| (index as u8) ^ 0xC3).collect();
    for (index, &value) in ram.iter().enumerate() {
        bus.write(0xBF00 + index as u16, value);
    }
    assert_eq!(dma(&mut bus, 0xBF), ram, "from enabled RAM at BF00");

    bus.write(0x2000, 0x05);
    let bank5: Vec<u8> = rom[5 * 0x4000 + 0x1200..][..160].to_vec();
    assert_eq!(dma(&mut bus, 0x52), bank5, "from ROM bank 5 at 5200");
    let bank0: Vec<u8> = rom[0x1200..][..160].to_vec();
    assert_eq!(dma(&mut bus, 0x12), bank0, "from ROM bank 0 at 1200");
}

/// #95 G1: MBC3 goes through the same routing. Bank 40 is unreachable on
/// MBC1, and an unmapped select byte reads FF for DMA as for the CPU.
#[test]
fn the_bus_and_oam_dma_route_an_mbc3_cartridge() {
    let rom = image(0x13, 0x06, 0x03); // 2 MiB ROM, 32 KiB RAM, battery.
    let (mut bus, mut reference) = pair(&rom);
    lcd_off(&mut bus);
    let writes: [(u16, u8); 10] = [
        (0x2000, 0x40), // ROM bank 40
        (0x0000, 0x0A), // RAM on
        (0x4000, 0x02), // RAM bank 2
        (0xA000, 0x66),
        (0x4000, 0x08), // a clock register: unmapped without a clock
        (0xA000, 0x77), // lost
        (0x4000, 0x02),
        (0x6000, 0x00), // latch sequence: no effect
        (0x6000, 0x01),
        (0x3FFF, 0x00), // 0 acts as 1
    ];
    for (step, (addr, value)) in writes.into_iter().enumerate() {
        bus.write(addr, value);
        reference.write(addr, value);
        assert_bus_matches(&bus, &reference, &format!("after write {step}"));
    }
    assert_eq!(bus.read(0xA000), 0x66, "RAM bank 2");
    assert_eq!(bus.cartridge().ram_writes(), 1, "only the mapped write");

    bus.write(0x2000, 0x40);
    assert_eq!(bus.read(0x4000), rom[0x40 * 0x4000], "ROM bank 40");
    let bank40: Vec<u8> = rom[0x40 * 0x4000 + 0x1200..][..160].to_vec();
    assert_eq!(dma(&mut bus, 0x52), bank40, "DMA from ROM bank 40");

    let ram: Vec<u8> = (0..OAM_LEN).map(|index| (index as u8) ^ 0x96).collect();
    for (index, &value) in ram.iter().enumerate() {
        bus.write(0xA000 + index as u16, value);
    }
    assert_eq!(dma(&mut bus, 0xA0), ram, "DMA from RAM bank 2");
    bus.write(0x4000, 0x0C);
    assert_eq!(dma(&mut bus, 0xA0), vec![0xFF; 160], "DMA from select 0C");
    assert_eq!(
        bus.cartridge().ram_writes(),
        1 + 160,
        "DMA reads not counted"
    );
}

/// #96 G2: MBC5 through the Bus and OAM DMA, including bank bit 8 and the
/// sixteenth RAM bank (docs/tasks/MAPPERS.md, G2 test contract).
#[test]
fn the_bus_and_oam_dma_route_an_mbc5_cartridge() {
    // 8 MiB ROM, 128 KiB RAM, battery. `image` repeats every 256 banks, so
    // the upper half is inverted to tell bank 1FF from bank FF.
    let mut rom = image(0x1B, 0x08, 0x04);
    for byte in &mut rom[0x100 * 0x4000..] {
        *byte = !*byte;
    }
    let (mut bus, mut reference) = pair(&rom);
    lcd_off(&mut bus);
    let writes: [(u16, u8); 11] = [
        (0x2000, 0xFF), // ROMB0
        (0x3000, 0x01), // ROMB1: bank 1FF
        (0x0000, 0x0A), // RAM on
        (0x4000, 0x0F), // RAM bank 15
        (0xA000, 0x66),
        (0x0000, 0x8A), // decision 4: off
        (0xA000, 0x77), // lost
        (0x0000, 0x0A),
        (0x6000, 0x01), // nothing
        (0x2000, 0x00), // bank 100
        (0x3000, 0x00), // bank 0, selectable
    ];
    for (step, (addr, value)) in writes.into_iter().enumerate() {
        bus.write(addr, value);
        reference.write(addr, value);
        assert_bus_matches(&bus, &reference, &format!("after write {step}"));
    }
    assert_eq!(bus.read(0xA000), 0x66, "RAM bank 15");
    assert_eq!(bus.read(0x4123), rom[0x0123], "ROM bank 0 at 4000-7FFF");
    assert_eq!(bus.cartridge().ram_writes(), 1, "only the mapped write");

    bus.write(0x2000, 0xFF);
    bus.write(0x3000, 0x01);
    let bank1ff: Vec<u8> = rom[0x1FF * 0x4000 + 0x1200..][..160].to_vec();
    assert_ne!(bank1ff, rom[0xFF * 0x4000 + 0x1200..][..160].to_vec());
    assert_eq!(dma(&mut bus, 0x52), bank1ff, "DMA from ROM bank 1FF");
    bus.write(0x2000, 0x00);
    bus.write(0x3000, 0x00);
    let bank0: Vec<u8> = rom[0x3F00..][..160].to_vec();
    assert_eq!(dma(&mut bus, 0x7F), bank0, "DMA from ROM bank 0 at 7F00");

    let ram: Vec<u8> = (0..OAM_LEN).map(|index| (index as u8) ^ 0x96).collect();
    for (index, &value) in ram.iter().enumerate() {
        bus.write(0xBF00 + index as u16, value);
    }
    assert_eq!(dma(&mut bus, 0xBF), ram, "DMA from RAM bank 15");
    bus.write(0x0000, 0x00);
    assert_eq!(
        dma(&mut bus, 0xBF),
        vec![0xFF; 160],
        "DMA from disabled RAM"
    );
    assert_eq!(
        bus.cartridge().ram_writes(),
        1 + 160,
        "DMA reads not counted"
    );
    assert_eq!(
        &bus.cartridge().ram()[15 * 0x2000 + 0x1F00..][..160],
        &ram[..]
    );
}

/// #98 G4: the Bus advances the cartridge's clock once per M-cycle, and OAM
/// DMA from A000-BFFF reads a selected clock register's latched value
/// (docs/tasks/MAPPERS.md, G4 test contract).
#[test]
fn the_bus_ticks_the_clock_once_per_m_cycle_and_dma_reads_a_clock_register() {
    let rom = image(0x10, 0x01, 0x03); // MBC3+TIMER+RAM+BATTERY, 32 KiB RAM.
    let mut bus = Bus::new(Cartridge::from_bytes(&rom).unwrap());
    lcd_off(&mut bus);
    bus.write(0x0000, 0x0A);
    bus.write(0x4000, 0x08); // seconds
    bus.write(0xA000, 0x00); // restarts the second
    let latch = |bus: &mut Bus| {
        bus.write(0x6000, 0x00);
        bus.write(0x6000, 0x01);
    };
    for _ in 0..(1 << 20) - 1 {
        bus.advance_mcycle();
    }
    latch(&mut bus);
    assert_eq!(bus.read(0xA000), 0x00, "one M-cycle short of a second");
    bus.advance_mcycle();
    latch(&mut bus);
    assert_eq!(bus.read(0xA000), 0x01, "2^20 Bus M-cycles");

    bus.write(0x4000, 0x09); // minutes
    bus.write(0xBFFF, 0x2D);
    latch(&mut bus);
    assert_eq!(bus.read(0xB000), 0x2D);
    let writes = bus.cartridge().ram_writes();
    assert_eq!(
        dma(&mut bus, 0xA0),
        vec![0x2D; 160],
        "DMA from a clock register"
    );
    assert_eq!(
        bus.cartridge().ram_writes(),
        writes,
        "DMA reads not counted"
    );

    // RAM bank 1 is still RAM.
    bus.write(0x4000, 0x01);
    bus.write(0xA000, 0x5A);
    assert_eq!(bus.cartridge().ram()[0x2000], 0x5A);
}

/// #92 C3: the Bus lends its cartridge out read-only, for the frontend's
/// saves; CPU reads and OAM DMA reads are not RAM writes.
#[test]
fn the_bus_exposes_its_cartridge_and_only_ram_writes_count() {
    let rom = image(0x03, 0x01, 0x02); // 64 KiB ROM, 8 KiB RAM, battery.
    let mut bus = Bus::new(Cartridge::from_bytes(&rom).unwrap());
    lcd_off(&mut bus);
    assert!(bus.cartridge().has_battery());
    assert_eq!(bus.cartridge().ram_writes(), 0);

    bus.write(0xA000, 0x11); // RAM still disabled.
    bus.write(0x0000, 0x0A);
    bus.write(0x2000, 0x02);
    assert_eq!(
        bus.cartridge().ram_writes(),
        0,
        "disabled and register writes"
    );

    for (index, value) in [0x5A, 0xA5, 0x3C].into_iter().enumerate() {
        bus.write(0xB000 + index as u16, value);
    }
    assert_eq!(bus.cartridge().ram_writes(), 3);
    assert_eq!(&bus.cartridge().ram()[0x1000..0x1003], &[0x5A, 0xA5, 0x3C]);

    bus.read(0xB000);
    dma(&mut bus, 0xB0);
    dma(&mut bus, 0x40);
    assert_eq!(bus.cartridge().ram_writes(), 3, "CPU and DMA reads");
    assert_eq!(bus.cartridge().rom(), rom.as_slice());
}
