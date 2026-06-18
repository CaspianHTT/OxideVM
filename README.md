# ⚡ OxideVM

> **Register-based Bytecode Virtual Machine in Rust**

![Rust](https://img.shields.io/badge/language-Rust-orange)
![ISA](https://img.shields.io/badge/ISA-Custom%2032%20instructions-blue)
![Status](https://img.shields.io/badge/status-educational--research-green)

A virtual machine with a custom instruction set, written entirely in Rust.
Includes an assembler, disassembler, execution engine, and interactive REPL.

**No dependencies. No crates. No LLVM. Just raw Rust and CPU cycles.**

---

## 🧠 Why?

To understand how computers really work at the lowest level — registers, memory,
stack frames, instruction encoding, and control flow — without the complexity
of real hardware. OxideVM is a sandbox for experimenting with computer architecture.

---

## 📋 Instruction Set (32 opcodes)

| Category | Instructions |
|----------|-------------|
| **Data** | MOV, LDI, LDW, STW, LDB, STB, MOVF |
| **Integer** | ADD, SUB, MUL, DIV, MOD, NEG, INC, DEC |
| **Float** | ADDF, SUBF, MULF, DIVF |
| **Bitwise** | AND, OR, XOR, NOT, SHL, SHR, ASHR |
| **Compare** | CMP, CMPE, CMPG |
| **Control** | JMP, CALL, RET, JE, JNE, JL, JLE, JG, JGE, JZ, JNZ |
| **Stack** | PUSH, POP, DUP |
| **I/O** | PRTI, PRTF, PRTC, PRTS, READ |
| **Heap** | ALLOC, FREE |
| **System** | HALT |

### Registers
- **16 general-purpose** (R0–R15, 32-bit signed)
- **8 float registers** (F0–F7, 32-bit IEEE 754)
- R15 = Stack Pointer, R14 = Return Address, R13 = Frame Pointer

---

## 🚀 Quick Start

```bash
# Build
cd OxideVM && cargo build --release

# REPL mode
./target/release/oxidevm

# Run a program
./target/release/oxidevm run examples/fib.oxm

# Assemble to bytecode
./target/release/oxidevm asm examples/hello.oxm prog.oxb

# Disassemble bytecode
./target/release/oxidevm dis prog.oxb
```

### REPL Example

```
  >> LDI R1, 42
  >> PRTI R1
  >> HALT
  >> .run
  Assembled: 7 bytes
  42
  (done — 3 steps)
```

---

## 🏗️ Architecture

```
┌─────────────────────────────────────┐
│           OxideVM CLI               │
│  ┌─────────┐ ┌───────┐ ┌────────┐  │
│  │  REPL   │ │ File  │ │ Bytecode│  │
│  │         │ │ Runner│ │ Tools   │  │
│  └────┬────┘ └───┬───┘ └───┬────┘  │
├───────┼──────────┼─────────┼───────┤
│  ┌────┴──────────┴─────────┴────┐  │
│  │        Assembler             │  │
│  │  (text → bytecode + labels)  │  │
│  └──────────────┬───────────────┘  │
│  ┌──────────────┴───────────────┐  │
│  │     VM Execution Engine      │  │
│  │  Regs │ Stack │ Memory │ Heap│  │
│  │  Fetch │ Decode │ Execute    │  │
│  └──────────────────────────────┘  │
└─────────────────────────────────────┘
```

---

## 📝 Example: Hello World

```asm
; Store "Hello" at address 0 and print
LDI R1, 72       ; 'H'
STB R1, R0, 0    ; memory[0] = 'H'
LDI R1, 101      ; 'e'
STB R1, R0, 1
...              ; etc
PRTS R0          ; print null-terminated string
HALT
```

### Fibonacci

```asm
LDI R1, 0        ; a = 0
LDI R2, 1        ; b = 1
LDI R3, 20       ; counter
loop:
    PRTI R1
    ADD R4, R1, R2
    MOV R1, R2
    MOV R2, R4
    DEC R3
    JNZ loop
HALT
```

---

## 📁 Project Structure

```
OxideVM/
├── src/
│   ├── main.rs         # CLI entry point
│   ├── opcode.rs       # Instruction set definition
│   ├── vm.rs           # Execution engine (~500 lines)
│   ├── assembler.rs    # Text → bytecode converter
│   └── repl.rs         # Interactive REPL
├── examples/
│   ├── hello.oxm       # Hello world
│   ├── fib.oxm         # Fibonacci sequence
│   ├── collatz.oxm     # Collatz conjecture
│   └── mandelbrot.oxm  # ASCII mandelbrot
├── docs/
│   └── ISA.md          # Full instruction set reference
├── Cargo.toml
└── README.md
```

---

## 🎯 Why This Exists

Built to understand computer architecture from first principles — no abstractions,
no frameworks, no dependencies. Every byte of the VM was written by hand.

Assembly to bytecode. Bytecode to execution. Execution to result.

That's all there is.

---

## License MIT
