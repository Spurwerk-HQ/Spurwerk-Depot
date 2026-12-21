# I0 PostgreSQL TLS client

This separate [driver trial](../../../docs/i0-driver-tls.md) exercises the two
disposable profiles on the approved native GitHub runners. The default build
has no active external packages. Only the gated Linux build enables
`native-trial`. Its four ignored cases require the loopback-only namespace,
temporary trust and explicit consent from the PostgreSQL harness.

The [stock retry](../../../docs/i0-driver-tls.md#lost-commit-reply) shares
the reservation and observation checks with the socket trial. Each TLS
connection authenticates independently with the runtime certificate.

Keep the [peer transaction probe](../driver/README.md) on its own lock file.
Neither dependency graph belongs to the service.
