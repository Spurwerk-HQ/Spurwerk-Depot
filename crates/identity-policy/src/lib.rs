// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! I0 trial of local account decisions on already validated synthetic evidence.
//!
//! Every fixture account has an independent local sign-in method. Session markers are
//! synthetic. No external claims, credentials or inventory permissions are processed.

pub mod api;

mod accounts;
mod evidence;
mod identity_policy;
mod session_book;
mod sign_in_attempt;
