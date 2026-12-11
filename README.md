# Null Program

The simplest Solana program that does nothing but return an error code from the entrypoint. 

## Building

```bash
solana-verify build --arch v3
```

The build targets SBPF v3. Clusters with SIMD-0500 active reject deploys of SBPF v0, v1 and v2 programs.

## Get hash
```bash
solana-verify get-executable-hash target/deploy/null_program.so
```

Expected hash:

| Build | `solana-verify get-executable-hash` | Program binary sha256 digest |
|---|---|---|
| [null_program_v3.so](./null_program_v3.so) | `d7e219932ba959d9301d663ef3fd2782389f8403dd62b58162904507c418e9de` | `71e2ea0383a7aacb2419dc14c120d5c7211daab3fe2e52059faf9e3b4faf7091` |

The discrepancy is due to `solana-verify` truncating trailing zeroes prior to hashing.

The binary is included, but you should build and verify it yourself.
