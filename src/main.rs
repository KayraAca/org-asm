#[derive(Clone, Copy)]
enum Instruction {
    Add  { rd: usize, rs1: usize, rs2: usize },
    Addi { rd: usize, rs1: usize, imm: i16 },
    Sub  { rd: usize, rs1: usize, rs2: usize },
    Jne  { rs1: usize, rs2: usize, offset: i16},
    Hcall { data: usize, code: usize, imm: i16 },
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
            Instruction::Hcall { data, code, imm } => {
                let number = self.read(code).wrapping_add(imm as u64);
                let value = self.read(data);
                match number {
                    0 => std::process::exit(value as i32),
                    1 => println!("{}", value as i64),
                    _ => panic!("unknown hcall {number}"),
                }
            }
        }
    }
    
    fn run(&mut self, program: &[u32]) {
        while self.pc < program.len() {
            let instruction = decode(program[self.pc]);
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
        0x04 => Instruction::Jne { rs1: rd, rs2: rs1, offset: imm },
        0x05 => Instruction::Hcall { data: rd, code: rs1, imm },
        _ => panic!("unknown opcode {opcode:#x}"),
    }
}

fn main() {
    let mut cpu = Cpu { regs: [0; 16], pc:0};

    let program = [
        0x0005_0102, // addi r1, r0, 5
        0x0001_2201, // add  r2, r2, r1
        0xFFFF_1102, // addi r1, r1, -1
        0xFFFD_0104, // jne  r1, r0, -3
        0x0001_0205, // hcall: print r2
        0x0000_0005, // hcall: exit with code 0
    ];
    cpu.run(&program);
}