// OxideVM Assembler — converts human-readable assembly to bytecode
// Format: one instruction per line
//   LABEL:        — define label
//   OP arg1, arg2 — instruction
//   ; comment     — comment

use crate::opcode::*;
use std::collections::HashMap;

pub struct Assembler {
    // Labels: name -> address (byte offset in output)
    labels: HashMap<String, usize>,
    // Forward references: (label_name, position_in_output)
    patches: Vec<(String, usize)>,
    // Output bytecode
    output: Vec<u8>,
    // Current offset
    offset: usize,
}

impl Assembler {
    pub fn new() -> Self {
        Assembler {
            labels: HashMap::new(),
            patches: Vec::new(),
            output: Vec::new(),
            offset: 0,
        }
    }
    
    /// Assemble source text into bytecode
    pub fn assemble(&mut self, source: &str) -> Result<Vec<u8>, String> {
        self.labels.clear();
        self.patches.clear();
        self.output.clear();
        self.offset = 0;
        
        // First pass: collect labels
        for line in source.lines() {
            let line = line.trim();
            // Strip inline comments for label sizing
            let line = if let Some(pos) = line.find(|c| c == ';' || c == '#') {
                line[..pos].trim()
            } else {
                line
            };
            if line.is_empty() { continue; }
            
            // Label definition
            if line.ends_with(':') {
                let label = line.trim_end_matches(':').trim().to_lowercase();
                self.labels.insert(label, self.offset);
                continue;
            }
            
            // Count instruction size (estimate)
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() { continue; }
            
            let op_name = parts[0].to_uppercase();
            // We need to know the size
            // Approximate: count operands in the line
            if let Some(op) = self.parse_opcode(&op_name) {
                self.offset += 1 + op.operand_bytes();
            }
        }
        
        // Second pass: encode instructions
        self.offset = 0;
        self.output.clear();
        
        // Re-parse to encode
        let lines: Vec<&str> = source.lines().collect();
        let mut i = 0;
        while i < lines.len() {
            let line = lines[i].trim();
            i += 1;
            
            // Strip inline comments (; or #)
            let line = if let Some(pos) = line.find(|c| c == ';' || c == '#') {
                line[..pos].trim()
            } else {
                line
            };
            
            if line.is_empty() { continue; }
            if line.ends_with(':') {
                continue;  // already handled in pass 1
            }
            
            let parts: Vec<&str> = line.split(|c| c == ' ' || c == '\t').filter(|s| !s.is_empty()).collect();
            if parts.is_empty() { continue; }
            
            let op_name = parts[0].to_uppercase();
            let op = self.parse_opcode(&op_name)
                .ok_or_else(|| format!("Unknown instruction: {}", op_name))?;
            
            // Parse operands
            let rest = line[parts[0].len()..].trim();
            let args: Vec<&str> = rest.split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            
            self.encode_instruction(op, &args)?;
        }
        
        // Apply patches (forward references)
        for (label, pos) in &self.patches {
            if let Some(&addr) = self.labels.get(label) {
                let addr_bytes = (addr as u16).to_le_bytes();
                if *pos + 2 <= self.output.len() {
                    self.output[*pos] = addr_bytes[0];
                    self.output[*pos + 1] = addr_bytes[1];
                }
            } else {
                return Err(format!("Undefined label: {}", label));
            }
        }
        
        Ok(self.output.clone())
    }
    
    fn parse_opcode(&self, name: &str) -> Option<Opcode> {
        match name {
            "MOV"  => Some(Opcode::MOV),  "LDI"  => Some(Opcode::LDI),
            "LDW"  => Some(Opcode::LDW),  "STW"  => Some(Opcode::STW),
            "LDB"  => Some(Opcode::LDB),  "STB"  => Some(Opcode::STB),
            "MOVF" => Some(Opcode::MOVF),
            "ADD"  => Some(Opcode::ADD),  "SUB"  => Some(Opcode::SUB),
            "MUL"  => Some(Opcode::MUL),  "DIV"  => Some(Opcode::DIV),
            "MOD"  => Some(Opcode::MOD),  "NEG"  => Some(Opcode::NEG),
            "INC"  => Some(Opcode::INC),  "DEC"  => Some(Opcode::DEC),
            "ADDF" => Some(Opcode::ADDF), "SUBF" => Some(Opcode::SUBF),
            "MULF" => Some(Opcode::MULF), "DIVF" => Some(Opcode::DIVF),
            "AND"  => Some(Opcode::AND),  "OR"   => Some(Opcode::OR),
            "XOR"  => Some(Opcode::XOR),  "NOT"  => Some(Opcode::NOT),
            "SHL"  => Some(Opcode::SHL),  "SHR"  => Some(Opcode::SHR),
            "ASHR" => Some(Opcode::ASHR),
            "CMP"  => Some(Opcode::CMP),  "CMPE" => Some(Opcode::CMPE),
            "CMPG" => Some(Opcode::CMPG),
            "JMP"  => Some(Opcode::JMP),  "CALL" => Some(Opcode::CALL),
            "RET"  => Some(Opcode::RET),
            "JE"   => Some(Opcode::JE),   "JNE"  => Some(Opcode::JNE),
            "JL"   => Some(Opcode::JL),   "JLE"  => Some(Opcode::JLE),
            "JG"   => Some(Opcode::JG),   "JGE"  => Some(Opcode::JGE),
            "JZ"   => Some(Opcode::JZ),   "JNZ"  => Some(Opcode::JNZ),
            "PUSH" => Some(Opcode::PUSH), "POP"  => Some(Opcode::POP),
            "DUP"  => Some(Opcode::DUP),
            "PRTI" => Some(Opcode::PRTI), "PRTF" => Some(Opcode::PRTF),
            "PRTC" => Some(Opcode::PRTC), "PRTS" => Some(Opcode::PRTS),
            "READ" => Some(Opcode::READ),
            "ALLOC" => Some(Opcode::ALLOC), "FREE" => Some(Opcode::FREE),
            "HALT" => Some(Opcode::HALT),
            _ => None,
        }
    }
    
    fn parse_reg(&self, s: &str) -> Result<u8, String> {
        let s = s.trim().to_uppercase();
        if s.starts_with('R') || s.starts_with('r') {
            let num: u8 = s[1..].parse().map_err(|_| format!("Bad register: {}", s))?;
            if num < 16 { Ok(num) } else { Err(format!("Register out of range: {}", s)) }
        } else if s.starts_with('F') || s.starts_with('f') {
            let num: u8 = s[1..].parse().map_err(|_| format!("Bad float register: {}", s))?;
            if num < 8 { Ok(num) } else { Err(format!("Float register out of range: {}", s)) }
        } else {
            Err(format!("Expected register, got: {}", s))
        }
    }
    
    fn parse_imm(&self, s: &str) -> Result<i32, String> {
        let s = s.trim();
        // Check if it's a label
        let lower = s.to_lowercase();
        if let Some(&addr) = self.labels.get(&lower) {
            return Ok(addr as i32);
        }
        // Try number
        s.parse::<i32>().map_err(|_| format!("Bad immediate: {}", s))
    }
    
    fn encode_instruction(&mut self, op: Opcode, args: &[&str]) -> Result<(), String> {
        self.output.push(op as u8);
        let _op_bytes = op.operand_bytes();
        
        match op {
            // 0 operands
            Opcode::RET | Opcode::DUP | Opcode::HALT => {
                // no operands
            }
            // 1 register
            Opcode::NEG | Opcode::INC | Opcode::DEC |
            Opcode::PUSH | Opcode::POP | Opcode::PRTI |
            Opcode::PRTF | Opcode::PRTC | Opcode::READ | Opcode::FREE |
            Opcode::PRTS => {
                let r = self.parse_reg(args[0])?;
                self.output.push(r);
            }
            // 1 register + 16-bit immediate
            Opcode::LDI => {
                let r = self.parse_reg(args[0])?;
                let imm = self.parse_imm(args[1])?;
                self.output.push(r);
                self.output.extend_from_slice(&(imm as i16 as u16).to_le_bytes());
            }
            // Jump targets (1 immediate = label)
            Opcode::JMP | Opcode::CALL | Opcode::JE | Opcode::JNE |
            Opcode::JL | Opcode::JLE | Opcode::JG | Opcode::JGE |
            Opcode::JZ | Opcode::JNZ => {
                let target = args[0].trim().to_lowercase();
                if let Some(&addr) = self.labels.get(&target) {
                    self.output.extend_from_slice(&(addr as u16).to_le_bytes());
                } else {
                    // Forward reference — patch later
                    let pos = self.output.len();
                    self.patches.push((target, pos));
                    self.output.extend_from_slice(&[0, 0]);
                }
            }
            // 2 registers
            Opcode::MOV | Opcode::MOVF | Opcode::NOT => {
                self.output.push(self.parse_reg(args[0])?);
                self.output.push(self.parse_reg(args[1])?);
            }
            Opcode::ALLOC => {
                self.output.push(self.parse_reg(args[0])?);
                self.output.push(self.parse_reg(args[1])?);
            }
            // 2 reg + byte offset
            Opcode::LDW | Opcode::STW | Opcode::LDB | Opcode::STB => {
                self.output.push(self.parse_reg(args[0])?);
                self.output.push(self.parse_reg(args[1])?);
                let off: u8 = self.parse_imm(args.get(2).unwrap_or(&"0"))? as u8;
                self.output.push(off);
            }
            // 3 registers
            Opcode::ADD | Opcode::SUB | Opcode::MUL | Opcode::DIV |
            Opcode::MOD | Opcode::ADDF | Opcode::SUBF | Opcode::MULF |
            Opcode::DIVF | Opcode::AND | Opcode::OR | Opcode::XOR |
            Opcode::SHL | Opcode::SHR | Opcode::ASHR |
            Opcode::CMP | Opcode::CMPE | Opcode::CMPG => {
                self.output.push(self.parse_reg(args[0])?);
                self.output.push(self.parse_reg(args[1])?);
                self.output.push(self.parse_reg(args[2])?);
            }
            Opcode::Unknown => {}
        }
        
        Ok(())
    }
}

/// Disassemble bytecode to assembly text
pub fn disassemble(bytecode: &[u8]) -> Result<String, String> {
    let mut result = String::new();
    let mut pc = 0;
    
    while pc < bytecode.len() {
        let op = Opcode::from_byte(bytecode[pc]);
        if op == Opcode::Unknown {
            return Err(format!("Unknown opcode at {}: 0x{:02X}", pc, bytecode[pc]));
        }
        
        result.push_str(&format!("    {:04X}:  {:<8}", pc, op.name()));
        let op_bytes = op.operand_bytes();
        
        if pc + 1 + op_bytes > bytecode.len() {
            return Err(format!("Truncated instruction at {}", pc));
        }
        
        let get = |off: usize| bytecode[pc + 1 + off];
        let get_u16 = |off: usize| u16::from_le_bytes([bytecode[pc + 1 + off], bytecode[pc + 2 + off]]);
        
        match op {
            Opcode::RET | Opcode::DUP | Opcode::HALT => {
                result.push('\n');
            }
            Opcode::NEG | Opcode::INC | Opcode::DEC |
            Opcode::PUSH | Opcode::POP | Opcode::PRTI |
            Opcode::PRTF | Opcode::PRTC | Opcode::READ | Opcode::FREE |
            Opcode::PRTS => {
                result.push_str(&format!("R{}\n", get(0)));
            }
            Opcode::LDI => {
                result.push_str(&format!("R{}, {}\n", get(0), get_u16(1) as i16));
            }
            Opcode::JMP | Opcode::CALL | Opcode::JE | Opcode::JNE |
            Opcode::JL | Opcode::JLE | Opcode::JG | Opcode::JGE |
            Opcode::JZ | Opcode::JNZ => {
                result.push_str(&format!("0x{:04X}\n", get_u16(0)));
            }
            Opcode::MOV | Opcode::MOVF | Opcode::NOT |
            Opcode::ALLOC => {
                result.push_str(&format!("R{}, R{}\n", get(0), get(1)));
            }
            Opcode::LDW | Opcode::STW | Opcode::LDB | Opcode::STB => {
                result.push_str(&format!("R{}, R{}, {}\n", get(0), get(1), get(2)));
            }
            _ => {
                result.push_str(&format!("R{}, R{}, R{}\n", get(0), get(1), get(2)));
            }
        }
        
        pc += 1 + op_bytes;
    }
    
    Ok(result)
}
