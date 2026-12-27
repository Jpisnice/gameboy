use std::arch::x86_64::_SIDD_LEAST_SIGNIFICANT;

use crate::models::memory::MemoryBus;

use super::{CPU, Flag, Register};

impl CPU {
    //Do nothing
    pub fn nop(&mut self) {
        // Do nothing dawg
    }

    //Jump Offset amount of times
    pub fn jr_e8(&mut self, d8: u8) {
        // Your implementation
        let offset = d8 as i8;
        self.set_pc(self.get_pc().wrapping_add(offset as i16 as u16));
    }

    pub fn jr_nz_e8(&mut self, d8: u8) {
        // Jump if Z = 0
        let z = self.get_flag(Flag::Zero);
        if(!z){
            self.jr_e8(d8);
        }
    }
    
    pub fn jr_z_e8(&mut self, d8: u8) {
        // Jump if Z = 1
        let z = self.get_flag(Flag::Zero);
        if(z){
            self.jr_e8(d8);
        }
    }
    
    pub fn jr_nc_e8(&mut self, d8: u8) {
        // Jump if C = 0
        let c = self.get_flag(Flag::Carry);
        if(!c){
            self.jr_e8(d8);
        }
    }
    
    pub fn jr_c_e8(&mut self, d8: u8) {
        // Jump if C = 1
        let c = self.get_flag(Flag::Carry);
        if(c){
            self.jr_e8(d8);
        }
    }

    pub fn jp_a16(&mut self,a16:u16){
        self.set_pc(a16);
    }

    pub fn jp_nz_a16(&mut self, a16:u16) {
        // Jump if Z = 0
        let z = self.get_flag(Flag::Zero);
        if(!z){
            self.jp_a16(a16);
        }
    }
    
    pub fn jp_z_a16(&mut self, a16:u16) {
        // Jump if Z = 1
        let z = self.get_flag(Flag::Zero);
        if(z){
            self.jp_a16(a16);
        }
    }
    
    pub fn jp_nc_a16(&mut self, a16:u16) {
        // Jump if C = 0
        let c = self.get_flag(Flag::Carry);
        if(!c){
            self.jp_a16(a16);
        }
    }
    
    pub fn jp_c_a16(&mut self, a16:u16) {
        // Jump if C = 1
        let c = self.get_flag(Flag::Carry);
        if(c){
            self.jp_a16(a16);
        }
    }

    pub fn jp_hl(&mut self) {
        let h = (self.get_h() as u16) << 8;
        let l = self.get_l() as u16;
        let hl = h | l;
        self.set_pc(hl);
    }

    pub fn call_a16(&mut self, mem: &mut MemoryBus, a16: u16) {
        // Your implementation
        let r = self.get_pc();
        self.push_u16(mem, r);
        self.set_pc(a16);
    }

    pub fn call_nz_a16(&mut self, mem: &mut MemoryBus, a16: u16) {
        // Jump if Z = 0
        let z = self.get_flag(Flag::Zero);
        if(!z){
            self.call_a16(mem,a16);
        }

    }
    
    pub fn call_z_a16(&mut self, mem: &mut MemoryBus, a16: u16) {
        // Jump if Z = 1
        //
            let z = self.get_flag(Flag::Zero);
            if(z){
                self.call_a16(mem,a16);
            }

    }
    
    pub fn call_nc_a16(&mut self, mem: &mut MemoryBus, a16: u16) {
        // Jump if C = 0
   
        let c = self.get_flag(Flag::Carry);
        if(!c){
            self.call_a16(mem,a16);
        }

    }
    
    pub fn call_c_a16(&mut self, mem: &mut MemoryBus, a16: u16) {
        // Jump if C = 1\

        let c = self.get_flag(Flag::Carry);
        if(c){
            self.call_a16(mem,a16);
        }
    }
    
    pub fn ret(&mut self, mem: &MemoryBus) {
        let ret = self.pop_u16(mem);
        self.set_pc(ret);
    }

    pub fn ret_nz(&mut self, mem: &mut MemoryBus) {
        // Jump if Z = 0
        let z = self.get_flag(Flag::Zero);
        if(!z){
            self.ret(mem);
        }

    }
    
    pub fn ret_z(&mut self, mem: &mut MemoryBus) {
        // Jump if Z = 1
        //
            let z = self.get_flag(Flag::Zero);
            if(z){
                self.ret(mem);
            }

    }
    
    pub fn ret_nc(&mut self, mem: &mut MemoryBus) {
        // Jump if C = 0
   
        let c = self.get_flag(Flag::Carry);
        if(!c){
            self.ret(mem);
        }

    }
    
    pub fn ret_c(&mut self, mem: &mut MemoryBus) {
        // Jump if C = 1\

        let c = self.get_flag(Flag::Carry);
        if(c){
            self.ret(mem);
        }
    }
    pub fn reti(&mut self, mem: &MemoryBus) {
        todo!("RETI will be implemented when interrupt handling is added");
    }

    pub fn rst(&mut self, mem: &mut MemoryBus, address: u16) {
        // Your implementation
        let res = self.get_pc();
        self.push_u16(mem, res);
        self.set_pc(address);
    }
}
