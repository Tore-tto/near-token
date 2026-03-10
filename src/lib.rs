use near_sdk::{env, near, AccountId, PanicOnDefault, require};
use near_sdk::json_types::U128;
use std::collections::HashMap;

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct BeldexToken {
    owner: AccountId,
    name: String,
    symbol: String,
    total_supply: u128,
    balances: HashMap<AccountId, u128>,
    paused: bool,
}

#[near]
impl BeldexToken {
    #[init]
    pub fn new(name: String, symbol: String) -> Self {
        Self {
            owner: env::predecessor_account_id(),
            name,
            symbol,
            total_supply: 0,
            balances: HashMap::new(),
            paused: false,
        }
    }

    pub fn name(&self) -> String { self.name.clone() }
    pub fn symbol(&self) -> String { self.symbol.clone() }
    pub fn decimals(&self) -> u8 { 9 }
    pub fn total_supply(&self) -> U128 { U128(self.total_supply) }
    pub fn is_paused(&self) -> bool { self.paused }
    pub fn owner(&self) -> AccountId { self.owner.clone() }

    pub fn balance_of(&self, account_id: AccountId) -> U128 {
        U128(*self.balances.get(&account_id).unwrap_or(&0))
    }

    pub fn pause(&mut self) {
        self.assert_owner();
        require!(!self.paused, "Already paused");
        self.paused = true;
        env::log_str("Contract paused");
    }

    pub fn unpause(&mut self) {
        self.assert_owner();
        require!(self.paused, "Not paused");
        self.paused = false;
        env::log_str("Contract unpaused");
    }

    pub fn mint(&mut self, to: AccountId, value: U128) {
        self.assert_owner();
        self.assert_not_paused();
        let amount = value.0;
        require!(amount > 0, "Amount must be > 0");
        *self.balances.entry(to.clone()).or_insert(0) += amount;
        self.total_supply += amount;
        env::log_str(&format!("Mint: {} to {}", amount, to));
    }

    pub fn burn(&mut self, value: U128) {
        self.assert_not_paused();
        let caller = env::predecessor_account_id();
        let amount = value.0;
        let balance = *self.balances.get(&caller).unwrap_or(&0);
        require!(balance >= amount, "Insufficient balance");
        *self.balances.entry(caller.clone()).or_insert(0) -= amount;
        self.total_supply -= amount;
        env::log_str(&format!("Burn: {} from {}", amount, caller));
    }

    pub fn transfer(&mut self, to: AccountId, value: U128) -> bool {
        self.assert_not_paused();
        let caller = env::predecessor_account_id();
        let amount = value.0;
        let from_balance = *self.balances.get(&caller).unwrap_or(&0);
        require!(from_balance >= amount, "Insufficient balance");
        *self.balances.entry(caller.clone()).or_insert(0) -= amount;
        *self.balances.entry(to.clone()).or_insert(0) += amount;
        env::log_str(&format!("Transfer: {} from {} to {}", amount, caller, to));
        true
    }

    fn assert_owner(&self) {
        require!(env::predecessor_account_id() == self.owner, "Owner only");
    }

    fn assert_not_paused(&self) {
        require!(!self.paused, "Contract is paused");
    }
}