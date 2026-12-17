# I0 daily version review

> **Doc type:** Living reference — local trial complete. Last reviewed: 2026-12-17.

[BUILD-01 and BUILD-04](plan/03-security-and-deployment.md#8-version-and-supply-chain-policy) ·
[CI](i0-ci.md) · [Dependency review](i0.md#dependency-review)

## Operation

[Review Depot versions](../.github/workflows/versions.yml) requests a daily run at 04:37 UTC
and accepts [manual runs](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch)
without inputs. Both require the original repository and `refs/heads/main`.
[Schedules](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule)
use the default branch and can be delayed. Confirm that a daily result exists and rerun a
missed check manually. A missing result leaves the review open.

The job grants only read access to repository contents. The pinned checkout discards its
credentials. The PowerShell step reads the checked-out pins and requests public HTTPS
metadata anonymously. It follows no redirects. Each response has a 15-second timeout,
a [4 MiB buffer limit](https://learn.microsoft.com/en-us/dotnet/api/system.net.http.httpclient.maxresponsecontentbuffersize?view=net-10.0)
and a [JSON depth limit](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/convertfrom-json?view=powershell-7.6)
of 20 where applicable. No project code runs, no package or image is installed and no
repository changes, pull requests or issues are created.

Read the [job summary](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-commands#adding-a-job-summary)
for discrepancies. A change, unavailable source, [API rate limit](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)
or incomplete check fails the job. Inspect the upstream release notes, provenance, licences,
native code, advisories and compatibility before updating a pin. Repeat the affected checks
and document any owner-approved exception with its expiry and retest.

## Local evidence

On 17 December 2026 the embedded PowerShell step ran locally with PowerShell 7.6.9
against the following primary sources. The trial used the actual SHA-256 checkout.

- The [stable Rust channel](https://static.rust-lang.org/dist/channel-rust-stable.toml)
  matched 1.100.1. Stable 1.101 ends [ADR-0004](adr/0004-i0-toolchain.md) and requires
  a minimum compiler review. The exception also expires at the end of I0.
- The [crates.io sparse index](https://doc.rust-lang.org/cargo/reference/registry-index.html)
  confirmed all 28 locked registry versions and checksums, including transitive packages.
  Only validated crates.io names from [Cargo.lock](../Cargo.lock) enter the request paths.
  Local Depot packages stay private. The highest stable, non-yanked version matched 27 pins.
  The remaining [gallery exception](i0.md#dependency-review) permits fluent-langneg 0.13.1
  under fluent-bundle 0.16.0 while upstream is 0.14.2. A newer 0.13 release, changed
  upstream version or extra consumer requires review. Remove the exception by the end of I0.
- The [GitHub release API](https://docs.github.com/en/rest/releases/releases#get-the-latest-release)
  and [Git reference](https://docs.github.com/en/rest/git/refs#get-a-reference) confirmed
  actions/checkout v7.0.1 at `3d3c42e5aac5ba805825da76410c181273ba90b1` in both workflows.
  The [four CI assets](i0-ci.md#verified-inputs) matched by release, filename and SHA-256.
  The [native-code register](i0.md#native-code-register) matched the upstream versions of
  [OpenSSL 4.1.1](https://github.com/openssl/openssl/releases/tag/openssl-4.1.1) and
  [libjxl 0.13.0](https://github.com/libjxl/libjxl/releases/tag/v0.13.0).
- [Docker Engine 29.10.2](https://github.com/moby/moby/releases/tag/docker-v29.10.2)
  matched the reference. Review the [hosted compatibility exception](i0-ci.md#hosted-evidence)
  separately when the runner moves off 28.0.4 or I0 ends. The job never accesses Docker.
  Docker Hub reported the [pinned PostgreSQL index](../crates/postgres-check/postgres-image.txt)
  for both [19.0-trixie](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/19.0-trixie)
  and [latest](https://hub.docker.com/v2/namespaces/library/repositories/postgres/tags/latest)
  with Linux amd64 and arm64 available. The floating tag is used only for comparison.

Twenty temporary offline cases passed with synthetic metadata. Two covered current pins
and an additional public crate. Eighteen required failure, including changed digests,
a yanked transitive package, a newer compatible Fluent release, an extra consumer,
an expired compiler exception, a changed Action target, missing arm64 and unavailable data.

## Outstanding evidence

Confirm scheduled and manual execution after the workflow reaches main. Keep the checks
aligned with the generated lockfile layout, CI asset format and Action inventory. Recheck
native package revisions and signatures, runner changes, Podman, new image bases and
per-platform digests separately. Repeat the review at every release cut, including
pre-releases, against the exact release commit. Release gates, advisory checks and
the end of I0 require separate verification.
