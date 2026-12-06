pub struct RegisterPair{
    pub high: u8,
    pub low: u8,
}

impl RegisterPair {

    pub fn new(high:u8,low:u8)->Self{
        Self { high, low }
    }

    pub fn get_high(&Self{ high,low}:&RegisterPair)->u8{
        high
    }
    pub fn get_low(&Self{ high,low}:&RegisterPair)->u8{
        low
    }
}
pub struct CPU {
    A: u8,
    pub BC: RegisterPair,
    pub DE: RegisterPair,
    pub HL: RegisterPair,
    F: u8,
    pub SP: RegisterPair,
    PC: RegisterPair,
}

impl CPU{

    pub fn new() -> Self{
        Self{
            A:0x00,
            BC:RegisterPair { high: 0x00, low: 0x00 },
            DE:RegisterPair { high: 0x00, low: 0x00},
            HL:RegisterPair { high: 0x00, low: 0x00 },
            F:0x00,
            PC:RegisterPair { high: 0x00, low: 0x00 },
            SP:RegisterPair { high: 0x00, low: 0x00 },
        }
    }
}
