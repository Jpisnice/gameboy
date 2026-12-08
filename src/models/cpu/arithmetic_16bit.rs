use crate::models::cpu::{CPU, Flag};

pub enum RegisterPair {
    BC,
    DE,
    HL,
    SP,
}

impl CPU {
    /// 16 bit addition to HL register,that adds a 16bit value 
    pub fn add_hl(&mut self, rr: u16) {
        let hl = ((self.get_h() as u16) << 8) | (self.get_l() as u16);

        let res = hl.wrapping_add(rr);

        let half = (hl & 0x0FFF) + (rr & 0x0FFF) > 0x0FFF;
        let full = (hl as u32 + rr as u32) > 0xFFFF;

        self.clear_flag(Flag::Negative);

        if half {
            self.set_flag(Flag::HalfCarry);
        } else {
            self.clear_flag(Flag::HalfCarry);
        }

        if full {
            self.set_flag(Flag::Carry);
        } else {
            self.clear_flag(Flag::Carry);
        }

        self.set_h(((res & 0xFF00) >> 8) as u8);
        self.set_l((res & 0x00FF) as u8);
    }

    /// 16 bit increment for register pairs BC,DE,HL & SP
    pub fn inc_rr(&mut self, rp: RegisterPair) {
        let h: u8;
        let l: u8;

        let res: u16;

        match rp {
            RegisterPair::BC => {
                h = self.get_b();
                l = self.get_c();

                // combine b & c as u16 and then perform wrapping add
                res = (((h as u16) << 8) | (l as u16)).wrapping_add(1);

                //split result into 8bits ,upper 8 go to b,lower 8 go to c
                self.set_b(((res & 0xFF00) >> 8) as u8);
                self.set_c((res & 0x00FF) as u8);
            }
            RegisterPair::DE => {
                h = self.get_d();
                l = self.get_e();

                res = (((h as u16) << 8) | (l as u16)).wrapping_add(1);

                self.set_d(((res & 0xFF00) >> 8) as u8);
                self.set_e((res & 0x00FF) as u8);
            }
            RegisterPair::HL => {
                h = self.get_h();
                l = self.get_l();

                res = (((h as u16) << 8) | (l as u16)).wrapping_add(1);

                self.set_h(((res & 0xFF00) >> 8) as u8);
                self.set_l((res & 0x00FF) as u8);
            }
            RegisterPair::SP => {
                self.set_sp(self.get_sp().wrapping_add(1));
            }
        }
    }

    pub fn dec_rr(&mut self, rp: RegisterPair) {
        let h: u8;
        let l: u8;

        let res: u16;

        match rp {
            RegisterPair::BC => {
                h = self.get_b();
                l = self.get_c();

                // combine b & c as u16 and then perform wrapping sub
                res = (((h as u16) << 8) | (l as u16)).wrapping_sub(1); 
                

                self.set_b(((res & 0xFF00) >> 8) as u8);
                self.set_c((res & 0x00FF) as u8);
            }
            RegisterPair::DE => {
                h = self.get_d();
                l = self.get_e();

                res = (((h as u16) << 8) | (l as u16)).wrapping_sub(1);

                self.set_d(((res & 0xFF00) >> 8) as u8);
                self.set_e((res & 0x00FF) as u8);
            }
            RegisterPair::HL => {
                h = self.get_h();
                l = self.get_l();

                res = (((h as u16) << 8) | (l as u16)).wrapping_sub(1);

                self.set_h(((res & 0xFF00) >> 8) as u8);
                self.set_l((res & 0x00FF) as u8);
            }
            RegisterPair::SP => {
                self.set_sp(self.get_sp().wrapping_sub(1));
            }
        }
    }
}
