#![cfg(test)]

use super::*;
use soroban_sdk::{Env, BytesN, Address};
use soroban_sdk::testutils::{Address as _};

#[test]
fn test_register_and_reward() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StellaroidEarn);
    let client = StellaroidEarnClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let token = Address::generate(&env);

    let hash = BytesN::from_array(&env, &[0;32]);

    client.register_certificate(&owner, &hash);

    // should verify true
    assert!(client.verify_certificate(&hash));
}

#[test]
#[should_panic]
fn test_duplicate_rejected() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StellaroidEarn);
    let client = StellaroidEarnClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let hash = BytesN::from_array(&env, &[1;32]);

    client.register_certificate(&owner, &hash);
    client.register_certificate(&owner, &hash);
}

#[test]
fn test_storage_state() {
    let env = Env::default();
    let contract_id = env.register_contract(None, StellaroidEarn);
    let client = StellaroidEarnClient::new(&env, &contract_id);

    let owner = Address::generate(&env);
    let hash = BytesN::from_array(&env, &[2;32]);

    client.register_certificate(&owner, &hash);

    let verified = client.verify_certificate(&hash);

    assert_eq!(verified, true);
}