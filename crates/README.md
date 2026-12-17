# Depot components

Each Cargo package declares its layer and kind in `package.metadata.spwk`.
[Development rules](../docs/development.md#domain-and-api-boundaries) apply to all members.

| Package | Layer | Responsibility |
|---|---|---|
| [equipment](equipment/src/lib.rs) | 1 · domain | Vehicle measurements and operating clearances without I/O |
| [gallery](gallery/src/main.rs) | 4 · app | Localised offline vehicle inspection with a synthetic record |
| [xtask](xtask/src/main.rs) | 4 · support | Local and CI dependency, architecture, source and documentation checks |
