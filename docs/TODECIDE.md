# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

- **D180's gap on CRI-O 1.38.** CRI-O's main, 1.38.0 on NRI v0.12.5, rejects the first container created after the agent stops, which fails `gate.rs:1415` in `next-runtimes.yml` (D249). Proposed default: when the e2e pins CRI-O 1.38, revisit D180 and D198 for it, assert the rejection on CRI-O 1.38 and later, and mark the gap closed for them in `docs/operations.md` § Break glass and `docs/security.md`.
