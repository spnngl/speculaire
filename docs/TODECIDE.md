# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

## Agent memory

- **Does D46's secure mode stay, now that it triples the agent's memory?** D46 is to be revisited when `just bench` shows the allocator costing more than the release bar. In a peer pull, the agent's `anon` peaks at 54–81 MiB under secure mimalloc, 18–20 MiB under plain mimalloc, 6 MiB under glibc, for 2.4 MB of heap (`docs/research/agent-memory.md`); the bench's 115–122 MiB against Spegel's 21–23 MiB (D114) fits that factor. Plain mimalloc also saves the reflector about 90 MiB (`docs/research/reflector-memory.md`), and loses secure mode's guard pages, encoded free lists and random allocation order. [Plain mimalloc, after a `just bench` confirms the agent's `anon` near Spegel's. Amends D46, D206.]

## Registry headers

- **Does the mirror send `registry.headers` to the token realm?** D88 sends an endpoint's headers, `registry.headers` and its `hosts.toml` host's `header`, only to the endpoint's own `host:port`: the token request to a Bearer challenge's `realm` carries none of them (`crates/registry/src/client.rs:267-270`). containerd v2.3.7 gives a host's headers to its authorizer (`core/remotes/docker/config/hosts.go:204-205`), which sets them on every token request (`core/remotes/docker/auth/fetch.go:127`, `:178`), wherever the realm is. Headers can hold secrets, and the registry's challenge picks the realm, which may be on another host. A registry whose token server needs the headers then works through containerd and fails through the mirror. Options: no headers to the realm (D88); headers to a realm on the endpoint's own `host:port` only; headers to any realm, as containerd. [No headers, until a user reports a registry whose token server needs them. Either other option amends D88 and moves a trust boundary of `docs/security.md`.]

