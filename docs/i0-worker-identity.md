# I0 preview worker identity and isolation

> **Doc type:** Living reference — isolated Linux trials. Last reviewed: 2026-12-24.

[Worker limits](i0-containers.md#task-and-scratch-enforcement) ·
[Admission](i0-containers.md#worker-admission) ·
[OPS-03 and MED-03](plan/03-security-and-deployment.md) · [T06](plan/04-roadmap.md)

## Local evidence

The [combined probe](../crates/preview-probe/src/main.rs) reads the running
process's own Linux records before the resource trials and again after the last
task exits. Both snapshots must pass. An absent, unreadable, oversized or
ambiguous required record stops the test. The probe never opens a network
connection or accepts a host path. Sources below were checked on 17 December 2026.

- [Process identity](../crates/preview-probe/src/identity.rs). Read at most
  4 KiB from `/proc/self/status`. Require real, effective, saved and filesystem
  user and group IDs of 65532, with no supplementary groups apart from that
  group. Require one empty 64-bit mask for each of the inheritable, permitted,
  effective, bounding and ambient capability sets. Check
  [Linux status fields](https://docs.kernel.org/filesystems/proc.html)
  and the [mask width](https://github.com/torvalds/linux/blob/master/fs/proc/array.c).
  Require [`NoNewPrivs`](https://docs.kernel.org/userspace-api/no_new_privs.html)
  equal to one. This limits privilege gains on execution.
  Also require [seccomp filter mode 2](https://github.com/torvalds/linux/blob/master/include/uapi/linux/seccomp.h)
  with a positive [filter count](https://github.com/torvalds/linux/blob/master/fs/proc/array.c)
  in each snapshot. A count of installed filters does not identify their rules.
- [Mount information](https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html).
  Reuse the same bounded 64 KiB snapshot of `/proc/self/mountinfo` for the
  [scratch controls](../crates/preview-probe/src/mounts.rs) and root mount.
  Require exactly one mount at `/` with the per-mount mode `ro`. The
  [kernel](https://github.com/torvalds/linux/blob/master/fs/proc_namespace.c)
  can report a writable backing superblock for that mount. Check
  [additional writable mounts](#additional-writable-mounts) separately.
- [Link state](../crates/preview-probe/src/links.rs). Enumerate the interfaces
  reported by [procfs](https://docs.kernel.org/networking/statistics.html)
  in `/proc/self/net/dev`. Validate unique, single-component names and the
  [receive and transmit counters](https://github.com/torvalds/linux/blob/master/net/core/net-procfs.c)
  before reading [sysfs flags](https://github.com/torvalds/linux/blob/master/net/core/net-sysfs.c)
  at `/sys/class/net/<name>/flags`. Each read is limited to 4 KiB.
  Require exactly one interface with both
  [`IFF_UP` and `IFF_LOOPBACK`](https://github.com/torvalds/linux/blob/master/include/uapi/linux/if.h).
  Refuse any additional enabled interface or disabled loopback. Inactive
  non-loopback devices are permitted. Interface names alone never establish type.

## Shared memory check

Corrected 2026-12-21. The root check accepted a separate mount at
`/dev/shm`. The [combined probe](../crates/preview-probe/src/identity.rs)
now also checks field five of each record in both bounded snapshots.
Reject a missing mount point or any mount at or below `/dev/shm`, even
a read-only one. A source name or a sibling such as `/dev/shm-other`
cannot establish such a mount. See [Linux man-pages 6.20](https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html)
and the [engine settings](i0-native-install.md#ipc-and-hostname-checks)
checked on 21 December 2026.

Two fresh Docker 29.10.2 Linux amd64 containers ran the same musl probe
with the 1 MiB scratch mount and account 65532 on 21 December 2026.
The control with `--ipc=private` exited 1 at the unexpected shared memory
mount. With `--ipc=none` the probe exited 0 with the exact reference
report, including one local memory kill, one task limit event, scratch
exhaustion and refusal of preview admission. Neither trial used host IPC.

## Scratch mount boundary

Corrected 2026-12-22. A second filesystem below `/scratch` passed the
capacity check on the parent. The size of that parent cannot establish
a limit on the child. The [mount checks](../crates/preview-probe/src/mounts.rs)
examine both snapshots, before the resource trials and after them. In
each snapshot require a complete final line, exactly one root and exactly
one scratch mount. Reject every mount below `/scratch`, regardless of
access mode, depth or record order. Match the destination in field five.
A sibling such as `/scratch-other` and a source name do not count.

Require writable per-mount and superblock modes for scratch. Check
`nodev`, `nosuid` and `noexec` once each on the mount and the expected
size once on the tmpfs superblock. Reject conflicting modes and surplus
fields after the superblock options. Allow optional fields before the
separator. See [Linux man-pages 6.20](https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html),
[proc section 3.5](https://docs.kernel.org/filesystems/proc.html)
and the [tmpfs size limit](https://docs.kernel.org/filesystems/tmpfs.html),
checked on 22 December 2026.

The regression cases use synthetic records. No extra filesystem is
mounted for the negative tests. The [capacity trial](i0-containers.md#task-and-scratch-enforcement)
still fills the scratch mount and checks the refusal of the next byte.
Two snapshots cannot establish the absence of a transient mount between them.

On 22 December 2026 both musl targets built with Rust 1.100.1 and the
toolchain linker on Windows x86-64. The three [local cases](#repeat-the-check)
passed again on Docker 29.10.2 for Linux amd64. The configured worker
matched the entire reference report, including refusal of the byte after
1 MiB and continued denial of preview admission. The other two cases
stopped at the missing scratch mount and the wrong account respectively.

## Empty scratch at both boundaries

Corrected 2026-12-24. Filling the byte budget leaves a gap in the staging
check. An empty file or directory can occupy a name without consuming
a data block. The [Linux tmpfs limits](https://docs.kernel.org/filesystems/tmpfs.html)
distinguish blocks and inodes.

The [combined probe](../crates/preview-probe/src/admission.rs) checks
`/scratch` after verifying the mount and identity and before inspecting
open descriptors. Require an empty directory both before the resource
trials and after all tasks have joined. The [directory check](../crates/preview-probe/src/scratch.rs)
asks for at most one entry. Treat an opening or iteration error as a failure.
Drop the iterator and entry before counting descriptors. Never open an
unexpected entry, follow a link, report its name or remove it individually.

As a positive control the probe must detect its own empty capacity file
before unlinking it. Fill the open file and check the extra byte as in the
[capacity trial](i0-containers.md#task-and-scratch-enforcement). Require
`scratch.entries=empty-occupied-empty` in the exact report. The synthetic
tests reject an entry at either boundary and a read error. A failed
initial check prevents the workload. A failed final check withholds the
entire report.

On 24 December 2026 all 49 probe tests passed on Windows x86-64.
Both Linux musl builds passed Clippy. Local Docker 29.10.2 on Linux amd64
rejected a missing scratch mount and the wrong account. The combined
trial detected the empty control file, confirmed both empty boundaries
and still refused admission. This evidence covers a fresh disposable
container. It cannot detect a file created and removed between checks
or establish [exclusive scheduling](i0-worker-slots.md).

Checked [Rust directory iteration](https://doc.rust-lang.org/std/fs/fn.read_dir.html),
[entry lifetimes](https://doc.rust-lang.org/std/fs/struct.DirEntry.html)
and the Linux tmpfs reference above on 24 December 2026.

## Additional writable mounts

Corrected 2026-12-24. The worker could accept an extra writable mount
outside the bounded scratch area. Both snapshots now check the per-mount
mode of every record. Require one mode and a complete filesystem suffix.
Reject raw ASCII control bytes other than the line delimiter before splitting
fields. A carriage return or form feed inside a path could otherwise shift
the mode into the optional fields. See the [kernel path escapes](https://github.com/torvalds/linux/blob/master/fs/proc_namespace.c)
checked on 24 December 2026. A read-only mount can still have a writable
backing filesystem.
The scratch and shared memory checks above take precedence.

Outside scratch, allow writable records only for procfs at `/proc`, tmpfs
at `/dev`, devpts at `/dev/pts` and mqueue at `/dev/mqueue`, each rooted
at its filesystem root. Also recognise individual tmpfs or devtmpfs bindings
for the matching standard device nodes and null-device masks below `/proc`.
Reject other writable records, including temporary directories, mounts under
system paths and the cgroup hierarchy. The records alone cannot prove device
identity, ownership or effective permissions. Keep the
[engine checks](i0-native-install.md#stopped-container-checks) and denial
of admission.

The [tests](../crates/preview-probe/src/mounts.rs) use synthetic records
in both orders, with lookalike names, escaped spaces, contradictory modes,
missing fields, device bindings and masked files. No extra storage is
attached. Sources checked on 24 December 2026 include
[Linux man-pages 6.20](https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html),
[Docker 28.0.4 defaults](https://github.com/moby/moby/blob/v28.0.4/oci/defaults.go),
[Podman 4.9.3 mounts](https://github.com/containers/podman/blob/v4.9.3/pkg/specgen/generate/oci_linux.go),
[read-only tmpfs settings](https://docs.podman.io/en/v4.9.3/markdown/podman-run.1.html#read-only-tmpfs)
and the [runc 1.3.3 masking example](https://github.com/opencontainers/runc/blob/v1.3.3/libcontainer/rootfs_linux.go).
The example illustrates file masks without fixing a runtime version for either engine.

On 24 December 2026 all 41 worker tests passed on Windows x86-64.
The musl builds passed for both Linux targets. Local Docker 29.10.2 on
Linux amd64 rejected missing storage and the wrong account. The bounded
worker returned the exact reference report, including refusal of preview
admission. An independent review identified the pathname delimiter case.
The regression reproduced it and the follow-up review found no blockers.

## Open file descriptors

The [descriptor check](../crates/preview-probe/src/descriptors.rs) runs twice
in the single-threaded Linux musl probe. It runs after the other snapshot files
have closed, first before the resource trials and then after the last task joins.
A failure stops the sequence without a success report.

- Enumerate [the process's own descriptors](https://man7.org/linux/man-pages/man5/proc_pid_fd.5.html).
  Expect exactly 0, 1 and 2 plus 3 for the
  [directory iterator](https://doc.rust-lang.org/std/fs/fn.read_dir.html).
  Match names once in any order. Reject missing or additional entries and
  read errors. Drop each [directory entry](https://doc.rust-lang.org/std/fs/struct.DirEntry.html)
  after taking its name. Never follow a link or report its target.
- [Duplicate](https://doc.rust-lang.org/std/os/fd/struct.BorrowedFd.html#method.try_clone_to_owned)
  each standard stream in turn. Require descriptor 3 and inspect its
  [file type](https://doc.rust-lang.org/std/os/unix/fs/trait.FileTypeExt.html)
  without reading its contents. Accept a pipe or FIFO, or a character device
  matching [Linux null](https://docs.kernel.org/admin-guide/devices.html)
  ([device number](https://github.com/torvalds/linux/blob/master/include/linux/kdev_t.h)
  1, 3). Reject sockets, regular files and other devices.
- While each duplicate is held, require exactly 0 through 4 including
  the new iterator. Repeat the original check after all duplicates close.
  This control shows the extra handle is visible. The snapshots establish
  neither the peer nor the direction of a pipe, nor what was open between checks.

Sources checked on 24 December 2026. All 46 probe tests passed on Windows
x86-64, including a failure at each boundary. Only the second case ran the
resource trial. Neither emitted a report. On local Docker 29.10.2 for Linux
amd64 the ordinary run matched the complete report. Two separate test builds
held an extra copy of standard error at the first or second boundary. Both
exited with code 1 and only the unexpected descriptor error. The images were
removed after the trials.

## Repeat the check

Use Rust 1.100.1 under [ADR-0004](adr/0004-i0-toolchain.md). Run
`cargo test --locked --offline -p spwk-depot-preview-probe` on the build host.
Prepare the single-binary scratch image and apply all
[worker settings](i0-containers.md#worker-limit-experiment). Disable proxies,
pulls and networking, attach no host directories and run a fresh container
per case. Keep the 64 MiB ceiling and other protections in all three cases.
Pass only `--limits-trial` to the probe.

| Case | Expected and observed locally |
|---|---|
| Omit the scratch mount with the normal worker account | Exit 1 with `missing private /scratch tmpfs`. |
| Include the [bounded tmpfs](i0-containers.md#task-and-scratch-enforcement) and replace the user option with `--user=65531:65531` | Exit 1 with `unexpected worker identity` before the resource trials. |
| Include that tmpfs and use `--user=65532:65532` | Exit 0 after both snapshots, CPU throttling, a single local memory kill, task enforcement and scratch exhaustion. Admission still refused the preview. |

The [expected report](../crates/preview-probe/limits-trial.txt) records the single line
returned by the successful trial. Both the [engine checks](../.github/workflows/check.yml)
and the [same-host check before decoding](../.github/workflows/jpeg-study.yml) require
exactly one line in the report and in the reference file. They compare every character
in order, including case and spaces. The report must end with the refusal at
`Unprivileged`.

On 17 December 2026 a local PowerShell 7.6.9 trial ran both workflow comparisons
with synthetic output. Each accepted the recorded report and rejected 12 variants,
including a changed user ID, missing controls, an extra line, a null character and
a report granting admission. This checked the comparisons without running a container.

The original 29 probe unit tests passed on Windows x86-64 on 17 December 2026.
The additional filter test accepts stacked filters and rejects missing,
disabled, malformed or out-of-range controls. All 30 host tests passed.
The original local Docker run below predates the filter requirement.
The local trial used a separate locked workspace with the three Depot crates
and workspace lints. Formatting, Clippy on the host and both Linux musl targets,
and both development builds passed. Docker 29.10.2 ran the three cases on
Linux amd64 via the local Docker Desktop pipe. Remove the disposable image
after the run. The arm64 cross-build provides compilation evidence only.

## Limits of this evidence

The [host group check](i0-native-install.md#supplementary-groups)
rejects extra grants before start. Keep both process snapshots because
a clean configuration cannot establish the groups of the running task.

Only `ReadOnlyRoot` is confirmed by the snapshots for the
[isolation policy](../crates/preview-policy/src/isolation.rs). The local
observations cannot establish the engine's privilege setting, provenance of
the network namespace, the other ends of pipes, confinement profile, contents
of image layers, access to other data or exclusive job ownership. Conditions
can also change between observations. The [admission adapter](../crates/preview-probe/src/admission.rs)
therefore retains the refusal at `Unprivileged`. No preview is authorised.
