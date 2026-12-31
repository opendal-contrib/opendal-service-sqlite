# opendal-service-sqlite

[![CI](https://github.com/opendal-contrib/opendal-service-sqlite/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-sqlite/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/opendal-service-sqlite.svg)](https://crates.io/crates/opendal-service-sqlite)
[![docs.rs](https://docs.rs/opendal-service-sqlite/badge.svg)](https://docs.rs/opendal-service-sqlite)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-sqlite/blob/main/LICENSE)

`opendal-service-sqlite` provides a SQLite-backed key-value storage service for
applications built with Apache OpenDAL™.

> **Note:** `opendal-service-sqlite` is independently developed and released,
> and is community-maintained by the `opendal-contrib` community outside the
> Apache Software Foundation (ASF). It is derived from Apache OpenDAL.
>
> The Apache OpenDAL PMC does not maintain, audit, endorse, provide user support, or handle security/CVE reports for this project.
>
> Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software
> Foundation.

## Compatibility

| `opendal-service-sqlite` | `opendal-core` |
| :--- | :--- |
| 0.60.0 | 0.60.0 |

## Installation

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-sqlite
```

## Usage

Pass a configured `Sqlite` builder to `Operator::new`:

```rust
use opendal_core::{Operator, Result};
use opendal_service_sqlite::Sqlite;

fn build_operator() -> Result<Operator> {
    let builder = Sqlite::default()
        .connection_string("sqlite::memory:")
        .table("data");
    Operator::new(builder)
}
```

### URI construction

Call `register_sqlite_service(OperatorRegistry::get())` to register the `sqlite`
scheme before using `Operator::from_uri` or `Operator::via_iter`. Direct
construction with `Operator::new` does not require registration.

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_sqlite::register_sqlite_service;

fn build_from_uri() -> Result<Operator> {
    register_sqlite_service(OperatorRegistry::get());
    Operator::from_uri("sqlite://data.db/kv")
}
```

The URI `sqlite://data.db/kv` connects to `sqlite://data.db` and uses the `kv`
table. Use `sqlite://data.db/kv/cache` to set the root to `cache`, or pass
`connection_string`, `table`, and `root` as options.

## Documentation

- [crates.io package](https://crates.io/crates/opendal-service-sqlite)
- [Rust API documentation](https://docs.rs/opendal-service-sqlite)
- [Service configuration and examples](https://docs.rs/opendal-service-sqlite/latest/opendal_service_sqlite/struct.Sqlite.html)

## Testing

Unit tests run with `cargo test`.

The SQLite behavior test uses a disposable database initialized from
`tests/sqlite/data.sql`. Run it locally with the fixture setup script:

```shell
bash scripts/test-sqlite.sh
```

The script requires `sqlite3`, creates a unique temporary directory, applies the
fixture schema, sets the four `OPENDAL_SQLITE_*` variables shown in
`.env.example`, runs the environment-configured operator test, and removes the
temporary directory on exit.

To run the behavior test manually against your own fresh database:

```bash
(
  set -euo pipefail
  tmp_dir="$(mktemp -d)"
  trap 'rm -rf -- "$tmp_dir"' EXIT
  sqlite3 "$tmp_dir/test.db" < tests/sqlite/data.sql
  export OPENDAL_SQLITE_CONNECTION_STRING="file://$tmp_dir/test.db"
  export OPENDAL_SQLITE_TABLE=data
  export OPENDAL_SQLITE_KEY_FIELD=key
  export OPENDAL_SQLITE_VALUE_FIELD=data
  cargo test --test sqlite_env -- --ignored
)
```

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](https://github.com/opendal-contrib/opendal-service-sqlite/blob/main/LICENSE) and [NOTICE](https://github.com/opendal-contrib/opendal-service-sqlite/blob/main/NOTICE).
