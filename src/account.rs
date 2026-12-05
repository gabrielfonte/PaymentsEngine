use crate::utils;
use log::debug;
use std::error::Error;
use std::fmt::Display;
use std::io::ErrorKind;

#[derive(Debug, Clone, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Account {
    pub client: u16,
    #[serde(
        deserialize_with = "utils::deserialize_float_str_to_int",
        serialize_with = "utils::serialize_int_to_float_str"
    )]
    pub available: i64,
    #[serde(
        deserialize_with = "utils::deserialize_float_str_to_int",
        serialize_with = "utils::serialize_int_to_float_str"
    )]
    pub held: i64,
    #[serde(
        deserialize_with = "utils::deserialize_float_str_to_int",
        serialize_with = "utils::serialize_int_to_float_str"
    )]
    pub total: i64,
    pub locked: bool,
}

impl Account {
    pub fn new(client: u16) -> Self {
        Account {
            client,
            available: 0,
            held: 0,
            total: 0,
            locked: false,
        }
    }

    pub fn deposit(&mut self, amount: i64) -> Result<(), Box<dyn Error>> {
        self.ensure_operable(amount)?;
        let available = self
            .available
            .checked_add(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Available balance overflow."))?;
        let total = self
            .total
            .checked_add(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Total balance overflow."))?;
        self.available = available;
        self.total = total;
        debug!("Deposit processed: {}", self.to_string());
        Ok(())
    }

    pub fn withdrawal(&mut self, amount: i64) -> Result<(), Box<dyn Error>> {
        self.ensure_operable(amount)?;

        if self.available < amount {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::Other,
                "Insufficient funds.",
            )));
        }

        let available = self
            .available
            .checked_sub(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Available balance underflow."))?;
        let total = self
            .total
            .checked_sub(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Total balance underflow."))?;
        self.available = available;
        self.total = total;
        debug!("Withdrawal processed: {}", self.to_string());
        Ok(())
    }

    pub fn dispute(&mut self, amount: i64) -> Result<(), Box<dyn Error>> {
        self.ensure_operable(amount)?;

        if self.available < amount {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::Other,
                "Insufficient funds.",
            )));
        }

        let available = self
            .available
            .checked_sub(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Available balance underflow."))?;
        let held = self
            .held
            .checked_add(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Held balance overflow."))?;
        self.available = available;
        self.held = held;
        debug!("Dispute processed: {}", self.to_string());
        Ok(())
    }

    pub fn resolve(&mut self, amount: i64) -> Result<(), Box<dyn Error>> {
        self.ensure_operable(amount)?;

        if self.held < amount {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::Other,
                "Insufficient funds.",
            )));
        }

        let held = self
            .held
            .checked_sub(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Held balance underflow."))?;
        let available = self
            .available
            .checked_add(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Available balance overflow."))?;
        self.held = held;
        self.available = available;
        debug!("Resolve processed: {}", self.to_string());
        Ok(())
    }

    pub fn chargeback(&mut self, amount: i64) -> Result<(), Box<dyn Error>> {
        self.ensure_operable(amount)?;

        if self.held < amount {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::Other,
                "Insufficient funds.",
            )));
        }

        let held = self
            .held
            .checked_sub(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Held balance underflow."))?;
        let total = self
            .total
            .checked_sub(amount)
            .ok_or_else(|| std::io::Error::new(ErrorKind::Other, "Total balance underflow."))?;
        self.held = held;
        self.total = total;
        self.locked = true;
        debug!("Chargeback processed: {}", self.to_string());
        Ok(())
    }

    fn ensure_operable(&self, amount: i64) -> Result<(), Box<dyn Error>> {
        if self.locked {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::PermissionDenied,
                "Account locked.",
            )));
        }

        if amount <= 0 {
            return Err(Box::new(std::io::Error::new(
                ErrorKind::InvalidInput,
                "Amount must be greater than zero.",
            )));
        }

        Ok(())
    }
}

impl Display for Account {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Account {{ client: {}, available: {}, held: {}, total: {}, locked: {} }}",
            self.client,
            utils::convert_int_to_float_string(&self.available),
            utils::convert_int_to_float_string(&self.held),
            utils::convert_int_to_float_string(&self.total),
            self.locked
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_account_starts_with_zero_funds_and_unlocked() {
        let id: u16 = 1;
        let account = Account::new(id);
        assert_eq!(account.client, id);
        assert_eq!(account.available, 0);
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn deposit_increases_available_and_total() {
        let mut account = Account::new(1);
        account.deposit(100).unwrap(); // This is 100 units deposit -> equivalent to 0.01 in float
        assert_eq!(account.available, 100);
        assert_eq!(account.total, 100);
    }

    #[test]
    fn withdrawal_decreases_available_and_total() {
        let mut account = Account::new(1);
        account.deposit(100_000).unwrap(); // 100_000 units deposit -> equivalent to 10.0 in float
        account.withdrawal(30_000).unwrap(); // 30_000 units withdrawal -> equivalent to 3.0 in float
        assert_eq!(account.available, 70_000); // 70_000 units -> equivalent to 7.0 in float
        assert_eq!(account.total, 70_000);
    }

    #[test]
    fn dispute_decreases_available_and_increases_held() {
        let mut account = Account::new(1);
        account.deposit(100_000).unwrap(); // 100_000 units deposit -> equivalent to 10.0 in float
        account.dispute(20_000).unwrap(); // 20_000 units dispute -> equivalent to 2.0 in float
        assert_eq!(account.available, 80_000); // 80_000 units -> equivalent to 8.0 in float
        assert_eq!(account.held, 20_000); // 20_000 units -> equivalent to 2.0 in float
    }

    #[test]
    fn resolve_increases_available_and_decreases_held() {
        let mut account = Account::new(1);
        account.deposit(100_000).unwrap(); // 100_000 units deposit -> equivalent to 10.0 in float
        account.dispute(20_000).unwrap(); // 20_000 units dispute -> equivalent to 2.0 in float
        account.resolve(20_000).unwrap(); // 20_000 units resolve -> equivalent to 2.0 in float
        assert_eq!(account.available, 100_000); // 100_000 units -> equivalent to 10.0 in float
        assert_eq!(account.held, 0);
    }

    #[test]
    fn chargeback_decreases_held_and_total_and_locks_account() {
        let mut account = Account::new(1);
        account.deposit(100_000).unwrap(); // 100_000 units deposit -> equivalent to 10.0 in float
        account.dispute(20_000).unwrap(); // 20_000 units dispute -> equivalent to 2.0 in float
        account.chargeback(20_000).unwrap(); // 20_000 units chargeback -> equivalent to 2.0 in float
        assert_eq!(account.held, 0);
        assert_eq!(account.total, 80_000); // 80_000 units -> equivalent to 8.0 in float
        assert_eq!(account.locked, true);
    }

    #[test]
    fn negative_amount_is_rejected_without_changing_balances() {
        let mut account = Account::new(1);
        assert!(account.deposit(-1).is_err());
        assert_eq!(account.available, 0);
        assert_eq!(account.total, 0);
    }

    #[test]
    fn overflowing_deposit_is_rejected_atomically() {
        let mut account = Account {
            client: 1,
            available: i64::MAX,
            held: 0,
            total: i64::MAX,
            locked: false,
        };
        assert!(account.deposit(1).is_err());
        assert_eq!(account.available, i64::MAX);
        assert_eq!(account.total, i64::MAX);
    }
}
