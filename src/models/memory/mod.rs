mod io;

pub struct MemoryBus{
    data: Box<[u8;65536]>,
}

impl MemoryBus{
    pub fn new()-> Self{
        Self { data: vec![0u8; 65536]
            .into_boxed_slice()
            .try_into()
            .unwrap(),
        }
    }
}