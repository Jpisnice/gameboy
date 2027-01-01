use crate::models::memory::MemoryBus;
impl MemoryBus {
    ///
    /// Read from memeory address
    pub fn read_byte(&self, addr: u16) -> u8 {
        self.data[addr as usize]
    }

    pub fn write_byte(&mut self, addr: u16, value: u8) {
        self.data[addr as usize] = value;
    }

    pub fn read_word(& self,addr:u16)->u16{
        let b1 = self.read_byte(addr) as u16;
        let b2 =  (self.read_byte(addr.wrapping_add(1)) as u16)<<8;

        b1|b2
    }

    pub fn write_word(&mut self,addr: u16,value: u16){
        let h = ((value&0xFF00) >>8) as u8;
        let l = (value&0x00FF) as u8;

        self.write_byte(addr, l);
        self.write_byte(addr.wrapping_add(1), h);
        
    }
}
