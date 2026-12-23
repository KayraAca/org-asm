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
- 8-bit opcodes
- No dedicated link register or stack pointer
- Misaligned loads are allowed
- Division by zero follows RISC-V rules
- Shifts use the low 6 bits of the shift amount

## Instructions

| Group | Instructions |
|---|---|
| Arithmetic | `ADD` `SUB` `MUL` `MULH` `MULHU` `DIV` `DIVU` `REM` `REMU` `ADDI` |
| Logic | `AND` `OR` `XOR` `ANDI` `ORI` `XORI` |
| Shifts | `SLL` `SLR` `SAR` `ROR` `SLLI` `SLRI` `SARI` `RORI` |
| Compare | `SEQ` `SNE` `SGT` `SGE` `SGTU` `SGEU` `SEQI` `SNEI` `SGEI` `SGEUI` `SLEI` `SLEUI` |
| Control flow | `JEQ` `JNE` `JGT` `JGE` `JGTU` `JGEU` `JAL` `JALR` |
| Load | `LD.8` `LD.16` `LD.32` `LD.64` `LDU.8` `LDU.16` `LDU.32` |
| Store | `ST.8` `ST.16` `ST.32` `ST.64` |
| Address and constants | `LEA` `LEAH` `LI.1` `LI.2` `LI.3` |
| 32-bit | `ADD.32` `SUB.32` `MUL.32` `ADDI.32` `SLL.32` `SLR.32` `SAR.32` `ROR.32` `SLLI.32` `SLRI.32` `SARI.32` `RORI.32` |
| Atomics | `CAS.32` `CAS.64` `FENCE` |
| Host | `HCALL` |

## Roadmap

- [ ] CPU state and instruction decoding
- [ ] Interpreter
- [ ] Assembler
- [ ] Tests

## Running

```sh
cargo run
```