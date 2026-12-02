---
name: jumpgate
description: jumpgate is retired and gets no further release. Use `mxv needs` to read and check an app's needs and provides tables, and `board service-map publish` and `board service-map list` for the cross-repository view of needs and provides.
---

# jumpgate is retired

jumpgate is retired, and no further release of it will be cut. Do not use
it for new work. Its code stays in the repository so that its history
stays readable.

## What replaces it

- `mxv needs --repo <dir>...` reads the `[needs.*]` and `[provides.*]`
  tables of each checkout's `mxv.toml` and reports each table the parser
  refused, with its code, file and line. `mxv up` checks the same tables
  when it resolves a workspace, and refuses a required need whose
  repository has no checkout. The multiverse library owns the schema and
  the one parser of those tables.
- `board service-map publish --repo <dir>`, or `--mounted` for every
  repository the board mounts, writes each checkout's needs and provides as
  records in the board.
- `board service-map list` prints each need with its status and each
  provide that no need names, which gives the view across repositories.

## What has no successor

jumpgate's matcher, its target and binding records, `jumpgate resolve` and
`jumpgate check` have no successor. Nothing replaces the
`jumpgate/plan/v1alpha1` plan.
