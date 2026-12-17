// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I0 trial of local account decisions on already validated synthetic evidence.
//!
//! Every fixture account has an independent local sign-in method. The trial never issues a
//! session, validates external claims, grants inventory rights or creates an account.

pub mod api;

mod evidence;
mod identity_policy;
