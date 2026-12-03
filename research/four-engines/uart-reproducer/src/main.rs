use rvemu::emulator::Emulator;
use std::{thread, time::Duration};

fn main() {
    for dropped in 0..=100 {
        if dropped % 25 == 0 {
            println!("dropped={dropped}");
            thread::sleep(Duration::from_secs(if dropped == 100 { 12 } else { 4 }));
        }
        if dropped < 100 {
            let emulator = Emulator::new();
            drop(emulator);
        }
    }
}
