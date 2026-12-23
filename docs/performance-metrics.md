# Performance Metrics

**Last Updated**: 2026-12-23

Best of 7 runs for each preset. WASM in Node 22 on a cloud container, not optimized with `wasm-opt`. The time includes the copy of the buffers to JavaScript. A browser on a phone is slower.

| Preset | Triangles | Time (ms) |
| --- | ---: | ---: |
| Lily | 5 602 | 5.9 |
| Tulip | 3 997 | 6.1 |
| Rose | 9 577 | 13.3 |
| Daisy | 15 837 | 27.3 |
| Sunflower | 35 911 | 43.1 |
| Foxglove | 165 010 | 76.6 |
| Giant allium | 56 330 | 15.6 |
| Queen Anne's lace | 118 992 | 42.3 |
| Yarrow | 147 724 | 43.3 |
| Astilbe | 206 788 | 52.9 |
| Rose bush | 194 180 | 67.2 |
| Wisteria tree | 370 894 | 187.4 |
| Weeping cherry | 339 007 | 86.8 |
| Jacaranda | 388 398 | 103.5 |
| Cherry tree | 310 362 | 103.6 |

These times are with the release profile (`opt-level = 3`). Petal overlap and different petals for each flower make generation slower than before: up to 12 flower variants are generated for each plant. On trees, the wood takes about a third to two thirds of the time.

The UI tests limit each preset to 400 000 triangles.

## To decrease the load

- Decrease the petal resolution.
- Use the "Fill a region" option with a smaller count, not "Indefinite".
- Decrease the branch count, above all in compound patterns.
- Set shadows to off.
