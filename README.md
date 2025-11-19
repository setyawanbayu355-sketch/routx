# RoutX Soroban Core (v0, Testnet)

This repository contains the **core Soroban contracts for RoutX** on Stellar testnet.

RoutX is a cross-chain liquidity primitive that lets users **teleport USDC from other chains into Stellar** and get a **synthetic receipt token (rUSDC)** that is always backed by assets in a Vault on Stellar.

> **v0 status:**  
> Economic kernel is live on testnet (one-way “teleport in”), without Blend integration or UI yet.

---

## Contracts

There are three main contracts:

### 1. Vault

Folder: [`vault/`](./vault)

**Role:**  
Represents the on-chain pool of USDC that backs all rUSDC on Stellar.

- Stores a single number: `total_assets`, representing the size of the backing pool.
- In v0, `total_assets` is updated manually via `add_assets` & `sub_assets` (simulating deposits/withdrawals into Blend).
- In later versions, this will be wired into:
  - USDC SAC token on Stellar
  - Blend money market positions

**Key functions (v0):**

- `init(admin: Address, usdc_token: Address, blend_market: Address)`

  Initialize the Vault:
  - `admin` – owner/DAO account (currently `routx-local` on testnet)
  - `usdc_token` – USDC SAC contract address (currently unused in v0)
  - `blend_market` – Blend market / adapter address (currently unused in v0)

- `add_assets(caller: Address, amount: i128)`

  Simulate adding more backing to the Vault (e.g. new deposits into Blend from the DAO).

  - Only `admin` may call this.
  - `amount` must be > 0.
  - Effect: `total_assets += amount`.

- `sub_assets(caller: Address, amount: i128)`

  Simulate withdrawing backing from the Vault.

  - Only `admin` may call this.
  - `amount` must be > 0 and <= `total_assets`.
  - Effect: `total_assets -= amount`.

- `total_assets() -> i128`

  Read-only view of the Vault backing.  
  This is the **core value** used by `TeleportManager` to enforce the economic invariant.

---

### 2. rUSDC

Folder: [`rusdc/`](./rusdc)

**Role:**  
Synthetic USDC-like token on Stellar that represents a **claim on the Vault**.

- Total rUSDC supply **must never exceed** the backing in the Vault.
- Only `TeleportManager` may mint/burn rUSDC.
- Users can freely transfer rUSDC between themselves.

**Key functions:**

- `init(admin: Address, teleport_manager: Address)`

  Set:
  - `admin` – owner/DAO (not used for mint/burn)
  - `teleport_manager` – the only contract allowed to call `mint` and `burn`.

- `mint(caller: Address, to: Address, amount: i128)`

  - Only callable by `TeleportManager`.
  - `amount > 0`.
  - Effects:
    - `total_supply += amount`
    - `balance[to] += amount`

- `burn(caller: Address, from: Address, amount: i128)`

  - Only callable by `TeleportManager`.
  - `amount > 0`, `balance[from] >= amount`.
  - Effects:
    - `total_supply -= amount`
    - `balance[from] -= amount`

- `balance_of(user: Address) -> i128`

  Return rUSDC balance of `user`.

- `total_supply() -> i128`

  Return total rUSDC in circulation.

- `transfer(from: Address, to: Address, amount: i128)`

  Standard token transfer between users.

---

### 3. TeleportManager

Folder: [`teleport_manager/`](./teleport_manager)

**Role:**  
This is the **economic brain** of RoutX.

- The only entry point for minting and burning rUSDC.
- Enforces the main invariant:

  > `rUSDC.total_supply() <= Vault.total_assets()`

- Restricts who can initiate teleport actions via a `relayer` address.

**Key functions:**

- `init(admin: Address, vault: Address, rusdc: Address, relayer: Address)`

  - `admin` – owner/DAO
  - `vault` – Vault contract address (e.g. `vault_routx_testnet`)
  - `rusdc` – rUSDC contract address (`rusdc_testnet`)
  - `relayer` – off-chain service address that is allowed to call `teleport_in` / `teleport_out`.

- `teleport_in(caller: Address, user: Address, amount: i128)`

  Called by the `relayer` when a user **locks USDC on another chain** (e.g. Solana).

  Checks:

  1. `caller == relayer`
  2. `amount > 0`
  3. `vault_assets = Vault.total_assets()`
  4. `current_supply = rUSDC.total_supply()`
  5. Ensure: `current_supply + amount <= vault_assets`

  If all checks pass:

  - Calls `rUSDC.mint(teleport_manager_address, user, amount)`.

- `teleport_out(caller: Address, user: Address, amount: i128)`

  Called by the `relayer` when the off-chain position is closed and collateral is unlocked.

  Checks:

  - `caller == relayer`
  - `amount > 0`

  Effect:

  - Calls `rUSDC.burn(teleport_manager_address, user, amount)`.

---

## Testnet Deployment (v0)

Network: **Stellar Testnet** (`Test SDF Network ; September 2015`)

Aliases (as configured via `stellar contract alias`):

- `vault_routx_testnet` → Vault contract
- `rusdc_testnet` → rUSDC contract
- `teleport_manager_testnet` → TeleportManager contract

> Note: These may be redeployed over time during development.  
> For the latest IDs, check your local `stellar` CLI aliases or update this section.

---

## Roadmap

High-level version plan for RoutX:

- **v0 (this repo)**  
  - One-way teleport in  
  - Invariant `supply <= total_assets` enforced on-chain  
  - No Blend integration yet

- **v1**  
  - Two-sided teleport logic fully modelled (entry & exit)  
  - Clean events for relayers

- **v2**  
  - Vault integrated with USDC SAC + Blend money market  
  - `total_assets` reflects real on-chain positions

- **v3**  
  - Frontend dashboard (Next.js / v0.vercel)  
  - View Vault state & rUSDC balances  
  - Trigger teleport operations from UI

- **v4**  
  - Yield & fee mechanics:
    - user share of yield
    - protocol fees
    - possible staking/LP incentives

---

## Development

Build WASM for each contract:

```bash
cd vault
cargo build --target wasm32v1-none --release

cd ../rusdc
cargo build --target wasm32v1-none --release

cd ../teleport_manager
cargo build --target wasm32v1-none --release

