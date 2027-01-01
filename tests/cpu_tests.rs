use gameboy::models::cpu::{CPU, Flag, Register, RegisterPair};
use gameboy::models::memory::MemoryBus;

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

fn set_all_flags(cpu: &mut CPU) {
    cpu.set_flag(Flag::Zero);
    cpu.set_flag(Flag::Negative);
    cpu.set_flag(Flag::HalfCarry);
    cpu.set_flag(Flag::Carry);
}

fn assert_all_flags_set(cpu: &CPU) {
    assert!(cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::Negative));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(cpu.get_flag(Flag::Carry));
}

// --------------------------------------------------
// ADD HL, rr
// --------------------------------------------------

#[test]
fn test_add_hl_normal() {
    let mut cpu = CPU::new();

    cpu.set_h(0x12);
    cpu.set_l(0x34);

    cpu.add_hl(0x0001);

    assert_eq!(cpu.get_h(), 0x12);
    assert_eq!(cpu.get_l(), 0x35);
}

#[test]
fn test_add_hl_half_carry() {
    let mut cpu = CPU::new();

    cpu.set_h(0x0F);
    cpu.set_l(0xFF);

    cpu.add_hl(0x0001);

    assert_eq!(cpu.get_h(), 0x10);
    assert_eq!(cpu.get_l(), 0x00);

    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
}

#[test]
fn test_add_hl_full_carry() {
    let mut cpu = CPU::new();

    cpu.set_h(0xFF);
    cpu.set_l(0xFF);

    // ADD HL, BC equivalent
    cpu.add_hl(0x0001);

    assert_eq!(cpu.get_h(), 0x00);
    assert_eq!(cpu.get_l(), 0x00);

    assert!(cpu.get_flag(Flag::Carry));
    assert!(cpu.get_flag(Flag::HalfCarry));
}

#[test]
fn test_add_hl_preserves_zero_flag() {
    let mut cpu = CPU::new();

    cpu.set_h(0x00);
    cpu.set_l(0x01);

    cpu.set_flag(Flag::Zero);

    cpu.add_hl(0x0001);

    assert!(cpu.get_flag(Flag::Zero));
    assert!(!cpu.get_flag(Flag::Negative));
}

// --------------------------------------------------
// INC rr
// --------------------------------------------------

#[test]
fn test_inc_bc() {
    let mut cpu = CPU::new();

    cpu.set_b(0x12);
    cpu.set_c(0xFF);

    cpu.inc_rr(RegisterPair::BC);

    assert_eq!(cpu.get_b(), 0x13);
    assert_eq!(cpu.get_c(), 0x00);
}

#[test]
fn test_inc_de_overflow() {
    let mut cpu = CPU::new();

    cpu.set_d(0xFF);
    cpu.set_e(0xFF);

    cpu.inc_rr(RegisterPair::DE);

    assert_eq!(cpu.get_d(), 0x00);
    assert_eq!(cpu.get_e(), 0x00);
}

#[test]
fn test_inc_hl() {
    let mut cpu = CPU::new();

    cpu.set_h(0x00);
    cpu.set_l(0x00);

    cpu.inc_rr(RegisterPair::HL);

    assert_eq!(cpu.get_h(), 0x00);
    assert_eq!(cpu.get_l(), 0x01);
}

#[test]
fn test_inc_sp_overflow() {
    let mut cpu = CPU::new();

    cpu.set_sp(0xFFFF);

    cpu.inc_rr(RegisterPair::SP);

    assert_eq!(cpu.get_sp(), 0x0000);
}

#[test]
fn test_inc_preserves_all_flags() {
    let mut cpu = CPU::new();

    cpu.set_b(0x12);
    cpu.set_c(0x34);

    set_all_flags(&mut cpu);

    cpu.inc_rr(RegisterPair::BC);

    assert_all_flags_set(&cpu);
}

// --------------------------------------------------
// DEC rr
// --------------------------------------------------

#[test]
fn test_dec_bc() {
    let mut cpu = CPU::new();

    cpu.set_b(0x12);
    cpu.set_c(0x00);

    cpu.dec_rr(RegisterPair::BC);

    assert_eq!(cpu.get_b(), 0x11);
    assert_eq!(cpu.get_c(), 0xFF);
}

#[test]
fn test_dec_de() {
    let mut cpu = CPU::new();

    cpu.set_d(0x12);
    cpu.set_e(0x34);

    cpu.dec_rr(RegisterPair::DE);

    assert_eq!(cpu.get_d(), 0x12);
    assert_eq!(cpu.get_e(), 0x33);
}

#[test]
fn test_dec_hl_underflow() {
    let mut cpu = CPU::new();

    cpu.set_h(0x00);
    cpu.set_l(0x00);

    cpu.dec_rr(RegisterPair::HL);

    assert_eq!(cpu.get_h(), 0xFF);
    assert_eq!(cpu.get_l(), 0xFF);
}

#[test]
fn test_dec_sp() {
    let mut cpu = CPU::new();

    cpu.set_sp(0x0000);

    cpu.dec_rr(RegisterPair::SP);

    assert_eq!(cpu.get_sp(), 0xFFFF);
}

#[test]
fn test_dec_preserves_all_flags() {
    let mut cpu = CPU::new();

    cpu.set_b(0x12);
    cpu.set_c(0x34);

    set_all_flags(&mut cpu);

    cpu.dec_rr(RegisterPair::BC);

    assert_all_flags_set(&cpu);
}

#[test]
fn test_ld_sp_hl() {
    let mut cpu = CPU::new();

    cpu.set_h(0x12);
    cpu.set_l(0x34);
    let val: u16 = ((cpu.get_h() as u16) << 8) | (cpu.get_l() as u16);

    cpu.ld_sp_hl();

    assert_eq!(cpu.get_sp(), val);
}

#[test]
fn check_ld_sp_hl() {
    let mut c = CPU::new();

    c.set_h(0x12);
    c.set_l(0x34);

    c.ld_sp_hl();

    assert_eq!(c.get_sp(), 0x1234);

    // HL should remain unchanged
    assert_eq!(c.get_h(), 0x12);
    assert_eq!(c.get_l(), 0x34);
}

#[test]
fn check_ld_sp_hl_max_value() {
    let mut c = CPU::new();

    c.set_h(0xFF);
    c.set_l(0xFF);

    c.ld_sp_hl();

    assert_eq!(c.get_sp(), 0xFFFF);
}

#[test]
fn check_ld_bc_d16() {
    let mut c = CPU::new();

    c.ld_rr_d16(RegisterPair::BC, 0x1234);

    assert_eq!(c.get_b(), 0x12);
    assert_eq!(c.get_c(), 0x34);
}

#[test]
fn check_ld_hl_d16() {
    let mut c = CPU::new();

    c.ld_rr_d16(RegisterPair::HL, 0xFFFF);

    assert_eq!(c.get_h(), 0xFF);
    assert_eq!(c.get_l(), 0xFF);
}

#[test]
fn check_ld_a16_sp() {
    let mut c = CPU::new();
    let mut mem = MemoryBus::new();

    c.set_sp(0x1234);

    c.ld_a16_sp(&mut mem, 0xC000);

    assert_eq!(mem.read_byte(0xC000), 0x34);
    assert_eq!(mem.read_byte(0xC001), 0x12);
}

#[test]
fn check_ld_a16_sp_wrapping() {
    let mut c = CPU::new();
    let mut mem = MemoryBus::new();

    c.set_sp(0xABCD);

    c.ld_a16_sp(&mut mem, 0xFFFF);

    assert_eq!(mem.read_byte(0xFFFF), 0xCD);
    assert_eq!(mem.read_byte(0x0000), 0xAB);
}

#[test]
fn check_ld_a16_sp_preserves_sp() {
    let mut c = CPU::new();
    let mut mem = MemoryBus::new();

    c.set_sp(0x5678);

    c.ld_a16_sp(&mut mem, 0xC000);

    assert_eq!(c.get_sp(), 0x5678);
}

#[test]
fn check_push_bc() {
    let mut c = CPU::new();
    let mut mem = MemoryBus::new();

    c.set_b(0x12);
    c.set_c(0x34);
    c.set_sp(0xC100);

    c.push_rr(&mut mem, RegisterPair::BC);

    assert_eq!(mem.read_byte(0xC0FF), 0x12);
    assert_eq!(mem.read_byte(0xC0FE), 0x34);
    assert_eq!(c.get_sp(), 0xC0FE);
}

#[test]
fn check_push_af() {
    let mut c = CPU::new();
    let mut mem = MemoryBus::new();

    c.set_a(0xAB);
    c.set_f(0xF0);
    c.set_sp(0xC100);

    c.push_rr(&mut mem, RegisterPair::AF);

    assert_eq!(mem.read_byte(0xC0FF), 0xAB);
    assert_eq!(mem.read_byte(0xC0FE), 0xF0);
    assert_eq!(c.get_sp(), 0xC0FE);
}

#[test]
fn check_push_af_masks_flags() {
    let mut c = CPU::new();
    let mut mem = MemoryBus::new();

    c.set_a(0xAB);
    c.set_f(0xFF);
    c.set_sp(0xC100);

    c.push_rr(&mut mem, RegisterPair::AF);

    assert_eq!(mem.read_byte(0xC0FE), 0xF0);
}

#[test]
fn test_pop_de() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_sp(0xFFFC);

    mem.write_byte(0xFFFC, 0xCD);
    mem.write_byte(0xFFFD, 0xAB);

    cpu.pop_rr(&mut mem, RegisterPair::DE);

    assert_eq!(cpu.get_d(), 0xAB);
    assert_eq!(cpu.get_e(), 0xCD);
    assert_eq!(cpu.get_sp(), 0xFFFE);
}

#[test]
fn test_pop_af_masks_lower_nibble() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_sp(0xFFFC);

    mem.write_byte(0xFFFC, 0xAB); // F
    mem.write_byte(0xFFFD, 0x12); // A

    cpu.pop_rr(&mut mem, RegisterPair::AF);

    assert_eq!(cpu.get_a(), 0x12);
    assert_eq!(cpu.get_f(), 0xA0);
    assert_eq!(cpu.get_sp(), 0xFFFE);
}

#[test]
fn test_ld_b_c() {
    let mut cpu = CPU::new();

    cpu.set_c(0x42);
    cpu.ld_r_r(Register::C, Register::B);

    assert_eq!(cpu.get_b(), 0x42);
    assert_eq!(cpu.get_c(), 0x42);
}

#[test]
fn test_ld_a_d() {
    let mut cpu = CPU::new();

    cpu.set_d(0xFF);
    cpu.ld_r_r(Register::D, Register::A);

    assert_eq!(cpu.get_a(), 0xFF);
}

#[test]
fn test_ld_h_l() {
    let mut cpu = CPU::new();

    cpu.set_l(0x00);
    cpu.ld_r_r(Register::L, Register::H);

    assert_eq!(cpu.get_h(), 0x00);
}

#[test]
fn test_ld_c_a() {
    let mut cpu = CPU::new();

    cpu.set_a(0xAB);
    cpu.ld_r_r(Register::A, Register::C);

    assert_eq!(cpu.get_c(), 0xAB);
}

#[test]
fn test_ld_r_r_self_copy() {
    let mut cpu = CPU::new();

    cpu.set_a(0x55);
    cpu.ld_r_r(Register::A, Register::A);

    assert_eq!(cpu.get_a(), 0x55);
}

#[test]
fn test_ld_r_r_flags_unchanged() {
    let mut cpu = CPU::new();

    cpu.set_flag(Flag::Zero);
    cpu.set_flag(Flag::Negative);
    cpu.set_flag(Flag::HalfCarry);
    cpu.set_flag(Flag::Carry);

    let flags_before = cpu.get_f();

    cpu.set_b(0x00);
    cpu.ld_r_r(Register::B, Register::A);

    assert_eq!(cpu.get_a(), 0x00);
    assert_eq!(cpu.get_f(), flags_before);
}

#[test]
fn test_ld_r_r_flags_remain_clear() {
    let mut cpu = CPU::new();

    cpu.set_f(0x00);
    cpu.set_a(0x00);

    cpu.ld_r_r(Register::A, Register::B);

    assert_eq!(cpu.get_b(), 0x00);
    assert_eq!(cpu.get_f(), 0x00);
}

#[test]
fn test_ld_hl_d8() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);

    cpu.ld_hl_d8(&mut mem, 0x42);

    assert_eq!(mem.read_byte(0xC000), 0x42);
}

#[test]
fn test_ld_hl_d8_zero() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC1);
    cpu.set_l(0x00);

    cpu.ld_hl_d8(&mut mem, 0x00);

    assert_eq!(mem.read_byte(0xC100), 0x00);
}

#[test]
fn test_ld_hl_d8_max_value() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC2);
    cpu.set_l(0x00);

    cpu.ld_hl_d8(&mut mem, 0xFF);

    assert_eq!(mem.read_byte(0xC200), 0xFF);
}

#[test]
fn test_ld_hl_d8_does_not_modify_hl() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x10);

    cpu.ld_hl_d8(&mut mem, 0x42);

    assert_eq!(cpu.get_h(), 0xC0);
    assert_eq!(cpu.get_l(), 0x10);
}

#[test]
fn test_ld_hl_d8_flags_unchanged() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_flag(Flag::Zero);
    cpu.set_flag(Flag::Negative);
    cpu.set_flag(Flag::HalfCarry);
    cpu.set_flag(Flag::Carry);

    let flags_before = cpu.get_f();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);

    cpu.ld_hl_d8(&mut mem, 0x42);

    assert_eq!(cpu.get_f(), flags_before);
}

#[test]
fn test_ld_a_hl() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);

    mem.write_byte(0xC000, 0x42);

    cpu.ld_r_hl(Register::A, &mem);

    assert_eq!(cpu.get_a(), 0x42);
}

#[test]
fn test_ld_b_hl() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC1);
    cpu.set_l(0x00);

    mem.write_byte(0xC100, 0xFF);

    cpu.ld_r_hl(Register::B, &mem);

    assert_eq!(cpu.get_b(), 0xFF);
}

#[test]
fn test_ld_c_hl_zero() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC2);
    cpu.set_l(0x00);

    mem.write_byte(0xC200, 0x00);

    cpu.ld_r_hl(Register::C, &mem);

    assert_eq!(cpu.get_c(), 0x00);
}

#[test]
fn test_ld_h_hl() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);

    mem.write_byte(0xC000, 0x42);

    cpu.ld_r_hl(Register::H, &mem);

    assert_eq!(cpu.get_h(), 0x42);
    assert_eq!(cpu.get_l(), 0x00);
}

#[test]
fn test_ld_l_hl() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);

    mem.write_byte(0xC000, 0x42);

    cpu.ld_r_hl(Register::L, &mem);

    assert_eq!(cpu.get_h(), 0xC0);
    assert_eq!(cpu.get_l(), 0x42);
}

#[test]
fn test_ld_r_hl_flags_unchanged() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);

    cpu.set_flag(Flag::Zero);
    cpu.set_flag(Flag::Carry);

    let flags_before = cpu.get_f();

    mem.write_byte(0xC000, 0x42);

    cpu.ld_r_hl(Register::A, &mem);

    assert_eq!(cpu.get_f(), flags_before);
}

#[test]
fn test_ld_hl_b() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);
    cpu.set_b(0x42);

    cpu.ld_hl_r(&mut mem, Register::B);

    assert_eq!(mem.read_byte(0xC000), 0x42);
}

#[test]
fn test_ld_hl_a() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC1);
    cpu.set_l(0x00);
    cpu.set_a(0xFF);

    cpu.ld_hl_r(&mut mem, Register::A);

    assert_eq!(mem.read_byte(0xC100), 0xFF);
}

#[test]
fn test_ld_hl_zero() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC2);
    cpu.set_l(0x00);
    cpu.set_c(0x00);

    cpu.ld_hl_r(&mut mem, Register::C);

    assert_eq!(mem.read_byte(0xC200), 0x00);
}

#[test]
fn test_ld_hl_r_does_not_modify_register() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);
    cpu.set_b(0x42);

    cpu.ld_hl_r(&mut mem, Register::B);

    assert_eq!(cpu.get_b(), 0x42);
}

#[test]
fn test_ld_hl_r_does_not_modify_hl() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_h(0xC0);
    cpu.set_l(0x10);
    cpu.set_b(0x42);

    cpu.ld_hl_r(&mut mem, Register::B);

    assert_eq!(cpu.get_h(), 0xC0);
    assert_eq!(cpu.get_l(), 0x10);
}

#[test]
fn test_ld_hl_r_flags_unchanged() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_flag(Flag::Zero);
    cpu.set_flag(Flag::Negative);
    cpu.set_flag(Flag::HalfCarry);
    cpu.set_flag(Flag::Carry);

    let flags_before = cpu.get_f();

    cpu.set_h(0xC0);
    cpu.set_l(0x00);
    cpu.set_b(0x42);

    cpu.ld_hl_r(&mut mem, Register::B);

    assert_eq!(cpu.get_f(), flags_before);
}

#[test]
fn test_jr_positive_offset() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.jr_e8(0x05);

    assert_eq!(cpu.get_pc(), 0x1007);
}

#[test]
fn test_jr_negative_offset() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.jr_e8(0xFE);

    assert_eq!(cpu.get_pc(), 0x1000);
}

#[test]
fn test_jr_negative_one() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.jr_e8(0xFF);

    assert_eq!(cpu.get_pc(), 0x1001);
}

#[test]
fn test_jr_zero_offset() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.jr_e8(0x00);

    assert_eq!(cpu.get_pc(), 0x1002);
}

#[test]
fn test_jr_max_positive_offset() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.jr_e8(0x7F);

    assert_eq!(cpu.get_pc(), 0x1081);
}

#[test]
fn test_jr_max_negative_offset() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.jr_e8(0x80);

    assert_eq!(cpu.get_pc(), 0x0F82);
}

#[test]
fn test_jr_address_overflow() {
    let mut cpu = CPU::new();

    cpu.set_pc(0xFFFE);
    cpu.jr_e8(0x05);

    assert_eq!(cpu.get_pc(), 0x0003);
}

#[test]
fn test_jr_address_underflow() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x0001);
    cpu.jr_e8(0xFE);

    assert_eq!(cpu.get_pc(), 0xFFFF);
}

#[test]
fn test_jr_nz_taken() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.clear_flag(Flag::Zero);

    cpu.jr_nz_e8(0x05);

    assert_eq!(cpu.get_pc(), 0x1007);
}

#[test]
fn test_jr_nz_not_taken() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1002);
    cpu.set_flag(Flag::Zero);

    cpu.jr_nz_e8(0x05);

    assert_eq!(cpu.get_pc(), 0x1002);
}

#[test]
fn check_jp_a16() {
    let mut cpu = CPU::new();

    cpu.set_pc(0x1500);
    cpu.jp_a16(0x4000);

    assert_eq!(cpu.get_pc(), 0x4000);
}

#[test]
fn check_jp_nz_a16() {
    let mut cpu = CPU::new();

    // Z = 0: Jump
    cpu.clear_flag(Flag::Zero);
    cpu.set_pc(0x1500);
    cpu.jp_nz_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x4000);

    // Z = 1: No jump
    cpu.set_flag(Flag::Zero);
    cpu.set_pc(0x1500);
    cpu.jp_nz_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x1500);
}

#[test]
fn check_jp_z_a16() {
    let mut cpu = CPU::new();

    // Z = 1: Jump
    cpu.set_flag(Flag::Zero);
    cpu.set_pc(0x1500);
    cpu.jp_z_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x4000);

    // Z = 0: No jump
    cpu.clear_flag(Flag::Zero);
    cpu.set_pc(0x1500);
    cpu.jp_z_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x1500);
}

#[test]
fn check_jp_nc_a16() {
    let mut cpu = CPU::new();

    // C = 0: Jump
    cpu.clear_flag(Flag::Carry);
    cpu.set_pc(0x1500);
    cpu.jp_nc_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x4000);

    // C = 1: No jump
    cpu.set_flag(Flag::Carry);
    cpu.set_pc(0x1500);
    cpu.jp_nc_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x1500);
}

#[test]
fn check_jp_c_a16() {
    let mut cpu = CPU::new();

    // C = 1: Jump
    cpu.set_flag(Flag::Carry);
    cpu.set_pc(0x1500);
    cpu.jp_c_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x4000);

    // C = 0: No jump
    cpu.clear_flag(Flag::Carry);
    cpu.set_pc(0x1500);
    cpu.jp_c_a16(0x4000);
    assert_eq!(cpu.get_pc(), 0x1500);
}

#[test]
fn check_jp_hl() {
    let mut cpu = CPU::new();

    cpu.set_h(0x40);
    cpu.set_l(0x50);
    cpu.set_pc(0x1500);

    cpu.jp_hl();

    assert_eq!(cpu.get_pc(), 0x4050);
}

#[test]
fn check_push_pop_u16() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_sp(0xFFFE);

    let value = 0x1503;

    cpu.push_u16(&mut mem, value);

    assert_eq!(cpu.get_sp(), 0xFFFC);
    assert_eq!(mem.read_byte(0xFFFC), 0x03);
    assert_eq!(mem.read_byte(0xFFFD), 0x15);

    let result = cpu.pop_u16(&mem);

    assert_eq!(result, value);
    assert_eq!(cpu.get_sp(), 0xFFFE);
}

#[test]
fn check_call_ret() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_pc(0x1503);
    cpu.set_sp(0xFFFE);

    // Call subroutine
    cpu.call_a16(&mut mem, 0x4000);

    assert_eq!(cpu.get_pc(), 0x4000);
    assert_eq!(cpu.get_sp(), 0xFFFC);

    // Return from subroutine
    cpu.ret(&mem);

    assert_eq!(cpu.get_pc(), 0x1503);
    assert_eq!(cpu.get_sp(), 0xFFFE);
}

#[test]
fn check_step_nop() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    mem.write_byte(0x0100, 0x00);
    cpu.set_pc(0x0100);
    cpu.set_a(0x42);

    assert_eq!(cpu.step(&mut mem), 4);
    assert_eq!(cpu.get_pc(), 0x0101);
    assert_eq!(cpu.get_a(), 0x42);
}

#[test]
fn check_step_ld_a_d8() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    mem.write_byte(0x0100, 0x3E);
    mem.write_byte(0x0101, 0x42);
    cpu.set_pc(0x0100);

    assert_eq!(cpu.step(&mut mem), 8);
    assert_eq!(cpu.get_a(), 0x42);
    assert_eq!(cpu.get_pc(), 0x0102);
}

#[test]
fn check_step_ld_b_d8() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    mem.write_byte(0x0100, 0x06);
    mem.write_byte(0x0101, 0x25);
    cpu.set_pc(0x0100);

    assert_eq!(cpu.step(&mut mem), 8);
    assert_eq!(cpu.get_b(), 0x25);
    assert_eq!(cpu.get_pc(), 0x0102);
}

#[test]
fn check_step_add_b() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_a(0xFF);
    cpu.set_b(0x01);
    cpu.set_pc(0x0100);
    mem.write_byte(0x0100, 0x80);

    assert_eq!(cpu.step(&mut mem), 4);
    assert_eq!(cpu.get_a(), 0x00);
    assert_eq!(cpu.get_pc(), 0x0101);

    assert!(cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(cpu.get_flag(Flag::Carry));
    assert!(!cpu.get_flag(Flag::Negative));
}

#[test]
fn check_step_sub_b() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    cpu.set_a(0x10);
    cpu.set_b(0x01);
    cpu.set_pc(0x0100);
    mem.write_byte(0x0100, 0x90);

    assert_eq!(cpu.step(&mut mem), 4);
    assert_eq!(cpu.get_a(), 0x0F);
    assert_eq!(cpu.get_pc(), 0x0101);

    assert!(!cpu.get_flag(Flag::Zero));
    assert!(cpu.get_flag(Flag::HalfCarry));
    assert!(!cpu.get_flag(Flag::Carry));
    assert!(cpu.get_flag(Flag::Negative));
}

#[test]
fn check_step_program() {
    let mut cpu = CPU::new();
    let mut mem = MemoryBus::new();

    let program = [0x3E, 0x05, 0x06, 0x03, 0x80, 0x00];

    for (i, byte) in program.iter().enumerate() {
        mem.write_byte(0x0100 + i as u16, *byte);
    }

    cpu.set_pc(0x0100);

    assert_eq!(cpu.step(&mut mem), 8);
    assert_eq!(cpu.step(&mut mem), 8);
    assert_eq!(cpu.step(&mut mem), 4);
    assert_eq!(cpu.step(&mut mem), 4);

    assert_eq!(cpu.get_a(), 0x08);
    assert_eq!(cpu.get_b(), 0x03);
    assert_eq!(cpu.get_pc(), 0x0106);

    assert_eq!(cpu.get_total_cycles(), 24);
}