pub struct RegisterPair{
    high:u8,
    low:u8
}

pub struct CPU{
    A :RegisterPair,
    BC : RegisterPair,
    DE : RegisterPair,
    HL : RegisterPair,
}
