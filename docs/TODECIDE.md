# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

## On containerd, a peer's wrong blob fails every pull of it that starts before the garbage collector runs (D244)

`e2e/tests/fetch.rs`'s `a_peer_that_serves_a_corrupted_blob_is_denied_with_a_warning_and_an_audit_event` fails now and then on containerd 2.4: B's retry fails with the same wrong digest as its first pull, 84 ms later on `main` at `c5522b54` (run 47809250945, unit mode, `unexpected commit digest sha256:ccfacde7…, expected sha256:e49a3462…`) and 0.72 s later on #409 (run 47879572904, DaemonSet mode, `sha256:fd3cf00a…` both times). D244 says the retry starts over; it does not, while containerd keeps the ingest. At v2.4.3:

1. The mirror fails the body before its last chunk (`crates/mirror/src/fetch.rs:423-426`). containerd's reader reopens at its offset with `Range` (`core/remotes/docker/httpreadseeker.go:86-103`); the mirror answers that `Range` 404 (`crates/mirror/src/pulls.rs:215-221`, and the 60 s `BROKEN_FOR` memo), so the next host, upstream, sends the last chunk (`core/remotes/docker/fetcher.go:346-363`). The ingest now holds A's wrong bytes and upstream's tail, the whole size, and `Commit` fails (`core/content/helpers.go:247-252`). The local store keeps the ingest (`plugins/content/local/writer.go:134-136`).
2. The ingest's ref is the digest's (`layer-sha256:<hex>`, `core/remotes/handlers.go:80-113`), so the next pull of the blob opens the same ingest and, its offset at the size, commits it without a request (`core/remotes/handlers.go:162-168`): the same wrong digest. The mirror sees no request, so its 404 rule cannot help.
3. Only the garbage collector ends it: the pull's lease is deleted, not synchronously, when the transfer ends (`core/transfer/local/transfer.go:137-168`), and the next collection, at least 245 ms later and about 1 s on a busy node (`plugins/gc/scheduler.go:334-350`), aborts the ingest (`core/metadata/gc.go:712-718`, `core/metadata/content.go:929-959`). The test retries at once, so it races that collection.

kubelet's first back-off, 10 s, outlasts the window, so a pod still sees one failed pull. A second pod pulling the same image on the node within the window fails too. CRI-O is not affected: it keeps no partial blob (D67).

Options:

- **A. Accept, fix the test and D244's Cost** (proposed default): `nodes.pulled` after a failed pull waits until `ctr -n k8s.io content active` no longer lists the layer, then pulls, as kubelet's back-off does. D244's Cost becomes: a peer's wrong blob fails each pull of it on the node until containerd's next garbage collection, about a second. Report the kept ingest upstream: a digest mismatch at `Commit` could discard it.
- **B. The agent aborts the ingest:** after a body it failed, the agent finds the ingest whose expected digest is the blob's (`Content.ListStatuses`) and calls `Content.Abort` once the pull releases it. It still races a retry that starts before the abort, and it is code against a containerd bug.
- **C. The mirror answers the resume differently:** a `Range` of a broken digest answered `200`, `416` or `5xx`, or a refusal per client for N seconds. None helps: any error sends containerd to the next host, and a complete ingest makes no request.
