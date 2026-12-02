# jumpgate

jumpgate is retired. No further release of it will be cut, and its code
stays in this repository so that its history stays readable.

## What replaces it

- `mxv needs --repo <dir>...` reads the `[needs.*]` and `[provides.*]`
  tables of each checkout's `mxv.toml` and reports each table the parser
  refused, with its code, file and line. `mxv up` checks the same tables
  when it resolves a workspace. The multiverse library owns the schema and
  the one parser of those tables.
- `board service-map publish` writes each checkout's needs and provides as
  records in a board, and `board service-map list` prints each need with
  its status and each provide that no need names. Together they give the
  view across repositories that jumpgate's records gave.

## What has no successor

jumpgate's matcher, its target and binding records, `jumpgate resolve`,
`jumpgate check` and the `jumpgate/plan/v1alpha1` plan have no successor.

## Licence

Licensed under either of the Apache License, Version 2.0
([LICENSE-APACHE](LICENSE-APACHE)) or the MIT licence
([LICENSE-MIT](LICENSE-MIT)), at your option.
