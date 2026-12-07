use gameboy::models::{Flag, cpu};

fn main() {
    let mut cp = cpu::CPU::new();

    let k = cp.get_f(Flag::Carry);
    println!("Hello Gameboy {:}",k);
}
