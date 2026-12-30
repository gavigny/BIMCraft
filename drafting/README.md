# Drafting examples

These examples start from an empty metric drawing. Each PNG pairs crops of actual vector PDF exports at the same magnification. Headings, captions and the close-up were added for comparison.

| Example | Before | After |
| --- | --- | --- |
| [Text note](text-leaders.png) | [One leader](examples/leaders-before.txt) | [Two leaders](examples/leaders-after.txt) |
| [Adjacent dimensions](dimension-ticks.png) | [Same two dimensions](examples/ticks.txt) | [Same two dimensions](examples/ticks.txt) |
| [Detail lines](detail-line-weights.png) | [Same drawing](examples/weights.txt) | [Same drawing](examples/weights.txt) |

Run each script in a fresh, empty directory with the corresponding build of `bimcraft-cli`. The scripts overwrite their named PDFs. Use separate directories for the two versions to keep both exports.

```sh
bimcraft-cli run --script ticks.txt
bimcraft-cli run --script weights.txt
bimcraft-cli run --script leaders-after.txt --save example.bimc
bimcraft-cli run example.bimc --script leaders-edit.txt
```

The [additional leader edits](examples/leaders-edit.txt) require the drawing saved by the two-leader script. They show custom elbows, a move, curved and straight lines, and removal. The original build rejects `leaders`, so its image shows the supported single-leader equivalent.

The dimension close-up shows the two separate ticks at their common reference. Detail lines in a drafting view now take the annotation weights automatically. The weights shown are the widths of the lower horizontal strokes in the PDF, in millimetres on paper. The dimension always uses annotation pen 4.
