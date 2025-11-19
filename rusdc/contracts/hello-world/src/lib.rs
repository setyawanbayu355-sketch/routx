#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracterror, contracttype,
    Address, Env, panic_with_error,
};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    TeleportManager,
    Balance(Address),
    TotalSupply,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracterror]
pub enum RusdcError {
    NotTeleportManager = 1,
    InvalidAmount = 2,
    InsufficientBalance = 3,
    AlreadyInitialized = 4,
}

fn is_initialized(env: &Env) -> bool {
    env.storage().persistent().has(&DataKey::Admin)
}

fn get_tm(env: &Env) -> Address {
    env.storage().persistent().get(&DataKey::TeleportManager).unwrap()
}

fn is_tm(env: &Env, caller: &Address) -> bool {
    let tm = get_tm(env);
    &tm == caller
}

fn read_balance(env: &Env, user: &Address) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::Balance(user.clone()))
        .unwrap_or(0)
}

fn write_balance(env: &Env, user: &Address, amount: i128) {
    env.storage().persistent().set(&DataKey::Balance(user.clone()), &amount);
}

fn read_supply(env: &Env) -> i128 {
    env.storage()
        .persistent()
        .get(&DataKey::TotalSupply)
        .unwrap_or(0)
}

fn write_supply(env: &Env, amount: i128) {
    env.storage().persistent().set(&DataKey::TotalSupply, &amount);
}

#[contract]
pub struct Rusdc;

#[contractimpl]
impl Rusdc {
    pub fn init(env: Env, admin: Address, teleport_manager: Address) {
        if is_initialized(&env) {
            panic_with_error!(&env, RusdcError::AlreadyInitialized);
        }

        env.storage().persistent().set(&DataKey::Admin, &admin);
        env.storage().persistent().set(&DataKey::TeleportManager, &teleport_manager);
        env.storage().persistent().set(&DataKey::TotalSupply, &0i128);
    }

    pub fn mint(env: Env, caller: Address, to: Address, amount: i128) {
        if !is_tm(&env, &caller) {
            panic_with_error!(&env, RusdcError::NotTeleportManager);
        }
        if amount <= 0 {
            panic_with_error!(&env, RusdcError::InvalidAmount);
        }

        let mut supply = read_supply(&env);
        supply += amount;
        write_supply(&env, supply);

        let mut bal = read_balance(&env, &to);
        bal += amount;
        write_balance(&env, &to, bal);
    }

    pub fn burn(env: Env, caller: Address, from: Address, amount: i128) {
        if !is_tm(&env, &caller) {
            panic_with_error!(&env, RusdcError::NotTeleportManager);
        }
        if amount <= 0 {
            panic_with_error!(&env, RusdcError::InvalidAmount);
        }

        let mut bal = read_balance(&env, &from);
        if bal < amount {
            panic_with_error!(&env, RusdcError::InsufficientBalance);
        }

        bal -= amount;
        write_balance(&env, &from, bal);

        let mut supply = read_supply(&env);
        supply -= amount;
        write_supply(&env, supply);
    }

    pub fn balance_of(env: Env, user: Address) -> i128 {
        read_balance(&env, &user)
    }

    pub fn total_supply(env: Env) -> i128 {
        read_supply(&env)
    }

    pub fn transfer(env: Env, from: Address, to: Address, amount: i128) {
        let mut fb = read_balance(&env, &from);
        if amount <= 0 || fb < amount {
            panic_with_error!(&env, RusdcError::InsufficientBalance);
        }

        let mut tb = read_balance(&env, &to);

        fb -= amount;
        tb += amount;

        write_balance(&env, &from, fb);
        write_balance(&env, &to, tb);
    }
}
