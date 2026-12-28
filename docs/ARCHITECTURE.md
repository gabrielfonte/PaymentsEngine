# Architecture

## Responsibilities

- `parser` converts CSV rows to typed transactions and serializes account snapshots.
- `transaction` defines transaction types and their input representation.
- `account` owns balance transitions and enforces account-level rules.
- `engine` applies transactions in input order, retains the transaction history needed by disputes, and writes accounts in client-ID order.
- `utils` converts decimal currency strings to fixed-point minor units without floating-point arithmetic.
- `main` handles command-line arguments, file access, and process-level errors.

## Money and identifiers

Amounts are represented as signed 64-bit integers scaled by 10,000. For example, `12.3456` is stored as `123456`. CSV amounts with more than four decimal places, negative values, malformed digits, or values outside the representable range are rejected. Account operations additionally require a strictly positive amount and use checked arithmetic.

Client IDs are `u16`, and transaction IDs are `u64`. Transaction IDs are unique across the input, not per client.

## Transaction invariants

- Deposits and withdrawals require an amount and a previously unused transaction ID.
- A transaction is recorded only after its account operation succeeds.
- Disputes, resolves, and chargebacks must reference an existing deposit owned by the same client.
- A transaction can enter dispute only once. A resolved or chargebacked deposit is terminal and cannot be disputed again.
- A successful chargeback removes the disputed amount from total and locks the client account. No later balance operation is accepted for a locked account.
- Failed transaction operations are reported to stderr and do not update account or dispute state.
- Invalid CSV rows fail the input rather than allowing a partially processed file.

The account invariant is `total = available + held`. A dispute moves funds from available to held without changing total; resolving reverses that move; a chargeback removes held funds from total.

## Processing and scaling

Transactions are applied sequentially because dispute, resolve, and chargeback operations depend on prior transaction state. Account state and transaction history are currently held in memory; this is appropriate for the exercise, but makes memory use proportional to the input history. A production service would need durable transaction/account storage, idempotency across restarts, audit records, and an explicit retention strategy before changing this processing model.

The current engine parses the full CSV before applying transactions. For larger inputs, the parser boundary can be changed to yield rows incrementally while preserving the same ordered state transitions. Parallelizing transactions without partitioning and ordering guarantees would be incorrect.

## Output

The engine emits a CSV header even when there are no accounts. Account rows are always sorted by client ID so output is reproducible.
