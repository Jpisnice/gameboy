pub struct CPU {
    a: u8,
    bc: u16,
    de: u16,
    hl: u16,
    f: u8,
    sp: u16,
    pc: u16,
}

impl CPU{

    pub fn new() -> Self{
        Self{
            a:0x00,
            bc:0x0000,
            de:0x0000,
            hl:0x0000,
            f:0x00,
            pc:0x0000,
            sp:0x0000,
        }
    }

    pub fn get_a(&self)->u8{
        let reg:u8 = self.a;
        reg
    }
    pub fn get_b(&self)->u8{
        let reg:u16 = self.bc;

        ((reg & 0xFF00)>>8) as u8
    }

    pub fn get_c(&self)->u8{
        let reg:u16 = self.bc;

        (reg & 0x00FF) as u8
    }
    pub fn get_d(&self)->u8{
        let reg:u16 = self.de;

        ((reg & 0xFF00)>>8) as u8
    }

    pub fn get_e(&self)->u8{
        let reg:u16 = self.de;

        (reg & 0x00FF) as u8
    }
    pub fn get_h(&self)->u8{
        let reg:u16 = self.hl;

        ((reg & 0xFF00)>>8) as u8
    }

    pub fn get_l(&self)->u8{
        let reg:u16 = self.hl;

        (reg & 0x00FF) as u8
    }

    pub fn get_pc(&self)->u16{
        let reg:u16 = self.pc;
        reg
    }

    pub fn get_sp(&self)->u16{
        let reg:u16 = self.sp;
        reg
    }

    pub fn get_f(&self)->u8{
        let reg:u8 = self.f;
        reg
    }

    pub fn set_b(&mut self,val:u8){

        //clear B,shift val by 8 places up and place in place of B
        self.bc = ((val as u16) << 8)|(self.bc&0x00FF)
        
    }
    pub fn set_c(&mut self,val:u8){
        //clear C and place val in place of C
        self.bc = (self.bc&0xFF00)|val as u16
    }

    pub fn set_d(&mut self,val:u8){

        //clear D,shift val by 8 places up and place in place of D
        self.de = ((val as u16) << 8)|(self.de&0x00FF)
        
    }
    pub fn set_e(&mut self,val:u8){
        //clear E and place val in place of E
        self.de = (self.de&0xFF00)|val as u16
    }

    pub fn set_h(&mut self,val:u8){

        //clear H,shift val by 8 places up and place in place of H
        self.hl = ((val as u16) << 8)|(self.hl&0x00FF)
        
    }
    
    pub fn set_l(&mut self,val:u8){
        //clear L and place val in place of L
        self.hl = (self.hl&0xFF00)|val as u16
    }

    pub fn set_f(&mut self,val:u8){
        self.f = (self.f&0x00)|val as u8
    }

    pub fn set_a(&mut self,val:u8){
        self.a = (self.a&0x00)|val as u8
    }

    pub fn set_pc(&mut self,val:u16){
        self.pc = (self.pc&0x0000)|val as u16
    }

    pub fn set_sp(&mut self,val:u16){
        self.sp = (self.sp&0x0000)|val as u16
    }
}
