<div align="center">

# org-asm

**An original 64-bit instruction set, and a virtual machine to run it.**

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![Status](https://img.shields.io/badge/status-early%20development-yellow)

</div>

---

## Overview

org-asm is a small RISC-style instruction set designed from scratch, with a virtual machine written in Rust.

> **Note:** the project has just started. The design below is taking shape, and the VM doesn't run programs yet.

## Design

- 64-bit, with 16 registers (`r0` is always zero)
- Fixed 32-bit instructions with 8-bit opcodes
- Integer, 32-bit and compare-and-swap instructions
- Host-defined memory size and host calls

See the [instruction set reference](docs/isa.md) for encodings and behavior.

## Running

```sh
cargo run
```

This runs a built-in example that adds the numbers from 1 to 5 and prints `15`.

## Using the library

```rust
use org_asm::Vm;

let mut memory = vec![0u8; 64 * 1024];
// copy your program into memory

let mut vm = Vm::new(&mut memory, |code, data| println!("{code}: {data}"));
let stop = vm.run(1_000_000);
```

## Layout

| Path | Contents |
|---|---|
| `src/vm.rs` | VM state, memory and the run loop |
| `src/instruction.rs` | Instructions and decoding |
| `src/execute.rs` | Instruction behavior |
| `src/main.rs` | Example host program |

## Roadmap

- [x] CPU state and instruction decoding
- [x] Interpreter
- [ ] Assembler
- [ ] Loading programs from files
- [ ] C bindings
- [ ] Tests