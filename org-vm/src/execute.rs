use crate::instruction::Instruction;
use crate::vm::{FaultKind, Vm};

/// The only host call the VM handles itself
const HALT: u64 = 0;

// Keep the low 32 bits and sign-extend them
fn sext32(value: u64) -> u64 {
    value as i32 as i64 as u64
}

impl Vm<'_> {
    // Offsets count instructions (4 bytes each) from the next instruction
    fn branch(&mut self, offset: i64) {
        self.pc = self.pc.wrapping_add((offset * 4) as u64);
    }

    // Atomics must be aligned
    fn load_atomic(&self, addr: u64, size: usize) -> Result<u64, FaultKind> {
        if addr % size as u64 != 0 {
            return Err(FaultKind::Misaligned(addr));
        }
        self.load(addr, size)
    }

    /// Returns `Some(exit code)` if the program halted
    pub(crate) fn execute(&mut self, instruction: Instruction) -> Result<Option<u64>, FaultKind> {
        use Instruction::*;

        match instruction {
            // Arithmetic
            Add { rd, rs1, rs2 } => self.set_reg(rd, self.reg(rs1).wrapping_add(self.reg(rs2))),
            Sub { rd, rs1, rs2 } => self.set_reg(rd, self.reg(rs1).wrapping_sub(self.reg(rs2))),
            Mul { rd, rs1, rs2 } => self.set_reg(rd, self.reg(rs1).wrapping_mul(self.reg(rs2))),
            Mulh { rd, rs1, rs2 } => self.set_reg(
                rd,
                ((self.reg(rs1) as i64 as i128 * self.reg(rs2) as i64 as i128) >> 64) as u64,
            ),
            Mulhu { rd, rs1, rs2 } => self.set_reg(
                rd,
                ((self.reg(rs1) as u128 * self.reg(rs2) as u128) >> 64) as u64,
            ),
            Div { rd, rs1, rs2 } => {
                let (a, b) = (self.reg(rs1) as i64, self.reg(rs2) as i64);
                let value = if b == 0 { -1 } else { a.wrapping_div(b) };
                self.set_reg(rd, value as u64);
            }
            Rem { rd, rs1, rs2 } => {
                let (a, b) = (self.reg(rs1) as i64, self.reg(rs2) as i64);
                let value = if b == 0 { a } else { a.wrapping_rem(b) };
                self.set_reg(rd, value as u64);
            }
            Divu { rd, rs1, rs2 } => self.set_reg(
                rd,
                self.reg(rs1).checked_div(self.reg(rs2)).unwrap_or(u64::MAX),
            ),
            Remu { rd, rs1, rs2 } => self.set_reg(
                rd,
                self.reg(rs1)
                    .checked_rem(self.reg(rs2))
                    .unwrap_or(self.reg(rs1)),
            ),
            // Arithmetic with immediate
            Addi { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1).wrapping_add(imm as u64)),
            // Bitwise
            And { rd, rs1, rs2 } => self.set_reg(rd, self.reg(rs1) & self.reg(rs2)),
            Or { rd, rs1, rs2 } => self.set_reg(rd, self.reg(rs1) | self.reg(rs2)),
            Xor { rd, rs1, rs2 } => self.set_reg(rd, self.reg(rs1) ^ self.reg(rs2)),
            // Bitwise with immediate
            Andi { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1) & (imm as u16 as u64)),
            Ori { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1) | (imm as u16 as u64)),
            Xori { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1) ^ (imm as u64)),
            // Shifts
            Sll { rd, rs1, rs2 } => {
                self.set_reg(rd, self.reg(rs1).wrapping_shl(self.reg(rs2) as u32))
            }
            Slr { rd, rs1, rs2 } => {
                self.set_reg(rd, self.reg(rs1).wrapping_shr(self.reg(rs2) as u32))
            }
            Sar { rd, rs1, rs2 } => self.set_reg(
                rd,
                (self.reg(rs1) as i64).wrapping_shr(self.reg(rs2) as u32) as u64,
            ),
            Ror { rd, rs1, rs2 } => {
                self.set_reg(rd, self.reg(rs1).rotate_right(self.reg(rs2) as u32))
            }
            // Shifts with immediate
            Slli { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1).wrapping_shl(imm as u32)),
            Slri { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1).wrapping_shr(imm as u32)),
            Sari { rd, rs1, imm } => {
                self.set_reg(rd, (self.reg(rs1) as i64).wrapping_shr(imm as u32) as u64)
            }
            Rori { rd, rs1, imm } => self.set_reg(rd, self.reg(rs1).rotate_right(imm as u32)),
            // Compare
            Seq { rd, rs1, rs2 } => self.set_reg(rd, (self.reg(rs1) == self.reg(rs2)) as u64),
            Sne { rd, rs1, rs2 } => self.set_reg(rd, (self.reg(rs1) != self.reg(rs2)) as u64),
            Sgt { rd, rs1, rs2 } => {
                self.set_reg(rd, ((self.reg(rs1) as i64) > (self.reg(rs2) as i64)) as u64)
            }
            Sge { rd, rs1, rs2 } => self.set_reg(
                rd,
                ((self.reg(rs1) as i64) >= (self.reg(rs2) as i64)) as u64,
            ),
            Sgtu { rd, rs1, rs2 } => self.set_reg(rd, (self.reg(rs1) > self.reg(rs2)) as u64),
            Sgeu { rd, rs1, rs2 } => self.set_reg(rd, (self.reg(rs1) >= self.reg(rs2)) as u64),
            // Compare with immediate
            Seqi { rd, rs1, imm } => self.set_reg(rd, (self.reg(rs1) == imm as u64) as u64),
            Snei { rd, rs1, imm } => self.set_reg(rd, (self.reg(rs1) != imm as u64) as u64),
            Sgei { rd, rs1, imm } => {
                self.set_reg(rd, ((self.reg(rs1) as i64) >= imm as i64) as u64)
            }
            Sgeui { rd, rs1, imm } => self.set_reg(rd, (self.reg(rs1) >= imm as u64) as u64),
            Slei { rd, rs1, imm } => {
                self.set_reg(rd, ((self.reg(rs1) as i64) <= imm as i64) as u64)
            }
            Sleui { rd, rs1, imm } => self.set_reg(rd, (self.reg(rs1) <= imm as u64) as u64),
            // Branches
            Jeq { rs1, rs2, offset } => {
                if self.reg(rs1) == self.reg(rs2) {
                    self.branch(offset as i64)
                }
            }
            Jne { rs1, rs2, offset } => {
                if self.reg(rs1) != self.reg(rs2) {
                    self.branch(offset as i64)
                }
            }
            Jgt { rs1, rs2, offset } => {
                if (self.reg(rs1) as i64) > (self.reg(rs2) as i64) {
                    self.branch(offset as i64)
                }
            }
            Jge { rs1, rs2, offset } => {
                if (self.reg(rs1) as i64) >= (self.reg(rs2) as i64) {
                    self.branch(offset as i64)
                }
            }
            Jgtu { rs1, rs2, offset } => {
                if self.reg(rs1) > self.reg(rs2) {
                    self.branch(offset as i64)
                }
            }
            Jgeu { rs1, rs2, offset } => {
                if self.reg(rs1) >= self.reg(rs2) {
                    self.branch(offset as i64)
                }
            }
            // Jumps
            Jal { rd, imm } => {
                self.set_reg(rd, self.pc);
                self.branch(imm as i64);
            }
            // Jumps
            Jalr { rd, rs1, imm } => {
                let target = self.reg(rs1).wrapping_add(imm as u64);
                self.set_reg(rd, self.pc);
                self.pc = target;
            }
            // Loads
            Ld8 { rd, rs1, imm } => self.set_reg(
                rd,
                self.load(self.reg(rs1).wrapping_add(imm as u64), 1)? as i8 as i64 as u64,
            ),
            Ld16 { rd, rs1, imm } => self.set_reg(
                rd,
                self.load(self.reg(rs1).wrapping_add(imm as u64), 2)? as i16 as i64 as u64,
            ),
            Ld32 { rd, rs1, imm } => self.set_reg(
                rd,
                self.load(self.reg(rs1).wrapping_add(imm as u64), 4)? as i32 as i64 as u64,
            ),
            Ld64 { rd, rs1, imm } => {
                self.set_reg(rd, self.load(self.reg(rs1).wrapping_add(imm as u64), 8)?)
            }
            Ldu8 { rd, rs1, imm } => {
                self.set_reg(rd, self.load(self.reg(rs1).wrapping_add(imm as u64), 1)?)
            }
            Ldu16 { rd, rs1, imm } => {
                self.set_reg(rd, self.load(self.reg(rs1).wrapping_add(imm as u64), 2)?)
            }
            Ldu32 { rd, rs1, imm } => {
                self.set_reg(rd, self.load(self.reg(rs1).wrapping_add(imm as u64), 4)?)
            }
            // Stores (rd holds the value to store)
            St8 { rd, rs1, imm } => {
                self.store(self.reg(rs1).wrapping_add(imm as u64), 1, self.reg(rd))?
            }
            St16 { rd, rs1, imm } => {
                self.store(self.reg(rs1).wrapping_add(imm as u64), 2, self.reg(rd))?
            }
            St32 { rd, rs1, imm } => {
                self.store(self.reg(rs1).wrapping_add(imm as u64), 4, self.reg(rd))?
            }
            St64 { rd, rs1, imm } => {
                self.store(self.reg(rs1).wrapping_add(imm as u64), 8, self.reg(rd))?
            }
            // Addresses
            Lea { rd, imm } => self.set_reg(rd, self.pc.wrapping_add(imm as u64)),
            Leah { rd, imm } => self.set_reg(rd, self.pc.wrapping_add((imm as i64 as u64) << 16)),
            // Load immediate: set one 16-bit chunk, sign-extend above it
            Li1 { rd, imm } => self.set_reg(
                rd,
                sext32((self.reg(rd) & 0xFFFF) | ((imm as u16 as u64) << 16)),
            ),
            Li2 { rd, imm } => self.set_reg(
                rd,
                ((((self.reg(rd) & 0xFFFF_FFFF) | ((imm as u16 as u64) << 32)) << 16) as i64 >> 16)
                    as u64,
            ),
            Li3 { rd, imm } => self.set_reg(
                rd,
                (self.reg(rd) & 0xFFFF_FFFF_FFFF) | ((imm as u16 as u64) << 48),
            ),
            // 32-bit
            Add32 { rd, rs1, rs2 } => {
                self.set_reg(rd, sext32(self.reg(rs1).wrapping_add(self.reg(rs2))))
            }
            Sub32 { rd, rs1, rs2 } => {
                self.set_reg(rd, sext32(self.reg(rs1).wrapping_sub(self.reg(rs2))))
            }
            Mul32 { rd, rs1, rs2 } => {
                self.set_reg(rd, sext32(self.reg(rs1).wrapping_mul(self.reg(rs2))))
            }
            // 32-bit with immediate
            Addi32 { rd, rs1, imm } => {
                self.set_reg(rd, sext32(self.reg(rs1).wrapping_add(imm as u64)))
            }
            // 32-bit shifts
            Sll32 { rd, rs1, rs2 } => self.set_reg(
                rd,
                sext32((self.reg(rs1) as u32).wrapping_shl(self.reg(rs2) as u32) as u64),
            ),
            Slr32 { rd, rs1, rs2 } => self.set_reg(
                rd,
                sext32((self.reg(rs1) as u32).wrapping_shr(self.reg(rs2) as u32) as u64),
            ),
            Sar32 { rd, rs1, rs2 } => self.set_reg(
                rd,
                (self.reg(rs1) as i32).wrapping_shr(self.reg(rs2) as u32) as i64 as u64,
            ),
            Ror32 { rd, rs1, rs2 } => self.set_reg(
                rd,
                sext32((self.reg(rs1) as u32).rotate_right(self.reg(rs2) as u32) as u64),
            ),
            // 32-bit shifts with immediate
            Slli32 { rd, rs1, imm } => self.set_reg(
                rd,
                sext32((self.reg(rs1) as u32).wrapping_shl(imm as u32) as u64),
            ),
            Slri32 { rd, rs1, imm } => self.set_reg(
                rd,
                sext32((self.reg(rs1) as u32).wrapping_shr(imm as u32) as u64),
            ),
            Sari32 { rd, rs1, imm } => self.set_reg(
                rd,
                (self.reg(rs1) as i32).wrapping_shr(imm as u32) as i64 as u64,
            ),
            Rori32 { rd, rs1, imm } => self.set_reg(
                rd,
                sext32((self.reg(rs1) as u32).rotate_right(imm as u32) as u64),
            ),
            // Atomics (rd: expected value in, old value out)
            Cas32 { rd, rs1, rs2 } => {
                let old = sext32(self.load_atomic(self.reg(rs1), 4)?);
                if old as u32 == self.reg(rd) as u32 {
                    self.store(self.reg(rs1), 4, self.reg(rs2))?;
                }
                self.set_reg(rd, old);
            }
            Cas64 { rd, rs1, rs2 } => {
                let old = self.load_atomic(self.reg(rs1), 8)?;
                if old == self.reg(rd) {
                    self.store(self.reg(rs1), 8, self.reg(rs2))?;
                }
                self.set_reg(rd, old);
            }
            // Other
            Fence => {} // nothing to do with a single core,
            Hcall { data, code, imm } => {
                let number = self.reg(code).wrapping_add(imm as u64);
                let value = self.reg(data);
                if number == HALT {
                    return Ok(Some(value));
                }
                (self.host)(number, value);
            }
        }

        Ok(None)
    }
}
