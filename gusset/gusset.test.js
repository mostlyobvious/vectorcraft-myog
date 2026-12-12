const assert = require("node:assert/strict");
const { execFileSync } = require("node:child_process");
const { mkdtempSync, readFileSync, rmSync } = require("node:fs");
const { tmpdir } = require("node:os");
const { join } = require("node:path");
const test = require("node:test");

const CLI = process.env.VECTORCRAFT_CLI || "/Applications/VectorCraft.app/Contents/MacOS/vectorcraft-cli";
const PT = 72 / 25.4;

const roundedSidePanel = "M20 20 L120 20 C230 20 320 110 320 220 L320 520 L20 520 Z";
const openTopSidePanel = "M20 20 L20 320 L220 320 L220 20";

test("gusset is as long as the rounded side panel's seam line", () => {
  const drawing = gusset(roundedSidePanel, { width: 60, allowance: 10 });

  assert.deepEqual(size(drawing["Gusset seam"]), [1514, 60]);
  assert.deepEqual(size(drawing["Gusset cut"]), [1534, 80]);
});

test("segment lengths follow the seam line from its first point", () => {
  const drawing = gusset(roundedSidePanel, { width: 60, allowance: 10 });

  assert.ok("Gusset lengths: 100, 314, 300, 300, 500 mm" in drawing);
});

test("notches mark where each panel point lands on the gusset", () => {
  const drawing = gusset(roundedSidePanel, { width: 60, allowance: 10 });

  assert.deepEqual(notchPositions(drawing), [100, 414, 714, 1014]);
});

test("gusset runs around three sides of a panel with an open top", () => {
  const drawing = gusset(openTopSidePanel, { width: 80, allowance: 10 });

  assert.deepEqual(size(drawing["Gusset seam"]), [800, 80]);
  assert.deepEqual(notchPositions(drawing), [300, 500]);
});

test("gusset without seam allowance has only a seam line", () => {
  const drawing = gusset(roundedSidePanel, { width: 60, allowance: 0 });

  assert.deepEqual(size(drawing["Gusset seam"]), [1514, 60]);
  assert.ok(!("Gusset cut" in drawing));
});

test("two selected panels are refused", () => {
  assert.throws(() => gusset([roundedSidePanel, openTopSidePanel], {}), /Select one panel seam line/);
});

function gusset(panels, params) {
  const folder = mkdtempSync(join(tmpdir(), "gusset-"));
  const svg = join(folder, "drawing.svg");
  const steps = [
    { command: "file.new", params: { width: "2000 mm", height: "1000 mm", units: "Millimeters" } },
    ...[panels].flat().map((d) => ({ command: "path.create", params: { d: inPoints(d) } })),
    { command: "select.all" },
    { command: "plugin.install", params: { path: join(__dirname, "gusset.vcplugin") } },
    { command: "plugin.run", params: { id: "gs.hraba.gusset", params } },
  ];
  try {
    execFileSync(CLI, ["run", "--commands", "-", "--export", svg], {
      input: JSON.stringify(steps),
      env: { ...process.env, VECTORCRAFT_NO_PREFS: "1" },
      encoding: "utf8",
      stdio: "pipe",
    });
    return shapesByName(readFileSync(svg, "utf8"));
  } catch (error) {
    throw new Error(`${error.message}\n${error.stdout}`);
  } finally {
    rmSync(folder, { recursive: true });
  }
}

function inPoints(d) {
  return d.replace(/\d+/g, (millimetres) => millimetres * PT);
}

function shapesByName(svg) {
  const shapes = [...svg.matchAll(/<(?:rect|path)\b[^>]*>/g)].map(([tag]) => attributes(tag));
  return Object.fromEntries(shapes.filter((s) => s["data-name"]).map((s) => [s["data-name"], s]));
}

function attributes(tag) {
  return Object.fromEntries([...tag.matchAll(/([\w-]+)="([^"]*)"/g)].map(([, name, value]) => [name, value]));
}

function size(rectangle) {
  return [rectangle.width, rectangle.height].map(roundedMillimetres);
}

function notchPositions(drawing) {
  const starts = [...drawing["Gusset notches"].d.matchAll(/M([\d.]+)/g)].map(([, x]) => x - drawing["Gusset seam"].x);
  return [...new Set(starts.map(roundedMillimetres))];
}

function roundedMillimetres(points) {
  return Math.round((points / PT) * 10) / 10;
}
