# I0 independent verification of ML-DSA signatures

> **Doc type:** Living reference — isolated verification trial. Last reviewed: 2026-12-17.

[Original CMS trial](i0-signatures.md) · [I0 evidence](i0.md) ·
[Release requirements](plan/03-security-and-deployment.md) · [T12](plan/04-roadmap.md)

## Approval and native-code register

On 17 December 2026 @greluc approved independent offline verification of synthetic
ML-DSA-44 CMS proofs with RustCrypto ml-dsa 0.1.3. The scope is Windows x86-64
MSVC, this I0 test only. Recheck and renew approval for a different version,
target, use or milestone. No signing in Rust, release key, product dependency,
publication, external trust service or release build is covered.

| Component | Approved BUILD-02 boundary |
|---|---|
| [OpenSSL 4.1.1](i0-signatures.md#extraction) · Apache-2.0 | Existing MSYS2 UCRT64 4.1.1-2 test package. The executable, two libraries, configuration and licence matched all five recorded SHA-256 values before use. Only generate local, disposable CMS fixtures. Keep OpenSSL outside the verifier. |
| [cmov 0.5.4](https://github.com/RustCrypto/utils/blob/5c7e4f9bb31af81bf766360e836b6d633b84dbff/cmov/src/backends/x86.rs) · Apache-2.0 OR MIT | Allow only the x86-64 inline conditional moves used by ctutils. No foreign library. |
| [num-traits 0.2.19](https://github.com/rust-num/num-traits/blob/7ec3d41d39b28190ec1d42db38021107b3951f3a/build.rs) with [autocfg 1.5.2](https://github.com/cuviper/autocfg/blob/f6fab9e9151633c787c03d2ad36f27260efd74a8/src/lib.rs) · MIT OR Apache-2.0 | Host compiler checks for standard library support and floating-point total ordering. Emit LLVM IR without linking or executing the probe. No download. |

## Source and dependency review

The [OpenSSL release index](https://github.com/openssl/openssl/releases/latest)
and [stable Rust channel](https://static.rust-lang.org/dist/channel-rust-stable.toml)
reported 4.1.1 and 1.100.1 respectively on 17 December 2026. Use the
[I0 compiler exception](adr/0004-i0-toolchain.md). Apply the Depot workspace
lints and warn-as-error settings to a disposable, unpublished Rust 2024 test
library named `spwk-depot-signature-trial`, version 0.1.0, resolver 3.

```toml
[dev-dependencies]
der = { version = "=0.8.3", default-features = false, features = ["oid"] }
ml-dsa = { version = "=0.1.3", default-features = false }
sha2 = { version = "=0.11.3", default-features = false }
```

All 21 [crates.io](https://index.crates.io/) packages were the newest stable,
non-yanked versions on the test date. Each archive matched the registry and
lock checksum. All 935 package files matched the archives. Each crate declares
MIT OR Apache-2.0 and includes both licence files. The temporary lock file
SHA-256 was `3995764273be5a6e4de285ff2ae3e60fa476f15cb50d6b2c7a8ee188feda1291`.
With the unused Unicode licence allowance removed from the temporary policy,
cargo-deny 0.22.3 passed advisory, ban, licence and source checks offline against
[RustSec revision 79da0be](https://github.com/RustSec/advisory-db/tree/79da0be5562ad9d0ef2455b2ec0144c376375db4).

| Registry packages | Review boundary |
|---|---|
| [ml-dsa 0.1.3](https://github.com/RustCrypto/signatures/tree/358f4a76d033b9e440d1e2caf3f916af009b4ea1/ml-dsa), signature 3.0.0, module-lattice 0.2.7, ctutils 0.4.9, cmov 0.5.4, num-traits 0.2.19, autocfg 1.5.2 | No random source or private-key input. Conditional moves and compiler probes as above. Numeric conversion includes unchecked integer conversion. |
| [der 0.8.3](https://docs.rs/der/0.8.3/der/), const-oid 0.10.3 | Borrowed DER values and object identifiers. Review representation conversions and slice bounds. No derive macros, general CMS or certificate library. |
| digest 0.11.3, crypto-common 0.2.2, hybrid-array 0.4.16, block-buffer 0.12.2, typenum 1.20.1, shake 0.1.0, sponge-cursor 0.1.0 | Buffer copying, initialisation, raw pointers and slice conversion rely on internal length invariants. |
| [sha2 0.11.3](https://docs.rs/crate/sha2/0.11.3/source/README.md), [keccak 0.2.4](https://docs.rs/crate/keccak/0.2.4/source/README.md), cfg-if 1.0.5, cpufeatures 0.3.2, libc 0.2.191 | Select both software hash implementations. Keep assembly for other architectures inactive. cpufeatures queries rustc target-feature names and emits Rust macros. libc is locked for other platforms and absent from the Windows tree. |

No active build script needs network access or downloads code. This review
does not establish a cryptographic audit. The ml-dsa project reports no
independent audit of its implementation.

## Reproduction procedure

The experiment used a disposable library with test-only modules, separate Cargo
home and target directories. No verifier source, signatures, key material or
new Cargo dependencies are installed in Depot. To repeat the measurement,
recreate the following fixed test harness outside the workspace.

### Generate the local inputs

1. Recheck the [five package files](i0-signatures.md#extraction). Start each
   process with an empty environment plus the verified `OPENSSL_CONF` and
   temporary `TMP` and `TEMP`. Use a new local working directory.
2. Follow the [inventory fixture](../crates/signature-check/src/inventory.rs).
   Use `synthetic-v1`, then the trimmed [PostgreSQL reference](../crates/postgres-check/postgres-image.txt)
   on a separate line, then ten entries in fixture order. Each entry contains
   its name, decimal byte count and lowercase SHA-256 separated by tabs.
   Use UTF-8 without a byte order mark and LF after every line. The preparation
   step used PowerShell 7 and .NET SHA-256 on the original payloads. The
   [deployment inventory](../crates/signature-check/fixtures/deployment.cdx.json)
   was 2,857 bytes with SHA-256
   `817a84211048f7ebcaedb61f44741e7486b3ec333e7635501c55d529b22988c7`.
   The correct listing was 955 bytes with SHA-256
   `72ab6d77e40440617eefd7a259f1538e3c0475ee742d6bf4a4de3950274ddddb`.
3. Prepare three additional listings. Change only the version to `synthetic-v2`,
   change only the database line to `synthetic:unpinned`, or remove only
   `worker-linux-arm64` including its final line feed.
4. Use the exact [request and CMS options](../crates/signature-check/src/open_ssl.rs)
   for each of two new one-day self-signed ML-DSA-44 test certificates.
   Use the initial key for all four listings and the successor for the correct
   one only. Capture each detached DER proof in a separate file using
   [CMS signing](https://docs.openssl.org/4.1/man1/openssl-cms/) with
   `-binary -md sha512 -nocerts`. Delete the disposable private key in a cleanup
   block after each signer, including on failure. Confirm absence before tests.
   Decode each public PEM certificate to DER and supply it separately as a pin.

The initial and successor certificates were both 4,004 bytes. Their five proofs
were each 2,780 bytes. The two correct-listing proofs had SHA-256
`644baeadab483d6511b63264fc70493635c6cd65a2ca6bdccb969d056e956f14`
and `79c0a7a3c46b3804176627c31574dedd10e5bed5d3873817190abf11f1b7e6dd`
respectively. These measurements identify one run. Fresh keys, serial numbers,
times and signatures change the results of hashing the proofs.

### Verify with Rust only

Compile the fixed public objects and synthetic listings into the tests. Accept
no file paths, network or runtime input. Apply these checks in the harness.

- Bound each pin, proof and listing to 4,096 bytes. Use `der::SliceReader` with
  fixed nesting, one detached `id-data` content type, SignedData version 1,
  one SHA-512 digest algorithm and exactly one SignerInfo version 1. Reject
  extra fields, embedded content or certificates, and trailing data. Require
  absent algorithm parameters for SHA-512 and ML-DSA-44.
- Extract the issuer, serial number and ML-DSA-44 public key from the selected
  synthetic v3 certificate. Require equal issuer and subject, octet-aligned
  key and signature bit strings and the expected signature algorithms.
  Verify the self-signature over the complete original TBSCertificate DER
  following [RFC 9881 §3](https://www.rfc-editor.org/rfc/rfc9881.html#section-3).
  Match the CMS issuer and serial to this pin. Never select a key from the proof.
- For this OpenSSL profile, require four signed attributes in DER order,
  each with one value. Check the content type, decode the UTC signing time,
  retain the S/MIME capabilities sequence as opaque signed data, and compare
  the message digest with `Sha512::digest` of the exact listing bytes.
  Re-encode the implicit attribute contents under `Tag::Set` in a 512-byte
  buffer including the full tag and length. Follow
  [RFC 5652 §5.4](https://www.rfc-editor.org/rfc/rfc5652.html#section-5.4)
  and [RFC 9882 §§3.2–3.3](https://www.rfc-editor.org/rfc/rfc9882.html#section-3.2).
- Use `VerifyingKey::<MlDsa44>::new_from_slice` and
  `Signature::<MlDsa44>::try_from`. Call
  [`Verifier::verify`](https://docs.rs/crate/ml-dsa/0.1.3/source/src/verifying.rs)
  on the complete encoded attributes using pure ML-DSA and the empty context.
  The SHA-512 value authenticates the detached content through the attributes.
- Independently rebuild the expected listing in Rust using the pinned
  version, image, ten names, payload lengths and `Sha256::digest` over each
  payload. Require exact equality with the verified bytes.

After locking, fetching and reviewing the sources, set `CARGO_NET_OFFLINE=true`
and use these flags and checks. Check each exit status before continuing.

```powershell
$target = 'x86_64-pc-windows-msvc'
$env:CARGO_ENCODED_RUSTFLAGS = @(
    '-D', 'warnings', '--cfg', 'sha2_backend="soft"', '--cfg', 'keccak_backend="soft"'
) -join [char]31
cargo deny --locked --offline check
if ($LASTEXITCODE) { throw 'Dependency check failed' }
cargo tree --locked --offline --target $target -e features
if ($LASTEXITCODE) { throw 'Dependency inspection failed' }
cargo fmt --check
if ($LASTEXITCODE) { throw 'Formatting check failed' }
cargo test --locked --offline --target $target --lib
if ($LASTEXITCODE) { throw 'Signature trial failed' }
cargo clippy --locked --offline --all-targets --target $target -- -D warnings
if ($LASTEXITCODE) { throw 'Lint check failed' }
```

The test also remapped its temporary path and disabled incremental builds.
Cargo fingerprints and compiler dependency files confirmed the software
backends for SHA-256, SHA-512 and Keccak, cmov's x86 implementation and
the absence of libc. No other dependency assembly was active.

## Observations on 17 December 2026

The first acceptance test failed with the verifier closed. The separate
inventory test failed before payload reconstruction. All 12 final Rust tests,
formatting, Clippy and the dependency checks passed on Windows x86-64.

| Control | Observed result |
|---|---|
| Two pins and five detached signatures | All five signatures verified with their own pins. Both cross-pairings failed. |
| Extra LF or altered signed UTC time | The digest comparison rejected the extra LF. A changed time digit preserved valid DER and failed ML-DSA verification. |
| Changed first signature byte in the CMS proof or the certificate | The proof or pinned certificate was rejected respectively. |
| ML-DSA-65 identifier substituted, or digest attribute replaced by a second content-type identifier | Both failed the fixture profile. |
| Missing proof, every shorter prefix of the 2,780-byte proof, one trailing byte or doubled size | Rejected as incomplete, non-exact or over the limit. |
| Ten omissions and ten duplicate additions | Each changed the reconstructed listing. |
| Equal-length SBOM replacement of the first `synthetic-v1` with `synthetic-v2` | The original CMS proof remained valid. Payload comparison failed. |
| Signed wrong version, unpinned database or omitted worker arm64 record | All three verified cryptographically and failed independent inventory comparison. |

The result demonstrates independent cryptographic verification for the exact
synthetic profile. It does not validate certificate paths, usage extensions,
validity windows, time trust, revocation or production key custody. The harness
has no external parser interface. A deployable verifier still needs a reviewed
format, parser testing, key policy and the separate artefact checks in
[BUILD-03](plan/03-security-and-deployment.md).
