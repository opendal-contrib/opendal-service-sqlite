#!/usr/bin/env bash
#
# Copyright 2026 opendal-contrib authors
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$repo_root/tests/sqlite/data.sql"
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

db_path="$tmp_dir/test.db"
sqlite3 "$db_path" < "$fixture"

export OPENDAL_SQLITE_CONNECTION_STRING="file://$db_path"
export OPENDAL_SQLITE_TABLE=data
export OPENDAL_SQLITE_KEY_FIELD=key
export OPENDAL_SQLITE_VALUE_FIELD=data

cd "$repo_root"
cargo test --test sqlite_env -- --ignored --nocapture
