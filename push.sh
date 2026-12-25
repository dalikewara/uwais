#!/bin/sh

BRANCH=$(git symbolic-ref --short HEAD 2>/dev/null || git rev-parse --abbrev-ref HEAD)

if [ -z "$BRANCH" ] || [ "$BRANCH" = "HEAD" ]; then
    echo "Error: Could not determine active branch (detached HEAD?)" >&2
    exit 1
fi

git pull origin "$BRANCH" || true
git add . || true
git status || true

if [ -n "$1" ]; then
    git commit -m "$1" || true
else
    git commit -m "update some scripts" || true
fi

git push -u origin "$BRANCH"
