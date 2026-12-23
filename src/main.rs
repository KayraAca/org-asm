struct Cpu {
    regs: [u64; 16],
}

impl Cpu {
    fn read(&self, r: usize) -> u64 {
        self.regs[r]
    }

    fn write(&mut self, r: usize, value: u64) {
        if r != 0 {
            self.regs[r] = value;
        }
    }

    fn reset(&mut self) {
        self.regs = [0; 16];
    }
}

fn main() {
    let mut cpu = Cpu { regs: [0; 16] };

    cpu.write(1, 5);
    cpu.write(2, 7);
    cpu.write(3, cpu.read(1).wrapping_add(cpu.read(2)));
    cpu.write(0, 99); // should be ignored

    println!("r3 = {}, r0 = {}", cpu.read(3), cpu.read(0));
}