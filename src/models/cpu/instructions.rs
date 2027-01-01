
use crate::models::memory::MemoryBus;

use super::{CPU, Flag, Register};

impl CPU {

    pub fn step(&mut self,mem: &mut MemoryBus)->u8{

        let op = self.fetch_byte(mem);

        let cycle = match op {
            0x00 =>{
                self.nop();
                4
            }
            0x3E=>{
                let val = self.fetch_byte(mem);
                self.ld_r_d8(Register::A, val);
                8
            }
            0x06=>{
                let val = self.fetch_byte(mem);
                self.ld_r_d8(Register::B, val);
                8
            }
            0x80=>{
                let val = self.get_b();
                self.add(val);
                4
            }
            0x90=>{
                let val = self.get_b();
                self.sub(val);
                4
            }
            _ =>{
                panic!("Unknow Op code match: cpu/instructions.rs")
            }
            
        };
        self.inc_cycles(cycle);
        cycle as u8
        
    }
    
    fn fetch_byte(&mut self,mem:&MemoryBus)->u8{
        let res = mem.read_byte(self.get_pc());
        self.inc_pc();
        res
    }

    fn fetch_word(&mut self,mem:&MemoryBus)->u16{
        let l = self.fetch_byte(mem);
        let h = self.fetch_byte(mem);
        let res = ((h as u16)<<8)|(l as u16);
        res
    }

    fn inc_cycles(&mut self,count:u64){
        if count <= 0{
            panic!("Invalid cycle count to increment")
        }
        self.total_cycles+= count;
    }
}
