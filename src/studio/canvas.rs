use crate::preview::Frame;
use std::{mem, ptr};
use windows_sys::Win32::{Foundation::RECT, Graphics::Gdi::*};

#[derive(Clone, Copy, Default)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Area {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn rect(self) -> RECT {
        RECT {
            left: self.x,
            top: self.y,
            right: self.x + self.w,
            bottom: self.y + self.h,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Font {
    Tiny,
    Label,
    Button,
    Title,
    Project,
}

pub struct Canvas {
    target: HDC,
    dc: HDC,
    area: Area,
    dpi: i32,
    bitmap: HBITMAP,
    original: HGDIOBJ,
    fonts: [HFONT; 5],
}

impl Canvas {
    pub fn new(target: HDC, width: i32, height: i32, dpi: i32) -> Option<Self> {
        if width <= 0 || height <= 0 {
            return None;
        }
        // The compatible bitmap is selected only into this memory DC and restored on drop.
        unsafe {
            let dc = CreateCompatibleDC(target);
            if dc.is_null() {
                return None;
            }
            let bitmap = CreateCompatibleBitmap(target, width, height);
            if bitmap.is_null() {
                DeleteDC(dc);
                return None;
            }
            let original = SelectObject(dc, bitmap);
            let fonts = [(11, 600), (13, 400), (13, 600), (19, 650), (23, 650)]
                .map(|(size, weight)| make_font(size, weight));
            SetMapMode(dc, MM_ANISOTROPIC);
            SetWindowExtEx(dc, 96, 96, ptr::null_mut());
            SetViewportExtEx(dc, dpi, dpi, ptr::null_mut());
            SetBkMode(dc, TRANSPARENT as i32);
            Some(Self {
                target,
                dc,
                area: Area::new(0, 0, width, height),
                dpi,
                bitmap,
                original,
                fonts,
            })
        }
    }

    pub fn render_size(&self, area: Area) -> (usize, usize) {
        (
            scaled(area.w, self.dpi) as usize,
            scaled(area.h, self.dpi) as usize,
        )
    }

    pub fn fill(&self, area: Area, color: u32) {
        unsafe {
            let brush = CreateSolidBrush(bgr(color));
            FillRect(self.dc, &area.rect(), brush);
            DeleteObject(brush);
        }
    }

    pub fn rounded(&self, area: Area, fill: u32, border: u32, radius: i32) {
        unsafe {
            let brush = CreateSolidBrush(bgr(fill));
            let pen = CreatePen(PS_SOLID, 1, bgr(border));
            let previous_pen = SelectObject(self.dc, pen);
            let previous_brush = SelectObject(self.dc, brush);
            RoundRect(
                self.dc,
                area.x,
                area.y,
                area.x + area.w,
                area.y + area.h,
                radius,
                radius,
            );
            SelectObject(self.dc, previous_pen);
            SelectObject(self.dc, previous_brush);
            DeleteObject(pen);
            DeleteObject(brush);
        }
    }

    pub fn text(&self, area: Area, value: &str, color: u32, font: Font) {
        self.draw_text(area, value, color, font, DT_LEFT);
    }

    pub fn centered(&self, area: Area, value: &str, color: u32, font: Font) {
        self.draw_text(area, value, color, font, DT_CENTER);
    }

    fn draw_text(&self, area: Area, value: &str, color: u32, font: Font, align: u32) {
        let mut rect = area.rect();
        let value = wide(value);
        unsafe {
            let old = SelectObject(self.dc, self.fonts[font as usize]);
            SetTextColor(self.dc, bgr(color));
            DrawTextW(
                self.dc,
                value.as_ptr(),
                value.len() as i32 - 1,
                &mut rect,
                align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
            SelectObject(self.dc, old);
        }
    }

    pub fn image(&self, frame: &Frame, area: Area) {
        unsafe {
            let bitmap = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: frame.width as i32,
                    biHeight: -(frame.height as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB,
                    ..mem::zeroed()
                },
                ..mem::zeroed()
            };
            SetStretchBltMode(self.dc, HALFTONE);
            StretchDIBits(
                self.dc,
                area.x,
                area.y,
                area.w,
                area.h,
                0,
                0,
                frame.width as i32,
                frame.height as i32,
                frame.pixels.as_ptr().cast(),
                &bitmap,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SetMapMode(self.dc, MM_TEXT);
            BitBlt(
                self.target,
                0,
                0,
                self.area.w,
                self.area.h,
                self.dc,
                0,
                0,
                SRCCOPY,
            );
            SelectObject(self.dc, self.original);
            DeleteObject(self.bitmap);
            for font in self.fonts {
                DeleteObject(font);
            }
            DeleteDC(self.dc);
        }
    }
}

pub fn make_font(size: i32, weight: i32) -> HFONT {
    unsafe {
        CreateFontW(
            -size,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET.into(),
            0,
            0,
            CLEARTYPE_QUALITY.into(),
            0,
            wide("Segoe UI").as_ptr(),
        )
    }
}

pub fn scaled(logical: i32, dpi: i32) -> i32 {
    (logical * dpi + 48) / 96
}

fn bgr(rgb: u32) -> u32 {
    (rgb & 0xff) << 16 | (rgb & 0xff00) | ((rgb >> 16) & 0xff)
}

pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}
