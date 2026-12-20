#!/usr/bin/env bash
# Update portofolio-rust di server: backup DB -> git pull -> build -> restart (opsional)
# Pakai: ./update.sh            (restart manual setelahnya)
#        SERVICE=portofolio ./update.sh   (sekalian restart systemd service)
set -euo pipefail
cd "$(dirname "$0")"

DB="${DATABASE_PATH:-portfolio.db}"
if [ -f "$DB" ]; then
  cp "$DB" "$DB.bak-$(date +%Y%m%d-%H%M%S)"
  echo "Backup DB: $DB.bak-$(date +%Y%m%d-%H%M%S)"
fi

git pull --ff-only
cargo build --release

if [ -n "${SERVICE:-}" ]; then
  sudo systemctl restart "$SERVICE"
  echo "Service $SERVICE direstart."
else
  echo "Build beres. Restart service-nya manual, atau jalankan ulang dengan SERVICE=nama-service."
fi
