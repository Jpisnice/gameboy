use gameboy::models::memory::MemoryBus;

// --------------------------------------------------
// Init memory
// --------------------------------------------------

#[test]
fn check_init_memory() {
    let mut mem = MemoryBus::new();

    mem.write_byte(0xFF00, 0x12 );

    assert_eq!(mem.read_byte(0xFF00),0x12);

    //if init with 0
    assert_eq!(mem.read_byte(0x0000),0x00);

}
