# VectorCraft plug-in for sewing patterns

Adds two commands to **Object › Plug-ins › Sewing** and to the menu that opens when you right-click a selected shape.

## Install

1. Build the plug-in:

   ```
   cd sewing
   devenv shell -- cargo build --release --target wasm32-unknown-unknown
   ```

2. In VectorCraft, choose **Object › Plug-ins › Install Plug-in…** and pick
   `sewing/target/wasm32-unknown-unknown/release/sewing.wasm`.
3. Approve the permissions. VectorCraft asks again after each change to the plug-in.

## Seam Allowance

Draw each piece at its finished size, select one or more, and choose **Seam Allowance**. Each shape becomes a group with
its seam line and a grey cutting line around it. The group takes the shape's name.

After changing the seam line, select the whole group and run the command again to replace its cutting line. The shape
must be closed.

## Gusset from Path

Turns the seam line of a side panel into the strip that sews around it. Select one panel, with or without its allowance.
The panel can be open, for a bag without a gusset across the top.

The strip appears 40 mm below the panel. Each point on the seam line gets a number on the panel, and the same number and
a notch on the strip. The strip also shows the length of each segment. To add a notch, add a point to the seam line
before running the command.

A closed panel starts and ends at point 1, so the strip's ends join there. To move the join, start the path at another
point.

The strip does not follow later changes to the panel. Delete the strip and the panel's numbers, then run the command
again.

## Tests

The tests build the plug-in and run it inside VectorCraft's command-line tool, without touching installed plug-ins or
preferences:

```
cd sewing
devenv shell -- cargo test
```

Set `VECTORCRAFT_CLI` when VectorCraft is not in `/Applications`.
