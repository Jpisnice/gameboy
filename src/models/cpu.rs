pub struct CPU {
    A: u8,
    BC: u16,
    DE: u16,
    HL: u16,
    F: u8,
    SP: u16,
    PC: u16,
}

impl CPU{

    pub fn new() -> Self{
        Self{
            A:0,
            BC:0,
            DE:0,
            HL:0,
            F:0,
            PC:0,
            SP:0,
        }
    }
    
    pub fn get_b(&self)->u8{
        let reg:u16 = self.BC;

        ((reg & 0xFF00)>>8) as u8
    }
}
