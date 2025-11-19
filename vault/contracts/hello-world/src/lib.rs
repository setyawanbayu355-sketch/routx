#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, contracterror,
    Address, Env, panic_with_error,
};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    UsdcToken,
    BlendMarket,
    TotalAssets,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracterror]
pub enum VaultError {
    AlreadyInitialized = 1,
    NotAdmin = 2,
    InvalidAmount = 3,
}

fn is_initialized(env: &Env) -> bool {
    env.storage().persistent().has(&DataKey::Admin)
}

fn get_admin(env: &Env) -> Address {
    env.storage()
        .persistent()
        .get(&DataKey::Admin)
        .expect("not initialized")
}

fn is_admin(env: &Env, caller: &Address) -> bool {
    let admin = get_admin(env);
    &admin == caller
}

#[contract]
pub struct Vault;

#[contractimpl]
impl Vault {
    /// Inisialisasi Vault.
    /// - admin: akun admin/DAO
    /// - usdc_token: kontrak SAC USDC
    /// - blend_market: alamat market Blend / adapter (boleh dummy dulu)
    pub fn init(env: Env, admin: Address, usdc_token: Address, blend_market: Address) {
        if is_initialized(&env) {
            panic_with_error!(&env, VaultError::AlreadyInitialized);
        }

        env.storage().persistent().set(&DataKey::Admin, &admin);
        env.storage().persistent().set(&DataKey::UsdcToken, &usdc_token);
        env.storage().persistent().set(&DataKey::BlendMarket, &blend_market);
        env.storage().persistent().set(&DataKey::TotalAssets, &0i128);
    }

    /// Sementara: hanya admin yg boleh menambah total_assets (simulasi deposit ke Blend).
    pub fn add_assets(env: Env, caller: Address, amount: i128) {
        if !is_admin(&env, &caller) {
            panic_with_error!(&env, VaultError::NotAdmin);
        }
        if amount <= 0 {
            panic_with_error!(&env, VaultError::InvalidAmount);
        }

        let mut total: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::TotalAssets)
            .unwrap_or(0);
        total += amount;
        env.storage().persistent().set(&DataKey::TotalAssets, &total);
    }

    /// Sementara: admin bisa mengurangi total_assets (simulasi withdraw dari Blend).
    pub fn sub_assets(env: Env, caller: Address, amount: i128) {
        if !is_admin(&env, &caller) {
            panic_with_error!(&env, VaultError::NotAdmin);
        }
        if amount <= 0 {
            panic_with_error!(&env, VaultError::InvalidAmount);
        }

        let mut total: i128 = env
            .storage()
            .persistent()
            .get(&DataKey::TotalAssets)
            .unwrap_or(0);

        if amount > total {
            panic_with_error!(&env, VaultError::InvalidAmount);
        }

        total -= amount;
        env.storage().persistent().set(&DataKey::TotalAssets, &total);
    }

    /// View untuk TeleportManager / observer.
    pub fn total_assets(env: Env) -> i128 {
        env.storage()
            .persistent()
            .get(&DataKey::TotalAssets)
            .unwrap_or(0)
    }
}

