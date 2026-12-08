use crate::models::cpu::{CPU,Flag};
impl CPU{
    pub fn add_hl(&mut self,rr:u16){

        let hl = ((self.get_h() as u16)<<8)|(self.get_l() as u16);

        let res = hl.wrapping_add(rr);

        let half = (hl & 0x0FFF) + (rr & 0x0FFF) > 0x0FFF;
        let full = (hl as u32 + rr as u32) > 0xFFFF;

        self.clear_flag(Flag::Negative);

        if half {
            self.set_flag(Flag::HalfCarry);
        }else{
            self.clear_flag(Flag::HalfCarry);
        }

        if full{
            self.set_flag(Flag::Carry);
        }else{
            self.clear_flag(Flag::Carry);
        }

        self.set_h(((res&0xFF00)>> 8) as u8);
        self.set_l((res&0x00FF) as u8);
    }
}