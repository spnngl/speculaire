# Agent memory in the bench

Why `just bench` measures the agent's `anon` at 115–122 MiB against Spegel's 21–23 MiB (D114), measured on 2026-11-30. It backs D217, which drops secure mode.

## Method

- **Run:** `speculaire-loadgen peer --size-mib 64 --pulls 10` (D116) in the `profile` image on an aarch64 Mac, each agent wrapped in a script that samples `RssAnon` from `/proc/<pid>/status` every 50 ms. Builds: `just musl` as released (D46, `MI_SECURE=4`), the same with the `mimalloc` crate's `secure` feature removed, and the `profile` image's glibc build.
- **Heap:** `just valgrind`'s DHAT of the same run with a 16 MiB blob. Its glibc build has no mimalloc: DHAT sees the heap, never the allocator's overhead.

## Peak `RssAnon` by allocator (MiB)

| Agent | glibc | mimalloc | mimalloc secure (D46) |
|---|---|---|---|
| puller | 6.4 | 18.2, 19.5 | 54.1, 61.7, 76.0, 80.9, 81.1 |
| holder | 3.7 | 7.8, 8.4 | 22.8, 23.0, 24.2, 24.9 |
| reflector, idle | 2.1 | 6.2, 6.4 | 7.7, 8.6, 8.6, 8.6 |

Times to last byte do not depend on the build: 74–129 ms at p50, on a machine other jobs shared.

## Findings

- **The heap is small.** DHAT puts the puller's peak heap at 2.4 MB, with a 16 MiB blob; its buffers do not grow with the blob. Its churn is large transient buffers: hyper's read buffer of the peer fetch, grown up to 1 MiB (120 MB over 798 blocks), `speculaire_runtime::content::read_span`'s 256 KiB reads (84 MB over 320), and rustls's 16 KiB records.
- **Secure mode triples the anon** of every agent that moves blobs, the puller 3–4×. mimalloc's committed peak in the puller was 126 MiB (`MIMALLOC_SHOW_STATS=1`), for that 2.4 MB of heap. Likely cause, not isolated: in secure mode a page extends its free list into fresh memory half the time instead of reusing freed blocks, and hands blocks out in random order (mimalloc v3.3.2, as vendored by `libmimalloc-sys` 0.1.49, `src/page.c:532`, `:866`), so a churn of large buffers touches far more pages.
- **Options do not close it:** `MIMALLOC_PURGE_DELAY=0` brings the secure puller to 41–49 MiB; `MIMALLOC_PAGE_FULL_RETAIN=0` and `TOKIO_WORKER_THREADS=2` change nothing beyond the noise, with one pull at a time.
- **Workers add `anon` under concurrent pulls:** with 4 pulls at a time, plain mimalloc, the puller's peak falls from 6.9–7.7 MiB with 10 workers to 5.5 with 4, since each worker that runs a pull keeps its own heap of freed buffers. D245 caps the workers at 4.
- **The bench pulls more at once** than this run, from upstream too, and gates each image: its 115–122 MiB fits a 3–4× factor over the same churn.
