use std::fmt;

/// OxideVM Instruction Set Architecture
/// 
/// Encoding: variable-length
///   byte 0: opcode
///   byte 1+: operands (register indices, immediates)
///
/// Operand counts per instruction:
///   0-args: HALT, RET, NOP, DUP
///   1-arg:  JMP, JE, JNE, JL, JLE, JG, JGE, JZ, JNZ, CALL, NEG, INC, DEC, PRTI, PRTF, PRTC, READ, PUSH, POP, FREE
///   1-reg+imm: LDI (2 bytes imm = 4 total), ALLOC
///   2-reg:  MOV, MOVF, NOT, PRTS
///   2-reg+imm: LDW, STW, LDB, STB (1 byte offset = 4 total)
///   3-reg:  ADD, SUB, MUL, DIV, MOD, ADDF, SUBF, MULF, DIVF, AND, OR, XOR, SHL, SHR, ASHR, CMP

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Opcode {
    // Data movement (2reg or 1reg+imm)
    MOV  = 0x01,  // MOV  Rdst, Rsrc     — copy register
    LDI  = 0x02,  // LDI  Rdst, imm16    — load 16-bit immediate
    LDW  = 0x03,  // LDW  Rdst, [Rsrc+off] — load word from memory
    STW  = 0x04,  // STW  [Rdst+off], Rsrc — store word to memory
    LDB  = 0x05,  // LDB  Rdst, [Rsrc+off]
    STB  = 0x06,  // STB  [Rdst+off], Rsrc
    MOVF = 0x07,  // MOVF Rdst, Rsrc     — copy float register
    
    // Integer arithmetic (3reg)
    ADD  = 0x10,  // ADD  Rdst, Ra, Rb   — Rdst = Ra + Rb
    SUB  = 0x11,  // SUB  Rdst, Ra, Rb
    MUL  = 0x12,  // MUL  Rdst, Ra, Rb
    DIV  = 0x13,  // DIV  Rdst, Ra, Rb
    MOD  = 0x14,  // MOD  Rdst, Ra, Rb
    
    // Unary (1reg)
    NEG  = 0x15,  // NEG  Rdst           — Rdst = -Rdst
    INC  = 0x16,  // INC  Rdst           — Rdst++
    DEC  = 0x17,  // DEC  Rdst           — Rdst--
    
    // Float arithmetic (3reg)
    ADDF = 0x18,  // ADDF Rdst, Ra, Rb
    SUBF = 0x19,
    MULF = 0x1A,
    DIVF = 0x1B,
    
    // Bitwise (3reg, 2reg for NOT)
    AND  = 0x20,  // AND  Rdst, Ra, Rb
    OR   = 0x21,
    XOR  = 0x22,
    NOT  = 0x23,  // NOT  Rdst, Rsrc
    SHL  = 0x24,  // SHL  Rdst, Ra, Rb
    SHR  = 0x25,
    ASHR = 0x26,
    
    // Compare (3reg — sets Rdst to 0 or 1)
    CMP  = 0x30,  // CMP  Rdst, Ra, Rb   — Rdst = (Ra < Rb) ? 1 : 0 (signed)
    CMPE = 0x31,  // CMPE Rdst, Ra, Rb   — Rdst = (Ra == Rb) ? 1 : 0
    CMPG = 0x32,  // CMPG Rdst, Ra, Rb   — Rdst = (Ra > Rb) ? 1 : 0
    
    // Control flow (1arg = addr as imm16)
    JMP  = 0x40,  // JMP  addr           — PC = addr
    CALL = 0x41,  // CALL addr           — push RA, PC = addr
    RET  = 0x42,  // RET                 — pop PC
    JE   = 0x44,  // JE   addr           — if eq flag, PC = addr
    JNE  = 0x45,
    JL   = 0x46,
    JLE  = 0x47,
    JG   = 0x48,
    JGE  = 0x49,
    JZ   = 0x4A,  // JZ   addr           — if R0 == 0
    JNZ  = 0x4B,  // JNZ  addr           — if R0 != 0
    
    // Stack (1reg or 0arg)
    PUSH = 0x50,  // PUSH Rsrc
    POP  = 0x51,  // POP  Rdst
    DUP  = 0x52,  // DUP               — duplicate stack top
    
    // I/O (1reg or 1reg for PRTS)
    PRTI = 0x60,  // PRTI Rsrc          — print integer
    PRTF = 0x61,  // PRTF Rsrc          — print float
    PRTC = 0x62,  // PRTC Rsrc          — print char (low byte)
    PRTS = 0x63,  // PRTS Rsrc          — print string at [Rsrc]
    READ = 0x64,  // READ Rdst          — read integer from stdin
    
    // Heap (2reg)
    ALLOC = 0x70, // ALLOC Rdst, Rsrc   — allocate Rsrc bytes, address in Rdst
    FREE  = 0x71, // FREE  Rdst         — free memory at [Rdst]
    
    // System
    HALT = 0xFF,  // HALT               — stop execution
    Unknown,
}

impl Opcode {
    pub fn from_byte(b: u8) -> Opcode {
        match b {
            0x01 => Opcode::MOV,  0x02 => Opcode::LDI,
            0x03 => Opcode::LDW,  0x04 => Opcode::STW,
            0x05 => Opcode::LDB,  0x06 => Opcode::STB,
            0x07 => Opcode::MOVF,
            0x10 => Opcode::ADD,  0x11 => Opcode::SUB,
            0x12 => Opcode::MUL,  0x13 => Opcode::DIV,
            0x14 => Opcode::MOD,  0x15 => Opcode::NEG,
            0x16 => Opcode::INC,  0x17 => Opcode::DEC,
            0x18 => Opcode::ADDF, 0x19 => Opcode::SUBF,
            0x1A => Opcode::MULF, 0x1B => Opcode::DIVF,
            0x20 => Opcode::AND,  0x21 => Opcode::OR,
            0x22 => Opcode::XOR,  0x23 => Opcode::NOT,
            0x24 => Opcode::SHL,  0x25 => Opcode::SHR,
            0x26 => Opcode::ASHR,
            0x30 => Opcode::CMP,  0x31 => Opcode::CMPE,
            0x32 => Opcode::CMPG,
            0x40 => Opcode::JMP,  0x41 => Opcode::CALL,
            0x42 => Opcode::RET,
            0x44 => Opcode::JE,   0x45 => Opcode::JNE,
            0x46 => Opcode::JL,   0x47 => Opcode::JLE,
            0x48 => Opcode::JG,   0x49 => Opcode::JGE,
            0x4A => Opcode::JZ,   0x4B => Opcode::JNZ,
            0x50 => Opcode::PUSH, 0x51 => Opcode::POP,
            0x52 => Opcode::DUP,
            0x60 => Opcode::PRTI, 0x61 => Opcode::PRTF,
            0x62 => Opcode::PRTC, 0x63 => Opcode::PRTS,
            0x64 => Opcode::READ,
            0x70 => Opcode::ALLOC, 0x71 => Opcode::FREE,
            0xFF => Opcode::HALT,
            _ => Opcode::Unknown,
        }
    }
    
    pub fn name(&self) -> &'static str {
        match self {
            Opcode::MOV => "MOV",   Opcode::LDI => "LDI",
            Opcode::LDW => "LDW",   Opcode::STW => "STW",
            Opcode::LDB => "LDB",   Opcode::STB => "STB",
            Opcode::MOVF => "MOVF",
            Opcode::ADD => "ADD",   Opcode::SUB => "SUB",
            Opcode::MUL => "MUL",   Opcode::DIV => "DIV",
            Opcode::MOD => "MOD",   Opcode::NEG => "NEG",
            Opcode::INC => "INC",   Opcode::DEC => "DEC",
            Opcode::ADDF => "ADDF", Opcode::SUBF => "SUBF",
            Opcode::MULF => "MULF", Opcode::DIVF => "DIVF",
            Opcode::AND => "AND",   Opcode::OR => "OR",
            Opcode::XOR => "XOR",   Opcode::NOT => "NOT",
            Opcode::SHL => "SHL",   Opcode::SHR => "SHR",
            Opcode::ASHR => "ASHR",
            Opcode::CMP => "CMP",   Opcode::CMPE => "CMPE",
            Opcode::CMPG => "CMPG",
            Opcode::JMP => "JMP",   Opcode::CALL => "CALL",
            Opcode::RET => "RET",
            Opcode::JE => "JE",     Opcode::JNE => "JNE",
            Opcode::JL => "JL",     Opcode::JLE => "JLE",
            Opcode::JG => "JG",     Opcode::JGE => "JGE",
            Opcode::JZ => "JZ",     Opcode::JNZ => "JNZ",
            Opcode::PUSH => "PUSH", Opcode::POP => "POP",
            Opcode::DUP => "DUP",
            Opcode::PRTI => "PRTI", Opcode::PRTF => "PRTF",
            Opcode::PRTC => "PRTC", Opcode::PRTS => "PRTS",
            Opcode::READ => "READ",
            Opcode::ALLOC => "ALLOC", Opcode::FREE => "FREE",
            Opcode::HALT => "HALT",
            Opcode::Unknown => "???",
        }
    }
    
    /// Number of operand bytes for this instruction
    pub fn operand_bytes(&self) -> usize {
        match self {
            // 0 operands
            Opcode::RET | Opcode::DUP | Opcode::HALT => 0,
            // 1 register operand
            Opcode::NEG | Opcode::INC | Opcode::DEC |
            Opcode::PUSH | Opcode::POP | Opcode::PRTI |
            Opcode::PRTF | Opcode::PRTC | Opcode::READ | Opcode::FREE |
            Opcode::PRTS => 1,
            // 1 register + 1 immediate (16-bit) = 3 bytes
            Opcode::LDI => 3,
            // Jump address (16-bit) = 2 bytes
            Opcode::JMP | Opcode::CALL | Opcode::JE |
            Opcode::JNE | Opcode::JL | Opcode::JLE | Opcode::JG |
            Opcode::JGE | Opcode::JZ | Opcode::JNZ => 2,
            // 2 register operands
            Opcode::MOV | Opcode::MOVF | Opcode::NOT |
            Opcode::ALLOC => 2,
            // 2 reg + 1 byte offset = 3
            Opcode::LDW | Opcode::STW | Opcode::LDB | Opcode::STB => 3,
            // 3 register operands
            Opcode::ADD | Opcode::SUB | Opcode::MUL | Opcode::DIV |
            Opcode::MOD | Opcode::ADDF | Opcode::SUBF | Opcode::MULF |
            Opcode::DIVF | Opcode::AND | Opcode::OR | Opcode::XOR |
            Opcode::SHL | Opcode::SHR | Opcode::ASHR |
            Opcode::CMP | Opcode::CMPE | Opcode::CMPG => 3,
            Opcode::Unknown => 0,
        }
    }
}

impl fmt::Display for Opcode {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}
