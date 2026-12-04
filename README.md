# Null Program

The simplest Solana program that does nothing but return an error code from the entrypoint. 

## Building

```bash
solana-verify build              # SBPF v0
solana-verify build --arch v3    # SBPF v3
```

Clusters with SIMD-0500 active reject deploys of SBPF v0, v1 and v2 programs. Use the v3 build there.

## Get hash
```bash
solana-verify get-executable-hash target/deploy/null_program.so
```

Expected hashes:

| Build | `solana-verify get-executable-hash` | Program binary sha256 digest |
|---|---|---|
| v0, [null_program.so](./null_program.so) | `8a0ee22e1f1f95f1c0f516e5669940c2c88f0cdc543e8a6d25460125debfcd8f` | `7d1e13e6790cc56a5eac5072db3d09482aa237ef7d1fb25691a9ecd1f2b51818` |
| v3, [null_program_v3.so](./null_program_v3.so) | `d7e219932ba959d9301d663ef3fd2782389f8403dd62b58162904507c418e9de` | `71e2ea0383a7aacb2419dc14c120d5c7211daab3fe2e52059faf9e3b4faf7091` |

The discrepancy is due to `solana-verify` truncating trailing zeroes prior to hashing.

The binaries are included, but you should build and verify them yourself.
