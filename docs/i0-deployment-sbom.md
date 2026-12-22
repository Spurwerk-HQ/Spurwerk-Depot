# Spurwerk Depot | I0 synthetic deployment SBOM

> **Doc type:** Living reference — synthetic inventory verified. Last reviewed: 2026-12-22.

[I0 evidence](i0.md) · [Cargo inventory](i0-sbom.md) · [Signature trial](i0-signatures.md) · [BUILD-03](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy) · [T12](plan/04-roadmap.md#9-verification-plan)

## Scope and fixture

`cargo xtask deployment-sbom` writes one compact [CycloneDX 1.7 JSON](https://cyclonedx.org/docs/1.7/json/)
document to standard output. It takes no arguments and uses the
[shared writer](../crates/xtask/src/sbom.rs). The custom lifecycle
`synthetic-deployment` identifies this exercise. Each component has version
`synthetic-v1` and a unique `bom-ref` formed by prefixing its name with `synthetic:`.

The [fixture](../crates/xtask/src/deployment.rs) pins nine SHA-256 digests.
For each Linux architecture `amd64` and `arm64`, replace `<arch>` with that exact
string. Hash the ASCII bytes in the last column without quotes, a terminator or
a line ending. The shared font occurs once across the four platform images.

| Name | Represents | CycloneDX type | Payload |
|---|---|---|---|
| `web-linux-<arch>` | Web image | `container` | `fixture web <arch>` |
| `worker-linux-<arch>` | Preview image | `container` | `fixture worker <arch>` |
| `base-linux-<arch>` | Base image | `container` | `fixture base <arch>` |
| `library-linux-<arch>` | Native library | `library` | `fixture library <arch>` |
| `font` | Shared font | `file` | `fixture font` |

Each web or worker image depends directly on its matching base and native library
and on the shared font. The five leaves have explicit empty dependency lists.
The generator uses the recorded hashes. The independent check below recomputes them.

## Offline checks on 17 December 2026

On Windows x86-64 with Rust 1.100.1 and PowerShell 7.6.9, two runs in the same
checkout produced identical output of 2,857 bytes with SHA-256
`817a84211048f7ebcaedb61f44741e7486b3ec333e7635501c55d529b22988c7`.
The graph had nine components, nine dependency nodes and twelve edges.
The separate pre-build Cargo inventory was byte-identical before and after the
writer change and retained its [gallery check digest](i0-sbom.md#gallery-dependency-check).

1. Set `$env:CARGO_NET_OFFLINE = 'true'` with a populated local cache. Redirect
   each `cargo xtask deployment-sbom` invocation directly to its own file outside
   the checkout. Stop on a non-zero exit. Compare the raw bytes before decoding.
2. Repeat the [offline schema check](i0-sbom.md#repeat-the-schema-check) for each
   document. The four [1.7.2 schema files](https://github.com/CycloneDX/specification/tree/1.7.2/schema)
   matched the recorded hashes. Both deployment documents and the Cargo document
   passed. Changing the font component type from `file` to `font` failed validation.
3. Independently construct the expected names, references and edge sets from the
   table. For each expected reference require exactly one component and one node.
   Compare the type, version, name and dependency list. Require a single SHA-256
   entry matching the independently hashed bytes. The PowerShell check passed on
   the original. Each of the following separate copies passed the schema and failed
   the independent check.

| Change to the deployment document | Failed check |
|---|---|
| Omit the font component | Component count |
| Give the second base the first base's reference | Unique reference |
| Link amd64 web to the arm64 base | Platform dependencies |
| Substitute the digest of `fixture library amd65` for the amd64 library digest | Same-length payload integrity |

The [Rust tests](../crates/xtask/src/deployment/tests.rs) check repeatability,
reversed fixture order, asset identities and exact platform links. They omit and
duplicate each component in turn and require failure before output.

The [offline ML-DSA trial](i0-signatures.md#deployment-inventory-binding)
checks the exact document and rejects an equal-length change to one component.

## Native counterpart

The [native installation trial](i0-native-install.md#native-deployment-inventory)
generates a separate document from the two scratch images built on each
runner. It records their measured files and links to the build inventories.
The fixed nine-component fixture remains the repeatable signing example.

## Limits

All nine payloads are synthetic strings. No image, native library or font was
loaded or redistributed. The generator does not inspect installed files.
For release evidence, reconcile each built image with its actual contents and
licences, verify the platform manifests and archives independently, and bind
the resulting inventories to the signed release. BUILD-03 and T12 remain open.
