#!/bin/zsh

set -e

NAME="$1"

if [ -z "$NAME" ]; then
    echo "Usage: ./scripts/review.sh <name>"
    exit 1
fi

BRANCH="review/$NAME"

echo "==> Checking develop..."
git checkout develop

echo "==> Running checks..."
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features

echo "==> Updating main..."
git checkout main
git pull origin main

echo "==> Creating review branch..."
git checkout -b "$BRANCH"

echo "==> Applying develop..."
git merge --squash develop

echo "==> Creating commit..."
git commit -m "feat: $NAME"

echo "==> Pushing..."
git push -u origin "$BRANCH"

echo "==> Done."
echo "Create PR: $BRANCH -> main"