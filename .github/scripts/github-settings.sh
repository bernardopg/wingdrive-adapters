#!/usr/bin/env bash
# Applies the settings that live outside git: merge options, features, scanning, environments and the
# rulesets in .github/rulesets. Safe to run again: it updates each ruleset by name.
# Usage: .github/scripts/github-settings.sh [owner/repo]   (needs `gh auth login` as an admin)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
repo="${1:-bernardopg/wingdrive-adapters}"
owner_id=$(gh api "users/${repo%%/*}" --jq .id)
step() { printf '==> %s\n' "$*"; }

step "Features, merge options and secret scanning"
gh api -X PATCH "repos/$repo" --input - > /dev/null <<'JSON'
{
	"has_issues": true, "has_discussions": true, "has_projects": true, "has_wiki": false,
	"allow_squash_merge": true, "allow_merge_commit": false, "allow_rebase_merge": false,
	"squash_merge_commit_title": "PR_TITLE", "squash_merge_commit_message": "PR_BODY",
	"allow_auto_merge": true, "allow_update_branch": true, "delete_branch_on_merge": true,
	"security_and_analysis": {
		"secret_scanning": { "status": "enabled" },
		"secret_scanning_push_protection": { "status": "enabled" },
		"secret_scanning_non_provider_patterns": { "status": "enabled" },
		"secret_scanning_validity_checks": { "status": "enabled" }
	}
}
JSON
gh api -X PUT "repos/$repo/vulnerability-alerts"
gh api -X PUT "repos/$repo/private-vulnerability-reporting"

step "CodeQL default setup"
gh api -X PATCH "repos/$repo/code-scanning/default-setup" --input - > /dev/null <<'JSON'
{ "state": "configured", "languages": ["actions", "python"], "query_suite": "extended" }
JSON

# A published index never changes: its assets and its tag are locked.
step "Immutable releases"
gh api -X PUT "repos/$repo/immutable-releases"

# registry-publish holds the signing key and waits for the owner on every run. discord only holds the
# webhook. Both accept main alone.
environment() { # <name> <reviewers>
	step "Environment $1"
	gh api -X PUT "repos/$repo/environments/$1" --input - > /dev/null <<JSON
{ "reviewers": $2, "deployment_branch_policy": { "protected_branches": false, "custom_branch_policies": true } }
JSON
	if ! gh api "repos/$repo/environments/$1/deployment-branch-policies" --jq '.branch_policies[].name' | grep -qx main; then
		gh api -X POST "repos/$repo/environments/$1/deployment-branch-policies" -f name=main -f type=branch > /dev/null
	fi
}
environment registry-publish "[{\"type\":\"User\",\"id\":$owner_id}]"
environment discord "[]"

for file in .github/rulesets/*.json; do
	name=$(jq -r .name "$file")
	id=$(gh api "repos/$repo/rulesets" --jq ".[] | select(.name == \"$name\") | .id")
	if [ -n "$id" ]; then
		step "Update ruleset '$name'"
		gh api -X PUT "repos/$repo/rulesets/$id" --input "$file" > /dev/null
	else
		step "Create ruleset '$name'"
		gh api -X POST "repos/$repo/rulesets" --input "$file" > /dev/null
	fi
done
