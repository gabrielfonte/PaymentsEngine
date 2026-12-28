# Payments Engine

A Rust command-line application that processes deposit, withdrawal, dispute, resolve, and chargeback transactions from CSV and writes account balances as CSV.

## Run

```bash
cargo run -- path/to/transactions.csv > accounts.csv
```

The input CSV must have `type,client,tx,amount` columns. Dispute, resolve, and chargeback rows have an empty `amount`. Currency amounts support up to four decimal places; malformed rows and unsupported precision fail the input. Unknown or invalid transaction operations are reported to stderr and skipped. Malformed CSV structure or amounts fail the input.

## Design

The implementation separates CSV parsing, transaction representation, account balance rules, and sequential transaction processing. It uses fixed-point integer money, validates transaction ownership for dispute operations, retains only successful transactions in history, and emits deterministic client-sorted output.

See [docs/ARCHITECTURE.md](./docs/ARCHITECTURE.md) for invariants, tradeoffs, and scaling considerations.

## Tests

```bash
cargo test
```
