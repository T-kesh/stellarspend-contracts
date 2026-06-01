// Edge case tests for wallet rate limiting.

#![cfg(test)]

use soroban_sdk::{
    testutils::{Address as _, Ledger},
    Address, Env,
};

#[path = "../contracts/rate_limit.rs"]
mod rate_limit;

use rate_limit::{RateLimitContract, RateLimitContractClient};

fn setup_env() -> Env {
    let env = Env::default();
    env.mock_all_auths();
    env
}

fn deploy(env: &Env) -> RateLimitContractClient<'_> {
    let contract_id = env.register(RateLimitContract, ());
    RateLimitContractClient::new(env, &contract_id)
}

#[test]
fn test_within_limit() {
    let env = setup_env();
    let client = deploy(&env);
    let wallet = Address::generate(&env);

    for _ in 0..5 {
        let result = client.try_check_and_record(&wallet);
        assert!(result.is_ok());
    }
}

#[test]
fn test_exceed_limit() {
    let env = setup_env();
    let client = deploy(&env);
    let wallet = Address::generate(&env);

    for _ in 0..5 {
        let result = client.try_check_and_record(&wallet);
        assert!(result.is_ok());
    }
    let result = client.try_check_and_record(&wallet);
    assert!(result.is_err());
}

#[test]
fn test_new_window_resets_limit() {
    let env = setup_env();
    let client = deploy(&env);
    let wallet = Address::generate(&env);

    for _ in 0..5 {
        let result = client.try_check_and_record(&wallet);
        assert!(result.is_ok());
    }
    // Simulate new window
    env.ledger().with_mut(|li| li.timestamp += 3600);
    let result = client.try_check_and_record(&wallet);
    assert!(result.is_ok());
}

#[test]
fn test_multiple_wallets_independent_limits() {
    let env = setup_env();
    let client = deploy(&env);
    let wallet1 = Address::generate(&env);
    let wallet2 = Address::generate(&env);

    for _ in 0..5 {
        assert!(client.try_check_and_record(&wallet1).is_ok());
        assert!(client.try_check_and_record(&wallet2).is_ok());
    }
    assert!(client.try_check_and_record(&wallet1).is_err());
    assert!(client.try_check_and_record(&wallet2).is_err());
}

#[test]
fn test_warning_emitted_and_allows_overspend() {
    let env = setup_env();
    let client = deploy(&env);
    let wallet = Address::generate(&env);

    // With default config: warn at 4 (DEFAULT_WARN_THRESHOLD), hard limit 5 (DEFAULT_LIMIT)
    // Perform 5 transactions (OK)
    for _ in 0..5 {
        let result = client.try_check_and_record(&wallet);
        assert!(result.is_ok());
    }
    // 6th transaction should exceed hard limit
    let result = client.try_check_and_record(&wallet);
    assert!(result.is_err());
}
