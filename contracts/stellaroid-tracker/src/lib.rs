#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Address, Env, Symbol, BytesN
};

#[contracttype]
#[derive(Clone)]
pub struct Certificate {
    pub owner: Address,
    pub hash: BytesN<32>,
    pub verified: bool,
}

#[contracttype]
pub enum DataKey {
    Certificate(BytesN<32>),
}

#[contract]
pub struct StellaroidEarn;

#[contractimpl]
impl StellaroidEarn {

    // register_certificate
    // Registers a certificate hash to an owner wallet
    // Prevents duplicate issuance
    pub fn register_certificate(
        env: Env,
        owner: Address,
        hash: BytesN<32>,
    ) {

        owner.require_auth();

        let key = DataKey::Certificate(hash.clone());

        // prevent duplicate certificate
        if env.storage().persistent().has(&key) {
            panic!("certificate already exists");
        }

        let cert = Certificate {
            owner: owner.clone(),
            hash: hash.clone(),
            verified: true,
        };

        env.storage().persistent().set(&key, &cert);

        // emit event
        env.events().publish(
            (symbol_short!("register"), owner),
            hash
        );
    }

    // reward_student
    // Transfers XLM reward to student wallet
    pub fn reward_student(
        env: Env,
        hash: BytesN<32>,
        token: Address,
        amount: i128,
    ) {

        let key = DataKey::Certificate(hash.clone());

        let cert: Certificate = env
            .storage()
            .persistent()
            .get(&key)
            .expect("certificate not found");

        // token transfer
        let client = soroban_sdk::token::Client::new(&env, &token);

        client.transfer(
            &env.current_contract_address(),
            &cert.owner,
            &amount,
        );
    }

    // verify_certificate
    // Returns boolean verification and emits event
    pub fn verify_certificate(
        env: Env,
        hash: BytesN<32>,
    ) -> bool {

        let key = DataKey::Certificate(hash.clone());

        let exists = env.storage().persistent().has(&key);

        env.events().publish(
            (symbol_short!("verify"),),
            hash
        );

        exists
    }

    // link_payment
    // Employer sends payment to verified student
    pub fn link_payment(
        env: Env,
        employer: Address,
        hash: BytesN<32>,
        token: Address,
        amount: i128,
    ) {

        employer.require_auth();

        let key = DataKey::Certificate(hash.clone());

        let cert: Certificate = env
            .storage()
            .persistent()
            .get(&key)
            .expect("certificate not found");

        let client = soroban_sdk::token::Client::new(&env, &token);

        client.transfer(
            &employer,
            &cert.owner,
            &amount,
        );
    }
}
