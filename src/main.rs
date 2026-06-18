// OxideVM — Main Entry Point
// 
// Usage:
//   oxidevm                  — interactive REPL
//   oxidevm run file.oxm     — assemble and run file
//   oxidevm asm file.oxm     — assemble to bytecode
//   oxidevm dis file.oxb     — disassemble bytecode file

mod opcode;
mod vm;
mod assembler;
mod repl;

use std::env;
use std::fs;
use std::process;

fn print_banner() {
    println!("           ██████╗ ██╗  ██╗██╗██████╗ ███████╗");
    println!("          ██╔═══██╗╚██╗██╔╝██║██╔══██╗██╔════╝");
    println!("          ██║   ██║ ╚███╔╝ ██║██║  ██║█████╗");
    println!("          ██║   ██║ ██╔██╗ ██║██║  ██║██╔══╝");
    println!("          ╚██████╔╝██╔╝ ██╗██║██████╔╝███████╗");
    println!("           ╚═════╝ ╚═╝  ╚═╝╚═╝╚═════╝ ╚══════╝");
    println!("          Register-based Bytecode Virtual Machine");
    println!("                     v0.2 — Rust");
    println!();
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        // REPL mode
        print_banner();
        repl::run_repl();
        return;
    }
    
    match args[1].as_str() {
        "run" => {
            if args.len() < 3 {
                eprintln!("Usage: oxidevm run <file.oxm>");
                process::exit(1);
            }
            let source = match fs::read_to_string(&args[2]) {
                Ok(s) => s,
                Err(e) => { eprintln!("Error reading file: {}", e); process::exit(1); }
            };
            
            let mut asm = assembler::Assembler::new();
            let bytecode = match asm.assemble(&source) {
                Ok(b) => b,
                Err(e) => { eprintln!("Assembly error: {}", e); process::exit(1); }
            };
            
            let mut vm = vm::VM::new();
            vm.load(bytecode);
            println!("Running {}...", args[2]);
            match vm.run() {
                Ok(()) => {
                    println!();
                    println!("(completed in {} steps)", vm.steps);
                }
                Err(e) => {
                    eprintln!();
                    eprintln!("Runtime error: {}", e);
                }
            }
        }
        "asm" => {
            // Assemble .oxm -> .oxb
            if args.len() < 3 {
                eprintln!("Usage: oxidevm asm <file.oxm> [output.oxb]");
                process::exit(1);
            }
            let source = match fs::read_to_string(&args[2]) {
                Ok(s) => s,
                Err(e) => { eprintln!("Error: {}", e); process::exit(1); }
            };
            
            let mut asm = assembler::Assembler::new();
            let bytecode = match asm.assemble(&source) {
                Ok(b) => b,
                Err(e) => { eprintln!("Assembly error: {}", e); process::exit(1); }
            };
            
            let out_name = if args.len() > 3 {
                args[3].clone()
            } else {
                args[2].replace(".oxm", ".oxb")
            };
            
            match fs::write(&out_name, &bytecode) {
                Ok(()) => println!("Wrote {} bytes -> {}", bytecode.len(), out_name),
                Err(e) => eprintln!("Write error: {}", e),
            }
        }
        "dis" => {
            if args.len() < 3 {
                eprintln!("Usage: oxidevm dis <file.oxb>");
                process::exit(1);
            }
            let bytecode = match fs::read(&args[2]) {
                Ok(b) => b,
                Err(e) => { eprintln!("Error: {}", e); process::exit(1); }
            };
            
            match assembler::disassemble(&bytecode) {
                Ok(text) => println!("{}", text),
                Err(e) => eprintln!("Disassembly error: {}", e),
            }
        }
        "help" | "--help" | "-h" => {
            print_banner();
            println!("Usage:");
            println!("  oxidevm                 — interactive REPL");
            println!("  oxidevm run <file.oxm>  — assemble & run");
            println!("  oxidevm asm <file.oxm>  — assemble to bytecode");
            println!("  oxidevm dis <file.oxb>  — disassemble bytecode");
            println!("  oxidevm help            — this help");
        }
        _ => {
            eprintln!("Unknown command: {} (try 'oxidevm help')", args[1]);
            process::exit(1);
        }
    }
}
