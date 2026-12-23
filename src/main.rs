#[derive(Clone, Copy)]
enum Instruction {
    Add  { rd: usize, rs1: usize, rs2: usize },
    Addi { rd: usize, rs1: usize, imm: i16 },
    Sub  { rd: usize, rs1: usize, rs2: usize },
    Jne  { rs1: usize, rs2: usize, offset: i16}
}

struct Cpu {
    regs: [u64; 16],
    pc: usize,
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
            Instruction::Jne { rs1, rs2, offset  } => {
                if self.read(rs1) != self.read(rs2) {
                    self.pc = self.pc.wrapping_add_signed(offset as isize);
                }
            }
        }
    }
    
    fn run(&mut self, program: &[Instruction]) {
        while self.pc < program.len() {
            let instruction = program[self.pc];
            self.pc += 1;
            self.execute(instruction);
        }
    }
    
    
    fn reset(&mut self) {
        self.regs = [0; 16];
    }
}

fn decode(word: u32) -> Instruction {
    let opcode = word & 0xFF;
    let rd = ((word >> 8) & 0xF) as usize;
    let rs1 = ((word >> 12) & 0xF) as usize;
    let rs2 = ((word >> 16) & 0xF) as usize;
    let imm = (word >> 16) as i16;

    match opcode {
        0x01 => Instruction::Add { rd, rs1, rs2 },
        0x02 => Instruction::Addi { rd, rs1, imm },
        0x03 => Instruction::Sub { rd, rs1, rs2 },
        _ => panic!("unknown opcode {opcode:#x}"),
    }
}

fn main() {
    let mut cpu = Cpu { regs: [0; 16], pc:0};

    let program = [
        Instruction::Addi { rd: 1, rs1: 0, imm: 5 },
        Instruction::Add { rd: 2, rs1: 2, rs2: 1 },
        Instruction::Addi { rd: 1, rs1: 1, imm: -1 },
        Instruction::Jne { rs1: 1, rs2: 0, offset: -3 },
    ];
    cpu.run(&program);
    println!("r2 = {}", cpu.read(2));

    cpu.execute(decode(0x0005_0502)); // addi r5, r0, 5
    cpu.execute(decode(0x0001_5603)); // addi r5, r0, 5
    println!("r6 = {}", cpu.read(6));
}