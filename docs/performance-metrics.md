# Performance Metrics

**Last Updated**: 2026-12-22

Best of 7 runs for each preset. WASM in Node 22 on a cloud container, not optimized with `wasm-opt`. The time includes the copy of the buffers to JavaScript. A browser on a phone is slower.

| Preset | Triangles | Time (ms) |
| --- | ---: | ---: |
| Lily | 3 104 | 0.8 |
| Tulip | 3 682 | 0.6 |
| Rose | 7 187 | 1.0 |
| Daisy | 13 446 | 2.5 |
| Sunflower | 34 466 | 6.6 |
| Foxglove | 85 295 | 9.5 |
| Giant allium | 115 730 | 17.7 |
| Queen Anne's lace | 195 720 | 24.9 |
| Yarrow | 223 780 | 33.4 |
| Astilbe (heaviest) | 383 960 | 57.0 |

These times are with `opt-level = 3`. The release profile uses `'z'`: about 8% slower, but the file is 11% smaller (103 kB compressed).

The UI tests limit each preset to 400 000 triangles.

## To decrease the load

- Decrease the petal resolution.
- Use the "Fill a region" option with a smaller count, not "Indefinite".
- Decrease the branch count, above all in compound patterns.
- Set shadows to off.
