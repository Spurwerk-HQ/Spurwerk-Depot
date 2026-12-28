# PostgreSQL image notices

> **Doc type:** Living reference — I0 provenance evidence. Last reviewed: 2026-12-28.

[Deployment checks](i0-containers.md#outstanding-deployment-checks) · [Offline plan](i0-offline.md)

## Scope and result

On 28 December 2026 the [pinned PostgreSQL 19.0 image](../crates/postgres-check/postgres-image.txt)
contained a readable copyright file for each of the 148 installed Debian
packages on each reviewed Linux architecture. Of these, 145 had direct
files. The other three resolved within the same image. All 148 notice
hashes matched across architectures. Only the installed version of
`grep` differed (`3.11-4` on amd64 and `3.11-4+b1` on arm64).

The [index-only refresh](i0-containers.md#index-only-refreshes) preserved
the [platform manifests](i0-containers.md#postgresql-base-refresh-on-20-december-2026).
The earlier comparison included Debian source entries. This count uses
only installed binary packages. The [PostgreSQL licence](https://www.postgresql.org/about/licence/)
alone cannot establish the terms of every component. Keep redistribution
on hold until the remaining review below is complete.

## Reproduction

Use an isolated task directory. The amd64 input was a local
[Docker archive](https://docs.docker.com/reference/cli/docker/image/save/)
for the pinned image and platform. The arm64 input came directly from
the [registry](https://docs.docker.com/reference/api/registry/latest/).
No registry upload, container invocation or extraction of layer paths
is required for this check.

1. Match the raw manifest SHA-256 to the reviewed platform pin. Check the
   configuration and all 12 ordered compressed layers against the sizes
   and SHA-256 values in that manifest. Confirm the OS and architecture.
2. Stream each layer in order. Apply replacements before interpreting the
   final files. Stop for review on a whiteout affecting a selected path,
   unexpected link or missing data. Read `var/lib/dpkg/status` and use the
   `Package` and `Version` fields of records with status `install ok installed`.
3. Resolve `usr/share/doc/<package>/copyright`. For `libgcc-s1` and
   `libstdc++6` the directory link points to `gcc-14-base`. For
   `libncursesw6` it points to `libtinfo6`. Require a non-empty file
   for every package. Hash the original file bytes.
4. Sort by package name in ordinal order. Write one row per package with
   four tab-separated columns in this order — package name, exact version,
   resolved documentation directory name and lower-case SHA-256 of the
   notice. Use UTF-8 without a BOM, no header and one LF after every row.

| Linux | Manifest pin | SHA-256 of the 148 rows |
|---|---|---|
| amd64 | [Manifest](../crates/postgres-check/postgres-amd64.sha256) | `55695921da9f832a69e2fa787a55e2ac8afe8d3fabe803c8475610fe7b990c9c` |
| arm64 | [Manifest](../crates/postgres-check/postgres-arm64.sha256) | `be8a78211e5a4ced6f5901cb1208158fe2a3f2ec3e3b438ee91808f959a804d3` |

The Debian metadata page for the `shadow` update remained unavailable.
The actual files in the two images provided the following evidence.

| Packages | Version | Bytes per notice | SHA-256 in both images |
|---|---|---:|---|
| `login.defs`, `passwd` | `1:4.17.5-0+deb13u1` | 5,869 | `305494b6f5f6bb65ead9160077d4fdf45ccdf06de7c958ff96f27a632b8729a3` |
| `postgresql-19`, `postgresql-client-19` | `19.0-2.pgdg13+1` | 15,437 | `1b8c222691a2fdd7cd890b571f2ee199576d6dcb59bd837ef50dba37271fa0bf` |

The first pair names BSD-3-clause, GPL-1 and GPL-2+ in distinct file
sections. The image contains the referenced GPL-1 and GPL-2 texts under
`usr/share/common-licenses`. Review the applicable sections against the
files actually shipped. The server and client notices include separate
terms for embedded components.

## Files outside the package count

Checked the [image recipe](https://github.com/docker-library/postgres/blob/5f4fd2610c1a678ef1bc7ec2962e39f32d895387/19/trixie/Dockerfile)
and its [licence](https://github.com/docker-library/postgres/blob/5f4fd2610c1a678ef1bc7ec2962e39f32d895387/LICENSE).
The two scripts in `usr/local/bin` matched the source files at that revision
on both platforms. The `docker-enforce-initdb.sh` link points to
`docker-ensure-initdb.sh`. The two `gosu` executables matched their respective
[1.20 release assets](https://github.com/tianon/gosu/releases/tag/1.20).

| File | Linux | SHA-256 |
|---|---|---|
| `docker-entrypoint.sh` | Both | `8f8c9ccf8f7040f7d3493f4e0d3c402db9eecc1a32e03cef04da3e429f742c70` |
| `docker-ensure-initdb.sh` | Both | `922ade6b23a312e65023349b36e873752b15ff38ae4c0ae461d74451e104f312` |
| `gosu` | amd64 | `b1892636c281590f34bc63c1118f058cd9de66c4ea463772e3909672d8b302ac` |
| `gosu` | arm64 | `c216cb762520edb5ab0acb21cb9bc4bcc5f1544d365e8952a21514f04ea233ee` |

## Matching Debian packages to SPDX

On 28 December 2026 both [platform inventories](i0-containers.md#postgresql-base-refresh-on-20-december-2026)
were rechecked directly against the registry. Verify the pinned index,
the platform-specific evidence manifest and the SHA-256 of its SPDX 2.3
statement in sequence. All 13 subjects per statement named the same
platform digest, including the `19.0-trixie` tag. The 12 compressed
layers per platform reproduced both [notice hashes](#reproduction).

The 263 package rows per platform comprise a root, 255 Debian rows and
[seven Go rows](#go-components-in-gosu). Compare the Debian rows as follows.

1. For each of the 171 package URLs with an `arch` qualifier, match name,
   version and architecture to the installed control record. Include
   `arch=all`. All 148 installed names were present. Check repeated rows
   before grouping them. The 84 rows without `arch` covered 56 additional
   names. Nine sources also had a binary of the same name.
2. Resolve [Source under Debian Policy 4.7.4.1](https://www.debian.org/doc/debian-policy/ch-controlfields.html#s-f-source).
   Use the installed name when the field is absent and the installed
   version when the source version is omitted. Compare with the decoded
   `upstream` qualifier in each matching package URL, applying the same
   defaults. Preserve literal plus signs in versions.
3. Compare sets of exact `name@version` pairs. Sort unique ASCII lines in
   ordinal order and hash as UTF-8 without a BOM, with one LF per line.

Both platforms yielded the same 97 source pairs with SHA-256
`c4922933aad8aa042d7be7a07189735f4cf5ad1d182e17269831af564b37a685`.
Counting only SPDX package names and versions gives 204 distinct pairs.
It misses source versions carried by `upstream` for `bash`, `libcap2` and
`libtext-charwidth-perl` on both platforms and `grep` on arm64. Including those
qualifiers matched the installed binary and source union exactly.

| Linux | Distinct pairs in the union | SHA-256 |
|---|---:|---|
| amd64 | 207 | `261f3b0d40ae3164efaf927a76929a196a8ba5b906ce46c1cb9973dd385fc367` |
| arm64 | 208 | `ce03e69295270644e951b0cab1750fcfb09f19c3eb11fcaa83aa051ea897ba3f` |

### Notices requiring manual review

For 17 binary packages per platform the [SPDX declared licence](https://spdx.github.io/spdx-spec/v2.3/package-information/)
was `NOASSERTION`. Grouping by source and [installed notice](https://www.debian.org/doc/debian-policy/ch-docs.html#copyright-information)
gave the following twelve groups on both architectures. Each digest
identifies the exact file to review. Keep the scope of each file and its
references when assembling notices. A declared expression on another
package also requires checking against the shipped files.

| Source and version | Installed binaries | Notice SHA-256 |
|---|---|---|
| `debian-archive-keyring@2025.1` | `debian-archive-keyring` | `8f918c0bebd1454a084698a95c09d9a03cec8453dad1fc6eab9e6427da9d33a9` |
| `gcc-14@14.2.0-19` | `gcc-14-base`, `libgcc-s1`, `libstdc++6` | `20390f8a6f3b1e4d7cb45dd8652dabb259bbef688cbad839bcdb0b9ba7252f79` |
| `gnutls28@3.8.9-3+deb13u4` | `libgnutls30t64` | `a07e99815cf1998f1dabbc21fe199460bfa09b85ead0d56b49a32cac3d1791b5` |
| `krb5@1.21.3-5+deb13u2` | `libgssapi-krb5-2`, `libk5crypto3`, `libkrb5-3`, `libkrb5support0` | `936728f4181718f42951b881c1e8f1386bf6b2723c4fbc533c374d6f42c71816` |
| `libgcrypt20@1.11.0-7+deb13u1` | `libgcrypt20` | `4feae258cab1ad4743fb569a77e0b2a5b7a0199520bdbc0a613916291b9aa8a8` |
| `libksba@1.6.7-2` | `libksba8` | `62f4bbaeb37f9e2c0795dd3ea7b1bfcf34fc9fef7a680bd863ee50fae0b4cf12` |
| `libtasn1-6@4.20.0-2+deb13u1` | `libtasn1-6` | `5f9f7b538d221104bdb561ae80fd794ec5f813eb8fd04650293bddcc0f856e7d` |
| `libxcrypt@1:4.4.38-1` | `libcrypt1` | `5a5e7ca0e9f3f9679977e3a3e9ede45ad92885a3297ea78e766979f9866c5a16` |
| `libxslt@1.1.35-1.2+deb13u3` | `libxslt1.1` | `4b82c8dd6e55001a5921bea1d6db20be5c51e5976d892e870324026c23f37b6f` |
| `nss-wrapper@1.1.16-1` | `libnss-wrapper` | `83feb9114f7114d4970a1090df6faecd5f6c3eab0c4c6aafd8cc5bb4090c7287` |
| `numactl@2.0.19-1` | `libnuma1` | `179c34f5e56cd0b6b73dd7970a97357ee784e2236e8293826656c7ebb3bface7` |
| `tzdata@2026f-0+deb13u1` | `tzdata` | `cb61132bc0fc7b26ef5a82ee18b2fb644a1362f4f286ed980ff22e408471f59a` |

### Files in the twelve groups

On 28 December 2026 both registry manifests reproduced the [148 notice
rows](#reproduction). For the 17 packages above, 580 distinct paths
matched on both platforms after substituting the architecture directory.
Each image had 503 regular files and 77 symbolic links. The contents of
19 regular files differed, including 16 shared objects, two configuration
files and the GDB Python loader. All 77 link targets matched.

To repeat the check, read the corresponding `var/lib/dpkg/info/*.list`
files, allowing for the architecture suffix on the package name. Match
paths directly against the final [image layers](https://github.com/opencontainers/image-spec/blob/main/layer.md).
Ignore directories and count absent paths separately. Per platform
84 listed paths were absent under `usr/share` (55 in `doc`, 20 in
`locale`, eight in `lintian` and one in `man`). These include author
lists. Never infer the contents of the image from the package list alone.

For each present file or link, join four fields with tabs — binary
package name, path without a leading slash, `RegularFile` or
`SymbolicLink`, then the lower-case SHA-256 of the file bytes or the
literal link target. Sort the complete rows in ordinal order, with
the original architecture paths. Hash the UTF-8 bytes without a BOM
and with one LF after each row.

| Linux | SHA-256 of the 580 rows |
|---|---|
| amd64 | `511503ed889d01b0937b23a9c8c6f72a65eda8b3c33f54213958e3dc4c1befd1` |
| arm64 | `465a2a0637a0b5faa5fd663ea6898fea409c2210774514f74b775de83bef4048` |

The following distinctions come from the [installed notices](#notices-requiring-manual-review).
Use the [Debian file sections](https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/)
where present. A source pattern alone cannot identify everything linked into a binary.

| Source | Scope to check before redistribution |
|---|---|
| `debian-archive-keyring` | Separate the archive keys from support files, which the notice places under GPL-2.0-or-later. |
| `gcc-14` | The runtime section names libgcc and libstdc++ under GPL-3.0-or-later with the GCC Runtime Library Exception 3.1. Check the five installed Python files separately. |
| `gnutls28` | The main library section specifies LGPL-2.1-or-later. Check embedded components independently of tools and wrappers. |
| `krb5` | Check all four libraries and the installed SPAKE plugin against the MIT Kerberos and third-party sections. |
| `libgcrypt20` | The library section names LGPL-2.1-or-later. Check the separately installed cleanup helper and component notices. |
| `libksba` | The library section offers LGPL-3.0-or-later or GPL-2.0-or-later. Keep the other file sections separate. |
| `libtasn1-6` | The notice distinguishes the LGPL-2.1-or-later library from build, test and documentation files. |
| `libxcrypt` | Review the individual source terms alongside the overall LGPL-2.1-or-later statement. |
| `libxslt` | Both libxslt and libexslt are present. Retain the distinct permission notices. |
| `nss-wrapper` | The BSD three-clause sections cover separate file groups. Include CMake and pkg-config files in the review. |
| `numactl` | The notice names LGPL 2.1 for libnuma. Its generic LGPL path points to version 3 in these images. |
| `tzdata` | The notice identifies the database as public domain. The local time link goes through `/etc/localtime` to `Etc/UTC` in these images. |

### References to shared licence texts

Both images contained all ten distinct explicit file names under
`/usr/share/common-licenses/` in the twelve notices above. Extending
the check to all 148 packages found 17 distinct names in 132 packages.
Count literal paths, expand the three names grouped in braces in the
`libffi8` notice and exclude directory-only mentions. Resolve the
`GPL`, `LGPL` and `GFDL` links within the image. Compare the indicated
versions with the actual text headers.

Two of the 17 names did not resolve on either platform. The indicated
versions were present under different names with matching SHA-256
values across platforms.

| Absent name | Notice and scope | Present file | SHA-256 of present file |
|---|---|---|---|
| `GPL-2.0` | `dirmngr`, `gnupg`, `gnupg-l10n`, `gpg`, `gpg-agent`, `gpgconf` and `gpgsm` refer to GPL version 2 | `GPL-2` | `edaef632cbb643e4e7a221717a6c441a4c1a7c918e6e4d56debc3d8739b233f6` |
| `GFDL-3` | The `gzip` documentation section names GFDL 1.3 or later | `GFDL-1.3` | `110535522396708cea37c72a802c5e7e81391139f5f7985631c93ef242b206a4` |

Keep the original notices intact. Verify the applicable files and
provide a checked mapping to the corresponding licence texts in each
delivery before clearing redistribution. A matching version heading
alone cannot establish that the delivery includes every required notice.

## Go components in gosu

The [1.20 release](https://github.com/tianon/gosu/releases/tag/1.20)
assets matched both [installed executable hashes](#files-outside-the-package-count).
Each SPDX statement had two file entries for `usr/local/bin/gosu`.
Only one carried a matching SHA-256. Follow the `evident-by` relationships
to that identifier. Seven package rows resolved to four distinct package
URLs. Four rows described the same standard library version. Neither
startup script appeared as a file at its installed path in these statements.
Keep their separate recipe checks.

Read the [inline Go build information](https://github.com/golang/go/blob/go1.24.6/src/debug/buildinfo/buildinfo.go)
from each verified asset without execution. For these two files the
aligned 32-byte header precedes two length-prefixed strings. Check the
compiler and hash the second string including both framing markers and
excluding its length prefix.

| Linux | Header offset in bytes | Second string bytes | SHA-256 |
|---|---:|---:|---|
| amd64 | 1601536 | 850 | `7b4d65aed7a5f0e458ce2051b1c2878a64efacc21cb615b8373d77fecca7520c` |
| arm64 | 1638400 | 852 | `14323178a7c2cb10b471401ce0b2e3856e1ac4894a08aa696f51e0dbb770efe7` |

On 28 December 2026 both records matched Go 1.24.6 and the three module
versions below, with cgo disabled. Compare the two dependency checksums
with [go.sum](https://github.com/tianon/gosu/blob/29b939aa5bd4dc588af765b8248f6e39150d2565/go.sum).
Recomputing [Go's directory hash](https://pkg.go.dev/golang.org/x/mod/sumdb/dirhash#Hash1)
over the module archives from `proxy.golang.org` matched both embedded
checksums. Each module archive contained the same licence bytes as its
upstream source. The [build recipe](https://github.com/tianon/gosu/blob/29b939aa5bd4dc588af765b8248f6e39150d2565/Dockerfile)
supplies version metadata through a Git substitute. Treat `vcs.revision=1.20`
as a label. It cannot authenticate the source commit.

| Component | Source licence file | SHA-256 |
|---|---|---|
| `github.com/tianon/gosu` v1.20.0 | [Apache-2.0](https://github.com/tianon/gosu/blob/29b939aa5bd4dc588af765b8248f6e39150d2565/LICENSE) | `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30` |
| `github.com/moby/sys/user` v0.4.1, 12 files | [Apache-2.0](https://github.com/moby/sys/blob/user/v0.4.1/LICENSE) | `cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30` |
| `golang.org/x/sys` v0.1.0, 506 files | [BSD-3-Clause](https://github.com/golang/sys/blob/v0.1.0/LICENSE) | `2d36597f7117c38b006835ae7f537487207d8ec407aa9d9980794b2030cbc067` |
| Go standard library 1.24.6 | [BSD-3-Clause](https://github.com/golang/go/blob/go1.24.6/LICENSE) | `911f8f5782931320f5b8d1160a76365b83aea6447ee6c04fa6d5591467db9dad` |

## Before distribution

- Check file-level coverage and applicable terms, including embedded
  third-party code in the Go runtime and dependencies. Include the
  [x/sys patent notice](https://github.com/golang/sys/blob/v0.1.0/PATENTS)
  in this review. Module records alone cannot identify every linked file.
- Confirm the notices, corresponding sources and any other materials
  required for the exact distributed versions and delivery method. Verify
  their presence in the offline package and the registry delivery.
- Verify signatures independently. Repeat this review when any used
  manifest changes. Obtain separate owner approval before publication.
