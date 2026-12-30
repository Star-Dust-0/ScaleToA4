"""Independent check of the Rust A4 fitting, measured with PyMuPDF.

The converter is the Rust binary (target/release/scaletoa4-cli); PyMuPDF is
only used here, as an outside tool, to build the inputs and to measure the
output: page size, rendered content bounds (no cropping) and text.
"""

import os
import subprocess
import sys
import tempfile

import pymupdf

A4_WIDTH = 595.28
A4_HEIGHT = 841.89
TOL = 2.5  # pt

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = os.environ.get("SCALETOA4_BIN", os.path.join(ROOT, "target", "release", "scaletoa4-cli"))


def convert(path):
    result = subprocess.run([BIN, path], capture_output=True, text=True)
    if result.returncode != 0:
        raise AssertionError("converter failed for {}: {}".format(path, result.stderr.strip()))
    return result.stdout.strip()


def make_pdf(path, pages):
    doc = pymupdf.open()
    for width, height, rotation in pages:
        page = doc.new_page(width=width, height=height)
        page.draw_rect(pymupdf.Rect(1, 1, width - 1, height - 1), color=(0, 0, 0), width=2)
        page.insert_text((12, 24), "{}x{} r{}".format(int(width), int(height), rotation), fontsize=10)
        if rotation:
            page.set_rotation(rotation)
    doc.save(path)
    doc.close()


def content_bbox(page):
    pix = page.get_pixmap(dpi=72, colorspace=pymupdf.csGRAY)
    samples = pix.samples
    width, height, stride = pix.width, pix.height, pix.stride
    left, top, right, bottom = width, height, -1, -1
    for y in range(height):
        row = samples[y * stride: y * stride + width]
        for x, value in enumerate(row):
            if value < 200:
                left = min(left, x)
                right = max(right, x)
                top = min(top, y)
                bottom = max(bottom, y)
    return pymupdf.Rect(left, top, right + 1, bottom + 1)


def expected_rect(src_w, src_h, canvas_w, canvas_h):
    scale = min(canvas_w / src_w, canvas_h / src_h)
    w, h = src_w * scale, src_h * scale
    return pymupdf.Rect((canvas_w - w) / 2, (canvas_h - h) / 2,
                        (canvas_w + w) / 2, (canvas_h + h) / 2)


def check(name, src_path, expect_pages):
    out = convert(src_path)
    assert out == os.path.splitext(src_path)[0] + "_A4.pdf", "output naming: {}".format(out)
    assert os.path.isfile(out), "missing output {}".format(out)
    src = pymupdf.open(src_path)
    doc = pymupdf.open(out)
    assert doc.page_count == expect_pages, "{} pages, expected {}".format(doc.page_count, expect_pages)
    print("\n== {} -> {}".format(name, os.path.basename(out)))
    ok = True
    for index, page in enumerate(doc):
        src_page = src[index]
        sw, sh = src_page.rect.width, src_page.rect.height
        cw, ch = page.rect.width, page.rect.height
        want_canvas = (A4_HEIGHT, A4_WIDTH) if sw > sh else (A4_WIDTH, A4_HEIGHT)
        size_ok = abs(cw - want_canvas[0]) < 0.01 and abs(ch - want_canvas[1]) < 0.01
        want = expected_rect(sw, sh, cw, ch)
        got = content_bbox(page)
        edges = max(abs(got.x0 - want.x0), abs(got.y0 - want.y0),
                    abs(got.x1 - want.x1), abs(got.y1 - want.y1))
        page_ok = size_ok and edges <= TOL
        ok = ok and page_ok
        print("  page {}: src {:.2f}x{:.2f} rot={} -> {:.2f}x{:.2f} ({}) "
              "content {} vs expected {} max-edge-diff {:.2f}pt {}".format(
                  index + 1, sw, sh, src_page.rotation, cw, ch,
                  "landscape" if cw > ch else "portrait",
                  tuple(round(v, 1) for v in got), tuple(round(v, 1) for v in want),
                  edges, "OK" if page_ok else "FAIL"))
    doc.close()
    src.close()
    return ok


def check_text(workdir):
    """A text page must stay text: still extractable, no raster page."""
    source = os.path.join(workdir, "text.pdf")
    doc = pymupdf.open()
    page = doc.new_page(width=420, height=640)
    page.insert_text((40, 90), "HELLO VECTOR TEXT", fontsize=18)
    doc.save(source)
    doc.close()

    out = convert(source)
    result = pymupdf.open(out)
    text = result[0].get_text().strip()
    images = len(result[0].get_images(full=True))
    result.close()
    ok = text == "HELLO VECTOR TEXT" and images == 0
    print("\n== text stays text: {} (images on page: {}) {}".format(
        repr(text), images, "OK" if ok else "FAIL"))
    return ok


def main():
    if not os.path.isfile(BIN):
        print("converter binary not found: {}".format(BIN))
        return 1
    workdir = tempfile.mkdtemp(prefix="scaletoa4-")

    mixed = os.path.join(workdir, "mixed.pdf")
    make_pdf(mixed, [
        (595.28, 841.89, 0),   # A4 portrait
        (841.89, 595.28, 0),   # A4 landscape
        (612.0, 792.0, 0),     # US Letter
        (300.0, 300.0, 0),     # square
        (1190.55, 841.89, 0),  # A3 landscape
        (595.28, 841.89, 90),  # rotated portrait
        (200.0, 900.0, 0),     # tall strip
    ])
    results = [check("mixed.pdf", mixed, 7)]

    single = os.path.join(workdir, "wide.pdf")
    make_pdf(single, [(1000.0, 400.0, 0)])
    results.append(check("wide.pdf", single, 1))

    from PIL import Image, ImageDraw
    for name, size in (("photo.png", (1600, 900)), ("tall.jpg", (600, 1500))):
        path = os.path.join(workdir, name)
        image = Image.new("RGB", size, "white")
        draw = ImageDraw.Draw(image)
        draw.rectangle([1, 1, size[0] - 2, size[1] - 2], outline="black", width=4)
        draw.ellipse([size[0] // 3, size[1] // 3, 2 * size[0] // 3, 2 * size[1] // 3], fill="black")
        image.save(path)
        results.append(check(name, path, 1))

    tiff = os.path.join(workdir, "scan.tif")
    frames = [Image.new("RGB", (800, 1100), "white"), Image.new("RGB", (1100, 800), "white")]
    for frame in frames:
        ImageDraw.Draw(frame).rectangle([1, 1, frame.size[0] - 2, frame.size[1] - 2], outline="black", width=3)
    frames[0].save(tiff, save_all=True, append_images=frames[1:])
    results.append(check("scan.tif", tiff, 2))

    results.append(check_text(workdir))

    print("\nALL OK" if all(results) else "\nFAILURES PRESENT")
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
