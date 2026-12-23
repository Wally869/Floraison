# Performance Metrics

**Last Updated**: 2026-12-23

Best of 7 runs for each preset. WASM in Node 22 on a cloud container, not optimized with `wasm-opt`. The time includes the copy of the buffers to JavaScript. A browser on a phone is slower.

| Preset | Triangles | Time (ms) |
| --- | ---: | ---: |
| Lily | 3 086 | 9.9 |
| Tulip | 3 856 | 11.5 |
| Rose | 6 557 | 27.9 |
| Daisy | 13 521 | 54.2 |
| Sunflower | 34 900 | 84.1 |
| Foxglove | 80 809 | 80.5 |
| Giant allium | 113 841 | 42.5 |
| Queen Anne's lace | 105 242 | 55.5 |
| Yarrow | 127 951 | 90.6 |
| Astilbe | 212 182 | 87.4 |
| Rose bush | 204 559 | 140.1 |
| Wisteria tree (slowest) | 293 867 | 376.3 |
| Weeping cherry | 339 007 | 147.3 |
| Jacaranda (most triangles) | 364 054 | 199.7 |
| Cherry tree | 318 304 | 285.7 |

These times are with the release profile (`opt-level = 'z'`). Petal overlap and different petals for each flower make generation slower than before: up to 12 flower variants are generated for each plant. On trees, the wood takes about a third to two thirds of the time.

The UI tests limit each preset to 400 000 triangles.

## To decrease the load

- Decrease the petal resolution.
- Use the "Fill a region" option with a smaller count, not "Indefinite".
- Decrease the branch count, above all in compound patterns.
- Set shadows to off.
