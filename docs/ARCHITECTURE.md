# Architecture

## 1. Type Definition

### Input Data
Input data has the following format:
```csv
type, client, tx, amount
deposit, 1, 1, 1.0
deposit, 2, 2, 2.0
deposit, 1, 3, 2.0
withdrawal, 1, 4, 1.5
withdrawal, 2, 5, 3.0
```

### Output Data
Output data has the following format:
```csv
client, available, held, total, locked
1, 1.5, 0.0, 1.5, false
2, 1.5, 0.0, 2.0, false
```

### Account
```rust
pub struct Account {
    pub client: u16, // Given we can use u16 ids
    pub available: i64, // Well, it is a lot of money (922 trillion) to be inflation proof ;)
    pub held: i64, 
    pub total: i64,
    pub locked: bool
}
```

Note: why not use float to store money? float values follows the IEEE 754 standard, using f32 would lose a lot of precision and
using f64 would loss less precision, but still lose some. Additionally, using integer types makes the calculus happen on CPU register instead of specialized FPU. 

#### Handling 4 decimal places of precision

To handle 4 decimal places of precision, we can convert it to the output format at the very end when needed.

E.g: to represent 1000 USD, we would save the value 1000**0000**, the last four digits represents the decimal places.
When converting to output format we just apply a fmt to transform this 10000000 in 1000.0000 so we will have 4 decimal places of precision without errors.

### Transaction

#### Transaction Types
```rust
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Dispute,
    Resolve,
    Chargeback
}
```

#### Transaction
```rust
pub struct Transaction {
    pub tx_type: TransactionType,
    pub client: u16,
    pub tx: u64, // Not given so I am using u64 because I don't know how many transactions are processed
    pub amount: i64
}
```

## 2. Code Structure

The code follows a simple structure with a main file that assembles all the modules together and the following modules:
- `account`: contains concrete implementation of `Account` struct and its methods/helpers
- `transaction`: contains concrete implementation of `Transaction` struct and its methods/helpers
- `engine`: contains the implementation of the `Engine` struct that processes the transactions and updates the accounts accordingly
- `parser`: contains the implementation of the CSV parser that reads the input data and converts it into `Transaction` structs
- `utils`: contains some utility functions that can be used across the project, such as serialization/deserialization functions

## 3. Conclusion

This architecture is a simple start to implement the payments engine, but there still improvements that can be made,
for instance we can use asynchronous strategies to process transactions in parallel. I did not add it now because It adds
complexity that we have to think about how to handle correctly with concurrency, such as using locks and atomic operations to
be able to be thread safe. Additionally, we can also add a database to store the accounts and transactions, but for now we will keep it simple and use in-memory data structures.
