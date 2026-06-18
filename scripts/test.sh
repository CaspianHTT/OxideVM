#!/bin/bash
set -e
cd "$(dirname "$0")/.."
echo "=== Building OxideVM ==="
cargo build --release 2>&1
echo ""
echo "=== Hello World ==="
./target/release/oxidevm run examples/hello.oxm
echo ""
echo "=== Fibonacci ==="
./target/release/oxidevm run examples/fib.oxm
echo ""
echo "=== Disassemble ==="
./target/release/oxidevm asm examples/hello.oxm /tmp/hello.oxb
./target/release/oxidevm dis /tmp/hello.oxb
