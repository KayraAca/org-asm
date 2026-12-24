use org_vm::{FaultKind, Stop, Vm};
use std::ffi::c_void;

type HostFn = unsafe extern "C" fn(code: u64, data: u64, user: *mut c_void);

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_create(
    mem: *mut u8,
    len: usize,
    host: Option<HostFn>,
    user: *mut c_void,
) -> *mut Vm<'static> {
    if mem.is_null() {
        return std::ptr::null_mut();
    }
    let memory = unsafe { std::slice::from_raw_parts_mut(mem, len) };
    let vm = Vm::new(memory, move |code, data| {
        if let Some(f) = host {
            unsafe { f(code, data, user) }
        }
    });
    Box::into_raw(Box::new(vm))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_destroy(vm: *mut Vm<'static>) {
    if !vm.is_null() {
        drop(unsafe { Box::from_raw(vm) });
    }
}

/// Why `org_run` returned
#[repr(C)]
pub struct OrgStop {
    kind: u32,  // 0 = halted, 1 = step limit, 2 = fault
    fault: u32, // 1 = bad address, 2 = misaligned, 3 = bad opcode
    pc: u64,    // where the fault happened
    value: u64, // exit code, bad address or bad opcode
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_run(vm: *mut Vm<'static>, max_steps: u64) -> OrgStop {
    let vm = unsafe { &mut *vm };
    let (kind, fault, pc, value) = match vm.run(max_steps) {
        Stop::Halted { code } => (0, 0, 0, code),
        Stop::StepLimit => (1, 0, 0, 0),
        Stop::Fault { kind, pc } => match kind {
            FaultKind::BadAddress(address) => (2, 1, pc, address),
            FaultKind::Misaligned(address) => (2, 2, pc, address),
            FaultKind::BadOpcode(opcode) => (2, 3, pc, opcode as u64),
        },
    };
    OrgStop { kind, fault, pc, value }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_get_reg(vm: *const Vm<'static>, r: u32) -> u64 {
    let vm = unsafe { &*vm };
    if r < 16 { vm.reg(r as usize) } else { 0 }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_set_reg(vm: *mut Vm<'static>, r: u32, value: u64) {
    let vm = unsafe { &mut *vm };
    if r < 16 {
        vm.set_reg(r as usize, value);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_get_pc(vm: *const Vm<'static>) -> u64 {
    unsafe { &*vm }.pc()
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn org_set_pc(vm: *mut Vm<'static>, pc: u64) {
    unsafe { &mut *vm }.set_pc(pc);
}