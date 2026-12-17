# Spurwerk Depot

A self-hosted web application for model railway collections, from a single wagon to the stock
of a whole club. The project is in planning. There is no software release yet.

Record a purchase once, then follow each locomotive, coach, decoder or spare part separately.
Keep track in quantities until a piece needs its own record. Scan a box to see its contents
and the vehicles currently on a layout. A vehicle can keep its usual return slot while it is away.

Depot works independently of [Spurwerk](https://github.com/Spurwerk-HQ/Spurwerk).
**Before Spurwerk 1.0**, desktop and headless Spurwerk must both be able to search, link,
create and edit records with Depot. Use of the connection is optional. Depot never controls
the railway.

## Plan

Start with the [planning index](docs/README.md). It covers the inventory model, storage and
labels, equipment, media, web accessibility, user management, the
[bidirectional interface](docs/plan/02-spurwerk-interface.md), secure deployment in Docker
and Podman, and [acceptance tests](docs/plan/04-roadmap.md).

## Project rules

This repository follows the [Spurwerk project rules](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/AGENTS.md)
and [Depot instructions](AGENTS.md). Use a SHA-256-capable Git client. The
[contribution process](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md)
and [organisation CLA](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CLA.md) apply.
The project uses [GPL-3.0-or-later](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/LICENSE.md)
under Spurwerk ADR-0004. Shared interface specifications and schemas in the main repository
use `MIT OR Apache-2.0`.
