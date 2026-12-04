# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

## Node links

- **Do node links outlive one request?** D215's revisit condition is met: on the real cluster (D35's second run), signing handshakes with the kubelet's RSA-2048 key took 40% of a reflector node's CPU in the first minute, when every agent's start-up discovery (D121) asks peers for referrers and artifacts. `fetch::ask` opens a TCP connection and a full mutual TLS handshake per request (`crates/mirror/src/fetch.rs`), and a referrers list asks up to 4 holders (D126). Resuming sessions skips the certificate check D215 keeps; a link kept open checks once, so a CA swapped in reaches it only when it closes. [Keep one HTTP/1.1 link per holder, idle for at most a few seconds and closed on an identity or CA reload; resume no session.]
