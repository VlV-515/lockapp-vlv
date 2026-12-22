#!/usr/bin/env bash
# Uploads the prepared files. SourceForge asks for the password of the given user.
set -euo pipefail

USERNAME="${1:-}"
PROJECT_NAME="${2:-lockapp-vlv}"
if [[ -z "$USERNAME" ]]; then
  echo "Usage: ./scripts/publish-sourceforge.sh <username> [project-name]" >&2
  exit 64
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"
FOLDER="$ROOT_DIR/dist/sourceforge/v$VERSION"

if [[ ! -d "$FOLDER" ]]; then
  "$ROOT_DIR/scripts/prepare-sourceforge-release.sh"
fi
(cd "$FOLDER" && shasum -a 256 -c ./*.sha256)

# Copies the folder itself, so its name is the version.
scp -r "$FOLDER" "$USERNAME@frs.sourceforge.net:/home/frs/project/$PROJECT_NAME/"

echo "Uploaded v$VERSION to $PROJECT_NAME"
