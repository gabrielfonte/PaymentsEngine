# Payments Engine

This is a simple payments engine that processes transactions from a CSV file and outputs the account states to stdout.

During the implementation I have taken some notes about design decisions:
- Take a look at the [DIARY](./docs/DIARY.md) file for more details about the reasoning
- Take a look at the [ARCHITECTURE](./docs/ARCHITECTURE.md) file for more details about the architecture of the project

## Usage

To run the project, you can use the following command:

```bash
cargo run -- cargo run -- input_file > output_file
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

## Declaration of AI Usage
I have used AI for the following specific tasks:
- Implement data generator and data validator
- Research about handling money in programming languages and the precision issues related to it
- General Questions asked on Google, but it returns AI generated answers
- I have not used AI for the implementation of the main logic of the project
- I have also used the free Github Copilot version already configured in my IDE (which is an AI tool) to help me with some code suggestions (autocomplete, mainly during unit tests implementation)
- I have not used any other advanced reasoning model such as AI Agents, advanced models or paid models
