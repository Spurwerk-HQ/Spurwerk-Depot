// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! In-memory wagon rehearsal with one unoccupied sample compartment.

mod controls;
mod session;

use spwk_depot_equipment::api::{
    Length, Measurement, Source, StorageFit, WagonArticle, WagonCategory,
};
use spwk_depot_label_check::api::{self, Decision, Visibility};

use crate::GalleryResult;
use crate::catalogue::{Language, Message};
use crate::length_form::{self, Action};
use crate::page::{Destination, MovementReview, PositionTrial};
use crate::placement;

pub(super) use session::run;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Stage {
    Create,
    Measure,
    Locate,
    Review,
    Placed,
    Conflict(MovementReview),
}

enum Feedback {
    Initial,
    Accepted,
    Correction(Message),
}

pub(super) struct Trial {
    language: Language,
    stage: Stage,
    name: String,
    category: Option<WagonCategory>,
    length: String,
    box_code: String,
    feedback: Feedback,
}

impl Trial {
    pub(super) const fn new(language: Language) -> Self {
        Self {
            language,
            stage: Stage::Create,
            name: String::new(),
            category: None,
            length: String::new(),
            box_code: String::new(),
            feedback: Feedback::Initial,
        }
    }

    pub(super) const fn stage(&self) -> Stage {
        self.stage
    }

    pub(super) fn length(&self) -> &str {
        &self.length
    }

    pub(super) fn submit(&mut self, command: &str, value: &str) -> GalleryResult<()> {
        if command == "switch" || command == "switch-coach" || command == "switch-freight" {
            return self.switch(command, value);
        }
        match (self.stage, command) {
            (Stage::Create, "coach") => self.create(value, WagonCategory::Coach),
            (Stage::Create, "freight") => self.create(value, WagonCategory::Freight),
            (Stage::Measure, "edit") => {
                value.clone_into(&mut self.length);
                self.advance(Stage::Create);
            }
            (Stage::Measure, "locate") => {
                value.clone_into(&mut self.length);
                match self.measurement() {
                    Ok(_) => self.advance(Stage::Locate),
                    Err(message) => self.feedback = Feedback::Correction(message),
                }
            }
            (Stage::Measure, step) => {
                let action = Action::named(step)?;
                value.clone_into(&mut self.length);
                let result = action.evaluate(self.language, value);
                match result {
                    Ok(length) => {
                        if !matches!(action, Action::Check) {
                            self.length = self.language.millimetres(length);
                        }
                        self.feedback = Feedback::Accepted;
                    }
                    Err(reason) => {
                        self.feedback = Feedback::Correction(length_form::correction(reason));
                    }
                }
            }
            (Stage::Locate, "back") => {
                value.clone_into(&mut self.box_code);
                self.advance(Stage::Measure);
            }
            (Stage::Locate, "find") => {
                value.clone_into(&mut self.box_code);
                if self.found() {
                    self.advance(Stage::Review);
                } else {
                    self.feedback = Feedback::Correction(Message::BOX_ERROR);
                }
            }
            (_, _) if !value.is_empty() => return Err("unexpected field for this stage".into()),
            (Stage::Review, "cancel") => self.advance(Stage::Locate),
            (Stage::Review, "place" | "accept") => self.place(command)?,
            (Stage::Placed, "undo") => self.advance(Stage::Measure),
            (Stage::Placed, "conflict") => self.advance(Stage::Conflict(MovementReview::Pending)),
            (Stage::Conflict(review), action) => self.resolve(review, action)?,
            _ => return Err("action unavailable at this stage".into()),
        }
        Ok(())
    }

    fn switch(&mut self, command: &str, value: &str) -> GalleryResult<()> {
        if self.stage != Stage::Create && command != "switch" {
            return Err("unexpected category".into());
        }
        match self.stage {
            Stage::Create => {
                value.clone_into(&mut self.name);
                self.category = match command {
                    "switch-coach" => Some(WagonCategory::Coach),
                    "switch-freight" => Some(WagonCategory::Freight),
                    _ => None,
                };
            }
            Stage::Measure => value.clone_into(&mut self.length),
            Stage::Locate => value.clone_into(&mut self.box_code),
            Stage::Review | Stage::Placed | Stage::Conflict(_) => {
                if !value.is_empty() {
                    return Err("unexpected draft".into());
                }
            }
        }
        let next = match self.language {
            Language::English => Language::German,
            Language::German => Language::English,
        };
        match self.measurement() {
            Ok(Measurement::Known { .. }) => {
                self.length = self.length.replace(
                    self.language.mark().separator(),
                    &next.mark().separator().to_string(),
                );
            }
            Err(problem) => {
                self.feedback = Feedback::Correction(if self.stage == Stage::Create {
                    Message::TRIAL_DRAFT
                } else {
                    problem
                });
                return Ok(());
            }
            Ok(_) => {}
        }
        self.language = next;
        self.feedback = Feedback::Accepted;
        Ok(())
    }

    fn advance(&mut self, stage: Stage) {
        self.stage = stage;
        self.feedback = Feedback::Accepted;
    }

    fn create(&mut self, value: &str, category: WagonCategory) {
        value.clone_into(&mut self.name);
        self.category = Some(category);
        if WagonArticle::new(&self.name, category).is_some() {
            self.advance(Stage::Measure);
            if let Err(message) = self.measurement() {
                self.feedback = Feedback::Correction(message);
            }
        } else {
            self.feedback = Feedback::Correction(Message::TRIAL_BLANK);
        }
    }

    fn measurement(&self) -> Result<Measurement, Message> {
        if self.length().is_empty() {
            return Ok(Measurement::Unknown);
        }
        let length = Length::parse_entry(self.length(), self.language.mark())
            .map_err(length_form::correction)?;
        Ok(Measurement::Known {
            length,
            source: Source::Measured,
        })
    }

    fn found(&self) -> bool {
        matches!(
            api::submit(self.box_code.as_bytes(), || Visibility::Permitted),
            Decision::Review(_)
        )
    }

    fn assessment(&self) -> GalleryResult<placement::Assessment> {
        let category = self.category.ok_or("missing category")?;
        WagonArticle::new(&self.name, category).ok_or("invalid wagon")?;
        let measured = self
            .measurement()
            .map_err(|_message| "invalid length for review")?;
        placement::Assessment::new(PositionTrial::Vacant, measured)
    }

    fn place(&mut self, command: &str) -> GalleryResult<()> {
        let fit = self.assessment()?.fit;
        if !self.found()
            || !matches!(
                (fit, command),
                (StorageFit::Overlength { .. }, "accept")
                    | (StorageFit::Unknown | StorageFit::Fits, "place")
            )
        {
            return Err("position or acknowledgement mismatch".into());
        }
        self.advance(Stage::Placed);
        Ok(())
    }

    fn resolve(&mut self, review: MovementReview, action: &str) -> GalleryResult<()> {
        let next = match (review, action) {
            (MovementReview::Pending, slug) => {
                let choice = Destination::ALL
                    .into_iter()
                    .find(|candidate| candidate.slug() == slug)
                    .ok_or("choose a destination")?;
                MovementReview::Confirm(choice)
            }
            (MovementReview::Confirm(_), "cancel") => MovementReview::Pending,
            (MovementReview::Confirm(choice), "confirm") => MovementReview::Result(choice),
            _ => return Err("review the conflicting move first".into()),
        };
        self.advance(Stage::Conflict(next));
        Ok(())
    }
}
