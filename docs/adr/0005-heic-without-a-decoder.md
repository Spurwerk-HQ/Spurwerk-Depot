# Depot ADR-0005 — HEIC originals in builds without an HEVC decoder

> **Doc type:** Decision record — accepted. Last reviewed: 2026-12-21.

- **Status** — Accepted by @greluc on 21 December 2026. Amends the preview
  requirement in [owner decision 9](README.md#owner-review) for HEIC only.
- **Related** — MED-01–05, SYNC-09, T06, T08 and [Spurwerk ADR-0051](https://github.com/Spurwerk-HQ/Spurwerk/blob/5e4045c7111c81db66d409c263955a3baf93cc1ca3c69dda595b947f2a029287/docs/adr/0051-heic-photos-kept-without-a-decoder-in-releases.md).

## Context

A phone photo can enter Depot directly or through the Collection. Spurwerk
accepts HEIC in every build and its releases omit HEVC decoding. Depot needs
to preserve a valid photo even when it cannot produce a preview. The
[isolated decoder trial](../i0-heif.md) gives no permission to ship a codec.

## Decision

Keep the original bytes, version, digest and attachment restrictions. For
an inspected HEIC photo in a Depot build without an HEVC decoder, show an
accessible text placeholder that identifies the format and explains that
the original is retained without a preview. Skip the decode job. Never send
the original as a thumbnail or to a conversion service.

Require bounded content inspection, size and dimension checks, quota,
authorisation and explicit confirmation as usual. Reject a malformed or
unverified container. Apply the exception only to the absence of the decoder
in the build. A failed worker, invalid image or exceeded limit keeps its
own error. AVIF and the other formats still require previews.

## Consequences

The [preview decision](../../crates/preview-policy/src/photo_format.rs)
is independent of the [exchange rules](../plan/02-spurwerk-interface.md#checks-against-the-approved-design).
An authorised HEIC photo up to 20 MiB can travel in either direction.
Spurwerk can strip metadata in its own copy without replacing the Depot
original. A larger photo can stay local within the configured upload limits.

Test both build profiles in I3. Verify bounded HEIF inspection without
decoding, accessibility, retrieval and unchanged hashes after restore.
Require the separate rights, isolation and coverage review before shipping
a decoder. This decision does not select a library or authorise distribution.

## Alternatives

Rejecting HEIC would exclude otherwise valid phone photos. Converting to
JPEG would still require decoding. Passing the original to the browser
for an automatic preview could expose restricted metadata.
