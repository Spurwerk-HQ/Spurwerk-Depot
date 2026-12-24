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
        b"fixture bundled amd64 SBOM",
    ),
    File::new("bundled-linux-arm64", b"fixture bundled arm64"),
    File::new(
        "bundled-linux-arm64.cdx.json",
        b"fixture bundled arm64 SBOM",
    ),
    File::new("provided-linux-amd64", b"fixture provided amd64"),
    File::new(
        "provided-linux-amd64.cdx.json",
        b"fixture provided amd64 SBOM",
    ),
    File::new("provided-linux-arm64", b"fixture provided arm64"),
    File::new(
        "provided-linux-arm64.cdx.json",
        b"fixture provided arm64 SBOM",
    ),
    WEB_LINUX_AMD64,
    File::new("web-linux-amd64.cdx.json", b"fixture web amd64 SBOM"),
    WEB_LINUX_ARM64,
    File::new("web-linux-arm64.cdx.json", b"fixture web arm64 SBOM"),
    WORKER_LINUX_AMD64,
    File::new("worker-linux-amd64.cdx.json", b"fixture worker amd64 SBOM"),
    WORKER_LINUX_ARM64,
    File::new("worker-linux-arm64.cdx.json", b"fixture worker arm64 SBOM"),
];

pub(super) fn inventory() -> Inventory<'static> {
    Inventory::fixture().with_files(FILES)
}
