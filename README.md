# VectorCraft plug-in for MYOG sewing patterns

For sewing your own bags and outdoor gear: MYOG is short for "make your own gear". **Seam Allowance** draws cutting
lines and alignment marks on pattern pieces. **Gusset from Path** turns a panel's outline into the gusset, the strip
that sews around it. Find both commands in **Object › Plug-ins › MYOG**, or right-click a selected shape.

## Install

1. Download `myog.wasm` from the [latest release](https://github.com/mostlyobvious/vectorcraft-myog/releases/latest).
2. In VectorCraft, choose **Object › Plug-ins › Install Plug-in…** and pick the downloaded file.
3. Approve the permissions.

## Seam Allowance

Draw each piece at its finished size, select one or more, and run the command. Each piece becomes a group with its seam
line, a grey cutting line and red alignment marks. The allowance is 10 mm unless you change it.

![A bag's side panel with an open top, a grey cutting line around it and red alignment marks where its corners start and
end.](docs/seam-allowance.svg)

- Leave a shape open where the piece has no seam, such as the opening of a bag. That side gets no allowance.
- Marks show where the seam line bends, starts to curve, or meets at a corner that is not square.
- To also mark where a shorter side ends along a longer one, select both pieces. They need two or more sides in a row of
  the same length, within 1 mm.
- After changing a seam line, select the whole group and run the command again.
- Shapes inside a selected piece, such as drill holes and fold lines, are left alone. To add an allowance to a
  pocket drawn on a panel, select only the pocket.
- On an open shape, the cutting line crosses itself inside notches and inward curves narrower than twice the allowance.

## Gusset from Path

Select one panel, with or without its allowance, and run the command. The strip appears below it, 60 mm wide with a
10 mm allowance on every side unless you change them. Each point on the seam line gets a number on the panel, and the
same number and a notch on the strip.

![A side panel with its points numbered 1 to 6. Below it, the gusset strip, with the same numbers and the length between
them.](docs/gusset.svg)

- Leave the panel open for a bag without a gusset across the top.
- To add a notch, add a point to the seam line first.
- On a closed panel, the strip's ends join at point 1. To move the join, start the path at another point.
- After changing the panel, delete the strip and the panel's numbers, then run the command again.
- A panel with more than about 50 points goes over VectorCraft's limit, and nothing is drawn.

The idea comes from the
[Unroll to Straight extension](https://github.com/pricklygorse/Inkscape-Unroll-to-Straight-Extension) for Inkscape by
[Prickly Gorse](https://www.myogtutorials.com). The code here is written from scratch.

## Print on A4

VectorCraft can split a large pattern across several A4 sheets. Set the artboard to a size that fills them:

| Sheets (across × down) | Artboard      |
| ---------------------- | ------------- |
| 1 × 1                  | 200 × 287 mm  |
| 2 × 1                  | 390 × 287 mm  |
| 2 × 2                  | 390 × 564 mm  |
| One more across        | 190 mm wider  |
| One more down          | 277 mm taller |

1. In **File › Print**, choose A4 portrait and **Tile Imageable Areas** at 100% scale, with a 5 mm unprintable margin
   and a 10 mm overlap.
2. Turn on **View › Show Print Tiling** and move pieces that fit on one sheet off the joins.
3. Draw a few small crosses in the middle of each overlap. The first overlaps are centred 195 mm from the artboard's
   left edge and 282 mm from its top.
4. Draw a 100 mm square to check the scale, then print. Keep the scale at 100% in your printer's own dialog too.
5. Measure the square, then tape the sheets together by the crosses, not by the paper edges.

Cut along the middle of the cutting line.

## Development

Install [devenv](https://devenv.sh), which provides the build tools, and VectorCraft, which runs the tests.

### Build

```
devenv shell -- cargo build --release --target wasm32-unknown-unknown
```

The plug-in is in `target/wasm32-unknown-unknown/release/myog.wasm`.

### Test

```
devenv test
```

To find code the tests don't check, let `cargo-mutants` break it one small change at a time:

```
devenv shell -- cargo mutants -j 6
```

`mutants.out/missed.txt` should be empty.

### How VectorCraft behaves

Checked with VectorCraft 0.25.3. Its plug-in guide is `docs/plugins.md` in
[its repository](https://github.com/storytold/vectorcraft).

- Plug-ins and commands work in points, also in a millimetre document. 1 mm is 72/25.4 points.
- `object.path.offsetPath` takes no object ids. It offsets the selection, so call `select.set` first. The new line lands
  in the same group as the original.
- `paint.setFill`, `paint.setStroke` and `stroke.set` also change the next shape you draw. Pass `objectOnly` to change
  only the given object.
- A run may use 50 million instructions, plus 4,000 for each byte of the selected shapes' data. Each command call costs
  10,000. VectorCraft stops a run that goes over and changes nothing in the drawing. Seam Allowance handled 31 pieces
  with four sides and one round corner in one run, but not 32.
