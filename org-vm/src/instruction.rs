#[derive(Clone, Copy)]
pub(crate) enum Instruction {
    // Arithmetic
    Add { rd: usize, rs1: usize, rs2: usize },
    Sub { rd: usize, rs1: usize, rs2: usize },
    Mul { rd: usize, rs1: usize, rs2: usize },
    Mulh { rd: usize, rs1: usize, rs2: usize },
    Mulhu { rd: usize, rs1: usize, rs2: usize },
    Div { rd: usize, rs1: usize, rs2: usize },
    Rem { rd: usize, rs1: usize, rs2: usize },
    Divu { rd: usize, rs1: usize, rs2: usize },
    Remu { rd: usize, rs1: usize, rs2: usize },
    // Arithmetic with immediate
    Addi { rd: usize, rs1: usize, imm: i16 },
    // Bitwise
    And { rd: usize, rs1: usize, rs2: usize },
    Or { rd: usize, rs1: usize, rs2: usize },
    Xor { rd: usize, rs1: usize, rs2: usize },
    // Bitwise with immediate
    Andi { rd: usize, rs1: usize, imm: i16 },
    Ori { rd: usize, rs1: usize, imm: i16 },
    Xori { rd: usize, rs1: usize, imm: i16 },
    // Shifts
    Sll { rd: usize, rs1: usize, rs2: usize },
    Slr { rd: usize, rs1: usize, rs2: usize },
    Sar { rd: usize, rs1: usize, rs2: usize },
    Ror { rd: usize, rs1: usize, rs2: usize },
    // Shifts with immediate
    Slli { rd: usize, rs1: usize, imm: i16 },
    Slri { rd: usize, rs1: usize, imm: i16 },
    Sari { rd: usize, rs1: usize, imm: i16 },
    Rori { rd: usize, rs1: usize, imm: i16 },
    // Compare
    Seq { rd: usize, rs1: usize, rs2: usize },
    Sne { rd: usize, rs1: usize, rs2: usize },
    Sgt { rd: usize, rs1: usize, rs2: usize },
    Sge { rd: usize, rs1: usize, rs2: usize },
    Sgtu { rd: usize, rs1: usize, rs2: usize },
    Sgeu { rd: usize, rs1: usize, rs2: usize },
    // Compare with immediate
    Seqi { rd: usize, rs1: usize, imm: i16 },
    Snei { rd: usize, rs1: usize, imm: i16 },
    Sgei { rd: usize, rs1: usize, imm: i16 },
    Sgeui { rd: usize, rs1: usize, imm: i16 },
    Slei { rd: usize, rs1: usize, imm: i16 },
    Sleui { rd: usize, rs1: usize, imm: i16 },
    // Branches
    Jeq { rs1: usize, rs2: usize, offset: i16 },
    Jne { rs1: usize, rs2: usize, offset: i16 },
    Jgt { rs1: usize, rs2: usize, offset: i16 },
    Jge { rs1: usize, rs2: usize, offset: i16 },
    Jgtu { rs1: usize, rs2: usize, offset: i16 },
    Jgeu { rs1: usize, rs2: usize, offset: i16 },
    // Jumps
    Jal { rd: usize, imm: i32 },
    // Jumps
    Jalr { rd: usize, rs1: usize, imm: i16 },
    // Loads
    Ld8 { rd: usize, rs1: usize, imm: i16 },
    Ld16 { rd: usize, rs1: usize, imm: i16 },
    Ld32 { rd: usize, rs1: usize, imm: i16 },
    Ld64 { rd: usize, rs1: usize, imm: i16 },
    Ldu8 { rd: usize, rs1: usize, imm: i16 },
    Ldu16 { rd: usize, rs1: usize, imm: i16 },
    Ldu32 { rd: usize, rs1: usize, imm: i16 },
    // Stores (rd holds the value to store)
    St8 { rd: usize, rs1: usize, imm: i16 },
    St16 { rd: usize, rs1: usize, imm: i16 },
    St32 { rd: usize, rs1: usize, imm: i16 },
    St64 { rd: usize, rs1: usize, imm: i16 },
    // Addresses
    Lea { rd: usize, imm: i32 },
    Leah { rd: usize, imm: i32 },
    // Load immediate: set one 16-bit chunk, sign-extend above it
    Li1 { rd: usize, imm: i16 },
    Li2 { rd: usize, imm: i16 },
    Li3 { rd: usize, imm: i16 },
    // 32-bit
    Add32 { rd: usize, rs1: usize, rs2: usize },
    Sub32 { rd: usize, rs1: usize, rs2: usize },
    Mul32 { rd: usize, rs1: usize, rs2: usize },
    // 32-bit with immediate
    Addi32 { rd: usize, rs1: usize, imm: i16 },
    // 32-bit shifts
    Sll32 { rd: usize, rs1: usize, rs2: usize },
    Slr32 { rd: usize, rs1: usize, rs2: usize },
    Sar32 { rd: usize, rs1: usize, rs2: usize },
    Ror32 { rd: usize, rs1: usize, rs2: usize },
    // 32-bit shifts with immediate
    Slli32 { rd: usize, rs1: usize, imm: i16 },
    Slri32 { rd: usize, rs1: usize, imm: i16 },
    Sari32 { rd: usize, rs1: usize, imm: i16 },
    Rori32 { rd: usize, rs1: usize, imm: i16 },
    // Atomics (rd: expected value in, old value out)
    Cas32 { rd: usize, rs1: usize, rs2: usize },
    Cas64 { rd: usize, rs1: usize, rs2: usize },
    // Other
    Fence,
    Hcall { data: usize, code: usize, imm: i16 },
}

pub(crate) fn decode(word: u32) -> Option<Instruction> {
    use Instruction::*;

    let opcode = word & 0xFF;
    let rd = ((word >> 8) & 0xF) as usize;
    let rs1 = ((word >> 12) & 0xF) as usize;
    let rs2 = ((word >> 16) & 0xF) as usize;
    let imm = (word >> 16) as i16;
    let imm20 = (word as i32) >> 12;

    let instruction = match opcode {
        // Numbers will be adjusted
        0x01 => Add { rd, rs1, rs2 },
        0x02 => Addi { rd, rs1, imm },
        0x03 => Sub { rd, rs1, rs2 },
        0x04 => Jne {
            rs1: rd,
            rs2: rs1,
            offset: imm,
        },
        0x05 => Hcall {
            data: rd,
            code: rs1,
            imm,
        },
        0x06 => Mul { rd, rs1, rs2 },
        0x07 => Div { rd, rs1, rs2 },
        0x08 => Rem { rd, rs1, rs2 },
        0x09 => Divu { rd, rs1, rs2 },
        0x0A => Remu { rd, rs1, rs2 },
        0x0B => Mulh { rd, rs1, rs2 },
        0x0C => Mulhu { rd, rs1, rs2 },
        0x0D => And { rd, rs1, rs2 },
        0x0E => Or { rd, rs1, rs2 },
        0x0F => Xor { rd, rs1, rs2 },
        0x10 => Andi { rd, rs1, imm },
        0x11 => Ori { rd, rs1, imm },
        0x12 => Xori { rd, rs1, imm },
        0x13 => Sll { rd, rs1, rs2 },
        0x14 => Slr { rd, rs1, rs2 },
        0x15 => Sar { rd, rs1, rs2 },
        0x16 => Ror { rd, rs1, rs2 },
        0x17 => Slli { rd, rs1, imm },
        0x18 => Slri { rd, rs1, imm },
        0x19 => Sari { rd, rs1, imm },
        0x1A => Rori { rd, rs1, imm },
        0x1B => Seq { rd, rs1, rs2 },
        0x1C => Sne { rd, rs1, rs2 },
        0x1D => Sgt { rd, rs1, rs2 },
        0x1E => Sge { rd, rs1, rs2 },
        0x1F => Sgtu { rd, rs1, rs2 },
        0x20 => Sgeu { rd, rs1, rs2 },
        0x21 => Seqi { rd, rs1, imm },
        0x22 => Snei { rd, rs1, imm },
        0x23 => Sgei { rd, rs1, imm },
        0x24 => Sgeui { rd, rs1, imm },
        0x25 => Slei { rd, rs1, imm },
        0x26 => Sleui { rd, rs1, imm },
        0x27 => Jeq {
            rs1: rd,
            rs2: rs1,
            offset: imm,
        },
        0x28 => Jgt {
            rs1: rd,
            rs2: rs1,
            offset: imm,
        },
        0x29 => Jge {
            rs1: rd,
            rs2: rs1,
            offset: imm,
        },
        0x2A => Jgtu {
            rs1: rd,
            rs2: rs1,
            offset: imm,
        },
        0x2B => Jgeu {
            rs1: rd,
            rs2: rs1,
            offset: imm,
        },
        0x2C => Jal { rd, imm: imm20 },
        0x2D => Jalr { rd, rs1, imm },
        0x2E => Ld8 { rd, rs1, imm },
        0x2F => Ld16 { rd, rs1, imm },
        0x30 => Ld32 { rd, rs1, imm },
        0x31 => Ld64 { rd, rs1, imm },
        0x32 => Ldu8 { rd, rs1, imm },
        0x33 => Ldu16 { rd, rs1, imm },
        0x34 => Ldu32 { rd, rs1, imm },
        0x35 => St8 { rd, rs1, imm },
        0x36 => St16 { rd, rs1, imm },
        0x37 => St32 { rd, rs1, imm },
        0x38 => St64 { rd, rs1, imm },
        0x39 => Lea { rd, imm: imm20 },
        0x3A => Leah { rd, imm: imm20 },
        0x3B => Li1 { rd, imm },
        0x3C => Li2 { rd, imm },
        0x3D => Li3 { rd, imm },
        0x3E => Add32 { rd, rs1, rs2 },
        0x3F => Sub32 { rd, rs1, rs2 },
        0x40 => Mul32 { rd, rs1, rs2 },
        0x41 => Addi32 { rd, rs1, imm },
        0x42 => Sll32 { rd, rs1, rs2 },
        0x43 => Slr32 { rd, rs1, rs2 },
        0x44 => Sar32 { rd, rs1, rs2 },
        0x45 => Ror32 { rd, rs1, rs2 },
        0x46 => Slli32 { rd, rs1, imm },
        0x47 => Slri32 { rd, rs1, imm },
        0x48 => Sari32 { rd, rs1, imm },
        0x49 => Rori32 { rd, rs1, imm },
        0x4A => Cas32 { rd, rs1, rs2 },
        0x4B => Cas64 { rd, rs1, rs2 },
        0x4C => Fence,
        _ => return None,
    };

    Some(instruction)
}
