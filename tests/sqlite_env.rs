// Licensed to the Apache Software Foundation (ASF) under one
// or more contributor license agreements.  See the NOTICE file
// distributed with this work for additional information
// regarding copyright ownership.  The ASF licenses this file
// to you under the Apache License, Version 2.0 (the
// "License"); you may not use this file except in compliance
// with the License.  You may obtain a copy of the License at
//
//   http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing,
// software distributed under the License is distributed on an
// "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY
// KIND, either express or implied.  See the License for the
// specific language governing permissions and limitations
// under the License.

use std::env;
use std::str::FromStr;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use opendal_core::Configurator;
use opendal_core::EntryMode;
use opendal_core::Operator;
use opendal_service_sqlite::Sqlite;
use opendal_service_sqlite::SqliteConfig;
use sqlx::Connection;
use sqlx::SqliteConnection;
use sqlx::sqlite::SqliteConnectOptions;

const ENV_FIELDS: [(&str, &str); 4] = [
    ("connection_string", "OPENDAL_SQLITE_CONNECTION_STRING"),
    ("table", "OPENDAL_SQLITE_TABLE"),
    ("key_field", "OPENDAL_SQLITE_KEY_FIELD"),
    ("value_field", "OPENDAL_SQLITE_VALUE_FIELD"),
];

fn env_value(name: &str) -> String {
    env::var(name)
        .unwrap_or_else(|err| panic!("{name} must be set for the SQLite fixture test: {err}"))
}

fn config_from_env() -> Vec<(String, String)> {
    ENV_FIELDS
        .iter()
        .map(|(key, name)| (key.to_string(), env_value(name)))
        .collect()
}

fn quote_identifier(identifier: &str) -> String {
    format!("\"{}\"", identifier.replace('"', "\"\""))
}

#[tokio::test]
#[ignore = "requires a database initialized from tests/sqlite/data.sql and the OPENDAL_SQLITE_* variables; run scripts/test-sqlite.sh"]
async fn sqlite_env_config_persists_to_configured_table_and_columns() {
    let config_pairs = config_from_env();
    let connection_string = env_value("OPENDAL_SQLITE_CONNECTION_STRING");
    let table = env_value("OPENDAL_SQLITE_TABLE");
    let key_field = env_value("OPENDAL_SQLITE_KEY_FIELD");
    let value_field = env_value("OPENDAL_SQLITE_VALUE_FIELD");

    let config = SqliteConfig::from_iter(config_pairs.clone()).expect("parse SQLite config");
    assert_eq!(
        config.connection_string.as_deref(),
        Some(connection_string.as_str())
    );
    assert_eq!(config.table.as_deref(), Some(table.as_str()));
    assert_eq!(config.key_field.as_deref(), Some(key_field.as_str()));
    assert_eq!(config.value_field.as_deref(), Some(value_field.as_str()));

    let op = Operator::from_iter::<Sqlite>(config_pairs.clone()).expect("build SQLite operator");
    assert_eq!(op.info().name(), table);

    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let namespace = format!("sqlite-env-{}-{unique}", std::process::id());
    let object = format!("{namespace}/object.bin");
    let renamed = format!("{namespace}/renamed.bin");
    let content = b"persisted through the configured SQLite table".to_vec();

    op.write(&object, content.clone()).await.unwrap();
    let meta = op.stat(&object).await.unwrap();
    assert_eq!(meta.mode(), EntryMode::FILE);
    assert_eq!(meta.content_length(), content.len() as u64);
    assert_eq!(op.read(&object).await.unwrap().to_vec(), content);

    let reopened =
        Operator::from_iter::<Sqlite>(config_pairs.clone()).expect("rebuild SQLite operator");
    assert_eq!(reopened.read(&object).await.unwrap().to_vec(), content);

    let mut conn = SqliteConnection::connect_with(
        &SqliteConnectOptions::from_str(&connection_string).unwrap(),
    )
    .await
    .unwrap();

    let select = format!(
        "SELECT {} FROM {} WHERE {} = ?",
        quote_identifier(&value_field),
        quote_identifier(&table),
        quote_identifier(&key_field),
    );
    let stored: Option<Vec<u8>> = sqlx::query_scalar(sqlx::AssertSqlSafe(select.clone()))
        .bind(&object)
        .fetch_optional(&mut conn)
        .await
        .unwrap();
    assert_eq!(stored, Some(content.clone()));

    reopened.rename(&object, &renamed).await.unwrap();
    assert!(!reopened.exists(&object).await.unwrap());
    assert_eq!(reopened.read(&renamed).await.unwrap().to_vec(), content);

    let old_row: Option<Vec<u8>> = sqlx::query_scalar(sqlx::AssertSqlSafe(select.clone()))
        .bind(&object)
        .fetch_optional(&mut conn)
        .await
        .unwrap();
    assert_eq!(old_row, None);

    let renamed_row: Option<Vec<u8>> = sqlx::query_scalar(sqlx::AssertSqlSafe(select))
        .bind(&renamed)
        .fetch_optional(&mut conn)
        .await
        .unwrap();
    assert_eq!(renamed_row, Some(content.clone()));

    reopened.delete(&renamed).await.unwrap();
    assert!(!reopened.exists(&renamed).await.unwrap());
    let deleted: Option<Vec<u8>> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {} FROM {} WHERE {} = ?",
        quote_identifier(&value_field),
        quote_identifier(&table),
        quote_identifier(&key_field),
    )))
    .bind(&renamed)
    .fetch_optional(&mut conn)
    .await
    .unwrap();
    assert_eq!(deleted, None);
}
