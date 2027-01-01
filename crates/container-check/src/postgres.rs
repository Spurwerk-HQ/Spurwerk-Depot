// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Image identity shared by the PostgreSQL and offline signing trials.

/// Reviewed image reference including the platform index digest.
pub const IMAGE: &str = include_str!("../../postgres-check/postgres-image.txt");

/// Docker's optional manifest digest for the selected platform.
pub const DOCKER_MANIFEST: &str = "{{with .ImageManifestDescriptor}}{{.Digest}}{{end}}";

/// Reviewed Linux image digests without the algorithm prefix.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub struct Platform {
    /// Configuration ID of the native image.
    pub config: &'static str,
    /// Manifest for the same architecture.
    pub manifest: &'static str,
}

impl Platform {
    /// Requires the native configuration or the reviewed index with its native manifest.
    #[must_use]
    pub fn matches_docker(self, image: &str, manifest: &str) -> bool {
        let native = image.strip_prefix("sha256:") == Some(self.config);
        if manifest.is_empty() {
            return native;
        }
        let index = IMAGE.trim().split_once('@').map(|(_, digest)| digest);
        (native || index == Some(image)) && manifest.strip_prefix("sha256:") == Some(self.manifest)
    }
}

/// Returns the reviewed image for a Rust architecture name, if available.
#[must_use]
pub fn platform(arch: &str) -> Option<Platform> {
    match arch {
        "x86_64" => Some(Platform {
            config: "aaedd39cfb96d19ad2b279709e36360b25a6e1fd6251e65979eb71d3e96dd021",
            manifest: include_str!("../../postgres-check/postgres-amd64.sha256").trim_end(),
        }),
        "aarch64" => Some(Platform {
            config: "a09de41b8d74e956fbfa3e5c426351a472cc319f63e998d0bc783e7ea7c048f6",
            manifest: include_str!("../../postgres-check/postgres-arm64.sha256").trim_end(),
        }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_native_configuration_can_stand_without_a_manifest() {
        let index = super::IMAGE.trim().split_once('@').expect("pinned index").1;
        for (arch, other) in [("x86_64", "aarch64"), ("aarch64", "x86_64")] {
            let native = super::platform(arch).expect("native image");
            let foreign = super::platform(other).expect("other image");
            let config = format!("sha256:{}", native.config);
            let manifest = format!("sha256:{}", native.manifest);
            let wrong = format!("sha256:{}", foreign.manifest);
            let other_config = format!("sha256:{}", foreign.config);
            for (image, absent, present) in [
                (config.as_str(), true, true),
                (index, false, true),
                (&other_config, false, false),
                (&manifest, false, false),
                (native.config, false, false),
                ("", false, false),
            ] {
                assert_eq!(native.matches_docker(image, ""), absent, "{arch} {image}");
                assert_eq!(
                    native.matches_docker(image, &manifest),
                    present,
                    "{arch} {image}"
                );
                for invalid in [wrong.as_str(), config.as_str(), native.manifest] {
                    assert!(
                        !native.matches_docker(image, invalid),
                        "{arch} {image} {invalid}"
                    );
                }
            }
        }
    }
}
