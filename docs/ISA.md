# OxideVM Instruction Set Architecture

## Overview

Register-based VM with 32-bit word size. Fixed-length programs loaded into linear memory.
Stack for call/return. Heap for dynamic allocation.

## Registers

| Index | Name | Purpose |
|-------|------|---------|
| 0-12  | R0-R12 | General purpose |
| 13    | FP | Frame pointer |
| 14    | RA | Return address |
| 15    | SP | Stack pointer |
| 0-7   | F0-F7 | Float registers |

## Instruction Encoding

Variable-length format:
```
Byte 0:     Opcode
Byte 1+:    Operands (register indices or immediates)
```

## Complete Instruction Reference

### Data Movement
- MOV Rdst, Rsrc — Copy register
- LDI Rdst, imm16 — Load 16-bit signed immediate
- LDW Rdst, [Rsrc+off] — Load 32-bit word from memory
- STW [Rdst+off], Rsrc — Store 32-bit word to memory
- LDB Rdst, [Rsrc+off] — Load byte
- STB [Rdst+off], Rsrc — Store byte

### Integer Arithmetic (wrapping)
- ADD Rdst, Ra, Rb — Rdst = Ra + Rb
- SUB Rdst, Ra, Rb — Rdst = Ra - Rb
- MUL Rdst, Ra, Rb — Rdst = Ra * Rb
- DIV Rdst, Ra, Rb — Rdst = Ra / Rb
- MOD Rdst, Ra, Rb — Rdst = Ra % Rb
- NEG Rdst — Rdst = -Rdst
- INC Rdst — Rdst++
- DEC Rdst — Rdst--

### Float Arithmetic
- ADDF Rdst, Ra, Rb — Float add
- SUBF, MULF, DIVF — Float ops

### Bitwise
- AND, OR, XOR, NOT, SHL, SHR, ASHR

### Compare
- CMP Rdst, Ra, Rb — Sets eq/lt/gt flags, Rdst = (Ra < Rb) ? 1 : 0
- CMPE — Rdst = (Ra == Rb) ? 1 : 0
- CMPG — Rdst = (Ra > Rb) ? 1 : 0

### Control Flow
- JMP addr — Unconditional jump
- CALL addr — Push return address, jump
- RET — Pop return address
- JE/JNE/JL/JLE/JG/JGE — Conditional jumps (based on flags)
- JZ/JNZ — Jump if R0 is zero/non-zero

### Stack
- PUSH Rsrc — Push register to stack
- POP Rdst — Pop from stack to register
- DUP — Duplicate top of stack

### I/O
- PRTI Rsrc — Print integer
- PRTF Rsrc — Print float
- PRTC Rsrc — Print char (low byte)
- PRTS Rsrc — Print null-terminated string at [Rsrc]
- READ Rdst — Read integer from stdin

### Heap
- ALLOC Rdst, Rsrc — Allocate Rsrc bytes, address in Rdst
- FREE Rdst — Free memory

### System
- HALT — Stop execution
