# I0 PostgreSQL TLS client

This separate [driver trial](../../../docs/i0-driver-tls.md) exercises the two
disposable profiles on the approved native GitHub runners. The default build
has no active external packages. Only the gated Linux build enables
`native-trial`. Its three ignored cases require the loopback-only namespace,
temporary trust and explicit consent from the PostgreSQL harness.

Keep the [peer transaction probe](../driver/README.md) on its own lock file.
Neither dependency graph belongs to the service.
