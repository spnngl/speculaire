# To decide

Open questions, each with a proposed default. Once a question is answered, record the answer as a decision (`docs/decisions/README.md`) and delete the question.

## Agent memory

- **Does D46's secure mode stay, now that it triples the agent's memory?** D46 is to be revisited when `just bench` shows the allocator costing more than the release bar. In a peer pull, the agent's `anon` peaks at 54–81 MiB under secure mimalloc, 18–20 MiB under plain mimalloc, 6 MiB under glibc, for 2.4 MB of heap (`docs/research/agent-memory.md`); the bench's 115–122 MiB against Spegel's 21–23 MiB (D114) fits that factor. Plain mimalloc also saves the reflector about 90 MiB (`docs/research/reflector-memory.md`), and loses secure mode's guard pages, encoded free lists and random allocation order. [Plain mimalloc, after a `just bench` confirms the agent's `anon` near Spegel's. Amends D46, D206.]

