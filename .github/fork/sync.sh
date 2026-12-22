#!/usr/bin/env bash
# Carry only the delta between two official stable release trees into the fork.
set -euo pipefail
repo=Koimsurai/Arke
read -r previous base < .github/fork/upstream
tag=$(gh api "repos/$repo/releases/latest" --jq .tag_name)
stable='^v[0-9]+\.[0-9]+\.[0-9]+$'
[[ $previous =~ $stable && $base =~ ^[0-9a-f]{40}$ && $tag =~ $stable ]]
upstream="https://github.com/$repo.git"
git fetch --no-tags "$upstream" "refs/tags/$tag"
next=$(git rev-parse 'FETCH_HEAD^{commit}')
if [[ $tag == "$previous" ]]; then
  [[ $next == "$base" ]] || { echo "::error::Upstream retagged $tag"; exit 1; }
else
  [[ $(printf '%s\n' "$previous" "$tag" | sort -V | tail -1) == "$tag" ]]
  git merge-base --is-ancestor "$base" "$next"
  # Never import workflows, automation credentials or our release policy from upstream.
  git diff --binary --full-index --no-renames "$base" "$next" -- . \
    ':(exclude).github/workflows/**' ':(exclude).github/fork/**' > "$RUNNER_TEMP/changes.patch"
  if [[ -s "$RUNNER_TEMP/changes.patch" ]]; then
    git apply --index --3way "$RUNNER_TEMP/changes.patch" || {
      git diff --name-only --diff-filter=U
      echo "::error::Resolve upstream conflicts before publishing $tag"; exit 1
    }
  fi
  printf '%s %s\n' "$tag" "$next" > .github/fork/upstream
  git add .github/fork/upstream
  git -c user.name='github-actions[bot]' -c user.email='41898282+github-actions[bot]@users.noreply.github.com' \
    commit -m "Sync Arke stable $tag ($next)"
fi
grep -Fxq 'repo = "daxiaamu/Arke"' release.toml
grep -Fq 'RWQu4e49MWAnUx9fT8mSWjUx2f/crNrI/XWTxA1NveXxPEtm091hnvda' crates/app/src/update_sig.rs
grep -Fxq "version = \"${tag#v}\"" Cargo.toml
test -s crates/app/src/workspace/favorites_bar.rs
sha=$(git rev-parse HEAD)
# Keep the existing main untouched until the Windows checks pass. The bundle contains only
# the new commit, with the triggering commit already available to every job.
if [[ $sha != "$GITHUB_SHA" ]]; then
  git bundle create "$RUNNER_TEMP/sync.bundle" HEAD "^$GITHUB_SHA"
fi
releases=$(gh api "repos/$GITHUB_REPOSITORY/releases?per_page=100")
revision=1
while read -r name; do
  [[ $name == "$tag".* ]] || continue
  n=${name##*.}
  [[ $n =~ ^[1-9][0-9]*$ ]] || continue
  if (( n >= revision )); then revision=$((n + 1)); fi
done < <(jq -r '.[].tag_name' <<< "$releases")
if [[ $sha == "$GITHUB_SHA" && $FORCE != true ]] &&
   jq -e --arg sha "$sha" --arg prefix "$tag." \
     'any(.[]; (.draft == false) and (.target_commitish == $sha) and (.tag_name | startswith($prefix)))' \
     <<< "$releases" >/dev/null; then
  echo "Already released $sha"
  exit 0
fi
echo "sha=$sha" >> "$GITHUB_OUTPUT"
echo "revision=$revision" >> "$GITHUB_OUTPUT"
echo "version=${tag#v}.$revision" >> "$GITHUB_OUTPUT"
