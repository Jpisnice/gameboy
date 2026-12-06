use gameboy::models::CPU;

#[test]
fn check_get_b() {
    let c = CPU::new();
    
    assert_eq!(c.get_b(), 0x12);
}

#[test]
fn check_get_c() {
    let c = CPU::new();
    
    assert_eq!(c.get_c(), 0x32);
}