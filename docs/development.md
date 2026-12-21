# Development rules for Spurwerk Depot

> **Doc type:** Living reference — binding. Last reviewed: 2026-12-21.

[Planning index](README.md) · [Agent instructions](../AGENTS.md) · [Decision register](adr/README.md)

Apply the current [Spurwerk development rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/AGENTS.md)
to Depot. This mapping was checked against [Spurwerk main at d3ca615](https://github.com/Spurwerk-HQ/Spurwerk/tree/d3ca61534b654fcbe91587314f0633654b4917519ab991ca396d1d51c5bc8c18)
on 17 December 2026. Recheck the relevant rules when the baseline changes. Keep shared rules
in Spurwerk and record how Depot meets them here. The approved Depot architecture and the
[release conditions](plan/04-roadmap.md) govern Depot's implementation.

| Shared concern | Application in Depot |
|---|---|
| Modular Rust components | Web service and isolated preview worker, with PostgreSQL storage and typed domain rules. See [Depot ADR-0001](adr/0001-service-and-storage.md). |
| UI and accessibility | Serve semantic HTML, use the design system and test the browser accessibility tree. Desktop windowing, GPU and AccessKit dependencies stay in Spurwerk. |
| Local ownership and privacy | The operator controls the server. Depot owns accounts and inventory rights. Keep optional identity providers and database connections within the approved data flows. See [Depot ADR-0002](adr/0002-accounts-and-trust.md). |
| Persistence | Apply migration, backup and recovery checks to PostgreSQL, originals and configuration. The desktop Collection and Project file formats remain Spurwerk's responsibility. |
| Cross-product behaviour | Use the released contract and synthetic inventories. Spurwerk owns the adapter, operating runtime, hardware and emergency-stop paths. See [Depot ADR-0003](adr/0003-spurwerk-exchange.md). |
| Build targets | Test the supported Linux containers, browsers and WebAssembly modules. Leave desktop installers, native desktop feature sets and hardware builds in the main repository. |

## Reviewing best practices

At I0 review every language, development environment and tool in the tree and plan. Include
Rust and Cargo, HTML, CSS, generated JavaScript bindings, WebAssembly, SQL, container engines,
editors, documentation, configuration, CI, packaging and releases. Distinguish candidates
from tools in use. Repeat the relevant research before first use and when versions, upstream
guidance or workflows change.

1. Read the upstream documentation, specifications and release notes. Record the source,
   applicable version or edition, date checked and any missing evidence.
2. Compare with Depot's requirements and decisions. Present each new recommendation to
   @greluc with its repository scope, benefit, cost, risks and proposed verification.
3. Keep the current rules until @greluc explicitly approves the practice for Depot. Record
   the agreed scope and update the applicable documentation and checks together. Preserve
   separate approvals for implementation, dependencies, data flows and publication.

### I0 offline wagon adapter

Approved by @greluc on 21 December 2026 for I0 only. The Node scripts in
[`crates/gallery/tests/wagon`](../crates/gallery/tests/wagon/launch.cjs) are a
[Windows-only Playwright test fixture](i0-wagon-test.md#test-boundary).
Use only the approved versions in the [native register](i0.md#native-code-register).
No script runs in the page. No installation, application dependency, listener,
CI execution or distribution is allowed by this exception. Application and
build code remain Rust. Review the exception before any change of scope.

## Rust and architecture

Read the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html) at source
before Rust work. Apply its general rules with the exclusions and approval process in
[AGENTS.md](../AGENTS.md). Use rustfmt. Keep source lines within 100 columns and files below
about 400 lines. Split by responsibility earlier where appropriate.

### Toolchain and lints

- Use edition 2024 and stable features only. Apply the [I0 exception](adr/0004-i0-toolchain.md)
  to the 1.101 minimum (Spurwerk O-76). Recheck [stable releases](https://blog.rust-lang.org/releases/)
  before each toolchain change. Update `rust-version` and `rust-toolchain.toml` together
  when the exception expires. No nightly or bootstrap override. Resolve versions under [BUILD-01 to BUILD-04](plan/03-security-and-deployment.md).
- Adopt the full rustc, rustdoc and Clippy list from
  [Spurwerk architecture §12](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/04-architecture.md#12-build-and-ci-from-m0).
  Declare it once in `[workspace.lints]`. Every member opts in with `workspace = true`
  under `[lints]`. Forbid `unsafe_code`. Set the other listed lints to warn, with Clippy
  `pedantic` at priority -1. Deny warnings in local checks and CI, including rustdoc.
  Check renamed and removed lints when changing the toolchain and update them in the same change.
- Prefer a narrow `#[expect(..., reason = "...")]` at the affected item. Any necessary
  `#[allow]` also carries its reason. Never relax a workspace gate to pass a build. Permit
  unwrap, expect, panic and indexing only in tests via the four test settings in §12.
- In I0 verify the configuration against [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html),
  [Clippy](https://doc.rust-lang.org/clippy/lint_configuration.html) and
  [rustdoc](https://doc.rust-lang.org/rustdoc/lints.html) for the chosen compiler.

### Domain and API boundaries

Keep each change maintainable. Introduce no technical debt. Reject duplicated business rules,
dead code, hidden coupling and temporary workarounds. Complete any necessary refactoring
with its tests before relying on it. If that exceeds the scope, raise it with @greluc first.
Report unrelated existing debt separately and propose a follow-up.

- Use small modules and explicit constructors. Avoid an ORM, dependency-injection container,
  global service registry and heavyweight frameworks. Keep one authoritative model for an
  article, physical object, lot or placement. The website and inventory API share use cases.
- Use newtypes for identities, units and addresses. Represent stock quantities and monetary
  amounts exactly, with units and currencies. Keep measured geometry in `f64` where computation
  requires floating point. Distinguish unknown, inapplicable, omitted and explicitly cleared
  values. Use enums for outcomes and modes. Avoid boolean control parameters in public APIs.
- Use `Option` for valid absence and `Result` with typed error enums in libraries. Follow the
  main project's `thiserror` convention and confine `anyhow` to binary boundaries, subject to
  dependency checks. Handle each variant explicitly. Mark extensible cross-crate enums
  `#[non_exhaustive]`. No production panics, unchecked indexing, ignored errors, magic
  numbers, needless clones, casts or allocations.
- Apply [Spurwerk §3.1](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/04-architecture.md)
  and the [module rules in §2.2](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/07-modularity-and-extensibility.md).
  Declare each crate's layer and kind under `[package.metadata.spwk]`. Check the graph with
  `cargo metadata`. Reject missing or unknown metadata, cycles, upward dependencies and direct
  dependencies between implementations. Only application entry points and test support select
  concrete implementations. Pass them to consumers through narrow ports and run their shared
  contract tests.
- Keep layers 0–2 (foundation, domain and engines) independent of UI, file systems, networks,
  processes, environment, FFI and async runtimes. Supply time through a `Clock`. Build these
  layers for `wasm32-unknown-unknown`. Keep SQL rows, HTTP and JSON representations, decoder
  internals and browser types inside their adapters. Export only `api` and, where needed,
  `api::model`. Keep implementation details crate-private.
- Only each executable's entry point creates runtimes, threads and pools. Use bounded
  message passing, cancellation and backpressure. Keep blocking operations off interactive
  paths. No mutable global state, thread-local state or shared application state behind a
  global lock. Keep database transactions in the web service. Pass a bounded job to the
  worker through the isolated staging area defined in [§7](plan/03-security-and-deployment.md).

### Documentation in code

Every Rust file starts with the two lines below, then a blank line before crate or module
documentation. Apply [Spurwerk ADR-0004 rule 8](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/adr/0004-licence-and-third-party-data.md)
to adopted code, retaining the original notices and required licence expression.

```rust
// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors
```

Document the crate's purpose with `//!` and every public item with rustdoc. State behaviour,
invariants and relevant failure contracts such as `# Errors`. Technical comments explain a
non-obvious constraint, unit, protocol detail or algorithm. Keep them short and current.
Leave history to commits and decisions to ADRs. No commented-out code, redundant narration,
TODO or FIXME markers. Preserve licence headers, directives, template markers and live syntax.

## Dependencies and trust

Apply [§§6–8](plan/03-security-and-deployment.md) at selection, update and release.
The dated feasibility table lists candidates. It grants no dependency approval.

- On 20 December 2026 @greluc authorised crate downloads for tests and prototypes
  without individual approval. Fetch direct and transitive crate archives from crates.io
  and inspect their sources without asking. This includes `cargo fetch --locked` for
  an existing lock file. Fetching a crate does not run its build script or approve
  native execution, a version exception or inclusion in a release.
- Use stable crates.io releases and committed lock files. No Git sources, alternative
  registries, yanked versions or wildcards. Use `--locked` for builds and tests. Verify
  direct and transitive versions against the registry and upstream repositories. Record
  licences, features, build scripts, unsafe boundaries and network behaviour. Gate licences,
  sources, bans and advisories with `cargo-deny`. Keep the tool set minimal under Spurwerk
  O-12. Exceptions need a reason, owner approval, an expiry and a retest.
- Before adopting native code, obtain @greluc's approval for Depot and record the component,
  version, licence, purpose, build behaviour, linkage, affected targets and review in the
  native-code register. Include native test tools, assembler, `-sys` crates and build scripts
  that compile or download code. Review the TLS provider, codecs and any native database
  client separately. A Spurwerk approval alone does not clear a Depot dependency.
- Use only material permitted by the [source register and licence rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/plan/06-licence-analysis.md).
  Verify licences in the source files before reuse, retain attribution and name the origin
  in the commit. No GPL-2.0-only or GPL-3.0-only imports, third-party catalogue dumps,
  protected diagrams, standards text or manufacturer photos in the repository. Keep private
  user uploads separate from shipped data. Follow Spurwerk's research exclusions.
- Get owner approval and update the data-flow inventory before storing new user data,
  adding a destination, transmitting a new data category or introducing a dependency
  that connects independently. Include OIDC, certificate verification, PostgreSQL, reverse
  proxies and Spurwerk. Deny access by default.
  Check inventory, principal, object and field permissions on every read and write, including
  exports, previews and change feeds. No telemetry, automatic updates, embedded third-party
  content or network access from the preview worker.
- Review each new parser and network service in its delivery milestone. Use the owner's
  checklist and a separate agent session without the implementation context. Record the
  review under `docs/security-reviews/` once reviews begin. Keep vulnerabilities private
  until fixed. The final I5 review also covers recovery, signing and deployment.

## Tests and delivery

The following checks are requirements for I0 and later implementation. See the
[I0 evidence register](i0.md) for what has actually been exercised.

### Per change

1. Start domain and engine changes with a failing behaviour test. Start a bug fix with a
   regression test. Use synthetic data. Include property tests for quantities, placement,
   costs and idempotent retries, plus snapshots for parsers and exports. Exercise conflicting
   transactions on PostgreSQL and check each adapter against its contract.
2. Bound every parser of untrusted data by input and decoded size, count, nesting and time.
   Cover uploads, archives, labels, imports, backups and network messages. Never use an
   archive path directly. Add a fuzz target with each parser. Follow
   [Spurwerk ADR-0018](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/adr/0018-fuzzing-with-cargo-fuzz-on-stable.md)
   with a separate locked fuzz workspace on stable Linux x86-64, subject to native-tool
   approval. Build all targets on parser or fuzz changes, run affected targets for 60 seconds
   each and run all targets daily for 3,600 seconds each. Block on failures. Protect daily
   crash artefacts and add a minimised, safe regression case with each fix.
3. Version persistent data and test forward migrations from every released version. Cover
   each new stored part in backup, restore, update and removal tests. Validate written formats
   against their registered editions. Keep public specifications, schemas, compatibility
   tests and migrations together. Use `MIT OR Apache-2.0` for public specifications and
   schemas under Spurwerk ADR-0004 rule 12. Never edit a frozen released version. The
   [shared contract](plan/02-spurwerk-interface.md) stays in Spurwerk.
4. Start with the design system and semantic tokens. Include new controls in the web gallery.
   Test keyboard, names, roles, state, focus, contrast and non-colour cues. Use Fluent with
   typed message IDs, complete `en-GB` messages and translator comments explaining context
   and variables. Update `de-DE` in the same commit. Change the ID when the meaning changes.
   Never concatenate translated sentence fragments. Keep the English and German guides
   current with the workflow. Test camera-free entry and loss of the scanner.
5. Update the [acceptance matrix](plan/04-roadmap.md) and report which checks ran and which
   remain untested. A feature must meet its linked acceptance criteria on its target platform.

### Development environments and CI

The owner approved these practices on 17 December 2026. The linked upstream guidance was
checked on that date. Introduce the CI checks at I0.

- **Rust and Cargo.** When the pinned compiler is newer than the declared
  [minimum Rust version](https://doc.rust-lang.org/cargo/reference/rust-version.html),
  run a separate CI build on that minimum for changes to Rust code, the toolchain,
  manifests or dependencies. Use the same committed lock file and `--locked`. A failure
  requires investigation before merging. Changes to the minimum need owner approval.
- **Editors and IDEs.** Keep editor choice open. Match the [project toolchain](https://rust-lang.github.io/rustup/overrides.html)
  and CI Cargo options for the active target and features, including locked resolution.
  Review unfamiliar checkouts before allowing automatic tasks, build scripts or procedural
  macros to execute. Use the editor's [workspace trust controls](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust)
  where available.
- **GitHub Actions.** Set `persist-credentials: false` for [checkout](https://github.com/actions/checkout)
  in verification jobs. Keep privileged jobs separate from untrusted builds. Never execute
  unreviewed PR code, scripts or artefacts in a privileged context, including
  [pull_request_target and workflow_run](https://docs.github.com/en/actions/reference/security/secure-use).
- **PowerShell 7.** In multi-step checks and release scripts inspect
  [`$LASTEXITCODE`](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_error_handling?view=powershell-7.6)
  immediately after each native process. Handle expected non-zero results explicitly.
  Stop on any unexpected failure before running dependent steps or publishing.
- **Build variants.** Build and test the web service and preview worker in
  [separate Cargo invocations](https://doc.rust-lang.org/cargo/reference/resolver.html#features).
  A combined build can hide missing feature declarations and unintended dependencies.
- **Localisation.** Exercise [Fluent selectors](https://projectfluent.org/fluent/guide/selectors.html)
  in `en-GB` and `de-DE`. Test plurals, decimal separators, units, dates and money where
  applicable. Switch languages and check that all stored values remain identical.
- **Markdown and YAML.** On relevant changes check internal links and
  [section anchors](https://docs.github.com/en/get-started/writing-on-github/getting-started-with-writing-and-formatting-on-github/basic-writing-and-formatting-syntax#section-links),
  including links to moved or renamed targets. Parse any issue forms and check their fields,
  IDs, labels and options against [GitHub's form schema](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-githubs-form-schema).
  Run these checks locally and in CI once available. Keep automated link checks offline.
- **Forced colours.** Test the Depot web interface with the operating system's
  [forced colours](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@media/forced-colors)
  enabled. Navigate by keyboard. Confirm focus, controls, status and errors remain visible
  without custom colours or shadows.

### Build and release checks

- Use Cargo and the `cargo xtask check` entry point for local and CI checks. Include
  formatting, workspace Clippy, rustdoc, tests, architecture, dependency policy, SPDX headers,
  localisation, design tokens and changelog fragments. Build browser modules separately.
  Exercise Docker and rootless Podman on Linux amd64 and arm64 for both database profiles,
  plus the browser and assistive technology matrix of UI-05.
- Verify SHA-256 support across all Git tools. Use fixed hosted runner labels, minimal
  permissions, Actions and reusable workflows pinned by full commit ID and images pinned by
  verified digest. No secrets in untrusted jobs. Check DCO and the central CLA roster,
  secret scanning with gitleaks and GitHub, and workflow linting with actionlint and zizmor.
  Leave repository settings and secret configuration to the owner.
- Review updates daily from I0. Rebuild independently without shared caches or artefacts.
  Check bit-for-bit reproducibility, the CycloneDX SBOM and Cosign artefact signatures.
  Require the additional ML-DSA signature for the stable Depot release manifest. Check
  offline verification, upgrades and recovery under [T11 and T12](plan/04-roadmap.md).
  Only @greluc creates release tags. Do not publish from an unsigned tag.

## Contributions

Follow the [Spurwerk contribution process](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md)
and [organisation CLA](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CLA.md). Use the
[central signature roster](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/cla-signatures.md).
Check the intended repository before any external write.

Commit regularly as each small, self-contained feature, fix, refactoring or documentation
change passes its checks. Keep each commit buildable, reviewable and independently reversible.
Include the tests and documentation. Split larger features into usable increments.

- Keep PRs small and focused. Use Conventional Commits with a crate, document area or `deps`
  scope, a lower-case imperative summary without a final full stop, the reason and relevant
  Depot IDs. Use signed commits with the author's DCO sign-off and the required agent trailer.
- Update affected documents in the same commit. For user-visible changes add a fragment under
  `changelog.d/` using the [shared fragment format](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/changelog.d/README.md)
  with Depot requirement IDs. Generate the changelog at release time.
- Keep the [PR description](https://docs.github.com/en/pull-requests/concepts/helping-others-review-your-changes)
  current throughout review. Compare it with the diff against the target branch on each
  material change, after each push and when checks finish. Include review fixes. Update scope,
  reason, issue, requirements, decisions, risks, remaining work and check results. Identify
  pending or skipped checks and remove obsolete claims.
- Before an authorised edit, read the live text again and preserve other contributors' updates.
  Use [`gh pr edit --body-file`](https://cli.github.com/manual/gh_pr_edit) for CLI edits.
  Without publication approval, prepare the revised text locally and report the pending update.
- Assign PRs to @greluc and use only existing labels with approval. Preserve commits through
  merge or rebase merges. Do not squash.
