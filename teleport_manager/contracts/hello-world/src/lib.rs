#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracterror, contracttype,
    Address, Env, Symbol, Vec, Val, IntoVal, panic_with_error,
};

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    Vault,
    Rusdc,
    Relayer,
}

#[derive(Clone, Debug, Eq, PartialEq)]
#[contracterror]
pub enum TmError {
    AlreadyInitialized = 1,
    NotRelayer = 2,
    InvalidAmount = 3,
    InvariantBreach = 4,
}

fn is_initialized(env: &Env) -> bool {
    env.storage().persistent().has(&DataKey::Admin)
}

fn get_vault(env: &Env) -> Address {
    env.storage()
        .persistent()
        .get(&DataKey::Vault)
        .expect("vault not set")
}

fn get_rusdc(env: &Env) -> Address {
    env.storage()
        .persistent()
        .get(&DataKey::Rusdc)
        .expect("rusdc not set")
}

fn get_relayer(env: &Env) -> Address {
    env.storage()
        .persistent()
        .get(&DataKey::Relayer)
        .expect("relayer not set")
}

fn is_relayer(env: &Env, caller: &Address) -> bool {
    let r = get_relayer(env);
    &r == caller
}

fn this(env: &Env) -> Address {
    env.current_contract_address()
}

#[contract]
pub struct TeleportManager;

#[contractimpl]
impl TeleportManager {
    /// Init:
    /// - admin: owner / DAO
    /// - vault: kontrak Vault (vault_routx_testnet)
    /// - rusdc: kontrak rUSDC (rusdc_testnet)
    /// - relayer: address yang boleh call teleport_in/out (sementara = routx-local)
    pub fn init(env: Env, admin: Address, vault: Address, rusdc: Address, relayer: Address) {
        if is_initialized(&env) {
            panic_with_error!(&env, TmError::AlreadyInitialized);
        }

        env.storage().persistent().set(&DataKey::Admin, &admin);
        env.storage().persistent().set(&DataKey::Vault, &vault);
        env.storage().persistent().set(&DataKey::Rusdc, &rusdc);
        env.storage().persistent().set(&DataKey::Relayer, &relayer);
    }

    /// Dipanggil relayer ketika user lock USDC di Solana (teleport masuk).
    /// user = address Stellar yang menerima rUSDC.
    pub fn teleport_in(env: Env, caller: Address, user: Address, amount: i128) {
        if !is_relayer(&env, &caller) {
            panic_with_error!(&env, TmError::NotRelayer);
        }
        if amount <= 0 {
            panic_with_error!(&env, TmError::InvalidAmount);
        }

        let vault = get_vault(&env);
        let rusdc = get_rusdc(&env);

        // Call Vault.total_assets() -> i128
        let empty_args: Vec<Val> = Vec::new(&env);
        let vault_assets: i128 = env.invoke_contract(
            &vault,
            &Symbol::new(&env, "total_assets"),
            empty_args,
        );

        // Call Rusdc.total_supply() -> i128
        let empty_args2: Vec<Val> = Vec::new(&env);
        let current_supply: i128 = env.invoke_contract(
            &rusdc,
            &Symbol::new(&env, "total_supply"),
            empty_args2,
        );

        // Invariant: supply + amount <= assets
        if current_supply + amount > vault_assets {
            panic_with_error!(&env, TmError::InvariantBreach);
        }

        // Mint rUSDC: rusdc.mint(tm_addr, user, amount)
        let tm_addr = this(&env);

        let mut args: Vec<Val> = Vec::new(&env);
        args.push_back(tm_addr.into_val(&env));
        args.push_back(user.into_val(&env));
        args.push_back(amount.into_val(&env));

        env.invoke_contract::<()>(
            &rusdc,
            &Symbol::new(&env, "mint"),
            args,
        );
    }

    /// Dipanggil relayer ketika posisi di Solana di-close (unlock collateral).
    pub fn teleport_out(env: Env, caller: Address, user: Address, amount: i128) {
        if !is_relayer(&env, &caller) {
            panic_with_error!(&env, TmError::NotRelayer);
        }
        if amount <= 0 {
            panic_with_error!(&env, TmError::InvalidAmount);
        }

        let rusdc = get_rusdc(&env);
        let tm_addr = this(&env);

        let mut args: Vec<Val> = Vec::new(&env);
        args.push_back(tm_addr.into_val(&env));
        args.push_back(user.into_val(&env));
        args.push_back(amount.into_val(&env));

        env.invoke_contract::<()>(
            &rusdc,
            &Symbol::new(&env, "burn"),
            args,
        );
    }
}

