"""ScaleToA4 - fit PDF pages and images onto A4 pages without cropping.

Every page (or image) is placed on an A4 canvas of 595.28 x 841.89 pt.
Portrait sources keep the portrait canvas, landscape sources get the
landscape canvas. Content is centred and scaled to fit, never cropped.
The result is written next to the original file as <name>_A4.pdf.
"""

from __future__ import annotations

import os
import sys

import pymupdf
import tkinter as tk
from tkinter import filedialog, messagebox

try:
    from tkinterdnd2 import DND_FILES, TkinterDnD
except Exception:  # drag and drop degrades gracefully
    DND_FILES = None
    TkinterDnD = None

APP_NAME = "ScaleToA4"
APP_TITLE = "ScaleToA4 - fit to A4"
A4_WIDTH = 595.28
A4_HEIGHT = 841.89

PDF_EXTENSIONS = {".pdf"}
IMAGE_EXTENSIONS = {".jpg", ".jpeg", ".png", ".bmp", ".tif", ".tiff", ".webp"}
SUPPORTED_EXTENSIONS = PDF_EXTENSIONS | IMAGE_EXTENSIONS

BG = "#16202E"
CARD = "#1E2A3B"
CARD_ACTIVE = "#24344A"
TEXT = "#E8EDF4"
MUTED = "#93A4B8"
ACCENT = "#2F80ED"


def resource_path(*parts: str) -> str:
    """Path to a bundled resource, both from source and from PyInstaller."""
    base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base, *parts)


def a4_canvas_size(width: float, height: float) -> tuple[float, float]:
    """A4 size that matches the orientation of the source."""
    if width > height:
        return A4_HEIGHT, A4_WIDTH
    return A4_WIDTH, A4_HEIGHT


def a4_output_path(path: str) -> str:
    stem, _ext = os.path.splitext(path)
    return stem + "_A4.pdf"


def fit_rect(content_width: float, content_height: float,
             canvas_width: float, canvas_height: float) -> pymupdf.Rect:
    """Largest centred rectangle with the source aspect ratio, no cropping."""
    scale = min(canvas_width / content_width, canvas_height / content_height)
    width = content_width * scale
    height = content_height * scale
    left = (canvas_width - width) / 2
    top = (canvas_height - height) / 2
    return pymupdf.Rect(left, top, left + width, top + height)


def fit_file_to_a4(path: str) -> str:
    """Fit every page of `path` onto A4 and return the written file."""
    target = a4_output_path(path)
    source = pymupdf.open(path)
    result = pymupdf.open()
    try:
        if source.page_count == 0:
            raise ValueError("the file has no pages")
        is_pdf = source.is_pdf
        for page in source:
            if is_pdf:
                # page.rect already reflects /Rotate; show_pdf_page ignores it,
                # so draw the unrotated page with an explicit rotation.
                rotation = page.rotation % 360
                canvas_width, canvas_height = a4_canvas_size(
                    page.rect.width, page.rect.height
                )
                new_page = result.new_page(width=canvas_width, height=canvas_height)
                if rotation:
                    page.set_rotation(0)
                new_page.show_pdf_page(
                    new_page.rect,
                    source,
                    page.number,
                    keep_proportion=True,
                    rotate=rotation,
                )
                if rotation:
                    page.set_rotation(rotation)
            else:
                pixmap = page.get_pixmap()
                canvas_width, canvas_height = a4_canvas_size(
                    pixmap.width, pixmap.height
                )
                new_page = result.new_page(width=canvas_width, height=canvas_height)
                new_page.insert_image(
                    fit_rect(pixmap.width, pixmap.height, canvas_width, canvas_height),
                    pixmap=pixmap,
                )
        result.save(target, garbage=4, deflate=True)
    finally:
        result.close()
        source.close()
    return target


def collect_supported(paths) -> list[str]:
    found = []
    for path in paths:
        if not path:
            continue
        path = os.path.abspath(path)
        if not os.path.isfile(path):
            continue
        if os.path.splitext(path)[1].lower() in SUPPORTED_EXTENSIONS:
            found.append(path)
    return found


def reveal(path: str) -> None:
    """Open a converted file with the default PDF viewer."""
    try:
        if sys.platform.startswith("win"):
            os.startfile(path)  # type: ignore[attr-defined]
        elif sys.platform == "darwin":
            os.system('open "{}"'.format(path))
        else:
            os.system('xdg-open "{}"'.format(path))
    except Exception as exc:  # pragma: no cover - platform dependent
        messagebox.showerror(APP_NAME, "Could not open the file:\n{}".format(exc))


class SuccessDialog(tk.Toplevel):
    """Small confirmation window with Open PDF and Close."""

    def __init__(self, master: tk.Misc, outputs: list[str]) -> None:
        super().__init__(master)
        self.outputs = outputs
        self.title("Successful")
        self.configure(bg=BG)
        self.resizable(False, False)
        self.transient(master)

        body = tk.Frame(self, bg=BG, padx=24, pady=22)
        body.pack(fill="both", expand=True)

        tk.Label(
            body, text="\u2714", bg=BG, fg="#4CD07D", font=("Segoe UI", 26)
        ).pack(anchor="w")

        count = len(outputs)
        headline = "1 file converted to A4" if count == 1 else "{} files converted to A4".format(count)
        tk.Label(
            body, text=headline, bg=BG, fg=TEXT, font=("Segoe UI", 12, "bold")
        ).pack(anchor="w", pady=(6, 2))

        first = os.path.basename(outputs[0])
        detail = first if count == 1 else "{} and {} more".format(first, count - 1)
        tk.Label(body, text=detail, bg=BG, fg=MUTED, font=("Segoe UI", 9)).pack(
            anchor="w"
        )
        tk.Label(
            body,
            text=os.path.dirname(outputs[0]),
            bg=BG,
            fg=MUTED,
            font=("Segoe UI", 8),
            wraplength=340,
            justify="left",
        ).pack(anchor="w", pady=(2, 18))

        buttons = tk.Frame(body, bg=BG)
        buttons.pack(fill="x")

        open_button = tk.Button(
            buttons,
            text="Open PDF",
            command=self._open,
            bg=ACCENT,
            fg="#FFFFFF",
            activebackground="#1C6ED8",
            activeforeground="#FFFFFF",
            relief="flat",
            bd=0,
            padx=18,
            pady=7,
            font=("Segoe UI", 9, "bold"),
            cursor="hand2",
        )
        open_button.pack(side="left")

        close_button = tk.Button(
            buttons,
            text="Close",
            command=self.destroy,
            bg=CARD,
            fg=TEXT,
            activebackground=CARD_ACTIVE,
            activeforeground=TEXT,
            relief="flat",
            bd=0,
            padx=18,
            pady=7,
            font=("Segoe UI", 9),
            cursor="hand2",
        )
        close_button.pack(side="left", padx=(10, 0))

        self.bind("<Escape>", lambda _event: self.destroy())
        self.update_idletasks()
        self._center_on(master)
        try:
            self.grab_set()
        except tk.TclError:
            pass

    def _center_on(self, master: tk.Misc) -> None:
        try:
            master.update_idletasks()
            x = master.winfo_rootx() + (master.winfo_width() - self.winfo_width()) // 2
            y = master.winfo_rooty() + (master.winfo_height() - self.winfo_height()) // 3
            self.geometry("+{}+{}".format(max(x, 0), max(y, 0)))
        except tk.TclError:
            pass

    def _open(self) -> None:
        reveal(self.outputs[0])


class ScaleApp:
    def __init__(self) -> None:
        self.root = TkinterDnD.Tk() if TkinterDnD else tk.Tk()
        self.root.title(APP_TITLE)
        self.root.configure(bg=BG)
        self.root.geometry("540x340")
        self.root.minsize(460, 300)
        self._set_icon()
        self._build_ui()
        self._wire_drop()

    def _set_icon(self) -> None:
        try:
            self.root.iconbitmap(resource_path("assets", "icon.ico"))
        except Exception:
            pass

    def _build_ui(self) -> None:
        header = tk.Frame(self.root, bg=BG)
        header.pack(fill="x", padx=26, pady=(22, 0))

        tk.Label(
            header, text="ScaleToA4", bg=BG, fg=TEXT, font=("Segoe UI", 17, "bold")
        ).pack(anchor="w")
        tk.Label(
            header,
            text="Every page fitted to A4 - no cropping, orientation kept.",
            bg=BG,
            fg=MUTED,
            font=("Segoe UI", 9),
        ).pack(anchor="w", pady=(3, 0))

        self.drop_zone = tk.Frame(
            self.root,
            bg=CARD,
            highlightbackground="#31445E",
            highlightthickness=2,
            bd=0,
        )
        self.drop_zone.pack(fill="both", expand=True, padx=26, pady=18)

        inner = tk.Frame(self.drop_zone, bg=CARD)
        inner.place(relx=0.5, rely=0.5, anchor="center")

        tk.Label(
            inner, text="Drop PDF or image files here", bg=CARD, fg=TEXT,
            font=("Segoe UI", 11, "bold"),
        ).pack()
        tk.Label(
            inner,
            text="PDF  JPG  PNG  BMP  TIFF  WEBP",
            bg=CARD,
            fg=MUTED,
            font=("Segoe UI", 8),
        ).pack(pady=(4, 14))

        choose = tk.Button(
            inner,
            text="Choose files",
            command=self.choose_files,
            bg=ACCENT,
            fg="#FFFFFF",
            activebackground="#1C6ED8",
            activeforeground="#FFFFFF",
            relief="flat",
            bd=0,
            padx=20,
            pady=7,
            font=("Segoe UI", 9, "bold"),
            cursor="hand2",
        )
        choose.pack()

        self.status = tk.Label(
            self.root,
            text="Drag files in, or drop them on the ScaleToA4 icon.",
            bg=BG,
            fg=MUTED,
            font=("Segoe UI", 8),
            anchor="w",
        )
        self.status.pack(fill="x", padx=28, pady=(0, 16))

    def _wire_drop(self) -> None:
        if not DND_FILES:
            return
        for widget in (self.root, self.drop_zone):
            try:
                widget.drop_target_register(DND_FILES)
                widget.dnd_bind("<<Drop>>", self._on_drop)
            except Exception:
                pass

    def _on_drop(self, event) -> None:
        try:
            paths = self.root.tk.splitlist(event.data)
        except Exception:
            paths = [event.data]
        self.convert(collect_supported(paths))

    def choose_files(self) -> None:
        paths = filedialog.askopenfilenames(
            title="Choose files to fit to A4",
            filetypes=[
                ("Supported files", "*.pdf *.jpg *.jpeg *.png *.bmp *.tif *.tiff *.webp"),
                ("PDF", "*.pdf"),
                ("Images", "*.jpg *.jpeg *.png *.bmp *.tif *.tiff *.webp"),
                ("All files", "*.*"),
            ],
        )
        if paths:
            self.convert(collect_supported(paths))

    def convert(self, paths: list[str]) -> None:
        if not paths:
            self.status.config(text="No supported file found in what you dropped.")
            return
        self.status.config(text="Converting {} file(s)...".format(len(paths)))
        self.root.update_idletasks()

        outputs, failures = [], []
        for path in paths:
            try:
                outputs.append(fit_file_to_a4(path))
            except Exception as exc:
                failures.append("{}: {}".format(os.path.basename(path), exc))

        if outputs:
            self.status.config(text="{} file(s) converted to A4.".format(len(outputs)))
            SuccessDialog(self.root, outputs)
        if failures:
            self.status.config(text="{} file(s) failed.".format(len(failures)))
            messagebox.showerror(APP_NAME, "\n".join(failures))

    def run(self, initial_paths: list[str] | None = None) -> None:
        self.root.after(120, lambda: self._startup(initial_paths or []))
        self.root.mainloop()

    def _startup(self, paths: list[str]) -> None:
        supported = collect_supported(paths)
        if supported:
            self.convert(supported)


def main() -> int:
    app = ScaleApp()
    app.run(sys.argv[1:])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
