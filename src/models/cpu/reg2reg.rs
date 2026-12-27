use crate::models::memory::MemoryBus;

use super::{CPU, Flag, Register};

impl CPU {
    //yet to implement
    pub fn ld_r_r(&mut self, source: Register, target: Register) {
        let val = self.get_register(source);
        self.set_register(target, val);
    }

    pub fn ld_r_d8(&mut self, reg: Register, d8: u8) {
        self.set_register(reg, d8);
    }

    //Writes intermediate 8bit value to memory location stored in HL
    pub fn ld_hl_d8(&self, mem: &mut MemoryBus, d8: u8) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;
        mem.write_byte(hl, d8);
    }

    //load register with value from memory location in HL
    pub fn ld_r_hl(&mut self, reg: Register, mem: &MemoryBus) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;
        self.set_register(reg, mem.read_byte(hl));
    }

    pub fn ld_hl_r(&self, mem: &mut MemoryBus, reg: Register) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;

        mem.write_byte(hl, self.get_register(reg));
    }

    //Load 8bit value to A from memeory addres in BC
    pub fn ld_a_bc(&mut self, mem: &MemoryBus) {
        let b = (self.get_b() as u16) << 8;
        let c = self.get_c() as u16;
        let bc = b | c;

        self.set_a(mem.read_byte(bc));
    }

    //Load 8bit value to A from memeory addres in DE
    pub fn ld_a_de(&mut self, mem: &MemoryBus) {
        let d = (self.get_d() as u16) << 8;
        let e = self.get_e() as u16;
        let de = d | e;

        self.set_a(mem.read_byte(de));
    }

    //Load 8 bit value from A to memoery location stored in BC
    pub fn ld_bc_a(&self, mem: &mut MemoryBus) {
        let b = (self.get_b() as u16) << 8;
        let c = self.get_c() as u16;
        let bc = b | c;

        mem.write_byte(bc, self.get_a());
    }

    //Load 8 bit value from A to memoery location stored in DE
    pub fn ld_de_a(&self, mem: &mut MemoryBus) {
        let d = (self.get_d() as u16) << 8;
        let e = self.get_e() as u16;
        let de = d | e;

        mem.write_byte(de, self.get_a());
    }

    //LD A, (HL+)
    //
    pub fn ld_a_hl_inc(&mut self, mem: &MemoryBus) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;

        self.set_a(mem.read_byte(hl));

        let res = hl.wrapping_add(1);
        self.set_h(((res & 0xFF00) >> 8) as u8);
        self.set_l((res & 0x00FF) as u8);
    }

    pub fn ld_a_hl_dec(&mut self, mem: &MemoryBus) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;

        self.set_a(mem.read_byte(hl));

        let res = hl.wrapping_sub(1);
        self.set_h(((res & 0xFF00) >> 8) as u8);
        self.set_l((res & 0x00FF) as u8);
    }

    pub fn ld_hl_a_inc(&mut self, mem: &mut MemoryBus) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;

        mem.write_byte(hl, self.get_a());

        let res = hl.wrapping_add(1);
        self.set_h(((res & 0xFF00) >> 8) as u8);
        self.set_l((res & 0x00FF) as u8);
    }

    pub fn ld_hl_a_dec(&mut self, mem: &mut MemoryBus) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;

        mem.write_byte(hl, self.get_a());

        let res = hl.wrapping_sub(1);
        self.set_h(((res & 0xFF00) >> 8) as u8);
        self.set_l((res & 0x00FF) as u8);
    }

    pub fn ldh_a8_a(&self, mem: &mut MemoryBus, a8: u8) {
        let address = 0xFF00u16.wrapping_add(a8 as u16);

        mem.write_byte(address, self.get_a());
    }

    pub fn ldh_a_a8(&mut self, mem: &MemoryBus, a8: u8) {
        let address = 0xFF00u16.wrapping_add(a8 as u16);

        let res = mem.read_byte(address);

        self.set_a(res);
    }
    pub fn ld_c_a(&mut self, mem: &mut MemoryBus) {
        let address = 0xFF00u16.wrapping_add(self.get_c() as u16);

        mem.write_byte(address, self.get_a());
    }
    pub fn ld_a_c(&mut self, mem: &MemoryBus) {
        let address = 0xFF00u16.wrapping_add(self.get_c() as u16);

        let res = mem.read_byte(address);

        self.set_a(res);
    }

    pub fn ld_a16_a(&self, mem: &mut MemoryBus, a16: u16) {
        mem.write_byte(a16, self.get_a());
    }

    pub fn ld_a_a16(&mut self, mem: &MemoryBus, a16: u16) {
        let res = mem.read_byte(a16);
        self.set_a(res);
    }
}
