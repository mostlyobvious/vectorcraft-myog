# VectorCraft plug-in for MYOG sewing patterns

Draw sewing patterns for bags and outdoor gear in [VectorCraft](https://getartcraft.com/apps/vectorcraft). MYOG is
short for "make your own gear".

| Command | Result |
|---|---|
| Seam Allowance | Draws cutting lines and alignment marks on pattern pieces |
| Gusset from Path | Turns a panel's outline into the gusset, the strip that sews around it |
| Compare Seams | Measures how much two seam lines differ in length, in total or between points you pair |
| Match Marks | Adds numbered marks at equal distances along two seam lines |
| MYOG Materials TOML | Exports the area, lengths and number of copies of each piece |

Find the first four in **Object › Plug-ins › MYOG**, or right-click a selection. The last is a format in
**File › Export As**.

## Install

1. Download one or both files from the
   [latest release](https://github.com/mostlyobvious/vectorcraft-myog/releases/latest):

   | File | Adds |
   |---|---|
   | `myog.wasm` | The four pattern commands |
   | `myog_materials.wasm` | Material quantities in **File › Export As** |

2. In VectorCraft, choose **Object › Plug-ins › Install Plug-in…** and pick a downloaded file. Repeat for the other.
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
same number on the strip. Interior points get notches across the allowance unless you split the strip there.

![A side panel with its points numbered 1 to 6. Below it, the gusset strip, with the same numbers and the length between
them.](docs/gusset.svg)

- Leave the panel open for a bag without a gusset across the top.
- To add a notch, add a point to the seam line first.
- On a closed panel, the strip's ends join at point 1. To move the join, start the path at another point.
- After changing the panel, delete the strip and the panel's numbers, then run the command again.
- A panel with more than about 50 points goes over VectorCraft's limit, and nothing is drawn.

The idea of unrolling a panel into a strip comes from the
[Unroll to Straight extension](https://github.com/pricklygorse/Inkscape-Unroll-to-Straight-Extension) for Inkscape by
[Prickly Gorse](https://www.myogtutorials.com). The code here is written from scratch.

### Taper or split a gusset

**Start width** applies at point 1. The end width, labelled **Width at open end or closed panel split**, applies at
the last point of an open panel or at the split of a closed one. Leave it at 0 for a constant width.

**Split at point** takes a panel point number, not a distance. Leave it at 0 for one strip. A split gives each piece
its own cutting line and adds the chosen allowance to both sides of the join. Match the repeated numbers when sewing.

| Panel | Start width | End width | Split at point | Finished widths |
|---|---:|---:|---:|---|
| Open, 200 mm long | 60 mm | 40 mm | 0 | 60 → 40 mm |
| Open, point 2 at 40 mm of 200 mm | 60 mm | 40 mm | 2 | 60 → 56 mm, then 56 → 40 mm |
| Closed, split opposite point 1 | 60 mm | 40 mm | 3 | 60 → 40 mm, then 40 → 60 mm |

A closed taper needs a split so the ends meet at the same width. Both long edges follow the panel's sewing
length. Measure along the sloping edges, not down the middle of the strip or along its cutting line.

## Compare Seams

Select two seam lines and run **Compare Seams**. A is the lower line in the stacking order, B the upper one.
Leave **Point pairs** blank to compare total lengths. The result appears in a notice without changing the drawing.

To check where the pieces line up, count points from 1 in each line's drawing direction, as in **Gusset from Path**.
Enter only the interior points you want to match, in sewing order. For example, `2:3 4:5` pairs A's second point
with B's third, then A's fourth with B's fifth. Start and end are automatic. A closed line returns to point 1.
If B runs the other way, check **Read upper path B backwards** and count down its original numbers, e.g. `2:5 4:3`.

Suppose both seams measure 200 mm. Point 2 on A lies at 80 mm and point 3 on B at 90 mm. Enter `2:3` to get
this notice:

```text
mm A 200.00, B 200.00 | B-A interval / cumulative | 2:3 +10.00/+10.00 | end -10.00/+0.00
```

Each pair of numbers after a label gives two differences:

| Up to | B minus A since the previous mark | B minus A since the start |
|---|---:|---:|
| `2:3` | +10 mm | +10 mm |
| End | −10 mm | 0 mm |

B has 10 mm extra before the mark and falls 10 mm short after it. If the notice would exceed VectorCraft's
200-character limit, the command asks for fewer pairs rather than dropping the final interval.

## Match Marks

Select two seam lines and run **Match Marks**. For a gusset, select just the edge you'll sew to the panel,
not the whole rectangle. Set **Mark spacing** in millimetres. If the upper line in the stacking order starts at
the opposite end, check **Read upper path B backwards**.

With the default spacing of 50 mm, a 120 mm curve and a straight strip get matching numbers:

| Mark | Along the curve | Along the strip |
|---|---:|---:|
| 1 | 50 mm | 50 mm |
| 2 | 100 mm | 100 mm |

The command stops before the shorter line ends. It leaves any extra length after the last pair. On a closed
line, measurement starts at point 1. One run draws at most 25 pairs. If the command asks for a larger spacing,
increase **Mark spacing**.

The ticks and numbers sit in separate **Matched marks A** and **Matched marks B** groups. Delete both groups
before marking the lines again. The numbers identify pairs, not the points used by **Compare Seams**.

## Export material quantities

The export lists each piece's area, lengths and number of copies in a TOML text file, so you can work out how much
material to buy.

In **File › Export As**, choose **MYOG Materials TOML** and save a `.toml` file. The exporter reads the document,
including hidden layers. Give each piece a name in Layers. Append ` x2` for two copies, ` x3` for three, and so on.
Without a suffix the exporter counts one copy.

| What to name | Example | Measurements per copy |
|---|---|---|
| Group made by Seam Allowance | `Side x2` | A 100 × 200 mm cutting outline gives `area_mm2 = 20000.0`. |
| Groups made by Gusset from Path | `Gusset`, `Gusset 2` | Each strip includes its own join allowances. With no allowance the seam is the cutting outline. |
| Separate closed path | `Cut: Foam` | The area inside the drawn outline, with no added allowance. |
| Separate path measured by length | `Length: Zipper x2` | A 120 mm curve gives `length_mm = 120.0`. |

Keep the generated names of the seam and cutting lines inside each group. Other unmarked paths, such as fold lines,
do not add material. Each measured outline must be a single path without holes.

Each `[[parts]]` entry identifies a group or standalone path by its `id` across saves in the same document.
`cut_mm` and `seam_mm` measure the entire cutting line and seam line of one piece, not an assembled seam.
The exporter omits fields that do not apply.

```toml
[[parts]]
id = 3
name = "Side"
quantity = 2
area_mm2 = 20000.0
seam_mm = 520.0
cut_mm = 600.0
```

Multiply by `quantity` once. The two sides above use 2 × 20,000 mm² = 0.04 m² of fabric.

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

Both `myog.wasm` and `myog_materials.wasm` land in `target/wasm32-unknown-unknown/release/`.

### Test

```
devenv test
```

To find code the tests don't check, let `cargo-mutants` break it one small change at a time:

```
devenv shell -- cargo mutants --workspace --test-package myog -j 6
```

`mutants.out/missed.txt` should be empty.

### How VectorCraft behaves

Checked with VectorCraft 0.25.3 and 0.27. Its plug-in guide is `docs/plugins.md` in
[its repository](https://github.com/storytold/vectorcraft).

- Plug-ins and commands work in points, also in a millimetre document. 1 mm is 72/25.4 points.
- `object.path.offsetPath` takes no object ids. It offsets the selection, so call `select.set` first. The new line lands
  in the same group as the original.
- `paint.setFill`, `paint.setStroke` and `stroke.set` also change the next shape you draw. Pass `objectOnly` to change
  only the given object.
- A run may use 50 million instructions, plus 4,000 for each byte of the selected shapes' data. Each command call costs
  10,000. VectorCraft stops a run that goes over and changes nothing in the drawing. Seam Allowance handled 31 pieces
  with four sides and one round corner in one run, but not 32.
