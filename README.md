# jumpgate

jumpgate is retired. No further release of it will be cut, and its code
stays in this repository so that its history stays readable.

## What replaces it

- `mxv needs --repo <dir>...`, in mxv 0.10.0 or later, reads the
  `[needs.*]` and `[provides.*]` tables of each checkout's `mxv.toml` and
  reports each table the parser refused, with its code, file and line.
  When `mxv up` resolves a workspace, it refuses a required need bind of a
  starmap file whose repository has no checkout, with
  `mxv::manifest::provided_unknown`. The multiverse library owns the schema
  and the one parser of those tables.
- Board's built-in `service-map` plugin gives the view across repositories
  that jumpgate's records gave. It ships in the first Board release after
  0.1.9; Board 0.1.9 and earlier do not have it. A board enables it once
  with `board plugin enable service-map`. `board service-map publish`
  writes each checkout's needs and provides as records in the board, and
  needs mxv 0.10.0 or later on `PATH`. `board service-map list` prints
  each need with its status and each provide that no need names.

## What has no successor

jumpgate's matcher, its target and binding records, `jumpgate resolve`,
`jumpgate check` and the `jumpgate/plan/v1alpha1` plan have no successor.

## Licence

Licensed under either of the Apache License, Version 2.0
([LICENSE-APACHE](LICENSE-APACHE)) or the MIT licence
([LICENSE-MIT](LICENSE-MIT)), at your option.
