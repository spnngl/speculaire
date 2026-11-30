# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

## Registry headers

- **Does the mirror send `registry.headers` to the token realm?** D88 sends an endpoint's headers, `registry.headers` and its `hosts.toml` host's `header`, only to the endpoint's own `host:port`: the token request to a Bearer challenge's `realm` carries none of them (`crates/registry/src/client.rs:267-270`). containerd v2.3.7 gives a host's headers to its authorizer (`core/remotes/docker/config/hosts.go:204-205`), which sets them on every token request (`core/remotes/docker/auth/fetch.go:127`, `:178`), wherever the realm is. Headers can hold secrets, and the registry's challenge picks the realm, which may be on another host. A registry whose token server needs the headers then works through containerd and fails through the mirror. Options: no headers to the realm (D88); headers to a realm on the endpoint's own `host:port` only; headers to any realm, as containerd. [No headers, until a user reports a registry whose token server needs them. Either other option amends D88 and moves a trust boundary of `docs/security.md`.]

