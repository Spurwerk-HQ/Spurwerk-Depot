// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Electrical properties and separate occupancy observations for a wheelset.

/// Electrical path between the two wheels.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[non_exhaustive]
pub enum AxlePath {
    /// Direct conductive connection.
    Bridge,
    /// Connection through a resistor.
    Resistor,
    /// The wheels are electrically isolated.
    Insulated,
    /// No path information is available.
    #[default]
    Unknown,
}

/// Measured resistance in thousandths of an ohm, including zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Milliohms(pub u64);

/// Method used for one occupancy check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum DetectionMethod {
    /// Sensing current draw in a track section.
    Current,
    /// Sensing a closed contact across the wheels.
    Contact,
}

/// Result of a single occupancy check.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Observation {
    /// Occupancy was reported.
    Detected,
    /// No occupancy was reported.
    NotDetected,
}

/// One observation under recorded conditions.
#[derive(Clone, Copy, Debug)]
pub struct DetectionTest<'a> {
    method: DetectionMethod,
    conditions: &'a str,
    observation: Observation,
}

impl<'a> DetectionTest<'a> {
    /// Preserves the exact conditions and rejects a blank description.
    #[must_use]
    pub fn new(
        method: DetectionMethod,
        conditions: &'a str,
        observation: Observation,
    ) -> Option<Self> {
        (!conditions.trim().is_empty()).then_some(Self {
            method,
            conditions,
            observation,
        })
    }

    /// Returns the detection method of this test.
    #[must_use]
    pub fn method(self) -> DetectionMethod {
        self.method
    }

    /// Returns the recorded conditions without normalisation.
    #[must_use]
    pub fn conditions(self) -> &'a str {
        self.conditions
    }

    /// Returns this individual reading even if other tests disagree.
    #[must_use]
    pub fn observation(self) -> Observation {
        self.observation
    }
}

/// Evidence for a single method and set of conditions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DetectionEvidence {
    /// All matching observations report occupancy.
    Detected,
    /// All matching observations report no occupancy.
    NotDetected,
    /// Both outcomes have been recorded.
    Contradictory,
    /// No matching test exists.
    Unknown,
}

/// One wheelset in its current configuration.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheelset<'a> {
    /// Known conductive path independent of measurements.
    pub path: AxlePath,
    /// Measured resistance, absent when no reading was taken.
    pub measured: Option<Milliohms>,
    /// Recorded observations for this wheelset.
    pub tests: &'a [DetectionTest<'a>],
}

impl Wheelset<'_> {
    /// Summarises observations matching both the method and exact conditions.
    #[must_use]
    pub fn evidence(self, method: DetectionMethod, conditions: &str) -> DetectionEvidence {
        let mut result = None;
        for test in self.tests {
            if test.method != method || test.conditions != conditions {
                continue;
            }
            if result.is_some_and(|previous| previous != test.observation) {
                return DetectionEvidence::Contradictory;
            }
            result = Some(test.observation);
        }
        match result {
            Some(Observation::Detected) => DetectionEvidence::Detected,
            Some(Observation::NotDetected) => DetectionEvidence::NotDetected,
            None => DetectionEvidence::Unknown,
        }
    }
}
