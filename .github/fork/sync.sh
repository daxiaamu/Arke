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
  # Keep the fork's automation, branding and generated icons across upstream releases.
  git diff --binary --full-index --no-renames "$base" "$next" -- . \
    ':(exclude).github/workflows/**' ':(exclude).github/fork/**' \
    ':(exclude)crates/app/assets/brand/arke*' ':(exclude)installer/wizard-*.bmp' \
    ':(exclude)packaging/linux/icons/arke-*.png' > "$RUNNER_TEMP/changes.patch"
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
grep -Fxq 'AppName=木栏' installer/arke.iss
grep -Fxq 'AppId={{5A55CF17-B97C-45BD-B81D-0F05CB6D42E2}' installer/arke.iss
grep -Fq 'daxiaamu.Mulan' crates/platform/src/windows/app_id.rs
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
# The pre-rename signing rehearsal already used v0.15.0.1. Never reuse a signed version.
if [[ $tag == v0.15.0 ]]; then revision=2; fi
while read -r name; do
  [[ $name == "$tag".* ]] || continue
  n=${name##*.}
  [[ $n =~ ^[1-9][0-9]*$ ]] || continue
  if (( n >= revision )); then revision=$((n + 1)); fi
done < <(jq -r '.[].tag_name' <<< "$releases")
# GitHub can return a branch name in target_commitish. Compare the published tag's tree
# so documentation or workflow-only changes never generate an unnecessary client update.
if [[ $sha == "$GITHUB_SHA" && $FORCE != true && $revision -gt 1 ]]; then
  released=$(jq -r --arg prefix "$tag." \
    '.[] | select(.draft == false) | .tag_name | select(startswith($prefix))' <<< "$releases" | sort -V | tail -1)
  if [[ -n $released && $released =~ ^v[0-9]+\.[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    published=$(git rev-parse "refs/tags/$released^{commit}")
    if git diff --quiet "$published" "$sha" -- . ':(exclude).github/workflows/**' \
        ':(exclude).github/fork/**' ':(exclude)README*.md' ':(exclude)docs/**'; then
      echo "Already released $released"
      exit 0
    fi
  fi
fi
echo "sha=$sha" >> "$GITHUB_OUTPUT"
echo "revision=$revision" >> "$GITHUB_OUTPUT"
echo "version=${tag#v}.$revision" >> "$GITHUB_OUTPUT"
