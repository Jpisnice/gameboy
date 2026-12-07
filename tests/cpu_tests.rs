use gameboy::models::cpu::{CPU, Flag};

#[test]
fn check_get_b() {
    let mut c = CPU::new();

    assert_eq!(c.get_b(), 0x00);

    c.set_b(0x12);
    assert_eq!(c.get_b(), 0x12);
}

#[test]
fn check_get_c() {
    let mut c = CPU::new();

    assert_eq!(c.get_c(), 0x00);

    c.set_c(0x32);
    assert_eq!(c.get_c(), 0x32);
}

#[test]
fn check_flags() {
    let mut c = CPU::new();

    assert_eq!(c.get_flag(Flag::HalfCarry), false);
    c.set_flag(Flag::HalfCarry);
    assert_eq!(c.get_flag(Flag::HalfCarry), true);
    c.clear_flag(Flag::HalfCarry);
    assert_eq!(c.get_flag(Flag::HalfCarry), false);
    c.toggle_flag(Flag::HalfCarry);
    assert_eq!(c.get_flag(Flag::HalfCarry), true);
    c.toggle_flag(Flag::HalfCarry);
    assert_eq!(c.get_flag(Flag::HalfCarry), false);
}

#[test]
fn check_arithmetic() {
    let mut c = CPU::new();

    c.add(2 as u8);
    assert_eq!(c.get_a(), 2 as u8);
    c.adc(12 as u8);
    assert_eq!(c.get_a(), 14 as u8);

    c.sub(2 as u8);
    assert_eq!(c.get_a(), 12 as u8);

    c.sbc(14 as u8);
    assert_eq!(c.get_a(), 254 as u8);
}

#[test]
fn check_logical() {
     let mut c = CPU::new();

     c.set_a(0x01); // a = 0001
     c.and(0x01);   // 0001 and 0001 = 0001
     assert_eq!(c.get_a(),0x01);

     c.or(10 as u8); // 0001 or 1010 = 1011
     assert_eq!(c.get_a(),0b1011);
     
}
