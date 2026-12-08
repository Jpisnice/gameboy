
use gameboy::models::cpu::{CPU, Flag};

// --------------------------------------------------
// Register tests
// --------------------------------------------------

#[test]
fn check_registers() {
    let mut cpu = CPU::new();

    assert_eq!(cpu.get_b(), 0x00);
    assert_eq!(cpu.get_c(), 0x00);

    cpu.set_b(0x12);
    cpu.set_c(0x32);

    assert_eq!(cpu.get_b(), 0x12);
    assert_eq!(cpu.get_c(), 0x32);
}

// --------------------------------------------------
// Flag tests
// --------------------------------------------------

#[test]
fn check_flags() {
    let mut cpu = CPU::new();

    assert!(!cpu.get_flag(Flag::HalfCarry));

    cpu.set_flag(Flag::HalfCarry);
    assert!(cpu.get_flag(Flag::HalfCarry));

    cpu.clear_flag(Flag::HalfCarry);
    assert!(!cpu.get_flag(Flag::HalfCarry));

    cpu.toggle_flag(Flag::HalfCarry);
    assert!(cpu.get_flag(Flag::HalfCarry));

    cpu.toggle_flag(Flag::HalfCarry);
    assert!(!cpu.get_flag(Flag::HalfCarry));
}

// --------------------------------------------------
// 8-bit arithmetic tests
// --------------------------------------------------

#[test]
fn check_add_adc_sub_sbc() {
    let mut cpu = CPU::new();

    // ADD: 0 + 2 = 2
    cpu.add(2);
    assert_eq!(cpu.get_a(), 2);

    // ADC: 2 + 12 = 14 (no incoming carry)
    cpu.adc(12);
    assert_eq!(cpu.get_a(), 14);

    // SUB: 14 - 2 = 12
    cpu.sub(2);
    assert_eq!(cpu.get_a(), 12);

    // SBC: 12 - 14 = 254 (no incoming borrow)
    cpu.sbc(14);
    assert_eq!(cpu.get_a(), 254);
}

#[test]
fn check_add_overflow() {
    let mut cpu = CPU::new();

    cpu.set_a(0xFF);
    cpu.add(0x01);

    assert_eq!(cpu.get_a(), 0x00);
    assert!(cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(cpu.get_flag(Flag::Carry));
    assert!(!cpu.get_flag(Flag::Negative));
}

// --------------------------------------------------
// Logical instruction tests
// --------------------------------------------------

#[test]
fn check_and() {
    let mut cpu = CPU::new();

    cpu.set_a(0b1100_1010);
    cpu.and(0b1010_0110);

    assert_eq!(cpu.get_a(), 0b1000_0010);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(!cpu.get_flag(Flag::Negative));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
}

#[test]
fn check_or() {
    let mut cpu = CPU::new();

    cpu.set_a(0b0000_0001);
    cpu.or(0b0000_1010);

    assert_eq!(cpu.get_a(), 0b0000_1011);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(!cpu.get_flag(Flag::Negative));
    assert!(!cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
}

#[test]
fn check_xor() {
    let mut cpu = CPU::new();

    cpu.set_a(0b1100_1010);
    cpu.xor(0b1010_0110);

    assert_eq!(cpu.get_a(), 0b0110_1100);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(!cpu.get_flag(Flag::Negative));
    assert!(!cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
}

#[test]
fn check_logical_zero_result() {
    let mut cpu = CPU::new();

    cpu.set_a(0xAA);
    cpu.xor(0xAA);

    assert_eq!(cpu.get_a(), 0x00);
    assert!(cpu.get_flag(Flag::Zero));
}

// --------------------------------------------------
// 8-bit INC / DEC tests
// --------------------------------------------------

#[test]
fn check_inc() {
    let mut cpu = CPU::new();

    // Normal increment
    let result = cpu.inc(0x05);
    assert_eq!(result, 0x06);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(!cpu.get_flag(Flag::Negative));
    assert!(!cpu.get_flag(Flag::HalfCarry));

    // Half-carry: F -> 0
    let result = cpu.inc(0x0F);
    assert_eq!(result, 0x10);

    assert!(cpu.get_flag(Flag::HalfCarry));

    // Overflow: FF -> 00
    let result = cpu.inc(0xFF);
    assert_eq!(result, 0x00);

    assert!(cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Negative));
}

#[test]
fn check_dec() {
    let mut cpu = CPU::new();

    // Normal decrement
    let result = cpu.dec(0x05);
    assert_eq!(result, 0x04);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::Negative));
    assert!(!cpu.get_flag(Flag::HalfCarry));

    // Half-borrow: 10 -> 0F
    let result = cpu.dec(0x10);
    assert_eq!(result, 0x0F);

    assert!(cpu.get_flag(Flag::HalfCarry));

    // Underflow: 00 -> FF
    let result = cpu.dec(0x00);
    assert_eq!(result, 0xFF);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::Negative));
    assert!(cpu.get_flag(Flag::HalfCarry));
}

// --------------------------------------------------
// 16-bit ADD HL tests
// --------------------------------------------------

#[test]
fn check_add_hl() {
    let mut cpu = CPU::new();

    // HL = 1234, rr = 0001
    cpu.set_h(0x12);
    cpu.set_l(0x34);

    cpu.add_hl(0x0001);

    assert_eq!(cpu.get_h(), 0x12);
    assert_eq!(cpu.get_l(), 0x35);

    assert!(!cpu.get_flag(Flag::Negative));
    assert!(!cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
}

#[test]
fn check_add_hl_half_carry() {
    let mut cpu = CPU::new();

    // 0FFF + 0001 = 1000
    cpu.set_h(0x0F);
    cpu.set_l(0xFF);

    cpu.add_hl(0x0001);

    assert_eq!(cpu.get_h(), 0x10);
    assert_eq!(cpu.get_l(), 0x00);

    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
}

#[test]
fn check_add_hl_full_carry() {
    let mut cpu = CPU::new();

    // FFFF + 0001 = 0000 (16-bit wrapping)
    cpu.set_h(0xFF);
    cpu.set_l(0xFF);

    // ADD HL preserves the previous Z flag.
    cpu.set_flag(Flag::Zero);

    cpu.add_hl(0x0001);

    assert_eq!(cpu.get_h(), 0x00);
    assert_eq!(cpu.get_l(), 0x00);

    assert!(cpu.get_flag(Flag::Zero));
    assert!(!cpu.get_flag(Flag::Negative));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(cpu.get_flag(Flag::Carry));
}
