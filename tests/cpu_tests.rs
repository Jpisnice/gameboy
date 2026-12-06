use gameboy::models::CPU;



#[test]
fn check_register_setup() {
    let c = CPU::new();
    assert_eq!(c.BC.high,0x00);
    assert_eq!(c.BC.low,0x00);
    assert_eq!(c.DE.high,0x00);
    assert_eq!(c.DE.low,0x00);
}
