#!/bin/bash

# Auto-commit and push script for cron
# This script checks for changes, commits them, and pushes to remote
# Designed to be run by cron periodically

PROJECT_DIR="/media/liuxu/data/code/github/xtool"
cd "$PROJECT_DIR" || exit 1

# Check if there are any changes (staged or unstaged)
if ! git status --porcelain | grep -q '^[^ ]'; then
    # No changes to commit
    exit 0
fi

# Check if remote exists
if ! git remote | grep -q '^origin$'; then
    exit 0
fi

# Stage all changes
git add -A

# Generate commit message based on recent commits
LAST_MSG=$(git log --oneline -1 2>/dev/null | cut -d' ' -f2-)
if [ -z "$LAST_MSG" ]; then
    COMMIT_MSG="Auto-commit: Update files"
else
    COMMIT_MSG="Auto-commit: $LAST_MSG"
fi

# Create commit with Claude attribution
git commit -m "$COMMIT_MSG" -m "Co-Authored-By: Claude Sonnet 4.5 <noreply@anthropic.com>"

# Push to remote (using proxychains for VPN)
proxychains git push
