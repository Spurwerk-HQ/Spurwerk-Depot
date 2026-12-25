// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Decoder budget for a single synthetic raster.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Bytes(pub(super) u64);

#[derive(Clone, Copy, Debug)]
pub(super) struct Pixels(pub(super) u64);

#[derive(Clone, Copy, Debug)]
pub(super) struct Budget {
    pub(super) pixels: Pixels,
    pub(super) decoded: Bytes,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    Pixels,
    DecodedBytes,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pixels => formatter.write_str("pixel count exceeds the trial limit"),
            Self::DecodedBytes => formatter.write_str("decoded raster exceeds the trial limit"),
        }
    }
}

impl std::error::Error for Refusal {}

impl Budget {
    pub(super) const MEMORY: Self = Self {
        pixels: Pixels(250_000_000),
        decoded: Bytes(36_000_000),
    };

    pub(super) const TRIAL: Self = Self {
        pixels: Pixels(512),
        decoded: Bytes(2048),
    };

    pub(super) fn check(self, width: u32, height: u32, decoded: Bytes) -> Result<(), Refusal> {
        if u64::from(width) * u64::from(height) > self.pixels.0 {
            return Err(Refusal::Pixels);
        }
        if decoded.0 > self.decoded.0 {
            return Err(Refusal::DecodedBytes);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Budget, Bytes, Refusal};

    #[test]
    fn memory_trial_distinguishes_an_oversized_canvas_from_excess_pixels() {
        let cap = Budget::MEMORY;
        assert_eq!(cap.check(4_000, 3_000, Bytes(36_000_000)), Ok(()));
        assert_eq!(
            cap.check(4_000, 3_000, Bytes(36_000_001)),
            Err(Refusal::DecodedBytes)
        );
        assert_eq!(
            cap.check(20_000, 10_000, Bytes(600_000_000)),
            Err(Refusal::DecodedBytes)
        );
        assert_eq!(
            cap.check(25_000, 10_000, Bytes(750_000_000)),
            Err(Refusal::DecodedBytes)
        );
        assert_eq!(
            cap.check(25_001, 10_000, Bytes(750_030_000)),
            Err(Refusal::Pixels)
        );
    }

    #[test]
    fn exact_pixel_budget_is_allowed_and_multiplication_is_widened() {
        let cap = Budget::TRIAL;
        assert_eq!(cap.check(32, 16, Bytes(2048)), Ok(()));
        assert_eq!(cap.check(32, 17, Bytes(1)), Err(Refusal::Pixels));
        assert_eq!(cap.check(65_536, 65_536, Bytes(1)), Err(Refusal::Pixels));
    }

    #[test]
    fn decoded_byte_budget_is_inclusive_and_independent_of_pixel_count() {
        let cap = Budget::TRIAL;
        assert_eq!(cap.check(32, 16, Bytes(2048)), Ok(()));
        assert_eq!(cap.check(1, 1, Bytes(2049)), Err(Refusal::DecodedBytes));
    }
}
