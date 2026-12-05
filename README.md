# Payments Engine

This is a simple payments engine that processes transactions from a CSV file and outputs the account states to stdout.

During the implementation I have taken some notes about design decisions:
- Take a look at the [DIARY](./docs/DIARY.md) file for more details about the reasoning
- Take a look at the [ARCHITECTURE](./docs/ARCHITECTURE.md) file for more details about the architecture of the project

## Usage

To run the project, you can use the following command:

```bash
cargo run -- input_file > output_file
```

Where `input_file` is the path to the CSV file containing the transactions, and `output_file` is the path where you want to save the output.
If not provided stdout will be used.

## Testing

To run the unit tests, you can use the following command:

```bash
cargo test
```
And for the dataset validation tests you can use the following command:

```bash
cargo run -p DataGenerator > data/generated_dataset.csv && \
cargo run -p PaymentsEngine -- data/generated_dataset.csv > output.csv && \
cargo run -p DataValidator < output.csv
```
