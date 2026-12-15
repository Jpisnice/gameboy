use crate::models::cpu::{CPU, Flag,RegisterPair};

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
    pub fn inc_rr(&mut self, rr: RegisterPair) {
        let h: u8;
        let l: u8;

        let res: u16;

        match rr {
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

    pub fn dec_rr(&mut self, rr: RegisterPair) {
        let h: u8;
        let l: u8;

        let res: u16;

        match rr {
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

    pub fn add_sp_e8(&mut self,e8:u8){
        let signed = e8 as i8;
        let signed_16 = signed as i16;
        
        let res = (self.get_sp() as i16).wrapping_add(signed_16) as u16;

        let half = ((self.get_sp() & 0x0F) + ((e8 as u16) & 0x0F)) > 0x0F;
        let carry = ((self.get_sp() & 0xFF) + (e8 as u16)) > 0xFF;
        
        self.clear_flag(Flag::Zero);
        self.clear_flag(Flag::Negative);

        if half{
            self.set_flag(Flag::HalfCarry);
        }else{
            self.clear_flag(Flag::HalfCarry);
        }

        if carry{
            self.set_flag(Flag::Carry);
        }else{
            self.clear_flag(Flag::Carry);
        }

        self.set_sp(res);
        
    }

    pub fn ld_hl_sp_e8(&mut self,e8:u8){
        let signed = e8 as i8;
        let signed_16 = signed as i16;
        let sp = self.get_sp();
        let res = (sp as i16).wrapping_add(signed_16) as u16;

        let half = ((sp & 0x0F) + ((e8 as u16) & 0x0F)) > 0x0F;
        let carry = ((sp & 0xFF) + (e8 as u16)) > 0xFF;
        
        self.clear_flag(Flag::Zero);
        self.clear_flag(Flag::Negative);

        if half{
            self.set_flag(Flag::HalfCarry);
        }else{
            self.clear_flag(Flag::HalfCarry);
        }

        if carry{
            self.set_flag(Flag::Carry);
        }else{
            self.clear_flag(Flag::Carry);
        }

        self.set_h(((res&0xFF00) >> 8)as u8);

        self.set_l((res&0x00FF) as u8);
        
    }

    pub fn ld_sp_hl(&mut self){

     let h:u8 =  self.get_h();
     let l:u8 = self.get_l();

     let val:u16 = ((h as u16)<<8)|(l as u16); 
     self.set_sp(val);
     
    }

    pub fn ld_rr_d16(&mut self,rr:RegisterPair,val:u16){

        //break down the val into high and low
        let h:u8 = ((val & 0xFF00 )>>8) as u8;
        let l:u8 = (val & 0x00FF) as u8;
        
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
        }
    }

    pub fn ld_a16_sp(){
        let k:u16 = 0x039;
    }
}
