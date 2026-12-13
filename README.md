# VectorCraft plug-in for MYOG sewing patterns

For sewing your own bags and outdoor gear: MYOG is short for "make your own gear". Adds seam allowances and alignment
marks to pattern pieces, and turns a panel's outline into the gusset strip that sews around it. Its two commands are in
**Object › Plug-ins › MYOG** and in the menu that opens when you right-click a selected shape.

## Install

1. Download `myog.wasm` from the [latest release](https://github.com/mostlyobvious/vectorcraft-myog/releases/latest).
2. In VectorCraft, choose **Object › Plug-ins › Install Plug-in…** and pick the downloaded file.
3. Approve the permissions. VectorCraft asks again after each change to the plug-in.

## Seam Allowance

Draw each piece at its finished size, select one or more, and choose **Seam Allowance**. The allowance is 10 mm unless
you change it. Each shape becomes a group with its seam line, a grey cutting line around it, and red alignment marks.
The group takes the shape's name. Shapes with holes are refused.

![A bag's side panel with an open top, a grey cutting line around it and red alignment marks where its corners start and
end.](docs/seam-allowance.svg)

Leave a shape open where the piece has no seam, such as the opening of a bag. That side is cut without an allowance. On
an open shape, the cutting line crosses itself inside notches and inward curves narrower than twice the allowance.

Alignment marks cross the allowance at the points to line up when sewing: where the seam line bends, starts to curve, or
meets at a corner that is not square. To also mark where a shorter side of one piece ends along a longer side of
another, select both pieces. The plug-in matches pieces that have two or more sides in a row of the same length, within
1 mm.

After changing the seam line, select the whole group and run the command again to replace its cutting line and marks.

Shapes drawn inside a selected piece, such as drill holes and fold lines, are left alone. To add an allowance to a piece
that lies on top of another, such as a pocket on a panel, select only the top piece the first time.

When a closed shape has a corner sharper than about 29°, its cutting line gets rounded outside corners. That gives the
sharp corner its full allowance without a long spike.

## Gusset from Path

Turns the seam line of a side panel into the strip that sews around it. Select one panel, with or without its allowance.
The panel can be open, for a bag without a gusset across the top. The strip is 60 mm wide, with a 10 mm allowance on
every side, unless you change them.

![A side panel with its points numbered 1 to 6. Below it, the gusset strip, with the same numbers and the length between
them.](docs/gusset.svg)

The strip appears 40 mm below the panel. Each point on the seam line gets a number on the panel, and the same number and
a notch on the strip. The strip also shows the length of each segment. To add a notch, add a point to the seam line
before running the command. A panel with more than about 50 points goes over VectorCraft's instruction limit, and
nothing is drawn.

A closed panel starts and ends at point 1, so the strip's ends join there. To move the join, start the path at another
point.

The strip does not follow later changes to the panel. Delete the strip and the panel's numbers, then run the command
again.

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
2. Turn on **View › Show Print Tiling** to see the sheets. Move pieces that fit on one sheet off the joins.
3. Draw a few small crosses in the middle of each overlap, so they print on both sheets. The first overlaps are centred
   195 mm from the artboard's left edge and 282 mm from its top.
4. Draw a 100 mm square to check the scale, then print. Keep the scale at 100% in your printer's own dialog too.
5. Measure the square, then line up the crosses and tape the sheets together. Don't line up the paper edges: a printer
   can shift each sheet slightly.

In a test print on 2 × 2 sheets, lines were off by up to 1 mm at the joins.

Lines are centred on the exact size. Measure from the middle of one line to the middle of the other, and cut along the
middle of the cutting line.

## Build from source

Install [devenv](https://devenv.sh), which provides the build tools, then build the plug-in:

```
devenv shell -- cargo build --release --target wasm32-unknown-unknown
```

The plug-in is in `target/wasm32-unknown-unknown/release/myog.wasm`.

## Tests

The tests build the plug-in and run it inside VectorCraft's command-line tool, without touching installed plug-ins or
preferences:

```
devenv shell -- cargo test
```

Set `VECTORCRAFT_CLI` when VectorCraft is not in `/Applications`.

Before committing, check formatting, run the Clippy linter and run the tests with one command:

```
devenv test
```

GitHub Actions runs the same command on pull requests and on `master`. It stops at the first failure. To fix formatting:

```
devenv shell -- cargo fmt
devenv shell -- nixfmt devenv.nix
```

To find code the tests don't check, let `cargo-mutants` break it one small change at a time:

```
devenv shell -- cargo mutants -j 6
```

`mutants.out/missed.txt` lists the changes no test noticed, and should be empty. `.cargo/mutants.toml` leaves out
changes that make no difference. The tests build the plug-in themselves, so a change that doesn't compile counts as
caught. Add those to `.cargo/mutants.toml` too; this finds them:

```
grep -l "could not compile" mutants.out/log/*.log
```

## Release

Set the new version in `Cargo.toml`, build the plug-in to update `Cargo.lock`, commit both files and push `master`. Then
push a tag with the same version:

```
git tag v1.0.0
git push origin v1.0.0
```

GitHub Actions runs the checks on the tagged commit, then publishes a release with the `myog.wasm` it tested. If a check
fails, the tag doesn't match the version in `Cargo.toml`, or someone other than the repository's owner pushed the tag,
nothing is published.

## How VectorCraft behaves

Checked with VectorCraft 0.25.3. Its plug-in guide is `docs/plugins.md` in
[its repository](https://github.com/storytold/vectorcraft).

- Plug-ins and commands work in points, also in a millimetre document. 1 mm is 72/25.4 points.
- `object.path.offsetPath` takes no object ids. It offsets the selection, so call `select.set` first. The new line lands
  in the same group as the original.
- Offset Path can't leave a side out, so the plug-in calculates the cutting line of open shapes itself.
- Offset Path cuts a corner off at the seam line when its point would reach further than 4 times the allowance
  (`miterLimit`). The plug-in asks for round corners (`joins`) on shapes with such a corner.
- `paint.setFill`, `paint.setStroke` and `stroke.set` also change the next shape you draw. Pass `objectOnly` to change
  only the given object.
- A run may use 50 million instructions, plus 4,000 for each byte of the selected shapes' data. Each command call costs
  10,000. VectorCraft stops a run that goes over and changes nothing in the drawing. Seam Allowance handled 31 pieces
  with four sides and one round corner in one run, but not 32.
- VectorCraft charges for a function's whole body, even when only part of it runs. Use a square root instead of
  `hypot`, which costs more.

## To do

- [ ] Set a different allowance for each edge, such as a wider one at a hem. VectorCraft doesn't tell plug-ins which
  edge is selected, so edges would be picked by number.
