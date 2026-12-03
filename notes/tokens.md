# Token use

One row per measured session, newest last (`python3 tools/tokens.py`). Each call re-reads the whole context, so re-read ≈ mean context × calls.

| When | Session | Calls | Context at first plan | Peak | Mean | Compactions | Re-read | Above 200k |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-11-18 14:35 | 07850e6c | 254 | 155k (call 31) | 659k | 398k | 1 | 100.3M | 53% |
| 2026-11-19 00:05 | 07850e6c | 613 | 155k (call 31) | 693k | 287k | 4 | 174.9M | 41% |
| 2026-11-19 08:01 | 07850e6c | 806 | 155k (call 31) | 693k | 256k | 6 | 204.5M | 35% |
| 2026-12-01 23:33 | 4a864793 | 615 | 136k (call 31) | 321k | 154k | 6 | 92.8M | 4% |
| 2026-12-02 23:13 | 07850e6c | 2628 | 155k (call 31) | 738k | 301k | 15 | 783.9M | 42% |
| 2026-12-03 00:24 | 07850e6c | 2682 | 155k (call 31) | 738k | 297k | 15 | 790.8M | 41% |
| 2026-12-03 12:48 | 07850e6c | 2832 | 155k (call 31) | 738k | 291k | 16 | 816.3M | 40% |
| 2026-12-03 18:24 | 07850e6c | 3103 | 155k (call 31) | 738k | 278k | 19 | 856.0M | 38% |
