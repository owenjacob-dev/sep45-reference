# SEP-45 web auth contract for stellar-key-recovery.com

This is the [SEP-45](https://github.com/stellar/stellar-protocol/blob/master/ecosystem/sep-0045.md) web auth contract of the account recovery server at [stellar-key-recovery.com](https://stellar-key-recovery.com/.well-known/stellar.toml): the `WEB_AUTH_CONTRACT_ID` of its `stellar.toml`. This repository is a fork of SDF's [stellar/sep45-reference](https://github.com/stellar/sep45-reference). The contract's code is unchanged. This fork builds it, attests the build and releases it, and records where it is deployed.

## Why the server has its own

SEP-45 lists one reference deployment on pubnet, and any domain can name it as its web auth contract. A wallet that scopes sign-ins by the contract's address can't tell a sign-in to the recovery server from a sign-in to an anchor. Examples are an OpenZeppelin Smart Account `CallContract` context rule and a Passkey Kit limit.

The recovery server only accepts sign-ins that call this contract. So a wallet rule keyed on this address covers every sign-in to the recovery server, and no sign-in to a server that uses another contract. A wallet can then require a stronger signer for it, as a recovery server can change who may recover the account.

## The contract

`web_auth_verify(args: Map<Symbol, String>)` requires the authorization of three addresses from `args`:
- `account`, the client account
- `web_auth_domain_account`, the server's `SIGNING_KEY`
- `client_domain_account`, only when the challenge has a client domain

It fails with `MissingArgument` (1) without `account` or `web_auth_domain_account`. It has no storage, no admin and no upgrade function. A deployed instance therefore runs the same code for good. A new release is a new deployment, with a new ID that `stellar.toml` then names.

`contracts/account` is the reference account contract, unchanged too. It is not released.

## What differs from upstream

- `server/`, the reference server, is removed, so this repository holds only the contracts.
- The Socket scans are removed, because they need SDF's Socket account.
- Every action is pinned by commit, and the build runs without a cache.
- `web_auth` has tests.

## Deployments

| Network | Contract ID | Release | Wasm hash (sha256) |
| --- | --- | --- | --- |
| pubnet | [`CAJJSAAEZ6LTL753JYEUCIWNJ2FG3RWUSYOWZUOI3JFD4K5LKGBAZ4CZ`](https://stellar.expert/explorer/public/contract/CAJJSAAEZ6LTL753JYEUCIWNJ2FG3RWUSYOWZUOI3JFD4K5LKGBAZ4CZ) | [`v1.0.0`](https://github.com/owenjacob-dev/sep45-reference/releases/tag/v1.0.0) | `8a6e6ced683d753b5b5873e15482d37162da7d66b879cb02708601d54d11cbc4` |
| testnet | [`CCA6SGZCJ3KHGTI6WEDRXWXN5DMFGDXWSSJUMDVY53G4WDR7D37PRPAH`](https://stellar.expert/explorer/testnet/contract/CCA6SGZCJ3KHGTI6WEDRXWXN5DMFGDXWSSJUMDVY53G4WDR7D37PRPAH) | [`v1.0.0`](https://github.com/owenjacob-dev/sep45-reference/releases/tag/v1.0.0) | `8a6e6ced683d753b5b5873e15482d37162da7d66b879cb02708601d54d11cbc4` |

The contract each network's server uses is the `WEB_AUTH_CONTRACT_ID` in its `stellar.toml`: see [pubnet's](https://stellar-key-recovery.com/.well-known/stellar.toml) and [testnet's](https://testnet.stellar-key-recovery.com/.well-known/stellar.toml).

## Releases

Pushing a `v*` tag builds `web_auth.wasm` with stellar-cli 23.3.0 and Rust 1.92.0 (`release.yml`). The build is `stellar contract build --optimize --meta source_repo=github:owenjacob-dev/sep45-reference`. The workflow attests the wasm's build provenance and publishes it as the release's asset.

To check a release (`gh attestation` needs gh 2.49 or later):

```bash
gh release download v1.0.0 --repo owenjacob-dev/sep45-reference --pattern web_auth.wasm
sha256sum web_auth.wasm
gh attestation verify web_auth.wasm --repo owenjacob-dev/sep45-reference
```

The build is reproducible. Running the command above in `contracts/`, with the same versions of stellar-cli and Rust, gives the same hash. It also reproduces the hash of SDF's v0.1.3 release with that repository's `source_repo`.

To check that a deployment runs a release:

```bash
stellar contract fetch --id <contract ID> --network <network> -o deployed.wasm
sha256sum deployed.wasm
stellar contract info meta --id <contract ID> --network <network>
```

## Deploying on pubnet

Use stellar-cli 23.3.0, and set `RPC_URL` to a pubnet Stellar RPC server. The deployer is a new key and nothing else. The contract has no admin, so the key holds no power over the contract once it is created. It only pays the fees and the rent. Simulated on pubnet in December 2026, the deploy costs about 3.8 XLM:
- the upload, 2.53 XLM, which pays rent for the 2,073,600 ledgers (about four months) that a new entry lives on pubnet
- the deploy, about 0.03 XLM
- extending the code to the maximum, about 1.2 XLM
- extending the instance, about 0.01 XLM

The account also keeps 1 XLM as its minimum balance. Rent rates move with the network's state, so send some margin.

```bash
stellar network add pubnet --rpc-url "$RPC_URL" \
  --network-passphrase "Public Global Stellar Network ; September 2015"
stellar keys generate web-auth-deployer
stellar keys address web-auth-deployer   # send it 10 XLM from a wallet or an exchange: that creates the account

gh release download v1.0.0 --repo owenjacob-dev/sep45-reference --pattern web_auth.wasm
gh attestation verify web_auth.wasm --repo owenjacob-dev/sep45-reference

# Prints the wasm hash, which must be the release's.
stellar contract upload --wasm web_auth.wasm --source-account web-auth-deployer --network pubnet

# The salt names the release, so the contract ID can be derived again.
SALT=$(printf '%s' 'stellar-key-recovery/web-auth/v1.0.0' | sha256sum | cut -d' ' -f1)
stellar contract deploy --wasm-hash <wasm hash> --salt "$SALT" \
  --source-account web-auth-deployer --network pubnet   # prints the contract ID
```

Then extend the instance and the code to the network's maximum time to live. That maximum is `max_entry_ttl` minus one, which is 3,110,399 ledgers on testnet as of December 2026. Read pubnet's value from its RPC server:

```bash
curl -s "$RPC_URL" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLedgerEntries","params":{"keys":["AAAACAAAAAo="]}}' \
  | jq -r '.result.entries[0].xdr' \
  | stellar xdr decode --type LedgerEntryData --input single-base64 --output json-formatted \
  | grep max_entry_ttl

stellar contract extend --id <contract ID> --ledgers-to-extend <max_entry_ttl - 1> \
  --source-account web-auth-deployer --network pubnet
stellar contract extend --wasm-hash <wasm hash> --ledgers-to-extend <max_entry_ttl - 1> \
  --source-account web-auth-deployer --network pubnet
```

Check the deployment as above, and add it to the table. The server's `stellar.toml` and the contract its challenges call then change to it together. SEP-45 clients check that each challenge calls the contract `stellar.toml` names.

Anyone can extend the contract's time to live again before it runs out, with the same `extend` commands. To take back what the deployer has left, including its 1 XLM minimum balance, merge it into another account with `stellar tx new account-merge --source-account web-auth-deployer --account <G...> --network pubnet`.
