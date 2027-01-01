# SinhalaToken

[![CI](https://github.com/ninduwaraminecraft12-dotcom/sinhalatoken/actions/workflows/ci.yml/badge.svg)](https://github.com/ninduwaraminecraft12-dotcom/sinhalatoken/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE) ![Zero Dependencies](https://img.shields.io/badge/dependencies-zero%20(std%20only)-brightgreen.svg)

**Zero-dependency Rust + WASM + MCP CLI measuring the Sinhala & Singlish LLM "token tax" relative to English.**

Sinhala text often costs **4x–6x more tokens** than equivalent English in modern LLM tokenizers due to multi-byte UTF-8 encoding, dependent vowel signs (*pilla*), *hal kirima* (`U+0DCA`), and hidden **ZWJ (`U+200D`)** conjuncts (*yansaya* / *rakaransaya*). SinhalaToken quantifies that cost across Claude, GPT-4o, and multilingual tokenizers — completely offline.

## Features

- **100% Pure Rust (`std` only)** — Zero external crates.
- **Zero-Import WebAssembly (`sinhalatoken.wasm`)** — Runs offline in Node.js, browsers, and edge runtimes.
- **Detailed Unicode Script Breakdown** — Counts Sinhala base chars, dependent vowel signs, *hal kirima*, ZWJ conjuncts, Tamil, ASCII, and bytes/char.
- **Token Tax Multiplier** — Compare Sinhala & Singlish side by side against English.
- **1K-Prompt USD Cost Estimates** — Claude Sonnet, GPT-4o, and Gemini Flash.
- **MCP Server** — Exposes `sinhalatoken_analyze`, `sinhalatoken_compare`, and `sinhalatoken_bench`.

## Quick Start

```bash
# Run built-in benchmark (Sinhala vs Singlish vs English)
node bin/sinhalatoken.mjs bench

# Analyze any Sinhala/Singlish text
node bin/sinhalatoken.mjs analyze --text "කරුණාකර මෙම දත්ත ගබඩා විමසුම ප්‍රශස්ත කරන්න."

# Compare equivalent strings
node bin/sinhalatoken.mjs compare \
  --en "Hello, how are you?" \
  --singlish "Ayubowan, oyaata kohomadha?" \
  --si "ආයුබෝවන්, ඔයාට කොහොමද?"
```

## MCP Configuration

```json
{
  "mcpServers": {
    "sinhalatoken": {
      "command": "node",
      "args": ["/path/to/sinhalatoken/bin/sinhalatoken-mcp.mjs"]
    }
  }
}
```

## Building & Testing

```bash
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
cargo build --target wasm32-unknown-unknown --profile wasm-release -p sinhalatoken-wasm
cp target/wasm32-unknown-unknown/wasm-release/sinhalatoken_wasm.wasm wasm/sinhalatoken.wasm
npm test
```

## License

MIT
