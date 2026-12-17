# I0 preview worker identity and isolation

> **Doc type:** Living reference — local Linux amd64 trial. Last reviewed: 2026-12-17.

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
- [Mount information](https://man7.org/linux/man-pages/man5/proc_pid_mountinfo.5.html).
  Reuse the same bounded 64 KiB snapshot of `/proc/self/mountinfo` for the
  [scratch controls](../crates/preview-probe/src/scratch.rs) and root mount.
  Require exactly one mount at `/` with the per-mount mode `ro`. The
  [kernel](https://github.com/torvalds/linux/blob/master/fs/proc_namespace.c)
  can report a writable backing superblock for that mount. Separate writable
  child mounts still require individual review.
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

The successful test returned this single line.

```text
memory.max=67108864 child=SIGKILL oom_kill_delta=1 pids.max=16 max_delta=1 scratch.bytes=1048576 overflow=ENOSPC uid=65532 gid=65532 caps=empty no_new_privs=1 root=ro links=loopback-only previews disabled: unverified preview control Unprivileged
```

All 29 probe unit tests passed on Windows x86-64 on 17 December 2026.
The local trial used a separate locked workspace with the three Depot crates
and workspace lints. Formatting, Clippy on the host and both Linux musl targets,
and both development builds passed. Docker 29.10.2 ran the three cases on
Linux amd64 via the local Docker Desktop pipe. Remove the disposable image
after the run. The arm64 cross-build provides compilation evidence only.

## Limits of this evidence

Only `ReadOnlyRoot` is confirmed by the new snapshots for the
[isolation policy](../crates/preview-policy/src/isolation.rs). The local
observations cannot establish the engine's privilege setting, provenance of
the network namespace, inherited descriptors, confinement profile, contents
of image layers, access to other data or exclusive job ownership. Conditions
can also change between observations. The [admission adapter](../crates/preview-probe/src/admission.rs)
therefore retains the refusal at `Unprivileged`. No preview is authorised.
