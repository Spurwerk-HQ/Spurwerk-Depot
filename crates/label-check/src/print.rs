// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fixed paper sizes and print tokens for the I0 fixture.

use crate::api::Sheets;
use crate::interaction::NUMBER;
use crate::pattern::Pattern;

pub(super) fn render(qr: &Pattern, barcode: &Pattern) -> Sheets {
    let label =
        format!("<figure><div>{qr}{barcode}</div><figcaption>{NUMBER}</figcaption></figure>");
    let page = |width: u16, height: u16| {
        let style = include_str!("print.css");
        format!(
            r#"<!doctype html>
<html lang="en-GB" dir="ltr">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{NUMBER} · {width} × {height} mm</title>
<style>@page {{ size: {width}mm {height}mm; margin: 4mm; }}
{style}</style>
<main>
<header>Spurwerk Depot · QR + Code 128 · {width} × {height} mm<br>1:1 · 1/1 · 2026-12-17</header>
{label}
<footer>50 × 10 mm</footer>
</main>
</html>
"#
        )
    };
    Sheets {
        a4: page(210, 297),
        roll: page(100, 60),
        roll_62mm: page(100, 62),
    }
}
