mod arithmetic_16bit;
mod arithmetic_8bit;
mod controlflow;
mod flags;
mod instructions;
mod load_16bit;
mod logical;
mod reg2reg;
mod registers;

pub use flags::Flag;
pub use registers::Register;
pub use registers::RegisterPair;

pub struct CPU {
    a: u8,
    bc: u16,
    de: u16,
    hl: u16,
    f: u8,
    sp: u16,
    pc: u16,

    total_cycles: u64,
}
impl CPU {
    pub fn new() -> Self {
        Self {
            a: 0x00,
            bc: 0x0000,
            de: 0x0000,
            hl: 0x0000,
            f: 0x00,
            pc: 0x0000,
            sp: 0x0000,

            total_cycles: 0,
        }
    }
}
