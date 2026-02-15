# Solana Transfer Extraction Substreams

This project extracts SOL transfer actions from specific Solana blocks using Rust and Substreams.

## How it works
- **Protobuf**: Defines the JSON-compatible output structure.
- **Rust Logic**: Filters for the Solana System Program and parses transfer instructions.
- **Substreams**: Handles the high-speed data stream from the blockchain.

## Target Blocks
- 385870151 to 385870156