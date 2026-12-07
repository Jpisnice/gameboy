#[repr(u8)]
pub enum Flag {
    Carry = 0x10,
    HalfCarry = 0x20,
    Negative = 0x40,
    Zero = 0x80,
}