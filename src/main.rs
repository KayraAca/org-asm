enum Instruction {
    Add  { rd: usize, rs1: usize, rs2: usize },
    Addi { rd: usize, rs1: usize, imm: i16 },
    Sub  { rd: usize, rs1: usize, rs2: usize },
}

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

    fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::Add { rd, rs1, rs2 } => {
                let value = self.read(rs1).wrapping_add(self.read(rs2));
                self.write(rd, value);
            }
            Instruction::Addi { rd, rs1, imm } => {
                let value = self.read(rs1).wrapping_add(imm as u64);
                self.write(rd, value);
            }
            Instruction::Sub { rd, rs1, rs2 } => {
                let value = self.read(rs1).wrapping_sub(self.read(rs2));
                self.write(rd, value);
            }
        }
    }

    fn reset(&mut self) {
        self.regs = [0; 16];
    }
}

fn main() {
    let mut cpu = Cpu { regs: [0; 16] };

    cpu.execute(Instruction::Addi { rd: 1, rs1: 0, imm: 5 });
    cpu.execute(Instruction::Addi { rd: 2, rs1: 0, imm: 7 });
    cpu.execute(Instruction::Add { rd: 3, rs1: 1, rs2: 2 });
    cpu.execute(Instruction::Sub { rd: 4, rs1: 1, rs2: 2 });
    println!("r4 = {}", cpu.read(4) as i64);
}