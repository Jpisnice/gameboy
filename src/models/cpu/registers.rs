use super::CPU;
use super::Flag;

pub enum RegisterPair {
    BC,
    DE,
    HL,
    SP,
    AF,
}

fn high(reg: u16) -> u8 {
    ((reg & 0xFF00) >> 8) as u8
}

fn low(reg: u16) -> u8 {
    (reg & 0x00FF) as u8
}

impl CPU {
    pub fn get_f(&self) -> u8 {
        self.f
    }

    pub fn get_a(&self) -> u8 {
        self.a
    }

    pub fn get_b(&self) -> u8 {
        high(self.bc)
    }

    pub fn get_c(&self) -> u8 {
        low(self.bc)
    }

    pub fn get_d(&self) -> u8 {
        high(self.de)
    }

    pub fn get_e(&self) -> u8 {
        low(self.de)
    }

    pub fn get_h(&self) -> u8 {
        high(self.hl)
    }

    pub fn get_l(&self) -> u8 {
        low(self.hl)
    }

    pub fn get_pc(&self) -> u16 {
        self.pc
    }

    pub fn get_sp(&self) -> u16 {
        self.sp
    }

    pub fn set_a(&mut self, val: u8) {
        self.a = val;
    }

    pub fn set_b(&mut self, val: u8) {
        self.bc = ((val as u16) << 8) | low(self.bc) as u16;
    }

    pub fn set_c(&mut self, val: u8) {
        self.bc = ((high(self.bc) as u16) << 8) | val as u16;
    }

    pub fn set_f(&mut self, val: u8) {
        self.f = val;
    }


    pub fn set_d(&mut self, val: u8) {
        self.de = ((val as u16) << 8) | low(self.de) as u16;
    }

    pub fn set_e(&mut self, val: u8) {
        self.de = ((high(self.de) as u16) << 8) | val as u16;
    }

    pub fn set_h(&mut self, val: u8) {
        self.hl = ((val as u16) << 8) | low(self.hl) as u16;
    }

    pub fn set_l(&mut self, val: u8) {
        self.hl = ((high(self.hl) as u16) << 8) | val as u16;
    }

    pub fn set_pc(&mut self, val: u16) {
        self.pc = val;
    }

    pub fn set_sp(&mut self, val: u16) {
        self.sp = val;
    }

    pub fn get_flag(&self, mask: Flag) -> bool {
        self.f & (mask as u8) != 0
    }
    pub fn set_flag(&mut self, mask: Flag) {
        self.f |= mask as u8
    }
    pub fn clear_flag(&mut self, mask: Flag) {
        self.f &= !(mask as u8)
    }
    pub fn toggle_flag(&mut self, mask: Flag) {
        self.f ^= mask as u8;
    }
}
