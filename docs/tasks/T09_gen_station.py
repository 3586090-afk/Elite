#!/usr/bin/env python3
"""T09-A: independent integer model for the Coriolis station wireframe projection.

This script does NOT read Rust code.  It parses the reference assembly
(library/common/main/variable/ship_coriolis.asm: the SHIP_CORIOLIS_VERTICES,
SHIP_CORIOLIS_EDGES and SHIP_CORIOLIS_FACES blocks) and is the source of truth
for the expected values in
crates/elite_core/tests/data/coriolis_projection_expected.rs.

The projection model (poses, normalisation, culling, backface test, edge
visibility, fixture format) is the same integer model as T06_gen_projection.py.

Usage:
    python docs/tasks/T09_gen_station.py            # (re)write fixture
    python docs/tasks/T09_gen_station.py --check    # compare, exit 1 on diff
"""

import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
FIXTURE = os.path.join(
    ROOT, "crates", "elite_core", "tests", "data",
    "coriolis_projection_expected.rs",
)

# ROOT/../elite-source-code-library-main/library/common/main/variable/ship_coriolis.asm
ASM = os.path.normpath(os.path.join(
    ROOT, "..", "elite-source-code-library-main", "library", "common",
    "main", "variable", "ship_coriolis.asm",
))

# ---------------------------------------------------------------- asm parsing
VERTEX_RE = re.compile(
    r"^\s*VERTEX\s+(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,"
    r"\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)",
    re.MULTILINE,
)
EDGE_RE = re.compile(
    r"^\s*EDGE\s+(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)",
    re.MULTILINE,
)
FACE_RE = re.compile(
    r"^\s*FACE\s+(-?\d+)\s*,\s*(-?\d+)\s*,\s*(-?\d+)\s*,\s*(\d+)",
    re.MULTILINE,
)


def read_asm(path):
    with open(path, "r", encoding="utf-8", errors="replace") as fh:
        return fh.read()


def section(text, start_marker, end_marker):
    """Return the text strictly between two markers."""
    i = text.index(start_marker)
    start = i + len(start_marker)
    end = text.index(end_marker, start) if end_marker else len(text)
    return text[start:end]


def parse_blueprint(text):
    """Parse VERTEX/EDGE/FACE rows out of the three SHIP_CORIOLIS blocks."""
    vsrc = section(text, ".SHIP_CORIOLIS_VERTICES", ".SHIP_CORIOLIS_EDGES")
    esrc = section(text, ".SHIP_CORIOLIS_EDGES", ".SHIP_CORIOLIS_FACES")
    fsrc = section(text, ".SHIP_CORIOLIS_FACES", None)

    vertices = [
        (int(m[0]), int(m[1]), int(m[2]),
         (int(m[3]), int(m[4]), int(m[5]), int(m[6])), int(m[7]))
        for m in VERTEX_RE.findall(vsrc)
    ]
    edges = [
        (int(m[0]), int(m[1]), (int(m[2]), int(m[3])), int(m[4]))
        for m in EDGE_RE.findall(esrc)
    ]
    faces = [
        (int(m[0]), int(m[1]), int(m[2]), int(m[3]))
        for m in FACE_RE.findall(fsrc)
    ]
    return vertices, edges, faces


# ---------------------------------------------------------------- projection model
IDENTITY = ((256, 0, 0), (0, 256, 0), (0, 0, 256))
YAW_180 = ((-256, 0, 0), (0, 256, 0), (0, 0, -256))
YAW_45 = ((181, 0, 181), (0, 256, 0), (-181, 0, 181))
PITCH_MINUS_45 = ((256, 0, 0), (0, 181, 181), (0, -181, 181))

# name, centre (fine units), orientation -- same nine poses as the T06 model
SCENES = [
    ("front", (0, 0, 512), YAW_180),
    ("rear", (0, 0, 512), IDENTITY),
    ("near", (0, 0, 300), YAW_180),
    ("side", (384, 0, 640), IDENTITY),
    ("outside_fov_x", (640, 0, 640), IDENTITY),
    ("far", (0, 0, 49152), IDENTITY),
    ("behind", (0, 0, -500), IDENTITY),
    ("yaw_45", (0, 0, 576), YAW_45),
    ("pitch_minus_45", (0, 0, 512), PITCH_MINUS_45),
]

SCREEN_CX = 128
SCREEN_CY = 96


def tdiv(a, b):
    """Integer division truncating towards zero (Rust `/`)."""
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def rotate(m, v):
    """(m . v) >> 8 with arithmetic shift, matching Rust i32 >>."""
    return tuple((m[r][0] * v[0] + m[r][1] * v[1] + m[r][2] * v[2]) >> 8
                 for r in range(3))


def normalise(p):
    q = list(p)
    for _ in range(16):
        if max(abs(q[0]), abs(q[1]), abs(q[2])) <= 255:
            break
        q = [x >> 1 for x in q]
    if q[2] < 4:
        q[2] = 4
    return tuple(q)


def project(centre, orientation, vertex):
    p = tuple(centre[i] + rotate(orientation, vertex)[i] for i in range(3))
    q = normalise(p)
    return (SCREEN_CX + tdiv(256 * q[0], q[2]),
            SCREEN_CY - tdiv(256 * q[1], q[2]))


def cull_reason(centre):
    cx, cy, cz = centre
    if cz <= 0:
        return "behind"
    if (cz >> 8) >= 192:
        return "far"
    if abs(cx) >= cz:
        return "outside_fov_x"
    if abs(cy) >= cz:
        return "outside_fov_y"
    return None


def face_visible(face, centre, orientation):
    n = (face[0], face[1], face[2])
    nw = rotate(orientation, n)
    dot = nw[0] * centre[0] + nw[1] * centre[1] + nw[2] * centre[2]
    return dot < 0


def scene(name, centre, orientation, vertices, edges, faces_data):
    reason = cull_reason(centre)
    face_flags = [False] * len(faces_data)
    if reason is None:
        for fi, face in enumerate(faces_data):
            face_flags[fi] = face_visible(face, centre, orientation)
    verts = [project(centre, orientation, (v[0], v[1], v[2]))
             for v in vertices]
    edge_rows = []
    if reason is None:
        for ei, (v1, v2, fpair, _vis) in enumerate(edges):
            if face_flags[fpair[0]] or face_flags[fpair[1]]:
                x1, y1 = verts[v1]
                x2, y2 = verts[v2]
                edge_rows.append((ei, x1, y1, x2, y2))
    return {
        "name": name,
        "visible": reason is None,
        "cull": reason if reason else "visible",
        "faces": face_flags,
        "vertices": verts,
        "edges": edge_rows,
    }


# ---------------------------------------------------------------- fixture writer
def render_fixture(scenes, n_vertices, n_faces):
    lines = [
        "// @generated by docs/tasks/T09_gen_station.py; do not edit by hand.",
        "// Independent integer model of the Coriolis station wireframe"
        " projection (T09-A).",
        "",
        "pub struct ExpectedScene {",
        "    pub name: &'static str,",
        "    pub visible: bool,",
        "    pub cull: &'static str,",
        "    pub faces: [bool; %d]," % n_faces,
        "    pub vertices: [(i32, i32); %d]," % n_vertices,
        "    pub edges: &'static [(u8, i32, i32, i32, i32)],",
        "}",
        "",
        "pub const CORIOLIS_SCENES: &[ExpectedScene] = &[",
    ]
    for s in scenes:
        faces = ", ".join("true" if f else "false" for f in s["faces"])
        verts = ", ".join("(%d, %d)" % v for v in s["vertices"])
        edges = ", ".join("(%d, %d, %d, %d, %d)" % e for e in s["edges"])
        lines.append("    ExpectedScene {")
        lines.append('        name: "%s",' % s["name"])
        lines.append("        visible: %s," % ("true" if s["visible"] else "false"))
        lines.append('        cull: "%s",' % s["cull"])
        lines.append("        faces: [%s]," % faces)
        lines.append("        vertices: [%s]," % verts)
        lines.append("        edges: &[%s]," % edges)
        lines.append("    },")
    lines.append("];")
    lines.append("")
    return "\n".join(lines)


def validate(vertices, edges, faces):
    problems = []
    if len(vertices) != 16:
        problems.append("expected 16 VERTEX rows, got %d" % len(vertices))
    if len(edges) != 28:
        problems.append("expected 28 EDGE rows, got %d" % len(edges))
    if len(faces) != 14:
        problems.append("expected 14 FACE rows, got %d" % len(faces))
    nv, ne, nf = len(vertices), len(edges), len(faces)
    if nv != 16 or ne != 28 or nf != 14:
        return problems
    for ei, (v1, v2, fpair, vis) in enumerate(edges):
        if v1 >= nv or v2 >= nv:
            problems.append("edge %d references vertex out of range" % ei)
        for f in fpair:
            if f >= nf:
                problems.append("edge %d references face %d out of range" % (ei, f))
        if vis > 31 or vis < 0:
            problems.append("edge %d has bad visibility %d" % (ei, vis))
    for vi, (x, y, z, fq, vis) in enumerate(vertices):
        for f in fq:
            if f >= nf:
                problems.append("vertex %d references face %d out of range" % (vi, f))
        if vis > 31 or vis < 0:
            problems.append("vertex %d has bad visibility %d" % (vi, vis))
    return problems


def main():
    if not os.path.exists(ASM):
        print("MISSING asm: " + ASM)
        return 1
    text = read_asm(ASM)
    vertices, edges, faces = parse_blueprint(text)

    print("asm: " + ASM)
    print("parsed: %d vertices, %d edges, %d faces"
          % (len(vertices), len(edges), len(faces)))
    problems = validate(vertices, edges, faces)
    for p in problems:
        print("DEVIATION: " + p)
    if problems:
        return 1

    scenes = [scene(name, centre, orientation, vertices, edges, faces)
              for name, centre, orientation in SCENES]
    text_out = render_fixture(scenes, len(vertices), len(faces))

    print("scenario summary (name: cull, visible faces, edges):")
    for s in scenes:
        vis_faces = [i for i, f in enumerate(s["faces"]) if f]
        print("  %-16s %-14s faces=%-20s edges=%d"
              % (s["name"], s["cull"],
                 ",".join(map(str, vis_faces)) or "none", len(s["edges"])))

    if "--check" in sys.argv:
        if not os.path.exists(FIXTURE):
            print("MISSING fixture: " + FIXTURE)
            return 1
        with open(FIXTURE, "r", encoding="utf-8", newline="") as fh:
            old = fh.read()
        if old.replace("\r\n", "\n") != text_out:
            print("FIXTURE MISMATCH: regenerate with T09_gen_station.py")
            return 1
        print("fixture matches independent model: " + FIXTURE)
        return 0

    os.makedirs(os.path.dirname(FIXTURE), exist_ok=True)
    with open(FIXTURE, "w", encoding="utf-8", newline="") as fh:
        fh.write(text_out)
    print("wrote " + FIXTURE)
    return 0


if __name__ == "__main__":
    sys.exit(main())
