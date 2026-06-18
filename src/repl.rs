// OxideVM REPL — Interactive Read-Eval-Print-Loop

use crate::vm::VM;
use crate::assembler::Assembler;
use std::io::{self, Write};

pub fn run_repl() {
    let mut vm = VM::new();
    let mut asm = Assembler::new();
    
    println!("╔════════════════════════════════════════╗");
    println!("║        OxideVM v0.2 — REPL             ║");
    println!("║  Type .help for commands               ║");
    println!("╚════════════════════════════════════════╝");
    println!();
    
    // Accumulator for multi-line input
    let mut buffer = String::new();
    
    loop {
        print!("  >> ");
        io::stdout().flush().ok();
        
        let mut line = String::new();
        io::stdin().read_line(&mut line).ok();
        let line = line.trim();
        
        if line.is_empty() { continue; }
        
        // Commands
        if line.starts_with('.') {
            let cmd = line[1..].trim().to_lowercase();
            match cmd.as_str() {
                "help" => {
                    println!("  Commands:");
                    println!("    .help       — this help");
                    println!("    .run        — assemble buffer and run");
                    println!("    .regs       — dump register state");
                    println!("    .reset      — reset VM");
                    println!("    .clear      — clear buffer");
                    println!("    .dis        — disassemble current buffer");
                    println!("    .stack      — show stack");
                    println!("    .mem  addr  — show memory at address");
                    println!("    .quit       — exit");
                    println!();
                    println!("  Type assembly instructions to build a program.");
                    println!("  End with empty line + .run to execute.");
                    println!("  Example:");
                    println!("    LDI R1, 42");
                    println!("    PRTI R1");
                    println!("    HALT");
                    println!("    .run");
                    println!("  => prints 42");
                }
                "run" | "go" => {
                    if buffer.trim().is_empty() {
                        println!("  (nothing to run)");
                        continue;
                    }
                    match asm.assemble(&buffer) {
                        Ok(bytecode) => {
                            println!("  Assembled: {} bytes", bytecode.len());
                            vm.load(bytecode);
                            match vm.run() {
                                Ok(()) => {
                                    println!();
                                    println!("  (done — {} steps)", vm.steps);
                                }
                                Err(e) => {
                                    println!();
                                    println!("  ERROR: {}", e);
                                }
                            }
                        }
                        Err(e) => {
                            println!("  ASSEMBLY ERROR: {}", e);
                        }
                    }
                    buffer.clear();
                }
                "regs" | "state" => {
                    vm.dump_state();
                }
                "reset" => {
                    vm = VM::new();
                    asm = Assembler::new();
                    buffer.clear();
                    println!("  VM reset");
                }
                "clear" => {
                    buffer.clear();
                    println!("  Buffer cleared");
                }
                "dis" | "disassemble" => {
                    if buffer.trim().is_empty() {
                        println!("  (buffer empty)");
                    } else {
                        match asm.assemble(&buffer) {
                            Ok(bytecode) => {
                                match crate::assembler::disassemble(&bytecode) {
                                    Ok(d) => println!("{}", d),
                                    Err(e) => println!("  DIS ERROR: {}", e),
                                }
                            }
                            Err(e) => println!("  ASSEMBLY ERROR: {}", e),
                        }
                    }
                }
                "stack" => {
                    println!("  Stack ({} items): {:?}", vm.stack.len(), vm.stack);
                }
                "mem" => {
                    // Show memory at address
                }
                "quit" | "exit" => {
                    println!("  Goodbye!");
                    return;
                }
                _ => {
                    println!("  Unknown command: .{}  (try .help)", cmd);
                }
            }
            continue;
        }
        
        // Add to buffer
        buffer.push_str(line);
        buffer.push('\n');
    }
}
