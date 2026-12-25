# I0 recovery of a synthetic JPEG without Depot

> **Doc type:** Living reference — native isolated process recovery verified. Last reviewed: 2026-12-17.

The [JPEG workflow](../.github/workflows/jpeg-study.yml) extends the
[native trial](i0-jxl.md#native-ci-trial) with a separate recovery image.
The [study](plan/04-roadmap.md#reversible-jpeg-storage-study) permits only
synthetic inputs. This test uses the JPEG with an embedded thumbnail, orientation
and XMP at effort 9. It leaves the eight-file storage and timing reports unchanged.

## Recovery procedure

1. Run `/probe --thumbnail-original` to generate the original and
   `/probe --thumbnail-backup` in another container to create the JPEG XL candidate.
   Both [operations](../crates/jxl-check/src/request.rs) accept no file arguments.
   Capture each binary stream separately using
   [PowerShell 7.4 or later](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.core/about/about_redirection?view=powershell-7.6).
   Keep diagnostics separate from the bytes and check each exit status.
2. The [encoder trial](../crates/jxl-check/src/codec.rs) reconstructs the original
   twice. Only a byte-exact candidate that saves space after the modelled 33 bytes
   of overhead passes the [accounting check](../crates/jxl-check/src/report.rs).
   Remove the first image before importing the recovery image.
3. Check the original JPEG against the 1,896-byte reference and SHA-256
   `d3fd727eb0eea52d208557f4b979ef320ef7fdd23574b47b371682f9ffb81489`.
   Calculate a separate SHA-256 for the candidate before copying it. Check the
   628-byte backup against that digest before decoding. Keep both digests and the
   reference JPEG outside the recovery image.
4. Import only the [verified decoder](i0-jxl.md#verified-inputs) and the read-only
   `/backup.jxl`. Apply the same non-root identity, limits, read-only filesystem,
   dropped capabilities and network isolation as in the
   [pilot](i0-jxl.md#reproducing-the-pilot). The decoder has no access to the probe,
   encoder, original or a Depot process. Use the following
   [libjxl 0.13.0 invocation](https://github.com/libjxl/libjxl/blob/v0.13.0/tools/djxl_main.cc)
   to require JPEG reconstruction and stream the output to the host.

   ```text
   /djxl --reconstruct_jpeg --num_threads=0 --output_format=jpg /backup.jxl -
   ```

5. Remove the recovery image on success or failure. Require the original length,
   SHA-256 and exact bytes. For both the backup and recovered output, require the
   same checks on existence, length and digest to reject an absent file, a copy
   missing its final byte and a copy with one bit flipped in its final byte.
   Keep the intact files unchanged. Never pass a damaged copy to the decoder.

## Evidence and limits

On 17 December 2026 the locked Windows debug trial generated the reference digest
above. The [Rust tests](../crates/jxl-check/src/tests.rs) check the fixed operations,
metadata markers and refusal of mismatched, empty or uneconomic candidates. Local
PowerShell tests used placeholder bytes for the candidate.

The [native jobs at 0a040c4](https://github.com/Spurwerk-HQ/Spurwerk-Depot/actions/runs/50078926292)
each recovered the exact 1,896-byte reference from a 628-byte backup. On both amd64
and arm64 the candidate had SHA-256
`51b5dd1c61424aef6263a2eb2aff1996ce99530629410e70a557aa8645f78b04`.
Both outputs matched the original digest and all 1,896 bytes. Both jobs rejected
three damaged or missing copies per representation. Require the candidate digest
above for this specific fixture, codec version and effort on subsequent runs.
Review any changed bytes before updating that expectation.

The digest comparison tests accidental corruption against separate trusted values.
It does not authenticate a backup. Both stages above use the same decoder version.
A [separate recovery check](i0-independent-jxl.md) uses a second implementation
with the same backup. An encrypted [service backup](plan/03-security-and-deployment.md)
and an independent host restore still require separate evidence. Keep immutable
originals under [ADR-0001](adr/0001-service-and-storage.md).
