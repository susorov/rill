//! Command-line runner for UTF-8 `.rill` source files.
//!
//! `rill <file.rill>` compiles and executes; `--bytecode <file.rill>` prints
//! instructions without running. `--help` and `--version` show usage and version.
//! Normal output goes to stdout. Reported errors go to stderr with exit status 1;
//! success returns 0. Syntax, compilation, and arithmetic errors include `path:line:column`.

use std::path::Path;
use std::process::ExitCode;

use rill_vm::vm::Vm;

const RILL_VERSION: &str = env!("CARGO_PKG_VERSION");
const HELP: &str = "\
Usage:
  rill <file.rill>
  rill --bytecode <file.rill>
  rill --version
  rill --help

Options:
  --bytecode  Print bytecode without executing
  --version   Print version information
  --help      Print this help message";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("rill: {message}");
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Mode {
    Run,
    Bytecode,
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();

    let (path, mode) = match args.as_slice() {
        [option] if option == "--help" => {
            println!("{HELP}");
            return Ok(());
        }
        [option] if option == "--version" => {
            println!("rill {RILL_VERSION}");
            return Ok(());
        }
        [option, path] if option == "--bytecode" => (path.as_str(), Mode::Bytecode),
        [path] if !path.starts_with('-') => (path.as_str(), Mode::Run),
        [option, ..] if option.starts_with('-') => {
            return Err(format!("unknown option '{option}'. Try 'rill --help'"));
        }
        _ => {
            return Err("usage: rill [--bytecode] <file.rill> | --version | --help".into());
        }
    };

    run_file(path, mode)
}

fn run_file(path: &str, mode: Mode) -> Result<(), String> {
    if Path::new(path).extension().and_then(|ext| ext.to_str()) != Some("rill") {
        return Err(format!("expected a '.rill' source file: '{path}'"));
    }

    let source =
        std::fs::read_to_string(path).map_err(|error| format!("cannot read '{path}': {error}"))?;

    let program = rill_syntax::parser::parse(&source)
        .map_err(|error| format_diagnostic(path, &source, &error.message, error.span.start))?;

    let diagnostic = |error: rill_compiler::CompileError| {
        format_diagnostic(path, &source, &error.message, error.span.start)
    };

    match mode {
        Mode::Run => {
            let (bytecode, source_map) =
                rill_compiler::compile_with_source_map(&program).map_err(diagnostic)?;
            let mut vm = Vm::new(&bytecode);
            vm.run().map_err(|error| {
                let message = error.to_string();
                match source_map.get(&vm.instruction_pointer()) {
                    Some(&start) => format_diagnostic(path, &source, &message, start),
                    None => message,
                }
            })?;
        }
        Mode::Bytecode => {
            let bytecode = rill_compiler::compile(&program).map_err(diagnostic)?;
            for instruction in &bytecode.instructions {
                println!("{instruction}");
            }
        }
    }

    Ok(())
}

fn format_diagnostic(path: &str, source: &str, message: &str, start: usize) -> String {
    let offset = start.min(source.len());
    let prefix = &source[..offset];

    let (mut line, mut column) = (1, 1);
    let mut chars = prefix.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' || ch == '\n' {
            // Treat CRLF as one newline, matching the lexer.
            if ch == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }

    format!("{path}:{line}:{column}: {message}")
}
