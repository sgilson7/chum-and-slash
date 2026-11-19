# Token use

One row per measured session, newest last (`python3 tools/tokens.py`). Each call re-reads the whole context, so re-read ≈ mean context × calls.

| When | Session | Calls | Context at first plan | Peak | Mean | Compactions | Re-read | Above 200k |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-11-18 14:35 | 07850e6c | 254 | 155k (call 31) | 659k | 398k | 1 | 100.3M | 53% |
| 2026-11-19 00:05 | 07850e6c | 613 | 155k (call 31) | 693k | 287k | 4 | 174.9M | 41% |
| 2026-11-19 08:01 | 07850e6c | 806 | 155k (call 31) | 693k | 256k | 6 | 204.5M | 35% |
