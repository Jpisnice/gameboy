#[repr(u8)]
pub enum Flag {
    Carry = 0x10,     //Full carry
    HalfCarry = 0x20, //Half carry
    Negative = 0x40,  //result negative
    Zero = 0x80,      //Result Zero
}
