// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Inventory rights, custom choices, lot arithmetic, page progress and operation retries.
//!
//! Each inventory models a snapshot of current memberships and grants. The trial never
//! authenticates an account, reads stock or changes stored rights.

pub mod api;

mod authority;
mod checkpoint;
mod choice_list;
mod closure;
mod code_attempts;
mod custom_field;
mod custom_policy;
mod description_edit;
mod device_attempt;
mod field;
mod field_policy;
mod grants;
mod history;
mod inventory;
mod lot_placements;
mod lot_quantity;
mod lot_share;
mod object_numbers;
mod pairing_activity;
mod pairing_pool;
mod pairing_review;
mod proof_history;
mod proof_window;
mod record_retry;
mod replay;
mod retry_after;
mod scope;
mod stock_grant;
mod stock_lot;
mod warranty;
