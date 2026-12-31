//! ScaleToA4 - a small Fluent-styled window that fits files onto A4.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, RichText, Rounding, Stroke, Vec2,
};

const ACCENT: Color32 = Color32::from_rgb(0x2F, 0x80, 0xED);
const ACCENT_HOVER: Color32 = Color32::from_rgb(0x1C, 0x6E, 0xD8);
const TEXT: Color32 = Color32::from_rgb(0xE8, 0xED, 0xF4);
const MUTED: Color32 = Color32::from_rgb(0x93, 0xA4, 0xB8);
const CARD: Color32 = Color32::from_rgb(0x1E, 0x2A, 0x3B);
const SURFACE: Color32 = Color32::from_rgb(0x14, 0x1C, 0x28);
const SUCCESS: Color32 = Color32::from_rgb(0x4C, 0xD0, 0x7D);

#[derive(Default)]
struct Outcome {
    outputs: Vec<PathBuf>,
    failures: Vec<String>,
}

struct App {
    outcome: Outcome,
    hovered: bool,
    handled_first_frame: bool,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        install_fonts(&cc.egui_ctx);
        configure_style(&cc.egui_ctx);
        Self {
            outcome: Outcome::default(),
            hovered: false,
            handled_first_frame: false,
        }
    }

    fn convert(&mut self, paths: Vec<PathBuf>) {
        let supported: Vec<PathBuf> = paths
            .into_iter()
            .filter(|path| scaletoa4_core::is_supported(path))
            .collect();
        if supported.is_empty() {
            return;
        }
        let mut outcome = Outcome::default();
        for path in supported {
            match scaletoa4_core::fit_file(&path) {
                Ok(output) => outcome.outputs.push(output),
                Err(error) => outcome.failures.push(format!(
                    "{}: {error}",
                    path.file_name().unwrap_or_default().to_string_lossy()
                )),
            }
        }
        self.outcome = outcome;
    }

    fn title_bar(&mut self, ctx: &egui::Context) {
        let height = 36.0;
        egui::TopBottomPanel::top("title_bar")
            .exact_height(height)
            .frame(egui::Frame::none().fill(Color32::TRANSPARENT))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let response = ui.interact(
                    rect,
                    ui.id().with("title_drag"),
                    egui::Sense::click_and_drag(),
                );
                if response.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                }

                ui.horizontal_centered(|ui| {
                    ui.add_space(12.0);
                    ui.label(
                        RichText::new("ScaleToA4")
                            .size(12.0)
                            .color(MUTED)
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(6.0);
                        if window_button(ui, "\u{2715}") {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }
                        if window_button(ui, "\u{2013}") {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                    });
                });
            });
    }

    fn drop_area(&mut self, ui: &mut egui::Ui) {
        let border = if self.hovered { ACCENT } else { Color32::from_rgb(0x31, 0x44, 0x5E) };
        egui::Frame::none()
            .fill(CARD)
            .rounding(Rounding::same(10.0))
            .stroke(Stroke::new(1.5, border))
            .inner_margin(egui::Margin::same(18.0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    ui.add_space(18.0);
                    ui.label(
                        RichText::new("Drop PDF or image files here")
                            .size(15.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new("PDF   JPG   PNG   BMP   TIFF   WEBP")
                            .size(10.0)
                            .color(MUTED),
                    );
                    ui.add_space(14.0);
                    let button = egui::Button::new(
                        RichText::new("Choose files").size(12.0).color(Color32::WHITE),
                    )
                    .fill(ACCENT)
                    .rounding(Rounding::same(6.0))
                    .min_size(Vec2::new(140.0, 32.0));
                    if ui.add(button).clicked() {
                        if let Some(paths) = rfd::FileDialog::new()
                            .add_filter(
                                "Supported files",
                                &["pdf", "jpg", "jpeg", "png", "bmp", "tif", "tiff", "webp"],
                            )
                            .pick_files()
                        {
                            self.convert(paths);
                        }
                    }
                    ui.add_space(18.0);
                });
            });
    }

    fn success_panel(&mut self, ui: &mut egui::Ui) {
        let count = self.outcome.outputs.len();
        ui.vertical_centered(|ui| {
            ui.add_space(10.0);
            ui.label(RichText::new("\u{2714}").size(30.0).color(SUCCESS));
            ui.add_space(4.0);
            ui.label(
                RichText::new(if count == 1 {
                    "1 file converted to A4".to_string()
                } else {
                    format!("{count} files converted to A4")
                })
                .size(16.0)
                .strong()
                .color(TEXT),
            );
            if let Some(first) = self.outcome.outputs.first() {
                let name = first
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                ui.label(RichText::new(name).size(11.0).color(MUTED));
                if let Some(parent) = first.parent() {
                    ui.label(
                        RichText::new(parent.display().to_string())
                            .size(10.0)
                            .color(MUTED),
                    );
                }
            }
            for failure in &self.outcome.failures {
                ui.label(
                    RichText::new(failure)
                        .size(10.0)
                        .color(Color32::from_rgb(0xE0, 0x6C, 0x6C)),
                );
            }
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.add_space((ui.available_width() - 236.0).max(0.0) / 2.0);
                let open = egui::Button::new(
                    RichText::new("Open PDF").size(12.0).color(Color32::WHITE),
                )
                .fill(ACCENT)
                .rounding(Rounding::same(6.0))
                .min_size(Vec2::new(112.0, 32.0));
                if ui.add(open).clicked() {
                    if let Some(first) = self.outcome.outputs.first() {
                        open_path(first);
                    }
                }
                let close = egui::Button::new(RichText::new("Close").size(12.0).color(TEXT))
                    .fill(Color32::from_rgb(0x24, 0x34, 0x4A))
                    .rounding(Rounding::same(6.0))
                    .min_size(Vec2::new(112.0, 32.0));
                if ui.add(close).clicked() {
                    self.outcome = Outcome::default();
                }
            });
        });
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Mostly opaque dark surface: readable everywhere, and the DWM Mica
        // backdrop still tints the window edge on Windows 11.
        [0.08, 0.11, 0.16, 0.96]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.handled_first_frame {
            self.handled_first_frame = true;
            apply_windows_backdrop();
            let files: Vec<PathBuf> = std::env::args()
                .skip(1)
                .map(PathBuf::from)
                .filter(|path| path.is_file())
                .collect();
            if !files.is_empty() {
                self.convert(files);
            }
        }

        let dropped: Vec<PathBuf> = ctx.input(|input| {
            input
                .raw
                .dropped_files
                .iter()
                .filter_map(|file| file.path.clone())
                .collect()
        });
        self.hovered = ctx.input(|input| !input.raw.hovered_files.is_empty());
        if !dropped.is_empty() {
            self.convert(dropped);
        }
        if self.hovered {
            ctx.request_repaint();
        }

        self.title_bar(ctx);

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(SURFACE)
                    .inner_margin(egui::Margin::symmetric(20.0, 12.0)),
            )
            .show(ctx, |ui| {
                if self.outcome.outputs.is_empty() && self.outcome.failures.is_empty() {
                    self.drop_area(ui);
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Files are saved next to the original as <name>_A4.pdf.")
                            .size(10.0)
                            .color(MUTED),
                    );
                } else {
                    self.success_panel(ui);
                }
            });
    }
}

fn window_button(ui: &mut egui::Ui, glyph: &str) -> bool {
    let size = Vec2::new(42.0, 30.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, Rounding::same(4.0), Color32::from_rgba_premultiplied(0x40, 0x40, 0x40, 0x60));
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::new(12.0, FontFamily::Proportional),
        TEXT,
    );
    response.clicked()
}

fn open_path(path: &Path) {
    #[cfg(windows)]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", ""])
            .arg(path)
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let candidates = [
        "C:/Windows/Fonts/segoeui.ttf",
        "C:/Windows/Fonts/SegoeUI.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("segoui".to_owned(), FontData::from_owned(bytes));
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "segoui".to_owned());
            break;
        }
    }
    ctx.set_fonts(fonts);
}

fn configure_style(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.panel_fill = SURFACE;
    style.visuals.window_fill = SURFACE;
    style.visuals.extreme_bg_color = SURFACE;
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    ctx.set_style(style);
}

#[cfg(windows)]
fn apply_windows_backdrop() {
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{
        DwmExtendFrameIntoClientArea, DwmSetWindowAttribute, DWMWA_SYSTEMBACKDROP_TYPE,
        DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DWMSBT_MAINWINDOW,
    };
    use windows_sys::Win32::UI::Controls::MARGINS;
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe {
        let class = wide("winit window");
        let title = wide("ScaleToA4");
        let mut hwnd: HWND = FindWindowW(class.as_ptr(), title.as_ptr());
        if hwnd.is_null() {
            hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
        }
        if hwnd.is_null() {
            return;
        }

        let margins = MARGINS {
            cxLeftWidth: -1,
            cxRightWidth: -1,
            cyTopHeight: -1,
            cyBottomHeight: -1,
        };
        DwmExtendFrameIntoClientArea(hwnd, &margins);

        let backdrop: i32 = DWMSBT_MAINWINDOW;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE as u32,
            &backdrop as *const i32 as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );

        let corner: i32 = DWMWCP_ROUND;
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE as u32,
            &corner as *const i32 as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

#[cfg(not(windows))]
fn apply_windows_backdrop() {}

fn selftest() -> i32 {
    use lopdf::{Dictionary, Document, Object, Stream};

    let mut dir = std::env::temp_dir();
    dir.push("scaletoa4-selftest");
    if std::fs::create_dir_all(&dir).is_err() {
        return 1;
    }
    let source = dir.join("selftest.pdf");
    let log_path = dir.join("selftest.log");
    let _ = std::fs::write(&log_path, "");
    let log = |message: &str| {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new().append(true).open(&log_path) {
            let _ = writeln!(file, "{message}");
        }
    };

    // A one page US Letter PDF with a drawn border.
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let content_id = doc.add_object(Stream::new(
        Dictionary::new(),
        b"1 0 0 RG 2 w 10 10 592 772 re S".to_vec(),
    ));

    let mut page = Dictionary::new();
    page.set("Type", Object::Name(b"Page".to_vec()));
    page.set(
        "MediaBox",
        Object::Array(vec![
            Object::Integer(0),
            Object::Integer(0),
            Object::Integer(612),
            Object::Integer(792),
        ]),
    );
    page.set("Contents", content_id);
    page.set("Parent", pages_id);
    let page_id = doc.add_object(page);

    let mut pages = Dictionary::new();
    pages.set("Type", Object::Name(b"Pages".to_vec()));
    pages.set("Kids", Object::Array(vec![Object::Reference(page_id)]));
    pages.set("Count", Object::Integer(1));
    doc.objects.insert(pages_id, Object::Dictionary(pages));

    let mut catalog = Dictionary::new();
    catalog.set("Type", Object::Name(b"Catalog".to_vec()));
    catalog.set("Pages", pages_id);
    let root_id = doc.add_object(catalog);
    doc.trailer.set("Root", root_id);

    if let Err(error) = doc.save(&source) {
        log(&format!("save source failed: {error}"));
        return 1;
    }

    let output = match scaletoa4_core::fit_file(&source) {
        Ok(path) => path,
        Err(error) => {
            log(&format!("convert failed: {error}"));
            return 1;
        }
    };
    log(&format!("output: {}", output.display()));

    let converted = match Document::load(&output) {
        Ok(document) => document,
        Err(error) => {
            log(&format!("reload failed: {error}"));
            return 1;
        }
    };
    let page_id = match converted.get_pages().values().next().copied() {
        Some(id) => id,
        None => return 1,
    };
    let dictionary = match converted.get_object(page_id).and_then(|object| object.as_dict()) {
        Ok(dictionary) => dictionary,
        Err(_) => return 1,
    };
    let media = match dictionary.get(b"MediaBox").and_then(|object| object.as_array()) {
        Ok(array) => array,
        Err(_) => return 1,
    };
    if media.len() != 4 {
        return 1;
    }
    let width = match media[2] {
        Object::Real(value) => value as f64,
        Object::Integer(value) => value as f64,
        _ => return 1,
    };
    let height = match media[3] {
        Object::Real(value) => value as f64,
        Object::Integer(value) => value as f64,
        _ => return 1,
    };

    let size_ok = (width - 595.28).abs() < 0.01 && (height - 841.89).abs() < 0.01;
    let rotate_ok = match dictionary.get(b"Rotate") {
        Ok(Object::Integer(value)) => *value == 0,
        Ok(_) => false,
        Err(_) => true,
    };
    let content_ok = converted.get_page_content(page_id).map(|data| !data.is_empty()).unwrap_or(false);

    log(&format!(
        "size {width} x {height} | rotate ok {rotate_ok} | content ok {content_ok}"
    ));
    if size_ok && rotate_ok && content_ok {
        0
    } else {
        1
    }
}

fn log_line(message: &str) {
    use std::io::Write;
    let path = std::env::temp_dir().join("scaletoa4.log");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{message}");
    }
}

fn main() -> eframe::Result<()> {
    if std::env::args().any(|arg| arg == "--selftest") {
        std::process::exit(selftest());
    }

    std::panic::set_hook(Box::new(|info| {
        log_line(&format!("panic: {info}"));
    }));
    log_line("start");

    let viewport = egui::ViewportBuilder::default()
        .with_inner_size([540.0, 340.0])
        .with_min_inner_size([460.0, 300.0])
        .with_decorations(false)
        .with_transparent(true)
        .with_title("ScaleToA4");

    let mut options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: viewport.clone(),
        centered: true,
        ..Default::default()
    };
    log_line("renderer: wgpu");
    let mut result = eframe::run_native(
        "ScaleToA4",
        options,
        Box::new(|cc| {
            log_line("creating the window");
            Ok(Box::new(App::new(cc)))
        }),
    );

    if result.is_err() {
        log_line(&format!("wgpu failed: {result:?}, retrying with glow"));
        options = eframe::NativeOptions {
            renderer: eframe::Renderer::Glow,
            viewport,
            centered: true,
            ..Default::default()
        };
        result = eframe::run_native(
            "ScaleToA4",
            options,
            Box::new(|cc| {
                log_line("creating the window (glow)");
                Ok(Box::new(App::new(cc)))
            }),
        );
    }

    log_line(&format!("run_native returned: {result:?}"));
    result
}
