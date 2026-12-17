// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I0 trial of inventory access for synthetic records within a single instance.
//!
//! Each inventory models a snapshot of current memberships and grants. The trial never
//! authenticates an account, reads stock or changes stored rights.

pub mod api;

mod inventory;
mod scope;
