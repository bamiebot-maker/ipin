#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, symbol_short, token, Address, Env};

const DAY_IN_LEDGERS: u32 = 17_280;
const INSTANCE_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const INSTANCE_LIFETIME_THRESHOLD: u32 = DAY_IN_LEDGERS;
const PERSISTENT_BUMP_AMOUNT: u32 = 30 * DAY_IN_LEDGERS;
const PERSISTENT_LIFETIME_THRESHOLD: u32 = DAY_IN_LEDGERS;

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Host,
    Merchant,
    Token,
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
    pub token: Address,
    pub target_amount: i128,
    pub total_collected: i128,
    pub deadline: u64,
    pub is_settled: bool,
}

#[contract]
pub struct IpinEscrowContract;

#[contractimpl]
impl IpinEscrowContract {
    /// Initialize a new bill room escrow vault bound to a Stellar Asset Contract (e.g. USDC).
    pub fn initialize(
        env: Env,
        host: Address,
        merchant: Address,
        token: Address,
        target_amount: i128,
        deadline: u64,
    ) {
        if env.storage().instance().has(&DataKey::Host) {
            panic!("Vault already initialized");
        }
        if target_amount <= 0 {
            panic!("Target amount must be positive");
        }
        if deadline <= env.ledger().timestamp() {
            panic!("Deadline must be in the future");
        }

        host.require_auth();

        env.storage().instance().set(&DataKey::Host, &host);
        env.storage().instance().set(&DataKey::Merchant, &merchant);
        env.storage().instance().set(&DataKey::Token, &token);
        env.storage().instance().set(&DataKey::TargetAmount, &target_amount);
        env.storage().instance().set(&DataKey::TotalCollected, &0i128);
        env.storage().instance().set(&DataKey::Deadline, &deadline);
        env.storage().instance().set(&DataKey::IsSettled, &false);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.events().publish(
            (symbol_short!("escrow"), symbol_short!("init")),
            (host, merchant, token, target_amount, deadline),
        );
    }

    /// Deposit diner portion into the escrow vault via Stellar Asset Contract transfer.
    pub fn deposit(env: Env, diner: Address, amount: i128) {
        if amount <= 0 {
            panic!("Deposit amount must be positive");
        }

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

        let token_address: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&diner, &env.current_contract_address(), &amount);

        let deposit_key = DataKey::DinerDeposit(diner.clone());
        let current_diner_balance: i128 = env
            .storage()
            .persistent()
            .get(&deposit_key)
            .unwrap_or(0i128);

        let new_diner_balance = current_diner_balance + amount;
        env.storage().persistent().set(&deposit_key, &new_diner_balance);
        env.storage()
            .persistent()
            .extend_ttl(&deposit_key, PERSISTENT_LIFETIME_THRESHOLD, PERSISTENT_BUMP_AMOUNT);

        let total_collected: i128 = env.storage().instance().get(&DataKey::TotalCollected).unwrap();
        let updated_total = total_collected + amount;
        env.storage().instance().set(&DataKey::TotalCollected, &updated_total);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        env.events().publish(
            (symbol_short!("escrow"), symbol_short!("deposit")),
            (diner, amount, updated_total),
        );
    }

    /// Release collected funds directly to the merchant address once target is funded.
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

        let merchant: Address = env.storage().instance().get(&DataKey::Merchant).unwrap();
        let token_address: Address = env.storage().instance().get(&DataKey::Token).unwrap();

        // Checks-effects-interactions: mark settled before external token transfer
        env.storage().instance().set(&DataKey::IsSettled, &true);
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&env.current_contract_address(), &merchant, &total_collected);

        env.events().publish(
            (symbol_short!("escrow"), symbol_short!("released")),
            (merchant, total_collected),
        );
    }

    /// Time-locked refund for a diner if the room expired without settling.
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

        let deposit_key = DataKey::DinerDeposit(diner.clone());
        let deposited: i128 = env
            .storage()
            .persistent()
            .get(&deposit_key)
            .unwrap_or(0i128);

        if deposited <= 0 {
            panic!("No deposited balance found");
        }

        let total_collected: i128 = env.storage().instance().get(&DataKey::TotalCollected).unwrap();
        let token_address: Address = env.storage().instance().get(&DataKey::Token).unwrap();

        // Checks-effects-interactions: clear diner balance before external token transfer
        env.storage().persistent().set(&deposit_key, &0i128);
        env.storage()
            .instance()
            .set(&DataKey::TotalCollected, &(total_collected - deposited));
        env.storage()
            .instance()
            .extend_ttl(INSTANCE_LIFETIME_THRESHOLD, INSTANCE_BUMP_AMOUNT);

        let token_client = token::Client::new(&env, &token_address);
        token_client.transfer(&env.current_contract_address(), &diner, &deposited);

        env.events().publish(
            (symbol_short!("escrow"), symbol_short!("refund")),
            (diner, deposited),
        );

        deposited
    }

    /// Query a specific diner's current escrowed deposit amount.
    pub fn get_diner_deposit(env: Env, diner: Address) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::DinerDeposit(diner))
            .unwrap_or(0i128)
    }

    /// Get summary metadata for the vault.
    pub fn get_vault_summary(env: Env) -> VaultSummary {
        VaultSummary {
            host: env.storage().instance().get(&DataKey::Host).unwrap(),
            merchant: env.storage().instance().get(&DataKey::Merchant).unwrap(),
            token: env.storage().instance().get(&DataKey::Token).unwrap(),
            target_amount: env.storage().instance().get(&DataKey::TargetAmount).unwrap(),
            total_collected: env.storage().instance().get(&DataKey::TotalCollected).unwrap(),
            deadline: env.storage().instance().get(&DataKey::Deadline).unwrap(),
            is_settled: env.storage().instance().get(&DataKey::IsSettled).unwrap(),
        }
    }
}

#[cfg(test)]
mod test;
