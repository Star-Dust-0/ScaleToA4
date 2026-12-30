"""Local check of the A4 fitting logic (runs anywhere PyMuPDF runs)."""

import os
import sys
import tempfile

import types

import pymupdf

# This machine has no Tk, and the fitting logic does not need it: stub the
# GUI modules so the module can be imported for a headless check.
if "tkinter" not in sys.modules:
    try:
        import tkinter  # noqa: F401
    except ModuleNotFoundError:
        tkinter = types.ModuleType("tkinter")
        for attr in ("Tk", "Toplevel", "Frame", "Label", "Button", "Canvas", "Misc", "TclError"):
            setattr(tkinter, attr, type(attr, (), {}))
        tkinter.TclError = type("TclError", (Exception,), {})
        dialogs = types.ModuleType("tkinter.filedialog")
        dialogs.askopenfilenames = lambda **kwargs: ()
        boxes = types.ModuleType("tkinter.messagebox")
        boxes.showerror = lambda *a, **k: None
        tkinter.filedialog = dialogs
        tkinter.messagebox = boxes
        sys.modules["tkinter"] = tkinter
        sys.modules["tkinter.filedialog"] = dialogs
        sys.modules["tkinter.messagebox"] = boxes

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from ScaleToA4 import A4_HEIGHT, A4_WIDTH, a4_output_path, fit_file_to_a4  # noqa: E402

TOL = 2.5  # pt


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
    out = fit_file_to_a4(src_path)
    assert out == a4_output_path(src_path), "output naming: {}".format(out)
    assert os.path.isfile(out), "missing output {}".format(out)
    assert os.path.dirname(out) == os.path.dirname(src_path), "not next to original"
    src = pymupdf.open(src_path)
    doc = pymupdf.open(out)
    assert doc.page_count == expect_pages, "{} pages, expected {}".format(doc.page_count, expect_pages)
    print("\n== {} -> {}".format(name, os.path.basename(out)))
    ok = True
    for index, page in enumerate(doc):
        src_page = src[index]
        sw, sh = src_page.rect.width, src_page.rect.height
        cw, ch = page.rect.width, page.rect.height
        landscape = sw > sh
        want_canvas = (A4_HEIGHT, A4_WIDTH) if landscape else (A4_WIDTH, A4_HEIGHT)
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


def main():
    workdir = tempfile.mkdtemp(prefix="scaletoa4-")
    mixed = os.path.join(workdir, "mixed.pdf")
    make_pdf(mixed, [
        (595.28, 841.89, 0),   # already A4 portrait
        (841.89, 595.28, 0),   # A4 landscape
        (612.0, 792.0, 0),     # US Letter portrait
        (300.0, 300.0, 0),     # square
        (1190.55, 841.89, 0),  # A3 landscape
        (595.28, 841.89, 90),  # rotated portrait
        (200.0, 900.0, 0),     # tall strip
    ])
    results = [check("mixed.pdf", mixed, 7)]

    # a single page landscape PDF
    single = os.path.join(workdir, "wide.pdf")
    make_pdf(single, [(1000.0, 400.0, 0)])
    results.append(check("wide.pdf", single, 1))

    # images
    from PIL import Image, ImageDraw
    for name, size in (("photo.png", (1600, 900)), ("tall.jpg", (600, 1500))):
        path = os.path.join(workdir, name)
        image = Image.new("RGB", size, "white")
        draw = ImageDraw.Draw(image)
        draw.rectangle([1, 1, size[0] - 2, size[1] - 2], outline="black", width=4)
        draw.ellipse([size[0] // 3, size[1] // 3, 2 * size[0] // 3, 2 * size[1] // 3], fill="black")
        image.save(path)
        results.append(check(name, path, 1))

    # multipage TIFF
    tiff = os.path.join(workdir, "scan.tif")
    frames = [Image.new("RGB", (800, 1100), "white"), Image.new("RGB", (1100, 800), "white")]
    for frame in frames:
        ImageDraw.Draw(frame).rectangle([1, 1, frame.size[0] - 2, frame.size[1] - 2], outline="black", width=3)
    frames[0].save(tiff, save_all=True, append_images=frames[1:])
    results.append(check("scan.tif", tiff, 2))

    print("\nALL OK" if all(results) else "\nFAILURES PRESENT")
    return 0 if all(results) else 1


if __name__ == "__main__":
    raise SystemExit(main())
