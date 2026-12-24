use crate::instruction::decode;

pub struct Vm<'a> {
    mem: &'a mut [u8],
    regs: [u64; 16],
    pub(crate) pc: u64,
    pub(crate) host: Box<dyn FnMut(u64, u64) + 'a>, // code, data
}

/// Why `run` returned
#[derive(Debug)]
pub enum Stop {
    Halted { code: u64 },
    StepLimit,
    Fault { kind: FaultKind, pc: u64 },
}

#[derive(Debug)]
pub enum FaultKind {
    BadAddress(u64),
    Misaligned(u64),
    BadOpcode(u8),
}

impl<'a> Vm<'a> {
    pub fn new(mem: &'a mut [u8], host: impl FnMut(u64, u64) + 'a) -> Self {
        Vm {
            mem,
            regs: [0; 16],
            pc: 0,
            host: Box::new(host),
        }
    }

    /// Register number must be 0 to 15
    pub fn reg(&self, r: usize) -> u64 {
        self.regs[r]
    }

    /// Writes to r0 are ignored
    pub fn set_reg(&mut self, r: usize, value: u64) {
        if r != 0 {
            self.regs[r] = value;
        }
    }

    pub fn pc(&self) -> u64 {
        self.pc
    }

    pub fn set_pc(&mut self, pc: u64) {
        self.pc = pc;
    }

    // Turn an address and size into a range that is inside memory
    fn range(&self, addr: u64, size: usize) -> Result<std::ops::Range<usize>, FaultKind> {
        usize::try_from(addr)
            .ok()
            .and_then(|start| Some(start..start.checked_add(size)?))
            .filter(|range| range.end <= self.mem.len())
            .ok_or(FaultKind::BadAddress(addr))
    }

    /// Read `size` (up to 8) bytes, little-endian, zero-extended
    pub fn load(&self, addr: u64, size: usize) -> Result<u64, FaultKind> {
        let range = self.range(addr, size)?;
        let mut bytes = [0; 8];
        bytes[..size].copy_from_slice(&self.mem[range]);
        Ok(u64::from_le_bytes(bytes))
    }

    /// Write the low `size` (up to 8) bytes of `value`
    pub fn store(&mut self, addr: u64, size: usize, value: u64) -> Result<(), FaultKind> {
        let range = self.range(addr, size)?;
        self.mem[range].copy_from_slice(&value.to_le_bytes()[..size]);
        Ok(())
    }

    fn step(&mut self) -> Result<Option<u64>, FaultKind> {
        let word = self.load(self.pc, 4)? as u32;
        let instruction = decode(word).ok_or(FaultKind::BadOpcode(word as u8))?;
        self.pc = self.pc.wrapping_add(4);
        self.execute(instruction)
    }

    pub fn run(&mut self, max_steps: u64) -> Stop {
        for _ in 0..max_steps {
            let pc = self.pc;
            match self.step() {
                Ok(None) => {}
                Ok(Some(code)) => return Stop::Halted { code },
                Err(kind) => {
                    self.pc = pc; // stay on the instruction that failed
                    return Stop::Fault { kind, pc };
                }
            }
        }
        Stop::StepLimit
    }
}
