use gameboy::models::{CPU,Flag};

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

  assert_eq!(c.get_f(Flag::HalfCarry), false);
  c.set_f(Flag::HalfCarry);
  assert_eq!(c.get_f(Flag::HalfCarry), true);
  c.clear_f(Flag::HalfCarry);
  assert_eq!(c.get_f(Flag::HalfCarry), false);
  c.toggle_f(Flag::HalfCarry);
  assert_eq!(c.get_f(Flag::HalfCarry), true);
  c.toggle_f(Flag::HalfCarry);
  assert_eq!(c.get_f(Flag::HalfCarry), false);
    
    
}