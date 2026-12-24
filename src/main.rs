use org_asm::{Stop, Vm};

fn main() {
    let program: [u32; 6] = [
        0x0005_0102, // addi r1, r0, 5
        0x0001_2201, // add  r2, r2, r1
        0xFFFF_1102, // addi r1, r1, -1
        0xFFFD_0104, // jne  r1, r0, -3
        0x0001_0205, // hcall: print r2
        0x0000_0005, // hcall: halt with code 0
    ];

    // Copy the program into memory at address 0
    let mut memory = vec![0u8; 64 * 1024];
    for (i, word) in program.iter().enumerate() {
        memory[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
    }

    let mut vm = Vm::new(&mut memory, |code, data| match code {
        1 => println!("{}", data as i64),
        _ => eprintln!("unknown hcall {code}"),
    });

    match vm.run(1_000_000) {
        Stop::Halted { code } => std::process::exit(code as i32),
        stop => eprintln!("stopped: {stop:?}"),
    }
}
