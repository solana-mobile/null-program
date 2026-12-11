# Null Program

The simplest Solana program that does nothing but return an error code from the entrypoint. 

## Building

```bash
solana-verify build --arch v3
```

The build targets SBPF v3 with the Solana 4.3.0 image pinned in `Cargo.toml`. Clusters with SIMD-0500 active reject deploys of SBPF v0, v1 and v2 programs. v3 builds from Solana 3.x images use an older layout that current loaders reject.

## Get hash
```bash
solana-verify get-executable-hash target/deploy/null_program.so
```

Expected hash:

| Build | `solana-verify get-executable-hash` | Program binary sha256 digest |
|---|---|---|
| [null_program_v3.so](./null_program_v3.so) | `faf3f76035e5a35f2d2cfd20f4e37f64251614c43ffedfe4946473a7d6b791fb` | `99e477e1bc8e0d357435ed811598ce6b45b3b27a496dafab776ee92efd1c1a3c` |

The discrepancy is due to `solana-verify` truncating trailing zeroes prior to hashing.

The binary is included, but you should build and verify it yourself.
