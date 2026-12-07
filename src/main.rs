use gameboy::models::cpu::{CPU, Flag};

fn main() {
    let mut cp = CPU::new();

    let k = cp.get_flag(Flag::Carry);
    println!("Hello Gameboy {:}", k);
}
