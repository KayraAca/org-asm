use crate::instruction::decode;
use std::marker::PhantomData;

pub struct Vm<'a> {
    mem: *mut u8,
    len: usize,
    regs: [u64; 16],
    pub(crate) pc: u64,
    pub(crate) host: Box<dyn FnMut(u64, u64) + 'a>, // code, data
    memory: PhantomData<&'a mut [u8]>,              // takes no space, keeps 'a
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
        // A slice is always valid, and stays borrowed as long as the Vm lives
        unsafe { Self::from_raw(mem.as_mut_ptr(), mem.len(), host) }
    }

    /// # Safety
    /// `mem` must point to `len` readable and writable bytes for as long as
    /// the Vm lives, and nothing else may access them while the Vm does.
    pub unsafe fn from_raw(mem: *mut u8, len: usize, host: impl FnMut(u64, u64) + 'a) -> Self {
        Vm {
            mem,
            len,
            regs: [0; 16],
            pc: 0,
            host: Box::new(host),
            memory: PhantomData,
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

    // Check that `size` bytes at `addr` are inside memory, and return the offset
    fn range(&self, addr: u64, size: usize) -> Result<usize, FaultKind> {
        usize::try_from(addr)
            .ok()
            .filter(|start| start.checked_add(size).is_some_and(|end| end <= self.len))
            .ok_or(FaultKind::BadAddress(addr))
    }

    /// Read `size` (up to 8) bytes, little-endian, zero-extended
    pub fn load(&self, addr: u64, size: usize) -> Result<u64, FaultKind> {
        let start = self.range(addr, size)?;
        let mut bytes = [0; 8];
        let out = &mut bytes[..size];
        // Safe because `range` checked the bounds
        unsafe { std::ptr::copy_nonoverlapping(self.mem.add(start), out.as_mut_ptr(), size) };
        Ok(u64::from_le_bytes(bytes))
    }

    /// Write the low `size` (up to 8) bytes of `value`
    pub fn store(&mut self, addr: u64, size: usize, value: u64) -> Result<(), FaultKind> {
        let start = self.range(addr, size)?;
        let bytes = value.to_le_bytes();
        let data = &bytes[..size];
        // Safe because `range` checked the bounds
        unsafe { std::ptr::copy_nonoverlapping(data.as_ptr(), self.mem.add(start), size) };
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