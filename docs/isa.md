# org-asm instruction set

## Machine model

- 16 registers of 64 bits, `r0` to `r15`. `r0` always reads as zero and ignores writes.
- No dedicated link register or stack pointer.
- `pc` is a byte address. Instructions are 4 bytes.
- Memory is little-endian. Its size is chosen by the host. Misaligned loads and stores are allowed.
- Arithmetic wraps on overflow.

## Encoding

Bit 0 is the lowest bit.

| Format | Bits 0–7 | Bits 8–11 | Bits 12–15 | Bits 16–19 | Bits 20–31 |
|---|---|---|---|---|---|
| R | opcode | rd | rs1 | rs2 | unused |
| I | opcode | rd | rs1 | imm (bits 16–31) | |
| B | opcode | rs1 | rs2 | offset (bits 16–31) | |
| W | opcode | rd | imm (bits 12–31) | | |

Immediates are sign-extended unless noted.

## Arithmetic

Format R. 

| Instruction | Opcode | Effect |
|---|---|---|
| `ADD` | `0x01` | rd = rs1 + rs2 |
| `SUB` | `0x03` | rd = rs1 - rs2 |
| `MUL` | `0x06` | low 64 bits of rs1 × rs2 |
| `MULH` | `0x0B` | high 64 bits, signed |
| `MULHU` | `0x0C` | high 64 bits, unsigned |
| `DIV` | `0x07` | signed quotient |
| `REM` | `0x08` | signed remainder |
| `DIVU` | `0x09` | unsigned quotient |
| `REMU` | `0x0A` | unsigned remainder |

Division by zero follows RISC-V: the quotient is all ones and the remainder is `rs1`. For `INT_MIN / -1`, the quotient is `INT_MIN` and the remainder is 0.

## Immediate arithmetic and logic

Format I. 

| Instruction | Opcode | Effect |
|---|---|---|
| `ADDI` | `0x02` | rd = rs1 + imm |
| `ANDI` | `0x10` | rd = rs1 & imm (zero-extended) |
| `ORI` | `0x11` | rd = rs1 \| imm (zero-extended) |
| `XORI` | `0x12` | rd = rs1 ^ imm (sign-extended) |

## Logic

Format R. 

| Instruction | Opcode | Effect |
|---|---|---|
| `AND` | `0x0D` | rd = rs1 & rs2 |
| `OR` | `0x0E` | rd = rs1 \| rs2 |
| `XOR` | `0x0F` | rd = rs1 ^ rs2 |

## Shifts

Format R. Only the low 6 bits of the amount are used.

| Instruction | Opcode | Effect |
|---|---|---|
| `SLL` | `0x13` | shift left |
| `SLR` | `0x14` | logical shift right |
| `SAR` | `0x15` | arithmetic shift right |
| `ROR` | `0x16` | rotate right |

## Immediate shifts

Format I. Same as above, with `imm` as the amount.

| Instruction | Opcode | Effect |
|---|---|---|
| `SLLI` | `0x17` | shift left |
| `SLRI` | `0x18` | logical shift right |
| `SARI` | `0x19` | arithmetic shift right |
| `RORI` | `0x1A` | rotate right |

## Compare

Format R. `rd` becomes 1 if true, otherwise 0.

| Instruction | Opcode | Effect |
|---|---|---|
| `SEQ` | `0x1B` | rs1 == rs2 |
| `SNE` | `0x1C` | rs1 != rs2 |
| `SGT` | `0x1D` | rs1 > rs2, signed |
| `SGE` | `0x1E` | rs1 >= rs2, signed |
| `SGTU` | `0x1F` | rs1 > rs2, unsigned |
| `SGEU` | `0x20` | rs1 >= rs2, unsigned |

## Immediate compare

Format I. The immediate is sign-extended, also for unsigned compares.

| Instruction | Opcode | Effect |
|---|---|---|
| `SEQI` | `0x21` | rs1 == imm |
| `SNEI` | `0x22` | rs1 != imm |
| `SGEI` | `0x23` | rs1 >= imm, signed |
| `SGEUI` | `0x24` | rs1 >= imm, unsigned |
| `SLEI` | `0x25` | rs1 <= imm, signed |
| `SLEUI` | `0x26` | rs1 <= imm, unsigned |

## Branches

Format B. The offset counts instructions from the next instruction.

| Instruction | Opcode | Effect |
|---|---|---|
| `JEQ` | `0x27` | branch if equal |
| `JNE` | `0x04` | branch if not equal |
| `JGT` | `0x28` | branch if greater, signed |
| `JGE` | `0x29` | branch if greater or equal, signed |
| `JGTU` | `0x2A` | branch if greater, unsigned |
| `JGEU` | `0x2B` | branch if greater or equal, unsigned |

## Jump and link

Format W. The offset counts instructions from the next instruction.

| Instruction | Opcode | Effect |
|---|---|---|
| `JAL` | `0x2C` | rd = next address, then jump by imm |

## Jump register

Format I. The target is a byte address.

| Instruction | Opcode | Effect |
|---|---|---|
| `JALR` | `0x2D` | rd = next address, then pc = rs1 + imm |

## Loads

Format I. The address is `rs1 + imm`.

| Instruction | Opcode | Effect |
|---|---|---|
| `LD.8` | `0x2E` | 8 bits, sign-extended |
| `LD.16` | `0x2F` | 16 bits, sign-extended |
| `LD.32` | `0x30` | 32 bits, sign-extended |
| `LD.64` | `0x31` | 64 bits |
| `LDU.8` | `0x32` | 8 bits, zero-extended |
| `LDU.16` | `0x33` | 16 bits, zero-extended |
| `LDU.32` | `0x34` | 32 bits, zero-extended |

## Stores

Format I. The address is `rs1 + imm`. `rd` holds the value.

| Instruction | Opcode | Effect |
|---|---|---|
| `ST.8` | `0x35` | store 8 bits |
| `ST.16` | `0x36` | store 16 bits |
| `ST.32` | `0x37` | store 32 bits |
| `ST.64` | `0x38` | store 64 bits |

## Addresses

Format W. Byte offsets from the next instruction.

| Instruction | Opcode | Effect |
|---|---|---|
| `LEA` | `0x39` | rd = next address + imm |
| `LEAH` | `0x3A` | rd = next address + (imm << 16) |

## Load immediate

Format I (`rs1` unused). Bits below the chunk are kept, and the result is sign-extended above it.

| Instruction | Opcode | Effect |
|---|---|---|
| `LI.1` | `0x3B` | set bits 16–31 |
| `LI.2` | `0x3C` | set bits 32–47 |
| `LI.3` | `0x3D` | set bits 48–63 |

To build a large constant, start with `ADDI rd, r0, low16`, then apply `LI.1`, `LI.2` and `LI.3` in order, as far as needed.

## 32-bit arithmetic

Format R. Results are sign-extended from 32 bits.

| Instruction | Opcode | Effect |
|---|---|---|
| `ADD.32` | `0x3E` | 32-bit add |
| `SUB.32` | `0x3F` | 32-bit subtract |
| `MUL.32` | `0x40` | 32-bit multiply |

## 32-bit add immediate

Format I. 

| Instruction | Opcode | Effect |
|---|---|---|
| `ADDI.32` | `0x41` | 32-bit add, sign-extended |

## 32-bit shifts

Format R. Only the low 5 bits of the amount are used. Results are sign-extended.

| Instruction | Opcode | Effect |
|---|---|---|
| `SLL.32` | `0x42` | shift left |
| `SLR.32` | `0x43` | logical shift right |
| `SAR.32` | `0x44` | arithmetic shift right |
| `ROR.32` | `0x45` | rotate right |

## 32-bit immediate shifts

Format I. 

| Instruction | Opcode | Effect |
|---|---|---|
| `SLLI.32` | `0x46` | shift left |
| `SLRI.32` | `0x47` | logical shift right |
| `SARI.32` | `0x48` | arithmetic shift right |
| `RORI.32` | `0x49` | rotate right |

## Atomics

Format R. `rs1` is the address, which must be naturally aligned. `rd` holds the expected value and receives the old one.

| Instruction | Opcode | Effect |
|---|---|---|
| `CAS.32` | `0x4A` | if the low 32 bits match, store rs2, rd = old value, sign-extended |
| `CAS.64` | `0x4B` | if equal, store rs2, rd = old value |
| `FENCE` | `0x4C` | memory fence (does nothing on a single core) |

## Host calls

Format I. `rs1` is in the `code` position and `rd` in the `data` position.

| Instruction | Opcode | Effect |
|---|---|---|
| `HCALL` | `0x05` | call number = rs1 + imm, with the value of rd as data |

Call 0 halts the VM, with the data as exit code. All other numbers are passed to the host.

## Faults

Execution stops on a bad memory address, a misaligned atomic or an unknown opcode. `pc` is left on the faulting instruction.