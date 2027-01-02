# Web assets for Spurwerk Depot

The gallery exports one copy of each required file per directory.
[Depot ADR-0007](../../../docs/adr/0007-flieder-web.md) and
[Spurwerk’s source register](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/06-licence-analysis.md#7-register-of-cleared-sources)
govern reuse. Files and embedded font metadata checked on 30 December 2026.
On 31 December 2026 we checked the 0.11.3 table paper token and the unchanged fonts.

On 2 January 2027 we checked the neutral feedback tokens and paired styles against 0.12.0.

## CSS and icons

Use [Flieder 0.12.0](https://github.com/greluc/flieder/tree/v0.12.0)
at `20b60ff2c46bb496c7b4cbdf5cf09fc5e867ece67543cbb4d73e5ed2a790defc`.
The [MIT licence](LICENSE-Flieder.txt) covers the four CSS files.
[Spacing](layout.css) and [print styles](publication.css) come from
`documents/site` at the same revision. Apply the publication rules only
in print. The illustrative article layout is separate.
[Tokens](tokens-radio.css) use [the exported CSS](https://github.com/greluc/flieder/blob/v0.12.0/web/tokens-radio.css)
with the SPDX header. Set `data-flieder-forced-colors="system-screen"`
and `data-flieder-page="a4"` on the root. The device palette applies to
System on screen. Light print uses white paper. Allow browser overrides.
[Components](flieder.css) use
[the web rules](https://github.com/greluc/flieder/blob/v0.12.0/web/flieder.css)
with local font paths and System focus colours. The [adapter](../src/theme.css)
owns the input rules, effective control sizes and Dimmed.
Start at Comfortable. Use Touch on confirmed touch-only devices and as the
hybrid default. Honour explicit desktop choices on mixed devices. Keep the
[isolated browser trial](../../../docs/i0-bindings.md) separate from the static export.
Keep values out of the [page layout](../src/controls.css).

[Tabler Outline 3.63.0](https://github.com/tabler/tabler-icons/releases/tag/v3.63.0)
supplies [alert-circle](alert-circle.svg) under its [MIT licence](LICENSE-Tabler.txt).
On 1 January 2027 the upstream [icon](https://github.com/tabler/tabler-icons/blob/494c26da296605baa5758c1d825faef6f49392ab/icons/outline/alert-circle.svg)
and licence matched the [cleared 3.56.0 files](https://github.com/tabler/tabler-icons/tree/bad6a483b1a7293061f2c9990fb4d5feb95025f2)
after normalising line endings. Preserve the SVG namespace for
[standalone validation](../../../docs/i0-web-design.md#offline-markup-validation).
The error message carries the meaning. The inline icon is hidden from assistive
technology. The gallery ships both notices beside the stylesheet.

## Local typography

[Flieder’s Noto Sans](https://github.com/greluc/flieder/blob/v0.12.0/crates/flieder-egui/assets/noto-sans/README.md)
matches [Spurwerk’s copies](https://github.com/Spurwerk-HQ/Spurwerk/tree/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/theme/fonts)
byte for byte. Keep the unmodified files and [OFL 1.1](OFL.txt) together.
The releases are [Noto Sans 2.015](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015)
and [Noto Sans Mono 2.014](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSansMono-v2.014).

| File | SHA-256 |
| --- | --- |
| [Noto Sans Regular](NotoSans-Regular.ttf) | `478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823` |
| [Noto Sans SemiBold](NotoSans-SemiBold.ttf) | `a4e91fd530ac2b4ef5367240144ff37d7d65d66cf76f2e9a2187b93c676f92d0` |
| [Noto Sans Mono Regular](NotoSansMono-Regular.ttf) | `65b5e2b2c4a1fba9ae8be1f026cb35b03dcb8886d9b2a4147054fde12f7e767d` |
