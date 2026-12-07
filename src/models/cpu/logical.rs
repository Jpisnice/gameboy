use super::{CPU, Flag};

impl CPU {
    pub fn and(&mut self, b: u8) {
        let res = (self.get_a() & b) as u8;

        let zero = res == 0;

        if zero {
            self.set_flag(Flag::Zero);
        } else {
            self.clear_flag(Flag::Zero);
        }
        self.clear_flag(Flag::Negative);
        self.set_flag(Flag::HalfCarry);
        self.clear_flag(Flag::Carry);

        self.set_a(res);
    }

    pub fn or(&mut self, b: u8) {
        let res = (self.get_a() | b) as u8;

        let zero = res == 0;

        if zero {
            self.set_flag(Flag::Zero);
        } else {
            self.clear_flag(Flag::Zero);
        }
        self.clear_flag(Flag::Negative);
        self.clear_flag(Flag::HalfCarry);
        self.clear_flag(Flag::Carry);

        self.set_a(res);
    }
    pub fn xor(&mut self, b: u8) {
        let res = (self.get_a() ^ b) as u8;

        let zero = res == 0;

        if zero {
            self.set_flag(Flag::Zero);
        } else {
            self.clear_flag(Flag::Zero);
        }
        self.clear_flag(Flag::Negative);
        self.clear_flag(Flag::HalfCarry);
        self.clear_flag(Flag::Carry);

        self.set_a(res);
    }

    pub fn cp(&mut self, b: u8) {
        let a = self.get_a();
        let _res = (a - b) as u8;

        let zero = a == b;
        let half = (a & 0x0F) < (b & 0x0F);
        let carry = a < b;

        self.set_flag(Flag::Negative);
         
        if zero{
            self.set_flag(Flag::Zero);
        } else {
            self.clear_flag(Flag::Zero);
        }
        
        if half {
            self.set_flag(Flag::HalfCarry);
        } else {
            self.clear_flag(Flag::HalfCarry);
        }

        if carry {
            self.set_flag(Flag::Carry);
        } else {
            self.clear_flag(Flag::Carry);
        }
    }
}
