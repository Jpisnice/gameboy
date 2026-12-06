pub struct CPU {
    a: u8,
    bc: u16,
    de: u16,
    hl: u16,
    f: u8,
    sp: u16,
    pc: u16,
}

impl CPU{

    pub fn new() -> Self{
        Self{
            a:0x00,
            bc:0x0000,
            de:0x0000,
            hl:0x0000,
            f:0x00,
            pc:0x0000,
            sp:0x0000,
        }
    }

    pub fn get_a(&self)->u8{
        let reg:u8 = self.a;
        reg
    }
    pub fn get_b(&self)->u8{
        let reg:u16 = self.bc;

        ((reg & 0xFF00)>>8) as u8
    }

    pub fn get_c(&self)->u8{
        let reg:u16 = self.bc;

        (reg & 0x00FF) as u8
    }
    pub fn get_d(&self)->u8{
        let reg:u16 = self.de;

        ((reg & 0xFF00)>>8) as u8
    }

    pub fn get_e(&self)->u8{
        let reg:u16 = self.de;

        (reg & 0x00FF) as u8
    }
    pub fn get_h(&self)->u8{
        let reg:u16 = self.hl;

        ((reg & 0xFF00)>>8) as u8
    }

    pub fn get_l(&self)->u8{
        let reg:u16 = self.hl;

        (reg & 0x00FF) as u8
    }

    pub fn get_pc(&self)->u16{
        let reg:u16 = self.pc;
        reg
    }

    pub fn get_sp(&self)->u16{
        let reg:u16 = self.sp;
        reg
    }

    pub fn get_f(&self)->u8{
        let reg:u8 = self.f;
        reg
    }
}
