# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

## containerd's default `config_path` sends no pull to the mirror, and the agent starts (D15, D86)

On a kind node, whose containerd 2.3.4 config of version 2 sets no `config_path`, the agent starts, `configure` writes `/etc/containerd/certs.d/_default/hosts.toml`, and no pull reaches the mirror: `speculaire_mirror_requests_total` stays 0 while busybox pulls (found by the quickstart, v0.2 step 07). At v2.3.7, the images plugin sets the unset key to `/etc/containerd/certs.d:/etc/docker/certs.d` (`plugins/cri/images/plugin.go:69-71`). The local pull splits that list (`internal/cri/server/images/image_pull.go:497-503`), but the transfer service, CRI's default, passes it whole as one root (`image_pull.go:316`, `core/transfer/registry/registry.go:127-128`), so it finds no `hosts.toml`. `crates/registry-config/src/containerd/config.rs:204-209` reads the same default as two roots, and the preflight (`crates/runtime/src/containerd/settings.rs`) refuses only `mirrors` on 2.3 and an empty `registry_config_path` on 2.4. The e2e node images set `config_path` (`e2e/node/containerd/Containerfile:42`), so e2e never ran this case.

Options:

- **A. Refuse a `config_path` that is a list while CRI pulls through the transfer service** (proposed default): the preflight and `check-config` name the key and tell to set it to `/etc/containerd/certs.d`, on 2.3 from the file, on 2.4 from the exports. Report the split upstream.
- **B. Write the mirror entry where containerd looks:** none exists while the list is one path.
- **C. Document only:** the quickstart and install pages set `config_path`; a node that does not loses the mirror silently.
