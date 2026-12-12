var MM = 72 / 25.4;
var GAP = 40 * MM;
var LABEL_HEIGHT = 5 * MM;

// Polylines on a 4 x 6 grid: object filters cannot create text objects.
var GLYPHS = {
  "0": [[[0, 0], [4, 0], [4, 6], [0, 6], [0, 0]]],
  "1": [[[1, 1], [2, 0], [2, 6]]],
  "2": [[[0, 0], [4, 0], [4, 3], [0, 3], [0, 6], [4, 6]]],
  "3": [[[0, 0], [4, 0], [4, 6], [0, 6]], [[1, 3], [4, 3]]],
  "4": [[[3, 6], [3, 0], [0, 4], [4, 4]]],
  "5": [[[4, 0], [0, 0], [0, 3], [4, 3], [4, 6], [0, 6]]],
  "6": [[[4, 0], [0, 0], [0, 6], [4, 6], [4, 3], [0, 3]]],
  "7": [[[0, 0], [4, 0], [1, 6]]],
  "8": [[[0, 0], [4, 0], [4, 6], [0, 6], [0, 0]], [[0, 3], [4, 3]]],
  "9": [[[4, 3], [0, 3], [0, 0], [4, 0], [4, 6], [0, 6]]],
  ".": [[[2, 5.5], [2, 6]]]
};
var ADVANCE = 5.5;

function polyline(points) {
  return {closed: false, anchors: points.map(function (p) { return {p: p}; })};
}

function rectangle(x0, y0, x1, y1) {
  return {closed: true, anchors: [{p: [x0, y0]}, {p: [x1, y0]}, {p: [x1, y1]}, {p: [x0, y1]}]};
}

function label(text, cx, cy, height, maxWidth) {
  var columns = text.length * ADVANCE - 1.5;
  var scale = Math.min(height / 6, maxWidth / columns);
  var strokes = [];
  text.split("").forEach(function (character, i) {
    GLYPHS[character].forEach(function (stroke) {
      strokes.push(polyline(stroke.map(function (p) {
        return [cx + (i * ADVANCE + p[0] - columns / 2) * scale, cy + (p[1] - 3) * scale];
      })));
    });
  });
  return strokes;
}

function subtract(a, b) { return [a[0] - b[0], a[1] - b[1]]; }
function length(v) { return Math.sqrt(v[0] * v[0] + v[1] * v[1]); }
function unit(v) { var l = length(v); return l ? [v[0] / l, v[1] / l] : [0, 0]; }

function segments(subpath) {
  var anchors = subpath.anchors, result = [];
  for (var i = 0; i < anchors.length - (subpath.closed ? 0 : 1); i++) {
    var from = anchors[i], to = anchors[(i + 1) % anchors.length];
    var curve = [from.p, from.out || from.p, to["in"] || to.p, to.p];
    var l = curveLength(curve);
    if (l > 0.01 * MM) result.push({curve: curve, length: l});
  }
  return result;
}

function curveLength(c) {
  var steps = 400, sum = 0;
  for (var i = 0; i <= steps; i++) {
    sum += length(derivative(c, i / steps)) * (i === 0 || i === steps ? 1 : i % 2 ? 4 : 2);
  }
  return sum / (3 * steps);
}

function derivative(c, t) {
  var u = 1 - t;
  return [0, 1].map(function (i) {
    return 3 * u * u * (c[1][i] - c[0][i]) + 6 * u * t * (c[2][i] - c[1][i]) + 3 * t * t * (c[3][i] - c[2][i]);
  });
}

function direction(c, atEnd) {
  var near = atEnd ? [[2, 3], [1, 3], [0, 3]] : [[0, 1], [0, 2], [0, 3]];
  for (var i = 0; i < near.length; i++) {
    var v = subtract(c[near[i][1]], c[near[i][0]]);
    if (length(v) > 0) return unit(v);
  }
}

function turnsClockwise(parts) {
  return parts.reduce(function (area, part) {
    for (var i = 0; i < 3; i++) area += part.curve[i][0] * part.curve[i + 1][1] - part.curve[i + 1][0] * part.curve[i][1];
    return area;
  }, 0) > 0;
}

function panelNumbers(parts, closed) {
  var inward = turnsClockwise(parts) ? 1 : -1, strokes = [];
  var count = parts.length + (closed ? 0 : 1);
  for (var i = 0; i < count; i++) {
    var before = parts[i - 1] || (closed ? parts[parts.length - 1] : parts[0]);
    var after = parts[i] || before;
    var arriving = i || closed ? direction(before.curve, true) : direction(after.curve, false);
    var leaving = parts[i] ? direction(after.curve, false) : arriving;
    var along = unit([arriving[0] + leaving[0], arriving[1] + leaving[1]]);
    var point = parts[i] ? after.curve[0] : before.curve[3];
    strokes = strokes.concat(label(String(i + 1),
      point[0] - along[1] * inward * 1.6 * LABEL_HEIGHT,
      point[1] + along[0] * inward * 1.6 * LABEL_HEIGHT, LABEL_HEIGHT, Infinity));
  }
  return strokes;
}

function run(input, params) {
  if (input.objects.length !== 1 || input.objects[0].path.subpaths.length !== 1) {
    return {error: "Select one panel seam line."};
  }
  var panel = input.objects[0], closed = panel.path.subpaths[0].closed;
  var parts = segments(panel.path.subpaths[0]);
  if (!parts.length) return {error: "The selected path has no length."};

  var width = params.width * MM, allowance = params.allowance * MM;
  var left = panel.bounds[0], top = panel.bounds[3] + GAP, bottom = top + width;
  var labelHeight = Math.min(LABEL_HEIGHT, width / 4);
  var x = left, notches = [], numbers = [], lengths = [], measured = [];

  function mark(i, shift) {
    var number = closed && i === parts.length ? 1 : i + 1;
    numbers = numbers.concat(label(String(number), x + shift, top + labelHeight, labelHeight, Infinity));
    if (shift || !allowance) return;
    notches.push(polyline([[x, top - allowance], [x, top]]), polyline([[x, bottom], [x, bottom + allowance]]));
  }

  mark(0, labelHeight);
  parts.forEach(function (part, i) {
    var millimetres = String(Math.round(part.length / MM * 10) / 10);
    measured.push(millimetres);
    lengths = lengths.concat(label(millimetres, x + part.length / 2, top + width / 2, labelHeight, part.length * 0.8));
    x += part.length;
    mark(i + 1, i + 1 === parts.length ? -labelHeight : 0);
  });

  function drawing(name, subpaths) {
    return {
      type: subpaths.length > 1 ? "compound" : "path", name: name, path: {subpaths: subpaths},
      strokes: [{paint: {type: "solid", color: {model: "gray", k: 1}}, width: 1}]
    };
  }

  var objects = [
    {id: panel.id},
    drawing("Panel numbers", panelNumbers(parts, closed)),
    drawing("Gusset seam", [rectangle(left, top, x, bottom)])
  ];
  if (allowance) objects.push(drawing("Gusset cut", [rectangle(left - allowance, top - allowance, x + allowance, bottom + allowance)]));
  if (notches.length) objects.push(drawing("Gusset notches", notches));
  objects.push(drawing("Gusset numbers", numbers), drawing("Gusset lengths: " + measured.join(", ") + " mm", lengths));
  return {objects: objects};
}
