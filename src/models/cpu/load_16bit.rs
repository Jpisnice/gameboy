use crate::models::{
    cpu::{CPU, Flag, RegisterPair},
    memory::MemoryBus,
};

impl CPU {
    pub fn ld_hl_sp_e8(&mut self, e8: u8) {
        let signed = e8 as i8;
        let signed_16 = signed as i16;
        let sp = self.get_sp();
        let res = (sp as i16).wrapping_add(signed_16) as u16;

        let half = ((sp & 0x0F) + ((e8 as u16) & 0x0F)) > 0x0F;
        let carry = ((sp & 0xFF) + (e8 as u16)) > 0xFF;

        self.clear_flag(Flag::Zero);
        self.clear_flag(Flag::Negative);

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

        self.set_h(((res & 0xFF00) >> 8) as u8);

        self.set_l((res & 0x00FF) as u8);
    }

    pub fn ld_sp_hl(&mut self) {
        let h: u8 = self.get_h();
        let l: u8 = self.get_l();

        let val: u16 = ((h as u16) << 8) | (l as u16);
        self.set_sp(val);
    }

    pub fn ld_rr_d16(&mut self, rr: RegisterPair, val: u16) {
        //break down the val into high and low
        let h: u8 = ((val & 0xFF00) >> 8) as u8;
        let l: u8 = (val & 0x00FF) as u8;

        match rr {
            RegisterPair::BC => {
                self.set_b(h);
                self.set_c(l);
            }
            RegisterPair::DE => {
                self.set_d(h);
                self.set_e(l);
            }
            RegisterPair::HL => {
                self.set_h(h);
                self.set_l(l);
            }
            RegisterPair::SP => {
                self.set_sp(val); //directly pass the orignical 16 bit val
            }
            _ => return,
        }
    }

    pub fn ld_a16_sp(&mut self, mem: &mut MemoryBus, addr: u16) {
        let sp = self.get_sp();

        let low = sp as u8;
        let high = (sp >> 8) as u8;

        mem.write_byte(addr, low);
        mem.write_byte(addr.wrapping_add(1), high);
    }

    pub fn push_rr(&mut self, mem: &mut MemoryBus, rr: RegisterPair) {
        let h: u8;
        let l: u8;

        match rr {
            RegisterPair::BC => {
                h = self.get_b();
                l = self.get_c();
            }
            RegisterPair::DE => {
                h = self.get_d();
                l = self.get_e();
            }
            RegisterPair::HL => {
                h = self.get_h();
                l = self.get_l();
            }
            RegisterPair::AF => {
                h = self.get_a();
                l = self.get_f() & 0xF0;
            }
            _ => {
                panic!("Unsupported Flag Pair passed")
            }
        }

        self.set_sp(self.get_sp().wrapping_sub(1));
        mem.write_byte(self.get_sp(), h);

        self.set_sp(self.get_sp().wrapping_sub(1));
        mem.write_byte(self.get_sp(), l);
    }

    pub fn pop_rr(&mut self, mem: &MemoryBus, rr: RegisterPair) {
        let l = mem.read_byte(self.get_sp());
        self.set_sp(self.get_sp().wrapping_add(1));

        let h = mem.read_byte(self.get_sp());
        self.set_sp(self.get_sp().wrapping_add(1));

        match rr {
            RegisterPair::BC => {
                self.set_b(h);
                self.set_c(l);
            }
            RegisterPair::DE => {
                self.set_d(h);
                self.set_e(l);
            }
            RegisterPair::HL => {
                self.set_h(h);
                self.set_l(l);
            }
            RegisterPair::AF => {
                self.set_a(h);
                self.set_f(l & 0xF0);
            }
            _ => {
                panic!("Unsupported Flag Pair passed")
            }
        }
    }

    pub fn push_u16(&mut self, mem: &mut MemoryBus, value: u16) {
        // Push any 16-bit value onto the stack
        let h = ((value & 0xFF00) >> 8) as u8;
        let l = (value & 0x00FF) as u8;
        self.set_sp(self.get_sp().wrapping_sub(1));
        mem.write_byte(self.get_sp(), h);

        self.set_sp(self.get_sp().wrapping_sub(1));
        mem.write_byte(self.get_sp(), l);
    }

    pub fn pop_u16(&mut self, mem: &MemoryBus) -> u16 {
        
        let l = mem.read_byte(self.get_sp());
        self.set_sp(self.get_sp().wrapping_add(1));

        let h = mem.read_byte(self.get_sp());
        self.set_sp(self.get_sp().wrapping_add(1));

        let hl = ((h as u16)<<8)|l as u16;
        hl
    }
}
