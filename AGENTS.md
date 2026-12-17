# Working on Spurwerk Depot

The [main project instructions](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/AGENTS.md)
bind this satellite, including all hard rules. Read them, the [planning index](docs/README.md)
and the affected documents before changing anything. Use British English with -ise. The
[main ADR index](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/docs/adr/README.md)
records the shared decisions, especially ADR-0004, ADR-0016 and ADR-0023.

- Follow the [confirmed planning decisions](docs/adr/README.md). Keep this phase to planning
  until @greluc separately authorises implementation. No build commands have been established.
  Keep stable requirement IDs and update their acceptance
  coverage with every change.
- Depot has its own lifecycle. Consume only versioned, released interface schemas and validators
  from Spurwerk. Never depend on its Rust source, publish crates or duplicate the shared
  specification. Use the Spurwerk design system and obtain approval for missing patterns.
- Both Spurwerk builds must pass the bidirectional checks before Spurwerk 1.0. The proposed
  connection and its data flow need separate approval under O-87 before implementation.
- Depot owns accounts and permissions locally. Optional OpenID Connect providers are separate
  sign-in methods. Confirm additional links with an existing method. Limit access to the
  approved inventory, records and fields. No telemetry, unapproved destinations or secrets
  in files, examples, logs or tests. Use only synthetic fixtures with cleared rights.
- Run image decoding in a dedicated container without network or database access. Use Rust for
  server-rendered HTML and focused WebAssembly, with reviewed generated browser bindings only.
- Depot has no hardware access. Never operate a railway or program a device. Test against the
  virtual layout only. No user-authored scripts or executable catalogue content.
- Check current primary sources, licences and native dependencies before adoption. Keep the
  source register and approval boundaries of the main project. Never copy other tools' data,
  protected specifications, catalogue images or manuals into the repository.
- Use SHA-256-capable tools, signed and signed-off commits with the required co-author trailer,
  and the organisation CLA. No push or external write without the owner's required approval.
