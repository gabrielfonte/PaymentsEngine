# DIARY - FRY ENGINE IMPLEMENTATION

This is a diary to register my thoughts about the decisions made while implementing this fry engine.

# 09/04 13:16 - START REASONING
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

# 09/04 14:08 - END REASONING


## TRANSACTION TYPES


DEPOSIT
++available
++total



WITHDRAW
--available
--total



DISPUTE
--available
++held



RESOLVE
--held
++available



CHARGEBACK
--held
--total
freeze