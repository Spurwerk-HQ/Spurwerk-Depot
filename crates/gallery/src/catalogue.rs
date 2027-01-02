// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fluent messages for the bilingual equipment gallery.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use spwk_depot_equipment::api::{DecimalMark, Length, Measurement};
use unic_langid::LanguageIdentifier;

use super::GalleryResult;

pub(super) use crate::html::escape_html;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Language {
    English,
    German,
}

impl Language {
    pub(super) const ALL: [Self; 2] = [Self::English, Self::German];

    pub(super) const fn tag(self) -> &'static str {
        match self {
            Self::English => "en-GB",
            Self::German => "de-DE",
        }
    }

    pub(super) const fn name(self) -> Message {
        match self {
            Self::English => Message::ENGLISH,
            Self::German => Message::GERMAN,
        }
    }

    pub(super) const fn mark(self) -> DecimalMark {
        match self {
            Self::English => DecimalMark::Point,
            Self::German => DecimalMark::Comma,
        }
    }

    pub(super) fn millimetres(self, length: Length) -> String {
        crate::length_edit::millimetres(self.mark(), length)
    }

    const fn resource(self) -> &'static str {
        match self {
            Self::English => include_str!("../locales/en-GB.ftl"),
            Self::German => include_str!("../locales/de-DE.ftl"),
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Message(&'static str);

impl Message {
    pub(super) const SETUP_SAMPLE: Self = Self("setup-sample");
    pub(super) const SETUP_PROOF: Self = Self("setup-proof");
    pub(super) const SETUP_LOCAL: Self = Self("setup-local");
    pub(super) const SETUP_INSTRUCTIONS: Self = Self("setup-instructions");
    pub(super) const SETUP_VALID: Self = Self("setup-valid");
    pub(super) const SETUP_EXPIRE: Self = Self("setup-expire");
    pub(super) const SETUP_CANCEL: Self = Self("setup-cancel");
    pub(super) const SETUP_REVIEW: Self = Self("setup-review");
    pub(super) const SETUP_ACCOUNT: Self = Self("setup-account");
    pub(super) const SETUP_RIGHTS: Self = Self("setup-rights");
    pub(super) const SETUP_CONFIRM: Self = Self("setup-confirm");
    pub(super) const SETUP_INVENTORY: Self = Self("setup-inventory");
    pub(super) const SETUP_READY: Self = Self("setup-ready");
    pub(super) const SETUP_OFFER: Self = Self("setup-offer");
    pub(super) const SETUP_CREATE: Self = Self("setup-create");
    pub(super) const SETUP_SKIP: Self = Self("setup-skip");
    pub(super) const SETUP_EXPIRED: Self = Self("setup-expired");
    pub(super) const SETUP_RETRY: Self = Self("setup-retry");
    pub(super) const SETUP_CANCELLED: Self = Self("setup-cancelled");
    pub(super) const SETUP_UNCHANGED: Self = Self("setup-unchanged");
    pub(super) const SETUP_DISCARD: Self = Self("setup-discard");
    pub(super) const SETUP_DONE: Self = Self("setup-done");
    pub(super) const SETUP_SERVER: Self = Self("setup-server");
    pub(super) const SETUP_PRIVATE: Self = Self("setup-private");
    pub(super) const SETUP_RESTART: Self = Self("setup-restart");
    pub(super) const PAIR_SAMPLE: Self = Self("pair-sample");
    pub(super) const PAIR_COMPARE: Self = Self("pair-compare");
    pub(super) const PAIR_SOURCE: Self = Self("pair-source");
    pub(super) const PAIR_TARGET: Self = Self("pair-target");
    pub(super) const PAIR_SAME: Self = Self("pair-same");
    pub(super) const PAIR_NAME: Self = Self("pair-name");
    pub(super) const PAIR_KEEP: Self = Self("pair-keep");
    pub(super) const PAIR_TAKE: Self = Self("pair-take");
    pub(super) const PAIR_NUMBER: Self = Self("pair-number");
    pub(super) const PAIR_ADD: Self = Self("pair-add");
    pub(super) const PAIR_SKIP: Self = Self("pair-skip");
    pub(super) const PAIR_EMPTY: Self = Self("pair-empty");
    pub(super) const PAIR_PENDING: Self = Self("pair-pending");
    pub(super) const PAIR_OPEN: Self = Self("pair-open");
    pub(super) const PAIR_PREVIEW: Self = Self("pair-preview");
    pub(super) const PAIR_CHANGE: Self = Self("pair-change");
    pub(super) const PAIR_CANCEL: Self = Self("pair-cancel");
    pub(super) const PAIR_CONFIRM: Self = Self("pair-confirm");
    pub(super) const PAIR_JOINED: Self = Self("pair-joined");
    pub(super) const PAIR_LINKS: Self = Self("pair-links");
    pub(super) const PAIR_RESET: Self = Self("pair-reset");
    pub(super) const PAIR_BLOCKED_NAME: Self = Self("pair-blocked-name");
    pub(super) const PAIR_BLOCKED_NUMBER: Self = Self("pair-blocked-number");
    pub(super) const PAIR_LATER_NAME: Self = Self("pair-later-name");
    pub(super) const PAIR_LATER_NUMBER: Self = Self("pair-later-number");
    pub(super) const PAIR_THEN: Self = Self("pair-then");
    pub(super) const PAIR_NOW: Self = Self("pair-now");
    pub(super) const PAIR_CHANGED: Self = Self("pair-changed");
    pub(super) const PAIR_RETURNED: Self = Self("pair-returned");
    pub(super) const FIND_TAGS: Self = Self("find-tags");
    pub(super) const FIND_TITLE: Self = Self("find-title");
    pub(super) const FIND_SAMPLE: Self = Self("find-sample");
    pub(super) const FIND_INVENTORY: Self = Self("find-inventory");
    pub(super) const FIND_PRIVATE: Self = Self("find-private");
    pub(super) const FIND_CLUB: Self = Self("find-club");
    pub(super) const FIND_QUERY: Self = Self("find-query");
    pub(super) const FIND_SUBMIT: Self = Self("find-submit");
    pub(super) const FIND_CLEAR: Self = Self("find-clear");
    pub(super) const FIND_COUNT: Self = Self("find-count");
    pub(super) const FIND_ITEM: Self = Self("find-item");
    pub(super) const FIND_NUMBER: Self = Self("find-number");
    pub(super) const FIND_BARCODE: Self = Self("find-barcode");
    pub(super) const FIND_EMPTY: Self = Self("find-empty");
    pub(super) const FIND_SELECTED: Self = Self("find-selected");
    pub(super) const FIND_BACK: Self = Self("find-back");
    pub(super) const TRIAL_DRAFT: Self = Self("trial-draft");
    pub(super) const TRIAL_TITLE: Self = Self("trial-title");
    pub(super) const TRIAL_BLANK: Self = Self("trial-blank");
    pub(super) const TRIAL_NAME: Self = Self("trial-name");
    pub(super) const TRIAL_CREATE: Self = Self("trial-create");
    pub(super) const TRIAL_EDIT: Self = Self("trial-edit");
    pub(super) const TRIAL_SKIP: Self = Self("trial-skip");
    pub(super) const LENGTH_TITLE: Self = Self("length-title");
    pub(super) const LENGTH_LABEL: Self = Self("length-label");
    pub(super) const LENGTH_SYNTAX: Self = Self("length-syntax");
    pub(super) const LENGTH_HINT: Self = Self("length-hint");
    pub(super) const LENGTH_CHECK: Self = Self("length-check");
    pub(super) const LENGTH_LESS: Self = Self("length-less");
    pub(super) const LENGTH_MORE: Self = Self("length-more");
    pub(super) const LENGTH_DOWN: Self = Self("length-down");
    pub(super) const LENGTH_UP: Self = Self("length-up");
    pub(super) const LENGTH_INEXACT: Self = Self("length-inexact");
    pub(super) const LENGTH_DIVISOR: Self = Self("length-divisor");
    pub(super) const LENGTH_MODEL_RANGE: Self = Self("length-model-range");
    pub(super) const LENGTH_LIMIT: Self = Self("length-limit");
    pub(super) const LENGTH_RESULT: Self = Self("length-result");
    pub(super) const COACH: Self = Self("coach");
    pub(super) const FREIGHT: Self = Self("freight");
    pub(super) const DESIGNATION: Self = Self("designation");
    pub(super) const CATEGORY: Self = Self("category");
    pub(super) const UNMEASURED_NOTE: Self = Self("unmeasured-note");
    pub(super) const PLACE_UNMEASURED: Self = Self("place-unmeasured");
    pub(super) const LOCATE_HINT: Self = Self("locate-hint");
    pub(super) const CHECK_SLOT: Self = Self("check-slot");
    pub(super) const PLACE_TITLE: Self = Self("place-title");
    pub(super) const PLACE_SLOT: Self = Self("place-slot");
    pub(super) const PLACE_USABLE: Self = Self("place-usable");
    pub(super) const PLACE_FITS: Self = Self("place-fits");
    pub(super) const PLACE_SHORT: Self = Self("place-short");
    pub(super) const PLACE_UNKNOWN: Self = Self("place-unknown");
    pub(super) const PLACE_OCCUPIED: Self = Self("place-occupied");
    pub(super) const PLACE_ACCEPT: Self = Self("place-accept");
    pub(super) const PLACE_CANCEL: Self = Self("place-cancel");
    pub(super) const PLACE_CONFIRM: Self = Self("place-confirm");
    pub(super) const PLACE_CASES: Self = Self("place-cases");
    pub(super) const PLACE_FREE_CASE: Self = Self("place-free-case");
    pub(super) const PLACE_SHORTER_CASE: Self = Self("place-shorter-case");
    pub(super) const PLACE_UNKNOWN_CASE: Self = Self("place-unknown-case");
    pub(super) const PLACE_OCCUPIED_CASE: Self = Self("place-occupied-case");
    pub(super) const PLACE_DONE: Self = Self("place-done");
    pub(super) const PLACE_UNDO: Self = Self("place-undo");
    pub(super) const PLACE_CONFLICT: Self = Self("place-conflict");
    pub(super) const RESULTS: Self = Self("results");
    pub(super) const RESULT_NOTE: Self = Self("result-note");
    pub(super) const RESULT_CAPTION: Self = Self("result-caption");
    pub(super) const RESULT_PICK: Self = Self("result-pick");
    pub(super) const RESULT_NUMBER: Self = Self("result-number");
    pub(super) const RESULT_LENGTH: Self = Self("result-length");
    pub(super) const RESULT_NUMBER_ASCENDING: Self = Self("result-number-ascending");
    pub(super) const RESULT_NUMBER_DESCENDING: Self = Self("result-number-descending");
    pub(super) const RESULT_LENGTH_ASCENDING: Self = Self("result-length-ascending");
    pub(super) const RESULT_LENGTH_DESCENDING: Self = Self("result-length-descending");
    pub(super) const RESULT_LOWEST: Self = Self("result-lowest");
    pub(super) const RESULT_HIGHEST: Self = Self("result-highest");
    pub(super) const RESULT_SHORTEST: Self = Self("result-shortest");
    pub(super) const RESULT_LONGEST: Self = Self("result-longest");
    pub(super) const SCHEME: Self = Self("scheme");
    pub(super) const PAPER: Self = Self("print-palette");
    pub(super) const ORIENTATION: Self = Self("page-orientation");
    pub(super) const PORTRAIT: Self = Self("page-portrait");
    pub(super) const LANDSCAPE: Self = Self("page-landscape");
    pub(super) const DENSITY: Self = Self("control-size");
    pub(super) const AUTOMATIC: Self = Self("size-automatic");
    pub(super) const COMPACT: Self = Self("size-compact");
    pub(super) const COMFORTABLE: Self = Self("size-comfortable");
    pub(super) const TOUCH: Self = Self("size-touch");
    pub(super) const USING_COMPACT: Self = Self("size-using-compact");
    pub(super) const USING_COMFORTABLE: Self = Self("size-using-comfortable");
    pub(super) const USING_TOUCH: Self = Self("size-using-touch");
    pub(super) const TOUCH_ONLY: Self = Self("size-touch-only");
    pub(super) const DISPLAY: Self = Self("appearance-and-print");
    pub(super) const DARK: Self = Self("scheme-dark");
    pub(super) const LIGHT: Self = Self("scheme-light");
    pub(super) const SYSTEM: Self = Self("scheme-system");
    pub(super) const DIMMED: Self = Self("scheme-dimmed");
    pub(super) const CONTRAST_DARK: Self = Self("scheme-contrast-dark");
    pub(super) const CONTRAST_LIGHT: Self = Self("scheme-contrast-light");
    pub(super) const SCAN_START: Self = Self("scan-start");
    pub(super) const SCAN_STOP: Self = Self("scan-stop");
    pub(super) const SCAN_ACTIVE: Self = Self("scan-active");
    pub(super) const SCAN_REFUSED: Self = Self("scan-refused");
    pub(super) const SCAN_MANUAL: Self = Self("scan-manual");
    pub(super) const SCAN_CANCELLED: Self = Self("scan-cancelled");
    pub(super) const PHONE_INTRO: Self = Self("phone-intro");
    pub(super) const PHONE_SCAN: Self = Self("phone-scan");
    pub(super) const BOX_AREA: Self = Self("box-area");
    pub(super) const BOX_TITLE: Self = Self("box-title");
    pub(super) const BOX_INTRO: Self = Self("box-intro");
    pub(super) const BOX_FIELD: Self = Self("box-field");
    pub(super) const BOX_SUBMIT: Self = Self("box-submit");
    pub(super) const BOX_HINT: Self = Self("box-hint");
    pub(super) const BOX_FOUND: Self = Self("box-found");
    pub(super) const BOX_NOTE: Self = Self("box-note");
    pub(super) const BOX_ERROR: Self = Self("box-error");
    pub(super) const MOVE_WAGON: Self = Self("move-wagon");
    pub(super) const MOVE_SAMPLE: Self = Self("move-sample");
    pub(super) const MOVE_PENDING: Self = Self("move-pending");
    pub(super) const MOVE_REVIEW: Self = Self("move-review");
    pub(super) const MOVE_RESULT: Self = Self("move-result");
    pub(super) const MOVE_LOCATION: Self = Self("move-location");
    pub(super) const MOVE_BASE: Self = Self("move-base");
    pub(super) const MOVE_LOCAL: Self = Self("move-local");
    pub(super) const MOVE_CURRENT: Self = Self("move-current");
    pub(super) const MOVE_BOX: Self = Self("move-box");
    pub(super) const MOVE_LAYOUT: Self = Self("move-layout");
    pub(super) const MOVE_WORKSHOP: Self = Self("move-workshop");
    pub(super) const MOVE_QUESTION: Self = Self("move-question");
    pub(super) const MOVE_CONFLICT: Self = Self("move-conflict");
    pub(super) const MOVE_REVIEW_LAYOUT: Self = Self("move-review-layout");
    pub(super) const MOVE_REVIEW_WORKSHOP: Self = Self("move-review-workshop");
    pub(super) const MOVE_TO_LAYOUT: Self = Self("move-to-layout");
    pub(super) const MOVE_KEEP_WORKSHOP: Self = Self("move-keep-workshop");
    pub(super) const MOVE_LAYOUT_EFFECT: Self = Self("move-layout-effect");
    pub(super) const MOVE_WORKSHOP_EFFECT: Self = Self("move-workshop-effect");
    pub(super) const MOVE_CANCEL: Self = Self("move-cancel");
    pub(super) const MOVE_CONFIRM_LAYOUT: Self = Self("move-confirm-layout");
    pub(super) const MOVE_CONFIRM_WORKSHOP: Self = Self("move-confirm-workshop");
    pub(super) const MOVE_OUTCOME: Self = Self("move-outcome");
    pub(super) const MOVE_MOVED: Self = Self("move-moved");
    pub(super) const MOVE_KEPT: Self = Self("move-kept");
    pub(super) const MOVE_RESET: Self = Self("move-reset");
    pub(super) const COUNT: Self = Self("vehicle-count");
    pub(super) const FILTER_DRIVE: Self = Self("vehicle-filter-drive");
    pub(super) const CLEAR_FILTER: Self = Self("vehicle-clear-filter");
    pub(super) const FITTED: Self = Self("vehicle-fitted");
    pub(super) const PREPARED: Self = Self("vehicle-prepared");
    pub(super) const INDIVIDUAL: Self = Self("vehicle-individual");
    pub(super) const INHERITED: Self = Self("vehicle-inherited");
    pub(super) const COUPLING_SOURCE: Self = Self("vehicle-coupling-source");
    pub(super) const SKIP_CONTENT: Self = Self("skip-content");
    pub(super) const BRAND: Self = Self("vehicle-brand");
    pub(super) const LANGUAGES: Self = Self("vehicle-languages");
    pub(super) const ENGLISH: Self = Self("vehicle-english");
    pub(super) const GERMAN: Self = Self("vehicle-german");
    pub(super) const EYEBROW: Self = Self("vehicle-eyebrow");
    pub(super) const TITLE: Self = Self("vehicle-title");
    pub(super) const INTRO: Self = Self("vehicle-intro");
    pub(super) const MEASUREMENTS: Self = Self("vehicle-measurements");
    pub(super) const BUFFERS: Self = Self("vehicle-buffers");
    pub(super) const COUPLINGS: Self = Self("vehicle-couplings");
    pub(super) const WIDTH: Self = Self("vehicle-width");
    pub(super) const WIRE: Self = Self("vehicle-wire");
    pub(super) const MARGIN: Self = Self("vehicle-margin");
    pub(super) const HINT: Self = Self("vehicle-hint");
    pub(super) const OPENINGS: Self = Self("vehicle-openings");
    pub(super) const HEIGHTS: Self = Self("vehicle-heights");
    pub(super) const POSITION: Self = Self("vehicle-position");
    pub(super) const MEASURED: Self = Self("vehicle-measured");
    pub(super) const REQUIRED: Self = Self("vehicle-required");
    pub(super) const LOWERED: Self = Self("vehicle-lowered");
    pub(super) const WORKING: Self = Self("vehicle-working");
    pub(super) const EXTENDED: Self = Self("vehicle-extended");
    pub(super) const WIDTHS: Self = Self("vehicle-widths");
    pub(super) const TRACK: Self = Self("vehicle-track");
    pub(super) const LEFT: Self = Self("vehicle-left");
    pub(super) const RIGHT: Self = Self("vehicle-right");
    pub(super) const TOTAL: Self = Self("vehicle-total");
    pub(super) const STRAIGHT: Self = Self("vehicle-straight");
    pub(super) const CURVE: Self = Self("vehicle-curve");
    pub(super) const RIGHT_CURVE: Self = Self("vehicle-right-curve");
    pub(super) const CURVE_LIMIT: Self = Self("vehicle-curve-limit");
    pub(super) const EXAMPLES: Self = Self("vehicle-examples");
    pub(super) const LOCOMOTIVES: Self = Self("vehicle-locomotives");
    pub(super) const WAGON_TITLE: Self = Self("wagon-title");
    pub(super) const WAGON_NOTE: Self = Self("wagon-note");
    pub(super) const WAGON_RUNNING: Self = Self("wagon-running");
    pub(super) const WAGON_WORKING: Self = Self("wagon-working");
    pub(super) const WAGON_EXTENDED: Self = Self("wagon-extended");
    pub(super) const UNKNOWN: Self = Self("vehicle-unknown");
    pub(super) const INAPPLICABLE: Self = Self("vehicle-inapplicable");
    pub(super) const TRACK_ARTICLE: Self = Self("track-article");
    pub(super) const TRACK_SAMPLE: Self = Self("track-sample");
    pub(super) const TRACK_TOTAL: Self = Self("track-total");
    pub(super) const TRACK_A: Self = Self("track-a");
    pub(super) const TRACK_B: Self = Self("track-b");
    pub(super) const TRACK_REST: Self = Self("track-rest");
    pub(super) const TRACK_MOVE: Self = Self("track-move");
    pub(super) const TRACK_AB: Self = Self("track-ab");
    pub(super) const TRACK_BA: Self = Self("track-ba");
    pub(super) const TRACK_AMOUNT: Self = Self("track-amount");
    pub(super) const TRACK_PIECES: Self = Self("track-pieces");
    pub(super) const TRACK_REVIEW: Self = Self("track-review");
    pub(super) const TRACK_BEFORE: Self = Self("track-before");
    pub(super) const TRACK_CANCEL: Self = Self("track-cancel");
    pub(super) const TRACK_CONFIRM: Self = Self("track-confirm");
    pub(super) const TRACK_DONE: Self = Self("track-done");
    pub(super) const TRACK_RESTART: Self = Self("track-restart");
    pub(super) const TRACK_PLACES: Self = Self("track-places");
    pub(super) const FOOTER: Self = Self("vehicle-footer");
    pub(super) const MILLIMETRES: Self = Self("vehicle-millimetres");
}

pub(super) struct Catalogue {
    bundle: FluentBundle<FluentResource>,
    language: Language,
}

impl Catalogue {
    pub(super) fn load(language: Language) -> GalleryResult<Self> {
        let locale = language.tag().parse::<LanguageIdentifier>()?;
        let mut bundle = FluentBundle::new(vec![locale]);
        let resource = FluentResource::try_new(language.resource().to_owned())
            .map_err(|(_, errors)| format!("{}: {errors:?}", language.tag()))?;
        bundle
            .add_resource(resource)
            .map_err(|errors| format!("{}: {errors:?}", language.tag()))?;
        Ok(Self { bundle, language })
    }

    pub(super) fn text(&self, message: Message) -> GalleryResult<String> {
        self.format(message, None)
    }

    pub(super) fn with_text(&self, message: Message, value: &str) -> GalleryResult<String> {
        let mut args = FluentArgs::new();
        args.set("value", value);
        self.format(message, Some(&args))
    }

    pub(super) fn merge_label(&self, source: &str, target: &str) -> GalleryResult<String> {
        let mut args = FluentArgs::new();
        args.set("source", source);
        args.set("target", target);
        self.format(Message::PAIR_CONFIRM, Some(&args))
    }

    pub(super) fn with_value(&self, message: Message, value: u32) -> GalleryResult<String> {
        let mut args = FluentArgs::new();
        args.set("value", value);
        self.format(message, Some(&args))
    }

    pub(super) fn measurement(&self, data: Measurement) -> GalleryResult<String> {
        match data {
            Measurement::Known { length, .. } => self.with_length(Message::MILLIMETRES, length),
            Measurement::Unknown => self.text(Message::UNKNOWN),
            Measurement::Inapplicable => self.text(Message::INAPPLICABLE),
        }
    }

    pub(super) fn with_length(&self, message: Message, length: Length) -> GalleryResult<String> {
        self.with_text(message, &self.language.millimetres(length))
    }

    fn format(&self, message: Message, args: Option<&FluentArgs<'_>>) -> GalleryResult<String> {
        let key = message.0;
        let pattern = self
            .bundle
            .get_message(key)
            .and_then(|entry| entry.value())
            .ok_or_else(|| format!("missing message {key}"))?;
        let mut errors = Vec::new();
        let value = self.bundle.format_pattern(pattern, args, &mut errors);
        if !errors.is_empty() {
            return Err(format!("{key}: {errors:?}").into());
        }
        Ok(escape_html(&value))
    }
}

#[cfg(test)]
mod tests;
