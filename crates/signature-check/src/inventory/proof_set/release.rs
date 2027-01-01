// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Expected members of the synthetic two-profile release.

use crate::inventory::{
    File, Inventory, SBOM, WEB_INDEX, WEB_LINUX_AMD64, WEB_LINUX_ARM64, WORKER_INDEX,
    WORKER_LINUX_AMD64, WORKER_LINUX_ARM64,
};

// The two checksum lists cover the remaining members and never each other.
pub(super) const FILES: &[File<'static>] = &[
    File::new("SHA256SUMS.txt", b"fixture SHA-256 list"),
    File::new("SHA3-512SUMS.txt", b"fixture SHA3-512 list"),
    SBOM,
    WEB_INDEX,
    WORKER_INDEX,
    File::new("bundled-linux-amd64", b"fixture bundled amd64"),
    File::new(
        "bundled-linux-amd64.cdx.json",
        include_bytes!("../../../fixtures/bundled-linux-amd64.cdx.json"),
    ),
    File::new("bundled-linux-arm64", b"fixture bundled arm64"),
    File::new(
        "bundled-linux-arm64.cdx.json",
        include_bytes!("../../../fixtures/bundled-linux-arm64.cdx.json"),
    ),
    File::new("provided-linux-amd64", b"fixture provided amd64"),
    File::new(
        "provided-linux-amd64.cdx.json",
        include_bytes!("../../../fixtures/provided-linux-amd64.cdx.json"),
    ),
    File::new("provided-linux-arm64", b"fixture provided arm64"),
    File::new(
        "provided-linux-arm64.cdx.json",
        include_bytes!("../../../fixtures/provided-linux-arm64.cdx.json"),
    ),
    WEB_LINUX_AMD64,
    File::new(
        "web-linux-amd64.cdx.json",
        include_bytes!("../../../fixtures/web-linux-amd64.cdx.json"),
    ),
    WEB_LINUX_ARM64,
    File::new(
        "web-linux-arm64.cdx.json",
        include_bytes!("../../../fixtures/web-linux-arm64.cdx.json"),
    ),
    WORKER_LINUX_AMD64,
    File::new(
        "worker-linux-amd64.cdx.json",
        include_bytes!("../../../fixtures/worker-linux-amd64.cdx.json"),
    ),
    WORKER_LINUX_ARM64,
    File::new(
        "worker-linux-arm64.cdx.json",
        include_bytes!("../../../fixtures/worker-linux-arm64.cdx.json"),
    ),
];

pub(super) fn inventory() -> Inventory<'static> {
    Inventory::fixture().with_files(FILES)
}

#[test]
fn every_package_uses_its_generated_document() {
    let mut count = 0;
    for file in FILES {
        if let Some(package) = file.name.strip_suffix(".cdx.json") {
            assert!(FILES.iter().any(|entry| entry.name == package));
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("fixtures")
                .join(file.name);
            assert_eq!(
                std::fs::read(path).expect(file.name),
                file.bytes,
                "{package}"
            );
            count += 1;
        }
    }
    assert_eq!(count, 8);
}
