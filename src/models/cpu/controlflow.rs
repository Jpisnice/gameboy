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
}
