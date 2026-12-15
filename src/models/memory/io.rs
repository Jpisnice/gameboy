use crate::models::memory::{MemoryBus};
impl MemoryBus {
    ///
    /// Read from memeory address
    pub fn read_byte(&self, addr: u16) -> u8 {
        self.data[addr as usize]
    }

    pub fn write_byte(&mut self, addr: u16, value: u8) {
        self.data[addr as usize] = value;
    }
}