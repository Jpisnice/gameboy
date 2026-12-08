use crate::models::cpu::{
    CPU,
    Flag::{self},
};

impl CPU {
    pub fn add(&mut self, b: u8) {
        let a = self.get_a();

        // Perform addition using u16 to preserve overflow.
        let res16 = a as u16 + b as u16;
        let res = res16 as u8;

        // Calculate flags.
        let zero = res == 0;
        let half_carry = ((a & 0x0F) as u16 + (b & 0x0F) as u16) > 0x0F;
        let carry = res16 > 0xFF;

        // Update flags.
        self.clear_flag(Flag::Negative);

        if zero {
            self.set_flag(Flag::Zero);
        } else {
            self.clear_flag(Flag::Zero);
        }

        if half_carry {
            self.set_flag(Flag::HalfCarry);
        } else {
            self.clear_flag(Flag::HalfCarry);
        }

        if carry {
            self.set_flag(Flag::Carry);
        } else {
            self.clear_flag(Flag::Carry);
        }

        // Store result.
        self.set_a(res);
    }

    pub fn adc(&mut self, b: u8) {
        let a = self.get_a();

        // Capture carry-in BEFORE modifying flags.
        let carry_in = self.get_flag(Flag::Carry) as u16;

        // Perform addition including carry-in.
        let res16 = a as u16 + b as u16 + carry_in;
        let res = res16 as u8;

        // Calculate flags.
        let zero = res == 0;
        let half_carry = (a & 0x0F) as u16 + (b & 0x0F) as u16 + carry_in > 0x0F;
        let carry = res16 > 0xFF;

        // Update flags.
        self.clear_flag(Flag::Negative);

        if zero {
            self.set_flag(Flag::Zero);
        } else {
            self.clear_flag(Flag::Zero);
        }

        if half_carry {
            self.set_flag(Flag::HalfCarry);
        } else {
            self.clear_flag(Flag::HalfCarry);
        }

        if carry {
            self.set_flag(Flag::Carry);
        } else {
            self.clear_flag(Flag::Carry);
        }

        // Store result.
        self.set_a(res);
    }

    pub fn sub(&mut self, b: u8) {
        let a = self.get_a();

        // Perform 8-bit subtraction with wrapping.
        let res = a.wrapping_sub(b);

        // Calculate flags using original operands.
        let half = (a & 0x0F) < (b & 0x0F);
        let carry = a < b;
        let zero = res == 0;

        // Update flags.
        self.set_flag(Flag::Negative);

        if zero {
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

        // Store result.
        self.set_a(res);
    }

    pub fn sbc(&mut self, b: u8) {
        let a = self.get_a();

        // Capture carry-in BEFORE modifying flags.
        let c = self.get_flag(Flag::Carry) as u16;

        // Perform subtraction with wrapping.
        let res = a.wrapping_sub(b).wrapping_sub(c as u8);

        // Calculate flags using original operands.
        let half = ((a & 0x0F) as u16) < (((b & 0x0F) as u16) + c);

        let carry = (a as u16) < ((b as u16) + c);

        let zero = res == 0;

        // Update flags.
        self.set_flag(Flag::Negative);

        if zero {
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

        // Store result.
        self.set_a(res);
    }

    pub fn inc(&mut self, val:u8)->u8{

        let res = val.wrapping_add(1 as u8);

        let zero = res == 0x00;
        let half = (val&0x0F) == 0x0F;

        self.clear_flag(Flag::Negative);// addition opration
        
        if zero {
            self.set_flag(Flag::Zero);
        }else{
            self.clear_flag(Flag::Zero);
        }

        if half {
            self.set_flag(Flag::HalfCarry);
        }else{
            self.clear_flag(Flag::HalfCarry);
        }
        

        res
    }
    
    pub fn dec(&mut self,val:u8)->u8{
        let res = val.wrapping_sub(1 as u8);

        let zero = res == 0x00;
        let half = (val&0x0F) == 0x00;

        self.set_flag(Flag::Negative);// subtraction opration
        
        if zero {
            self.set_flag(Flag::Zero);
        }else{
            self.clear_flag(Flag::Zero);
        }

        if half {
            self.set_flag(Flag::HalfCarry);
        }else{
            self.clear_flag(Flag::HalfCarry);
        }
        

        res
    }
}
