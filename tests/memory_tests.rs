use gameboy::models::memory::MemoryBus;

// --------------------------------------------------
// Init memory
// --------------------------------------------------

#[test]
fn check_init_memory() {
    let mut mem = MemoryBus::new();

    mem.write_byte(0xFF00, 0x12);

    assert_eq!(mem.read_byte(0xFF00), 0x12);

    //if init with 0
    assert_eq!(mem.read_byte(0x0000), 0x00);
}

#[test]
fn check_read_word() {
    let mut mem = MemoryBus::new();

    mem.write_byte(0xC000, 0x34);
    mem.write_byte(0xC001, 0x12);

    assert_eq!(mem.read_word(0xC000), 0x1234);
}

#[test]
fn check_write_word() {
    let mut mem = MemoryBus::new();

    mem.write_word(0xC000, 0xABCD);

    assert_eq!(mem.read_byte(0xC000), 0xCD);
    assert_eq!(mem.read_byte(0xC001), 0xAB);
}

#[test]
fn check_word_round_trip() {
    let mut mem = MemoryBus::new();

    mem.write_word(0xC100, 0x5678);

    assert_eq!(mem.read_word(0xC100), 0x5678);
}

#[test]
fn check_word_address_wrapping() {
    let mut mem = MemoryBus::new();

    mem.write_word(0xFFFF, 0x1234);

    assert_eq!(mem.read_byte(0xFFFF), 0x34);
    assert_eq!(mem.read_byte(0x0000), 0x12);
    assert_eq!(mem.read_word(0xFFFF), 0x1234);
}