# RoutX Soroban Core – Manual Test Scenarios (v0)

This document describes how to manually verify the core behavior of the three contracts:

- Vault
- rUSDC
- TeleportManager

All commands assume:

- Network: `--network testnet`
- Admin & relayer account alias: `routx-local`
- Contract aliases:
  - `vault_routx_testnet`
  - `rusdc_testnet`
  - `teleport_manager_testnet`

Adjust names if your local setup differs.

---

## 1. Vault Tests

### 1.1. Read `total_assets`

```bash
stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  -- \
  total_assets
Expected: returns a string with the current integer value, e.g. "80000".

1.2. add_assets happy path
Simulate adding 12345 units to the Vault:

bash
Salin kode
ADMIN=$(stellar keys address routx-local)

stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  add_assets \
  --caller $ADMIN \
  --amount 12345
Then:

bash
Salin kode
stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  -- \
  total_assets
Expected: total_assets increased by 12345.

1.3. add_assets invalid amount (negative test)
bash
Salin kode
stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  add_assets \
  --caller $ADMIN \
  --amount 0
Expected: transaction fails with contract error InvalidAmount.

1.4. sub_assets invalid (more than total)
bash
Salin kode
stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  sub_assets \
  --caller $ADMIN \
  --amount 999999999
Expected: transaction fails with contract error (invalid amount / insufficient total).

2. rUSDC Tests
2.1. Read total_supply and balance_of
bash
Salin kode
ADMIN=$(stellar keys address routx-local)

stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  total_supply

stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  balance_of \
  --user $ADMIN
Expected: both return consistent values (e.g. "1000").

2.2. Generate a second user (alice) and test transfer
bash
Salin kode
stellar keys generate alice
ALICE=$(stellar keys address alice)
ADMIN=$(stellar keys address routx-local)
Transfer 100 rUSDC from admin to alice:

bash
Salin kode
stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  transfer \
  --from $ADMIN \
  --to $ALICE \
  --amount 100
Check balances:

bash
Salin kode
stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  balance_of \
  --user $ADMIN

stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  balance_of \
  --user $ALICE
Expected:

Admin balance decreased by 100.

Alice balance increased by 100.

total_supply unchanged.

2.3. Transfer more than balance (negative test)
bash
Salin kode
stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  transfer \
  --from $ALICE \
  --to $ADMIN \
  --amount 999999999
Expected: transaction fails with contract error InsufficientBalance
(e.g. Error(Contract, #3) if error codes match RusdcError::InsufficientBalance).

2.4. Direct mint should fail (only TeleportManager is allowed)
bash
Salin kode
stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  mint \
  --caller $ADMIN \
  --to $ADMIN \
  --amount 1
Expected: transaction fails with contract error NotTeleportManager
(e.g. Error(Contract, #1)).

3. TeleportManager Tests
3.1. Sanity: ensure Vault & rUSDC are initialized
bash
Salin kode
stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  -- \
  total_assets

stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  total_supply
Ensure:

total_assets > 0 (e.g. "80000")

total_supply is a reasonable value (e.g. "0" or "1000")

If needed, add assets to Vault:

bash
Salin kode
ADMIN=$(stellar keys address routx-local)

stellar contract invoke \
  --id vault_routx_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  add_assets \
  --caller $ADMIN \
  --amount 80000
3.2. teleport_in happy path
Simulate a user teleporting 1000 units in:

bash
Salin kode
ADMIN=$(stellar keys address routx-local)

stellar contract invoke \
  --id teleport_manager_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  teleport_in \
  --caller $ADMIN \
  --user $ADMIN \
  --amount 1000
Then:

bash
Salin kode
stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  balance_of \
  --user $ADMIN

stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  total_supply
Expected:

balance_of(ADMIN) increased by 1000.

total_supply increased by 1000.

Invariant automatically respected because Vault has enough total_assets.

3.3. Invariant breach (negative test)
Try teleporting an amount that is clearly larger than Vault assets:

bash
Salin kode
stellar contract invoke \
  --id teleport_manager_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  teleport_in \
  --caller $ADMIN \
  --user $ADMIN \
  --amount 999999999
Expected: transaction fails with contract error corresponding to TmError::InvariantBreach
(e.g. Error(Contract, #4)).

3.4. Non-relayer should not be able to call teleport
Generate a fake account:

bash
Salin kode
stellar keys generate fake
FAKE=$(stellar keys address fake)
Then:

bash
Salin kode
stellar contract invoke \
  --id teleport_manager_testnet \
  --network testnet \
  --source-account fake \
  -- \
  teleport_in \
  --caller $FAKE \
  --user $ADMIN \
  --amount 100
Expected: transaction fails with NotRelayer
(e.g. Error(Contract, #2)).

3.5. teleport_out burn path
If ADMIN currently has some rUSDC balance (e.g. 1000), simulate a teleport exit:

bash
Salin kode
stellar contract invoke \
  --id teleport_manager_testnet \
  --network testnet \
  --source-account routx-local \
  -- \
  teleport_out \
  --caller $ADMIN \
  --user $ADMIN \
  --amount 200
Then:

bash
Salin kode
stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  balance_of \
  --user $ADMIN

stellar contract invoke \
  --id rusdc_testnet \
  --network testnet \
  -- \
  total_supply
Expected:

balance_of(ADMIN) decreased by 200.

total_supply decreased by 200.
