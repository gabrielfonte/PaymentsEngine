# DIARY - FRY ENGINE IMPLEMENTATION

This is a diary to register my thoughts about the decisions made while implementing this fry engine.

### 09/04 13:16 - START REASONING
Before starting the implementation I read the challenge document to understand the requirements.

Data is given as a CSV input, so I will have to create a parser for CSV data

Transactions come from this input and they can be contested if needed, but I have to be careful with fraudulent transactions. During contestation, the client accounts needs to hold funds until the contestation resolves (available value is returned) or chargeback (funds removed from client account).

I will need a model for client, including its id, available, held, total and locked fields at least.

Note: One important thing about the transaction is that it should be an atomic operation because if the program does not complete the whole transaction, the previous state needs to be restored.

This leads to another important point. Even that this is a simple engine, I cannot have trustable transactions without storing them. What if the program is interrupted during the transaction? To solve this and keep a simple implementation (avoiding docker images and infra setup) I can use sqlite as database as it is filesystem based and does support ATOMIC TRANSACTIONS with ROLLBACK. It is very easy to interact with it in rust and in the case the program crashes I can restore the already processed transactions and the already saved accounts.

In a real system I would analyze and benchmark to choose the best database to support the atomic transactions thinking in concurrency and throughput, but as this is a challenge sqlite should be fine.

If keeping transactions and account state I will also need to be careful with duplicate transactions, so if the program crashes It can resume from the point It was running.

To handle all these requirements there is the need to implement a program that is compliant to ACID transactions:

Ref: https://www.datacamp.com/blog/acid-transactions

### Trade Off
When using ACID transactions we are sacrificing performance in favor of consistency, but as we are dealing with money we can't accept any inconsistency.

### 09/04 14:08 - END REASONING

### 09/04 20:00 - CREATED TYPE DEFINITION

Created type definition and added the reasoning for some design decisions [here](ARCHITECTURE.md).

AI Prompts
Google: 
- IEEE DOUBLE MAX ERROR -> [Result](https://share.google/aimode/xgTtsZA7up6Lv9leA) 
- 1.844.674.407.370.955 HOW MUCH IS THIS IN USD -> [Result](https://share.google/aimode/lA7Bt6KKJop9Q3iKa)

#### Discovered:
This number is well known in financial market because it limits the value for money in SQL Server.

### 10/04 17:30 - IMPLEMENTED PARSER

- Created the codebase and implemented the defined types and the CSV parser
- Added the test_data.csv file with the example data given in the challenge document
- Used the serde and csv crates, using the types to serialize/deserialize the data
- Implemented custom serialization/deserialization for transaction amount to handle the 4 decimal places of precision

Docs consulted: 
- [rust_decimal - crates.io](https://crates.io/crates/serde): Rust Package Registry (to handle 4 decimal places, but choose to make my own implementation due to the simplicity and avoid overhead not needed for this challenge)
- [serde - crates.io](https://crates.io/crates/serde): Rust Package Registry: To remember some specific syntax for custom serialization/deserialization
- [csv - docs.rs](https://docs.rs/csv/latest/csv/): Check how to use the crate to parse the input

AI Prompts
- rust unit test reader as input string -> [Result](https://share.google/aimode/dPJ1fjVcJSZ8s4qhR)

### 10/04 21:53 - IMPLEMENTED ACCOUNT

- Create impl for account, with methods to handle each transaction type
- Reused the same code from serialization/deserialization to implement the methods so serde can use it on account also
- Implemented display for account to be able to print the output in the required format
- Added unit tests for all the accounts methods verifying the correct behavior

### 10/04 22:30 - IMPLEMENTED ENGINE

- Implemented the engine mod, using the already created modules
- Added an "unparse" operation to the parser
- Added missing serde functions to account
- Created more UTs

### Assumptions
- Transactions already in dispute ignores next dispute operation for same transaction id
- Only deposit transactions can be disputed as withdrawal does not add funds to the account
- Resolve and Chargeback only applies to transactions in dispute

### 11/04 8h30 - TESTING
- Added test dataset with all the transaction types and edge cases
- Verified the output is correct for all the test cases

I would like to implement ACID transactions, but I don't have much time left and I think the current implementation is good enough for the challenge, so I will not implement it for now. 
If I had more time I would implement it using sqlite as mentioned in the reasoning section.


## TRANSACTION TYPES

```
DEPOSIT
++available
++total
```

```
WITHDRAW
--available
--total
```

```
DISPUTE
--available
++held
```

```
RESOLVE
--held
++available
```

```
CHARGEBACK
--held
--total
freeze
```