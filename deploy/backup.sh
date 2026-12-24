#!/usr/bin/env bash
set -euo pipefail

db_path="${DB_PATH:-/var/lib/golden-token/golden_token.db}"
backup_dir="${BACKUP_DIR:-/var/backups/golden-token}"
retention_days="${RETENTION_DAYS:-7}"
mkdir -p "$backup_dir"
timestamp="$(date -u +%Y%m%dT%H%M%SZ)"
backup_file="$backup_dir/golden_token-$timestamp.db"
temporary_file="$backup_dir/.golden_token-$timestamp.tmp"
sqlite3 "$db_path" ".backup '$temporary_file'"
mv "$temporary_file" "$backup_file"
find "$backup_dir" -name 'golden_token-*.db' -mtime "+$retention_days" -delete
