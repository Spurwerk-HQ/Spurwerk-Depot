# Depot components

Each Cargo package declares its layer and kind in `package.metadata.spwk`.
[Development rules](../docs/development.md#domain-and-api-boundaries) apply to all members.

| Package | Layer | Responsibility |
|---|---|---|
| [units](units/src/lib.rs) | 0 · kernel | Exact byte counts for storage, upload and worker limits |
| [equipment](equipment/src/lib.rs) | 1 · domain | Minimal wagon articles, individual equipment, vehicle measurements, operating clearances and compartment fit without I/O |
| [identity-policy](identity-policy/src/lib.rs) | 1 · domain | Confirming additional sign-in methods against a synthetic local account |
| [inventory-policy](inventory-policy/src/lib.rs) | 1 · domain | Synthetic availability, exact lot splits, assigned slots, field delegation, custom choices, device approval, pairing activity, sender binding and rotation, exchange permissions, description conflicts, receipt retries and page progress |
| [purchase](purchase/src/lib.rs) | 1 · domain | Purchase date precision, warranty periods and exact shares by weight and stable position ID |
| [preview-policy](preview-policy/src/lib.rs) | 1 · domain | Per-file limits, cumulative decode budgets, worker admission and exclusive job reservations |
| [fitment](fitment/src/lib.rs) | 2 · engine | Turnout drive contents, compatible servo models, individual installations, available spares and offline description edits |
| [media-study](media-study/src/lib.rs) | 2 · engine | Reversible JPEG accounting, per-inventory totals, verified original retrieval and resumable file exchange trials |
| [container-check](container-check/src/lib.rs) | 3 · adapter | Shared image identity, proxy assignments and inspection verdicts for the database and offline image trials |
| [gallery](gallery/src/main.rs) | 4 · app | Localised offline vehicle inspection, placement, movement review and synthetic box lookup |
| [postgres-check](postgres-check/src/main.rs) | 4 · support | Socket-only migration, concurrency and recovery plus separate in-container PostgreSQL TLS checks |
| [TLS driver trial](postgres-check/tls-driver/README.md) | 4 · support | Isolated Linux GNU test client for certificate, TLS group and profile checks |
| [driver trial](postgres-check/driver/README.md) | 4 · support | Separate test workspace for native Linux musl clients in the disposable cluster |
| [preview-probe](preview-probe/src/main.rs) | 4 · app | Linux cgroup v2 deployment checks for an isolated test worker |
| [jxl-check](jxl-check/src/main.rs) | 4 · support | Isolated synthetic JPEG reconstruction and storage measurements |
| [Independent JPEG XL checks](jxl-check/independent/README.md) | 4 · support | Separate recovery and RGB comparison binaries under one test lock |
| [Raster trial](preview-probe/raster/README.md) | 4 · support | Isolated JPEG, PNG, GIF, BMP, TIFF and WebP to PNG checks |
| [JPEG XL trial](preview-probe/jxl/README.md) | 4 · support | Scalar JPEG XL decoding and pixel comparison |
| [HEIF trial](preview-probe/heif/README.md) | 4 · support | Synthetic HEIC grids and AVIF stills under measured limits |
| [signature-check](signature-check/src/main.rs) | 4 · support | Offline CMS trial with synthetic ML-DSA signers and a fixed inventory |
| [tls-check](tls-check/src/main.rs) | 4 · support | Loopback TLS 1.3 group, certificate and trust rotation trials |
| [Browser trial](label-check/browser/README.md) | 4 · support | Isolated Rust WebAssembly adapter for simulated label captures |
| [label-check](label-check/src/main.rs) | 4 · support | Synthetic A4 and roll labels with independent QR and Code 128 readback |
| [xtask](xtask/src/main.rs) | 4 · support | [Browser pairing tests](xtask/src/browser_pairing.rs), [native installation checks](../docs/i0-native-install.md) plus local and CI dependency, architecture, source, documentation and [offline configuration](xtask/fixtures/compose.i0.json) checks |
