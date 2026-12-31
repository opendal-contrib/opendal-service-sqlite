# Apache OpenDAL™ SQLite Service

[![CI](https://github.com/opendal-contrib/opendal-service-sqlite/actions/workflows/ci.yml/badge.svg)](https://github.com/opendal-contrib/opendal-service-sqlite/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://github.com/opendal-contrib/opendal-service-sqlite/blob/main/LICENSE)

> **Note:** This project is maintained by the Apache OpenDAL™ PMC as a community-supported out-of-tree component under `opendal-contrib`. It is developed and released independently outside the Apache Software Foundation (ASF) release process. Apache OpenDAL, OpenDAL, and Apache are trademarks of the Apache Software Foundation.

`opendal-service-sqlite` provides a key-value storage backend backed by SQLite for
applications built with Apache OpenDAL™.


## Use with `opendal-core`

Add the split crates directly:

```shell
cargo add opendal-core opendal-service-sqlite
```

Pass a configured service builder to `Operator::new`:

```rust
use opendal_core::{Operator, OperatorRegistry, Result};
use opendal_service_sqlite::{register_sqlite_service, Sqlite};

fn build_operator(builder: Sqlite) -> Result<Operator> {
    Operator::new(builder)
}

fn register_for_uri() {
    register_sqlite_service(OperatorRegistry::get());
}
```

`register_for_uri` is only needed for scheme-driven construction through
`Operator::from_uri` or `Operator::via_iter`.

Services that send HTTP requests also require an HTTP transport in
`OperationContext`. See the
[`opendal-core` composition example](https://crates.io/crates/opendal-core).

## Documentation

- [Service configuration and examples](https://opendal.apache.org/services/sqlite)
- [Rust API documentation](https://docs.rs/opendal-service-sqlite)
- [Apache OpenDAL documentation](https://opendal.apache.org/docs/)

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
