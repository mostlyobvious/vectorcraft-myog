# VectorCraft plug-ins for sewing patterns

## Gusset from Path

Turns the seam line of a side panel into the strip that sews around it.

Install `gusset/gusset.vcplugin` with **Object › Plug-ins › Install Plug-in…**. After changing the plug-in, install it
again.

1. Select the panel's seam line, not its cutting line. It must be a single path, closed or open.
2. Choose **Object › Plug-ins › Gusset from Path**.
3. Enter the gusset width and seam allowance in millimetres.

The strip appears 40 mm below the panel. Each point on the seam line gets a number on the panel, and the same number and
a notch on the strip. The strip also shows the length of each segment in millimetres. To add a notch, add a point to the
seam line before running the plug-in.

A closed panel starts and ends at point 1, so the strip's ends join there. To move the join, start the path at another
point.

## Tests

The tests run the plug-in inside VectorCraft's command-line tool, without touching installed plug-ins or preferences:

```
devenv shell -- node --test
```

Set `VECTORCRAFT_CLI` when VectorCraft is not in `/Applications`.
