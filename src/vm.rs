// OxideVM — Execution Engine
// Register-based virtual machine with memory, stack, and heap

use crate::opcode::*;
use std::io::{self, Write};

const STACK_SIZE: usize = 4096;
const _HEAP_SIZE: usize = 65536;
const MEM_SIZE: usize = 65536;

pub struct VM {
    // 16 general-purpose registers (i32)
    pub regs: [i32; 16],
    
    // Float register file (8 float registers)
    pub fregs: [f32; 8],
    
    // Comparison flags
    pub eq_flag: bool,
    pub lt_flag: bool,
    pub gt_flag: bool,
    pub zero_flag: bool,
    
    // Stack
    pub stack: Vec<i32>,
    
    // Linear memory
    pub memory: Vec<u8>,
    
    // Heap allocator (bump pointer)
    pub heap_ptr: usize,
    
    // Program counter
    pub pc: usize,
    
    // Bytecode program
    pub program: Vec<u8>,
    
    // Running state
    pub running: bool,
    
    // Step count (safety limit)
    pub steps: u64,
    max_steps: u64,
}

impl VM {
    pub fn new() -> Self {
        VM {
            regs: [0; 16],
            fregs: [0.0; 8],
            eq_flag: false,
            lt_flag: false,
            gt_flag: false,
            zero_flag: false,
            stack: Vec::with_capacity(STACK_SIZE),
            memory: vec![0; MEM_SIZE],
            heap_ptr: MEM_SIZE / 2,  // bottom half for static, top half for heap
            pc: 0,
            program: Vec::new(),
            running: false,
            steps: 0,
            max_steps: 10_000_000,
        }
    }
    
    pub fn load(&mut self, bytecode: Vec<u8>) {
        self.program = bytecode;
        self.pc = 0;
        self.running = true;
        self.steps = 0;
        
        // Reset registers
        self.regs = [0; 16];
        self.fregs = [0.0; 8];
        self.eq_flag = false;
        self.lt_flag = false;
        self.gt_flag = false;
        self.zero_flag = false;
        self.stack.clear();
        self.heap_ptr = MEM_SIZE / 2;
    }
    
    /// Run the loaded program to completion
    pub fn run(&mut self) -> Result<(), String> {
        self.running = true;
        
        while self.running && self.pc < self.program.len() {
            self.step()?;
            
            self.steps += 1;
            if self.steps > self.max_steps {
                return Err("Execution limit exceeded (infinite loop?)".into());
            }
        }
        
        Ok(())
    }
    
    /// Execute a single instruction
    pub fn step(&mut self) -> Result<(), String> {
        if self.pc >= self.program.len() {
            self.running = false;
            return Err("Program counter out of bounds".into());
        }
        
        let opcode_byte = self.program[self.pc];
        let op = Opcode::from_byte(opcode_byte);
        
        if op == Opcode::Unknown {
            return Err(format!("Unknown opcode: 0x{:02X} at PC={}", opcode_byte, self.pc));
        }
        
        let operand_count = op.operand_bytes();
        let instr_len = 1 + operand_count;
        
        if self.pc + instr_len > self.program.len() {
            return Err(format!("Instruction overflow at PC={}", self.pc));
        }
        
        // Extract operands
        let get = |offset: usize| -> u8 { self.program[self.pc + 1 + offset] };
        let get_u16 = |offset: usize| -> u16 {
            u16::from_le_bytes([self.program[self.pc + 1 + offset], self.program[self.pc + 2 + offset]])
        };
        let get_i16 = |offset: usize| -> i32 { get_u16(offset) as i16 as i32 };
        
        match op {
            // === Data movement ===
            Opcode::MOV => {
                let dst = get(0) as usize;
                let src = get(1) as usize;
                if dst < 16 && src < 16 { self.regs[dst] = self.regs[src]; }
            }
            Opcode::LDI => {
                let dst = get(0) as usize;
                let imm = get_i16(1);
                if dst < 16 { self.regs[dst] = imm; }
            }
            Opcode::LDW => {
                let dst = get(0) as usize;
                let base = get(1) as usize;
                let off = get(2) as usize;
                if dst < 16 && base < 16 {
                    let addr = (self.regs[base] as usize).wrapping_add(off);
                    if addr + 4 <= self.memory.len() {
                        let bytes: [u8; 4] = self.memory[addr..addr+4].try_into().unwrap();
                        self.regs[dst] = i32::from_le_bytes(bytes);
                    }
                }
            }
            Opcode::STW => {
                let base = get(0) as usize;
                let src = get(1) as usize;
                let off = get(2) as usize;
                if base < 16 && src < 16 {
                    let addr = (self.regs[base] as usize).wrapping_add(off);
                    if addr + 4 <= self.memory.len() {
                        let bytes = self.regs[src].to_le_bytes();
                        self.memory[addr..addr+4].copy_from_slice(&bytes);
                    }
                }
            }
            Opcode::LDB => {
                let dst = get(0) as usize;
                let base = get(1) as usize;
                let off = get(2) as usize;
                if dst < 16 && base < 16 {
                    let addr = (self.regs[base] as usize).wrapping_add(off);
                    if addr < self.memory.len() {
                        self.regs[dst] = self.memory[addr] as i32;
                    }
                }
            }
            Opcode::STB => {
                let base = get(0) as usize;
                let src = get(1) as usize;
                let off = get(2) as usize;
                if base < 16 && src < 16 {
                    let addr = (self.regs[base] as usize).wrapping_add(off);
                    if addr < self.memory.len() {
                        self.memory[addr] = (self.regs[src] & 0xFF) as u8;
                    }
                }
            }
            Opcode::MOVF => {
                let dst = get(0) as usize;
                let src = get(1) as usize;
                if dst < 8 && src < 8 { self.fregs[dst] = self.fregs[src]; }
            }
            
            // === Integer arithmetic ===
            Opcode::ADD => {
                let d = get(0) as usize; let a = get(1) as usize; let b = get(2) as usize;
                if d < 16 && a < 16 && b < 16 { self.regs[d] = self.regs[a].wrapping_add(self.regs[b]); }
            }
            Opcode::SUB => {
                let d = get(0) as usize; let a = get(1) as usize; let b = get(2) as usize;
                if d < 16 && a < 16 && b < 16 { self.regs[d] = self.regs[a].wrapping_sub(self.regs[b]); }
            }
            Opcode::MUL => {
                let d = get(0) as usize; let a = get(1) as usize; let b = get(2) as usize;
                if d < 16 && a < 16 && b < 16 { self.regs[d] = self.regs[a].wrapping_mul(self.regs[b]); }
            }
            Opcode::DIV => {
                let d = get(0) as usize; let a = get(1) as usize; let b = get(2) as usize;
                if d < 16 && a < 16 && b < 16 && self.regs[b] != 0 {
                    self.regs[d] = self.regs[a].wrapping_div(self.regs[b]);
                }
            }
            Opcode::MOD => {
                let d = get(0) as usize; let a = get(1) as usize; let b = get(2) as usize;
                if d < 16 && a < 16 && b < 16 && self.regs[b] != 0 {
                    self.regs[d] = self.regs[a].wrapping_rem(self.regs[b]);
                }
            }
            Opcode::NEG => {
                let d = get(0) as usize;
                if d < 16 { self.regs[d] = self.regs[d].wrapping_neg(); }
            }
            Opcode::INC => {
                let d = get(0) as usize;
                if d < 16 { self.regs[d] = self.regs[d].wrapping_add(1); }
            }
            Opcode::DEC => {
                let d = get(0) as usize;
                if d < 16 { self.regs[d] = self.regs[d].wrapping_sub(1); }
            }
            
            // === Float arithmetic ===
            Opcode::ADDF => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<8&&a<8&&b<8 { self.fregs[d]=self.fregs[a]+self.fregs[b]; } }
            Opcode::SUBF => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<8&&a<8&&b<8 { self.fregs[d]=self.fregs[a]-self.fregs[b]; } }
            Opcode::MULF => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<8&&a<8&&b<8 { self.fregs[d]=self.fregs[a]*self.fregs[b]; } }
            Opcode::DIVF => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<8&&a<8&&b<8&&self.fregs[b]!=0.0 { self.fregs[d]=self.fregs[a]/self.fregs[b]; } }
            
            // === Bitwise ===
            Opcode::AND => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<16&&a<16&&b<16 { self.regs[d]=self.regs[a]&self.regs[b]; } }
            Opcode::OR  => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<16&&a<16&&b<16 { self.regs[d]=self.regs[a]|self.regs[b]; } }
            Opcode::XOR => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<16&&a<16&&b<16 { self.regs[d]=self.regs[a]^self.regs[b]; } }
            Opcode::NOT => { let d=get(0) as usize; let a=get(1) as usize; if d<16&&a<16 { self.regs[d]=!self.regs[a]; } }
            Opcode::SHL => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<16&&a<16&&b<16 { self.regs[d]=self.regs[a]<<((self.regs[b]&0x1F) as u32); } }
            Opcode::SHR => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<16&&a<16&&b<16 { self.regs[d]=((self.regs[a] as u32)>>((self.regs[b]&0x1F) as u32))as i32; } }
            Opcode::ASHR => { let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize; if d<16&&a<16&&b<16 { self.regs[d]=self.regs[a]>>((self.regs[b]&0x1F) as u32); } }
            
            // === Compare ===
            Opcode::CMP => {
                let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize;
                if d<16&&a<16&&b<16 {
                    self.lt_flag = self.regs[a] < self.regs[b];
                    self.gt_flag = self.regs[a] > self.regs[b];
                    self.eq_flag = self.regs[a] == self.regs[b];
                    self.regs[d] = if self.regs[a] < self.regs[b] { 1 } else { 0 };
                }
            }
            Opcode::CMPE => {
                let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize;
                if d<16&&a<16&&b<16 {
                    self.eq_flag = self.regs[a] == self.regs[b];
                    self.regs[d] = if self.eq_flag { 1 } else { 0 };
                }
            }
            Opcode::CMPG => {
                let d=get(0) as usize; let a=get(1) as usize; let b=get(2) as usize;
                if d<16&&a<16&&b<16 {
                    self.gt_flag = self.regs[a] > self.regs[b];
                    self.regs[d] = if self.gt_flag { 1 } else { 0 };
                }
            }
            
            // === Control flow ===
            Opcode::JMP => {
                let addr = get_u16(0) as usize;
                if addr < self.program.len() {
                    self.pc = addr;
                    return Ok(());
                }
                return Err(format!("JMP to invalid address: {}", addr));
            }
            Opcode::CALL => {
                let addr = get_u16(0) as usize;
                if addr < self.program.len() {
                    self.stack.push((self.pc + instr_len) as i32);
                    self.pc = addr;
                    return Ok(());
                }
                return Err(format!("CALL to invalid address: {}", addr));
            }
            Opcode::RET => {
                if let Some(addr) = self.stack.pop() {
                    self.pc = addr as usize;
                    return Ok(());
                }
                return Err("RET with empty stack".into());
            }
            Opcode::JE  => { if self.eq_flag { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JNE => { if !self.eq_flag { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JL  => { if self.lt_flag { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JLE => { if self.lt_flag||self.eq_flag { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JG  => { if self.gt_flag { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JGE => { if self.gt_flag||self.eq_flag { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JZ  => { if self.regs[0] == 0 { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            Opcode::JNZ => { if self.regs[0] != 0 { let a=get_u16(0) as usize; self.pc=a; return Ok(()); } }
            
            // === Stack ===
            Opcode::PUSH => {
                let src = get(0) as usize;
                if src < 16 { self.stack.push(self.regs[src]); }
            }
            Opcode::POP => {
                let dst = get(0) as usize;
                if dst < 16 {
                    if let Some(val) = self.stack.pop() {
                        self.regs[dst] = val;
                    }
                }
            }
            Opcode::DUP => {
                if let Some(&val) = self.stack.last() {
                    self.stack.push(val);
                }
            }
            
            // === I/O ===
            Opcode::PRTI => {
                let src = get(0) as usize;
                if src < 16 { print!("{}", self.regs[src]); }
            }
            Opcode::PRTF => {
                let src = get(0) as usize;
                if src < 8 { print!("{}", self.fregs[src]); }
            }
            Opcode::PRTC => {
                let src = get(0) as usize;
                if src < 16 { print!("{}", (self.regs[src] & 0xFF) as u8 as char); }
            }
            Opcode::PRTS => {
                let src = get(0) as usize;
                if src < 16 {
                    let mut addr = self.regs[src] as usize;
                    while addr < self.memory.len() && self.memory[addr] != 0 {
                        print!("{}", self.memory[addr] as char);
                        addr += 1;
                    }
                }
            }
            Opcode::READ => {
                let dst = get(0) as usize;
                if dst < 16 {
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).ok();
                    self.regs[dst] = input.trim().parse().unwrap_or(0);
                }
            }
            
            // === Heap ===
            Opcode::ALLOC => {
                let dst = get(0) as usize;
                let src = get(1) as usize;
                if dst < 16 && src < 16 {
                    let size = self.regs[src] as usize;
                    let addr = self.heap_ptr;
                    self.heap_ptr += size;
                    if self.heap_ptr > self.memory.len() {
                        return Err("Heap overflow".into());
                    }
                    self.regs[dst] = addr as i32;
                }
            }
            Opcode::FREE => {
                // Bump allocator — free is a no-op
                // In a real allocator we'd have a free list
            }
            
            // === System ===
            Opcode::HALT => {
                self.running = false;
                io::stdout().flush().ok();
            }
            
            Opcode::Unknown => unreachable!(),
        }
        
        self.pc += instr_len;
        Ok(())
    }
    
    /// Print register state (debug)
    pub fn dump_state(&self) {
        println!("--- VM State ---");
        print!("Regs: ");
        for i in 0..8 { print!("R{}={} ", i, self.regs[i]); }
        println!();
        print!("      ");
        for i in 8..16 { print!("R{}={} ", i, self.regs[i]); }
        println!();
        print!("FRegs: ");
        for i in 0..8 { print!("F{}={} ", i, self.fregs[i]); }
        println!();
        println!("Flags: eq={} lt={} gt={} zero={}", self.eq_flag, self.lt_flag, self.gt_flag, self.zero_flag);
        println!("PC: {} | Stack: {} items | Heap: {} used", self.pc, self.stack.len(), self.heap_ptr - MEM_SIZE/2);
    }
}
