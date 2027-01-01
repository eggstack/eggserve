# Public NIST ACVP test vector provenance

Source: NIST's public ACVP Server sample data at immutable commit
[`3adf0837732eab0f801b387692b2db2166687208`](https://github.com/usnistgov/ACVP-Server/tree/3adf0837732eab0f801b387692b2db2166687208/gen-val/json-files).
FIPS 204 revision, pure ML-DSA external signature interface, empty context,
no external message representative and no prehash.

| File | Source internalProjection.json | Group / case | Expected |
| --- | --- | --- | --- |
| keygen-65.hex | ML-DSA-keyGen-FIPS204 | 2/26 | public key |
| keygen-87.hex | ML-DSA-keyGen-FIPS204 | 3/51 | public key |
| accept-65.hex | ML-DSA-sigGen-FIPS204 | 3/45 | valid signature |
| accept-87.hex | ML-DSA-sigGen-FIPS204 | 5/66 | valid signature |
| reject-65.hex | ML-DSA-sigVer-FIPS204 | 3/40 | modified signature - hint |
| reject-87.hex | ML-DSA-sigVer-FIPS204 | 5/72 | modified signature - commitment |

The key-generation files contain seed then expected public key, in exact
hexadecimal source form. The signature files contain public key, message,
signature, in that order. Expanded private-key fields are not copied.
The publicly published key-generation seeds are strictly test fixtures.
Signature-generation cases are used for independent verification, not
deterministic byte-for-byte generation (the production provider randomizes
signatures). The selected six cases are a limited independent witness, not
a complete ACVP suite or a CAVP certificate.

NIST test data belongs to the originating U.S. government source; no
third-party implementation is incorporated.

Original Git blob IDs: keyGen `9ee99da9c689eb7f8de2c68e29706251923fc93d`,
sigGen `681285cb4ffccd421c6c4e263774c63208036b8e`, sigVer
`07b7d2561077dd33f3811df40745f357ae91cf4f`.
