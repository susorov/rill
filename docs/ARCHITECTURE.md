# Rill architecture

The CLI reads a `.rill` file and passes its contents through the syntax,
compiler, and VM crates.

```mermaid
flowchart LR
    Source[".rill source"]

    subgraph syntax["rill-syntax"]
        Tokens["Tokens"]
        AST["Syntax tree"]
        Tokens --> AST
    end

    subgraph compiler["rill-compiler"]
        Bytecode["Bytecode"]
    end

    subgraph vm["rill-vm"]
        Execution["Execution"]
    end

    Source --> Tokens
    AST --> Bytecode
    Bytecode --> Execution

    Bytecode -.->|"--bytecode"| Listing["Instruction listing"]
```

- **rill-syntax** turns source text into tokens and parses them into a syntax tree.
  Source spans record byte offsets for diagnostics.
- **rill-compiler** resolves block-scoped variable names to typed local slots,
  checks arithmetic, comparison, and logical operands and boolean conditions,
  and translates the syntax tree into bytecode. Logical `&&` and `||` use forward
  jumps to skip their right operand when the left determines the result.
- **rill-vm** defines the bytecode instructions and runtime values. It executes
  instructions using an operand stack and local slots, following jumps for
  conditionals and short-circuit logical expressions.
- **rill-cli** connects these stages and reports errors. By default it runs
  the bytecode. With `--bytecode`, it prints the instruction listing.
  Arithmetic errors use the compiler's instruction-to-source map to report
  the file, line, and column of the failing expression.

See the [language grammar](GRAMMAR.md) and [bytecode guide](BYTECODE.md) for details.
