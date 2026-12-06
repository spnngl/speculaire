#!/usr/bin/env bash
# Prints, as a Markdown list, every pin behind its upstream, and nothing when all are current (D246). The pins: each
# value under a `# renovate: datasource=… depName=…` comment, each image pinned by tag and digest in a Containerfile, a
# workflow or an e2e suite, and each action pinned by commit. A pin named `<name>_<major>_<minor>` stays on that minor
# (D63), any other image on its major; the rest compare to the newest release of their shape. Needs git, curl and jq.
set -euo pipefail

# The ERE of the versions shaped like $1 that keep its first $2 numbers: `1.36.7`, 2 → `^1\.36\.[0-9]+$`.
shape() {
    local rest=$1 out='^' n=0
    while [[ $rest =~ ^([^0-9]*)([0-9]+)(.*)$ ]]; do
        out+=${BASH_REMATCH[1]//./\\.}
        if ((n < $2)); then out+=${BASH_REMATCH[2]}; else out+='[0-9]+'; fi
        rest=${BASH_REMATCH[3]} n=$((n + 1))
    done
    printf '%s%s$' "$out" "${rest//./\\.}"
}

# The newest of the versions on stdin shaped like $1 that keep its first $2 numbers.
newest() { grep -E "$(shape "$1" "$2")" | sort -V | tail -n 1 || true; }

# The tags of image repository $1 (`<host>/<path>`) whose name holds $2: on Docker Hub the 100 pushed last, else all.
image_tags() {
    local host=${1%%/*} path=${1#*/} token next
    if [[ $host == docker.io ]]; then
        curl -fsS -G "https://hub.docker.com/v2/namespaces/${path%%/*}/repositories/${path#*/}/tags" \
            -d page_size=100 -d ordering=last_updated --data-urlencode "name=$2" | jq -r '.results[].name'
        return
    fi
    token=$(curl -fsS "https://$host/token?scope=repository:$path:pull" | jq -r .token)
    next="/v2/$path/tags/list?n=1000"
    while [[ -n $next ]]; do
        curl -fsS -D "$headers" -H "Authorization: Bearer $token" "https://$host$next" | jq -r '.tags[]'
        next=$(sed -nE 's/^[Ll]ink: <([^>]+)>.*/\1/p' "$headers" | tr -d '\r')
    done
}

# Each pin, once per file: `<datasource>\t<depName>\t<value>\t<numbers kept>\t<file>`.
pins() {
    git grep -n -A1 -E '# renovate: datasource=' -- justfile '*Containerfile' .github/workflows | awk '
        match($0, /datasource=[a-z-]+ depName=[^ ]+/) { split(substr($0, RSTART, RLENGTH), kv, /[= ]/); next }
        kv[2] != "" && match($0, /^[^ ]+-[0-9]+-/) {
            file = substr($0, 1, RLENGTH); sub(/-[0-9]+-$/, "", file); text = substr($0, RLENGTH + 1)
            keep = text ~ /^[a-z0-9]+_[0-9]+_[0-9]+ :=/ ? 2 : kv[2] == "docker" ? 1 : 0
            if (match(text, /"[^"]+"/)) value = substr(text, RSTART + 1, RLENGTH - 2)
            else if (match(text, /=[^ ]+/)) value = substr(text, RSTART + 1, RLENGTH - 1)
            sub(/@sha256:.*/, "", value)
            printf "%s\t%s\t%s\t%d\t%s\n", kv[2], kv[4], value, keep, file; kv[2] = ""
        }'
    git grep -oE '"?(docker|ghcr)\.io/[a-z0-9._/-]+:[A-Za-z0-9._-]+@sha256:' -- \
        '*Containerfile' .github/workflows 'e2e/src/*.rs' |
        sed -E 's/:"?/\t/; s/:([^:]*)@sha256:$/\t\1/' | grep -v $'\tghcr.io/spnngl/' |
        awk -F'\t' '{ printf "docker\t%s\t%s\t1\t%s\n", $2, $3, $1 }'
    git grep -E 'uses: [^ ]+@[0-9a-f]{40} # ' -- .github |
        sed -E 's/^([^:]+):.*uses: ([^/]+\/[^/@]+)[^@]*@[0-9a-f]{40} # ([^ ]+).*/github-releases\t\2\t\3\t0\t\1/'
}

headers=$(mktemp)
trap 'rm -f "$headers"' EXIT

pins | sort -u | awk -F'\t' '
    {
        key = $1 "\t" $2 "\t" $3 "\t" $4
        if (!(key in files)) order[++n] = key
        files[key] = files[key] (files[key] ? ", " : "") $5
    }
    END { for (i = 1; i <= n; i++) print order[i] "\t" files[order[i]] }' |
    while IFS=$'\t' read -r source dep value keep files; do
        case $source in
            crate)
                latest=$(curl -fsS -A 'speculaire pins (https://github.com/spnngl/speculaire)' \
                    "https://crates.io/api/v1/crates/$dep" | jq -r .crate.max_stable_version) ;;
            github-releases)
                latest=$(git ls-remote --tags --refs "https://github.com/$dep" | sed -E 's|.*refs/tags/v?||' |
                    newest "${value#v}" "$keep")
                latest=${latest:+${value%%[0-9]*}$latest} ;;
            git-refs)
                latest=$(git ls-remote "$dep" HEAD | cut -f1) ;;
            docker)
                filter=$(sed -E "s/^(([^0-9]*[0-9]+){$keep}[^0-9]*).*/\\1/" <<<"$value")
                latest=$(image_tags "$dep" "$filter" | newest "$value" "$keep") ;;
            *)
                echo "pins.sh: no check for datasource $source ($dep)" >&2
                exit 1 ;;
        esac
        [[ -z $latest || ${latest#v} == "${value#v}" ]] ||
            printf -- "- \`%s\` %s → %s (%s)\n" "$dep" "$value" "$latest" "$files"
    done
