use org_vm::Vm;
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