# brainrs

A minimal Brainfuck bytecode compiler and virtual machine written in Rust

## Architecture

The project separates compilation from execution via a flat bytecode IR (`ByteCode` / `Vec<Operators>`), so neither stage is tightly coupled to the other:

- **Compiler:** Single-pass parser that translates `.bf` source text into `Operators`, ignoring non-instruction characters and using a stack to backpatch `[` / `]` jump targets in $O(1)$ runtime.
- **Interpreter:** Runs the compiled bytecode over a 30,000-cell wrapping `u8` tape with a single data pointer (`dp`) and instruction pointer (`ip`).

## Supported Instructions

| Op | Description |
| :---: | :--- |
| `>` / `<` | Increment / decrement data pointer (`dp`) |
| `+` / `-` | Wrapping increment / decrement of `cells[dp]` |
| `.` | Print `cells[dp]` as ASCII |
| `,` | Read one byte from `stdin` into `cells[dp]` |
| `[` / `]` | Loop while `cells[dp] != 0` (pre-resolved jump indices) |

## Usage

```bash
cargo run -- path/to/program.bf
