use gameboy::models::CPU;

#[test]
fn check_get_b() {
    let c = CPU::new();
    
    assert_eq!(c.get_b(), 1);
}