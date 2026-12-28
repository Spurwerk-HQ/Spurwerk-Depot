// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Byte accounting for a single verified scratch image on the two I0 engines.

use std::io::Write;
use std::num::NonZeroU64;

use super::{Engine, Role, layout};
use crate::CheckResult;

#[derive(Debug)]
pub(super) struct Footprint {
    pub(super) executable: u64,
    pub(super) blobs: layout::Sizes,
    pub(super) manifest: u64,
    pub(super) timestamp: usize,
}

impl Footprint {
    fn expected(&self, engine: Engine) -> CheckResult<u64> {
        match engine {
            Engine::Docker => Ok(self.executable),
            Engine::Podman => {
                // containers/storage counts the manifest under both the default and digest keys.
                let sizes = [
                    self.blobs.layer,
                    self.blobs.config,
                    self.manifest,
                    self.manifest,
                ];
                sizes
                    .into_iter()
                    .try_fold(0_u64, u64::checked_add)
                    .ok_or_else(|| "image size overflow".into())
            }
        }
    }

    pub(super) fn check(
        &self,
        engine: Engine,
        role: Role,
        measured: NonZeroU64,
        mut report: impl Write,
    ) -> CheckResult {
        let expected = self.expected(engine)?;
        writeln!(
            report,
            "Offline bytes {engine:?} {} executable={} layer={} config={} manifest={} \
             timestamp={} expected={expected} observed={measured}",
            role.name(),
            self.executable,
            self.blobs.layer,
            self.blobs.config,
            self.manifest,
            self.timestamp
        )?;
        if expected != measured.get() {
            return Err("loaded size differs from verified image components".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Engine, Footprint, NonZeroU64, Role, layout};

    #[test]
    fn only_podman_counts_the_configuration_and_both_manifest_keys() {
        let mut size = Footprint {
            executable: 1024,
            blobs: layout::Sizes {
                config: 500,
                layer: 2560,
            },
            manifest: 400,
            timestamp: 30,
        };
        for (engine, bytes) in [(Engine::Docker, 1024), (Engine::Podman, 3860)] {
            let check = |value| {
                size.check(
                    engine,
                    Role::Gallery,
                    NonZeroU64::new(value).expect("positive size"),
                    std::io::sink(),
                )
            };
            check(bytes).expect("verified total");
            assert!(check(bytes - 1).is_err());
            assert!(check(bytes + 1).is_err());
        }
        size.blobs.config = u64::MAX;
        assert!(size.expected(Engine::Podman).is_err());
    }
}
