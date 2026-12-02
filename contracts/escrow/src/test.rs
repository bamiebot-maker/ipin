#![cfg(test)]
use super::*;
use soroban_sdk::{
    testutils::{Address as _, Ledger},
    token, Address, Env,
};

fn create_token_contract<'a>(
    env: &Env,
    admin: &Address,
) -> (token::Client<'a>, token::StellarAssetClient<'a>, Address) {
    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token_client = token::Client::new(env, &sac.address());
    let token_admin_client = token::StellarAssetClient::new(env, &sac.address());
    (token_client, token_admin_client, sac.address())
}

#[test]
fn test_full_escrow_lifecycle_and_merchant_release() {
    let env = Env::default();
    env.mock_all_auths();

    let token_admin = Address::generate(&env);
    let host = Address::generate(&env);
    let merchant = Address::generate(&env);
    let diner_a = Address::generate(&env);
    let diner_b = Address::generate(&env);

    let (token_client, token_admin_client, token_addr) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&diner_a, &600);
    token_admin_client.mint(&diner_b, &400);

    let contract_id = env.register(IpinEscrowContract, ());
    let client = IpinEscrowContractClient::new(&env, &contract_id);

    env.ledger().with_mut(|li| {
        li.timestamp = 1_000;
    });

    client.initialize(&host, &merchant, &token_addr, &1_000, &5_000);

    client.deposit(&diner_a, &600);
    client.deposit(&diner_b, &400);

    assert_eq!(client.get_diner_deposit(&diner_a), 600);
    assert_eq!(client.get_diner_deposit(&diner_b), 400);
    assert_eq!(token_client.balance(&contract_id), 1_000);

    let summary = client.get_vault_summary();
    assert_eq!(summary.total_collected, 1_000);
    assert!(!summary.is_settled);

    client.release_to_merchant();

    let settled_summary = client.get_vault_summary();
    assert!(settled_summary.is_settled);
    assert_eq!(token_client.balance(&contract_id), 0);
    assert_eq!(token_client.balance(&merchant), 1_000);
}

#[test]
fn test_timelocked_refund_after_deadline() {
    let env = Env::default();
    env.mock_all_auths();

    let token_admin = Address::generate(&env);
    let host = Address::generate(&env);
    let merchant = Address::generate(&env);
    let diner_a = Address::generate(&env);

    let (token_client, token_admin_client, token_addr) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&diner_a, &500);

    let contract_id = env.register(IpinEscrowContract, ());
    let client = IpinEscrowContractClient::new(&env, &contract_id);

    env.ledger().with_mut(|li| {
        li.timestamp = 1_000;
    });

    client.initialize(&host, &merchant, &token_addr, &1_000, &2_000);
    client.deposit(&diner_a, &500);
    assert_eq!(token_client.balance(&diner_a), 0);
    assert_eq!(token_client.balance(&contract_id), 500);

    // Advance ledger past deadline
    env.ledger().with_mut(|li| {
        li.timestamp = 2_001;
    });

    let refunded = client.refund(&diner_a);
    assert_eq!(refunded, 500);
    assert_eq!(token_client.balance(&diner_a), 500);
    assert_eq!(token_client.balance(&contract_id), 0);
    assert_eq!(client.get_diner_deposit(&diner_a), 0);
}

#[test]
#[should_panic(expected = "Target amount not yet reached")]
fn test_cannot_release_before_target_reached() {
    let env = Env::default();
    env.mock_all_auths();

    let token_admin = Address::generate(&env);
    let host = Address::generate(&env);
    let merchant = Address::generate(&env);
    let diner = Address::generate(&env);

    let (_, token_admin_client, token_addr) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&diner, &400);

    let contract_id = env.register(IpinEscrowContract, ());
    let client = IpinEscrowContractClient::new(&env, &contract_id);

    env.ledger().with_mut(|li| {
        li.timestamp = 1_000;
    });

    client.initialize(&host, &merchant, &token_addr, &1_000, &5_000);
    client.deposit(&diner, &400);

    // Must panic because 400 < 1000
    client.release_to_merchant();
}

#[test]
#[should_panic(expected = "Deadline has not yet expired")]
fn test_cannot_refund_before_deadline() {
    let env = Env::default();
    env.mock_all_auths();

    let token_admin = Address::generate(&env);
    let host = Address::generate(&env);
    let merchant = Address::generate(&env);
    let diner = Address::generate(&env);

    let (_, token_admin_client, token_addr) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&diner, &400);

    let contract_id = env.register(IpinEscrowContract, ());
    let client = IpinEscrowContractClient::new(&env, &contract_id);

    env.ledger().with_mut(|li| {
        li.timestamp = 1_000;
    });

    client.initialize(&host, &merchant, &token_addr, &1_000, &5_000);
    client.deposit(&diner, &400);

    // Must panic because timestamp 1000 <= 5000
    client.refund(&diner);
}

#[test]
#[should_panic(expected = "Cannot refund after vault settlement")]
fn test_cannot_refund_after_settlement() {
    let env = Env::default();
    env.mock_all_auths();

    let token_admin = Address::generate(&env);
    let host = Address::generate(&env);
    let merchant = Address::generate(&env);
    let diner = Address::generate(&env);

    let (_, token_admin_client, token_addr) = create_token_contract(&env, &token_admin);
    token_admin_client.mint(&diner, &1_000);

    let contract_id = env.register(IpinEscrowContract, ());
    let client = IpinEscrowContractClient::new(&env, &contract_id);

    env.ledger().with_mut(|li| {
        li.timestamp = 1_000;
    });

    client.initialize(&host, &merchant, &token_addr, &1_000, &5_000);
    client.deposit(&diner, &1_000);
    client.release_to_merchant();

    env.ledger().with_mut(|li| {
        li.timestamp = 6_000;
    });

    client.refund(&diner);
}
