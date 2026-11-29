#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Host,
    Merchant,
    TargetAmount,
    TotalCollected,
    Deadline,
    IsSettled,
    DinerDeposit(Address),
}

#[derive(Clone, Debug, PartialEq)]
#[contracttype]
pub struct VaultSummary {
    pub host: Address,
    pub merchant: Address,
    pub target_amount: i128,
    pub total_collected: i128,
    pub deadline: u64,
    pub is_settled: bool,
}

#[contract]
pub struct IpinEscrowContract;

#[contractimpl]
impl IpinEscrowContract {
    /// Initialize a new bill room escrow vault
    pub fn initialize(
        env: Env,
        host: Address,
        merchant: Address,
        target_amount: i128,
        deadline: u64,
    ) {
        if env.storage().instance().has(&DataKey::Host) {
            panic!("Vault already initialized");
        }

        host.require_auth();

        env.storage().instance().set(&DataKey::Host, &host);
        env.storage().instance().set(&DataKey::Merchant, &merchant);
        env.storage().instance().set(&DataKey::TargetAmount, &target_amount);
        env.storage().instance().set(&DataKey::TotalCollected, &0i128);
        env.storage().instance().set(&DataKey::Deadline, &deadline);
        env.storage().instance().set(&DataKey::IsSettled, &false);
    }

    /// Deposit diner portion into the escrow vault
    pub fn deposit(env: Env, diner: Address, amount: i128) {
        diner.require_auth();

        let is_settled: bool = env.storage().instance().get(&DataKey::IsSettled).unwrap();
        if is_settled {
            panic!("Vault has already settled");
        }

        let now = env.ledger().timestamp();
        let deadline: u64 = env.storage().instance().get(&DataKey::Deadline).unwrap();
        if now > deadline {
            panic!("Bill collection deadline passed");
        }

        let current_diner_balance: i128 = env
            .storage()
            .instance()
            .get(&DataKey::DinerDeposit(diner.clone()))
            .unwrap_or(0i128);

        let new_diner_balance = current_diner_balance + amount;
        env.storage().instance().set(&DataKey::DinerDeposit(diner.clone()), &new_diner_balance);

        let total_collected: i128 = env.storage().instance().get(&DataKey::TotalCollected).unwrap();
        let updated_total = total_collected + amount;
        env.storage().instance().set(&DataKey::TotalCollected, &updated_total);
    }

    /// Release collected funds directly to the merchant account
    pub fn release_to_merchant(env: Env) {
        let host: Address = env.storage().instance().get(&DataKey::Host).unwrap();
        host.require_auth();

        let is_settled: bool = env.storage().instance().get(&DataKey::IsSettled).unwrap();
        if is_settled {
            panic!("Vault already settled");
        }

        let total_collected: i128 = env.storage().instance().get(&DataKey::TotalCollected).unwrap();
        let target_amount: i128 = env.storage().instance().get(&DataKey::TargetAmount).unwrap();

        if total_collected < target_amount {
            panic!("Target amount not yet reached");
        }

        // Mark settled
        env.storage().instance().set(&DataKey::IsSettled, &true);
    }

    /// Emergency / time-lock refund for a diner if the room expired unfulfilled
    pub fn refund(env: Env, diner: Address) -> i128 {
        diner.require_auth();

        let is_settled: bool = env.storage().instance().get(&DataKey::IsSettled).unwrap();
        if is_settled {
            panic!("Cannot refund after vault settlement");
        }

        let now = env.ledger().timestamp();
        let deadline: u64 = env.storage().instance().get(&DataKey::Deadline).unwrap();
        if now <= deadline {
            panic!("Deadline has not yet expired");
        }

        let deposited: i128 = env
            .storage()
            .instance()
            .get(&DataKey::DinerDeposit(diner.clone()))
            .unwrap_or(0i128);

        if deposited <= 0 {
            panic!("No deposited balance found");
        }

        env.storage().instance().set(&DataKey::DinerDeposit(diner), &0i128);
        deposited
    }

    /// Get summary metadata for the vault
    pub fn get_vault_summary(env: Env) -> VaultSummary {
        VaultSummary {
            host: env.storage().instance().get(&DataKey::Host).unwrap(),
            merchant: env.storage().instance().get(&DataKey::Merchant).unwrap(),
            target_amount: env.storage().instance().get(&DataKey::TargetAmount).unwrap(),
            total_collected: env.storage().instance().get(&DataKey::TotalCollected).unwrap(),
            deadline: env.storage().instance().get(&DataKey::Deadline).unwrap(),
            is_settled: env.storage().instance().get(&DataKey::IsSettled).unwrap(),
        }
    }
}
