# Web assets for Spurwerk Depot

The gallery exports one copy of each required file per directory.
[Depot ADR-0007](../../../docs/adr/0007-flieder-web.md) and
[Spurwerk’s source register](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/06-licence-analysis.md#7-register-of-cleared-sources)
govern reuse. Files and embedded font metadata checked on 29 December 2026.

## CSS and icons

Use [Flieder 0.4.1](https://github.com/greluc/flieder/tree/v0.4.1)
at `0382b23e74a6cb5af9b30950c712d986fe7099ca7c7da97d6fa7875dc40384e2`.
On 29 December 2026 a Git comparison with the [0.3.0 baseline](https://github.com/greluc/flieder/tree/v0.3.0)
of ADR-0007 confirmed identical contents in `web`, `brand`, `tokens`, `icons`
and `crates/flieder-egui/assets`. The two upstream licence files also match.
Keep [mapping 3](../../../docs/i0-web-design.md#scope-and-baseline) and its local CSS adaptations.
The [MIT licence](LICENSE-Flieder.txt) covers the two CSS files.
[Tokens](tokens-radio.css) adapt [the exported CSS](https://github.com/greluc/flieder/blob/v0.4.1/web/tokens-radio.css)
to the System screen setting and four independent print palettes. The
device palette applies to screens only. Light print uses the white panel as
its page surface. Keep browser overrides enabled in all media.
[Components](flieder.css) use
[the web rules](https://github.com/greluc/flieder/blob/v0.4.1/web/flieder.css)
with local font paths and System focus colours. The [adapter](../src/theme.css)
owns the input rules, effective control sizes, print orientation and Dimmed.
Keep hybrid and unknown inputs at Touch, including explicit smaller preferences.
Keep values out of the [page layout](../src/controls.css).

[Tabler Outline 3.63.0](https://github.com/tabler/tabler-icons/releases/tag/v3.63.0)
supplies [alert-circle](alert-circle.svg) under its [MIT licence](LICENSE-Tabler.txt).
The error message carries the meaning. The inline icon is hidden from assistive
technology. The gallery ships both notices beside the stylesheet.

## Local typography

[Flieder’s Noto Sans](https://github.com/greluc/flieder/blob/v0.4.1/crates/flieder-egui/assets/noto-sans/README.md)
matches [Spurwerk’s copies](https://github.com/Spurwerk-HQ/Spurwerk/tree/76d7ee0c846f3b031c46842e170895b43bdc1b98017865153421b5810939a0fa/crates/theme/fonts)
byte for byte. Keep the unmodified files and [OFL 1.1](OFL.txt) together.
The releases are [Noto Sans 2.015](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSans-v2.015)
and [Noto Sans Mono 2.014](https://github.com/notofonts/latin-greek-cyrillic/releases/tag/NotoSansMono-v2.014).

| File | SHA-256 |
| --- | --- |
| [Noto Sans Regular](NotoSans-Regular.ttf) | `478c558ea716033cd60c03438f628dfa75694dcf6b5f6d505a2f05fd2b4f3823` |
| [Noto Sans SemiBold](NotoSans-SemiBold.ttf) | `a4e91fd530ac2b4ef5367240144ff37d7d65d66cf76f2e9a2187b93c676f92d0` |
| [Noto Sans Mono Regular](NotoSansMono-Regular.ttf) | `65b5e2b2c4a1fba9ae8be1f026cb35b03dcb8886d9b2a4147054fde12f7e767d` |
