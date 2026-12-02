mod canvas;
mod layout;

use crate::{
    export,
    mesh::Mesh,
    model::{self, Character, Color, FaceStyle, Field, Hair, Outfit, Preset, Result, Swatch},
    preview::{self, Camera, Frame},
};
use canvas::{Area, Canvas, make_font, scaled, wide};
use std::{
    cell::RefCell,
    ffi::OsString,
    mem,
    os::windows::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
    ptr,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{
        Console::{GetConsoleProcessList, GetConsoleWindow},
        LibraryLoader::GetModuleHandleW,
    },
    UI::{
        Controls::{Dialogs::*, EM_SETLIMITTEXT, EM_SETSEL},
        HiDpi::*,
        Input::KeyboardAndMouse::*,
        WindowsAndMessaging::*,
    },
};

const CLASS: &[u16] = &[121, 121, 51, 68, 67, 104, 97, 114, 97, 99, 116, 101, 114, 0];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Body,
    Face,
    Style,
    Palette,
}

#[derive(Clone, Copy)]
enum Action {
    New,
    Open,
    Save,
    Export,
    Undo,
    Redo,
    Rename,
    Preset(Preset),
    Tab(Tab),
    Slider(Field),
    FaceStyle(FaceStyle),
    Hair(Hair),
    Outfit(Outfit),
    Color(Swatch),
    Front,
    Angle,
    Side,
    Portrait,
    Orbit,
}

enum Drag {
    Slider {
        before: Character,
        field: Field,
        area: Area,
    },
    Orbit {
        x: i32,
        y: i32,
    },
}

struct State {
    character: Character,
    saved: Character,
    file: Option<PathBuf>,
    undo: Vec<Character>,
    redo: Vec<Character>,
    tab: Tab,
    camera: Camera,
    mesh: Option<Mesh>,
    frame: Option<Frame>,
    thumbnails: Vec<Frame>,
    actions: Vec<(Area, Action)>,
    drag: Option<Drag>,
    status: String,
    edit: HWND,
    edit_font: HFONT,
    custom_colors: [u32; 16],
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn state<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> {
    STATE.with(|cell| Some(f(cell.try_borrow_mut().ok()?.as_mut()?)))
}

pub fn run(path: Option<PathBuf>) -> Result<()> {
    let character = path
        .as_deref()
        .map(model::load)
        .transpose()?
        .unwrap_or_default();
    STATE.with(|cell| {
        *cell.borrow_mut() = Some(State {
            saved: character.clone(),
            character,
            file: path,
            undo: Vec::new(),
            redo: Vec::new(),
            tab: Tab::Body,
            camera: Camera::default(),
            mesh: None,
            frame: None,
            thumbnails: Preset::ALL
                .iter()
                .map(|&p| {
                    preview::render(
                        &Mesh::build(&Character::from_preset(p)),
                        Camera {
                            portrait: true,
                            yaw: 0.18,
                            zoom: 1.25,
                            ..Camera::default()
                        },
                        106,
                        104,
                    )
                })
                .collect(),
            actions: Vec::new(),
            drag: None,
            status: String::new(),
            edit: ptr::null_mut(),
            edit_font: ptr::null_mut(),
            custom_colors: [0xFFFFFF; 16],
        })
    });
    // Win32 owns the window and delivers every callback on this thread.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let dpi = GetDpiForSystem() as i32;
        let mut process = 0;
        if GetConsoleProcessList(&mut process, 1) == 1 {
            ShowWindow(GetConsoleWindow(), SW_HIDE);
        }
        let instance = GetModuleHandleW(ptr::null());
        let class = WNDCLASSW {
            lpfnWndProc: Some(window_proc),
            hInstance: instance,
            lpszClassName: CLASS.as_ptr(),
            hCursor: LoadCursorW(ptr::null_mut(), IDC_ARROW),
            style: CS_HREDRAW | CS_VREDRAW,
            ..mem::zeroed()
        };
        if RegisterClassW(&class) == 0 {
            return Err(std::io::Error::last_os_error().into());
        }
        let mut work: RECT = mem::zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, ptr::from_mut(&mut work).cast(), 0);
        let width =
            (work.right - work.left - scaled(20, dpi)).clamp(scaled(960, dpi), scaled(1260, dpi));
        let height =
            (work.bottom - work.top - scaled(20, dpi)).clamp(scaled(630, dpi), scaled(812, dpi));
        let hwnd = CreateWindowExW(
            0,
            CLASS.as_ptr(),
            wide("yy3DCharacter").as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            width,
            height,
            ptr::null_mut(),
            ptr::null_mut(),
            instance,
            ptr::null(),
        );
        if hwnd.is_null() {
            return Err(std::io::Error::last_os_error().into());
        }
        ShowWindow(hwnd, SW_SHOW);
        let mut msg: MSG = mem::zeroed();
        loop {
            match GetMessageW(&mut msg, ptr::null_mut(), 0, 0) {
                -1 => return Err(std::io::Error::last_os_error().into()),
                0 => return Ok(()),
                _ => {}
            }
            let edit = state(|s| s.edit).unwrap_or_default();
            if !edit.is_null()
                && msg.hwnd == edit
                && msg.message == WM_KEYDOWN
                && matches!(msg.wParam as u16, VK_RETURN | VK_ESCAPE)
            {
                end_rename(hwnd, msg.wParam as u16 == VK_RETURN);
                continue;
            }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // The message payloads and GDI handles below follow their documented Win32 lifetimes.
    unsafe {
        match msg {
            WM_GETMINMAXINFO => {
                let limits = &mut *(l as *mut MINMAXINFO);
                let dpi = dpi(hwnd);
                limits.ptMinTrackSize = POINT {
                    x: scaled(960, dpi),
                    y: scaled(630, dpi),
                };
            }
            WM_DPICHANGED => {
                let new_area = &*(l as *const RECT);
                SetWindowPos(
                    hwnd,
                    ptr::null_mut(),
                    new_area.left,
                    new_area.top,
                    new_area.right - new_area.left,
                    new_area.bottom - new_area.top,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
                redraw(hwnd);
            }
            WM_SIZE => {
                if let Some(edit) = state(|s| s.edit).filter(|edit| !edit.is_null()) {
                    let dpi = dpi(hwnd);
                    let width = (l & 0xffff) as i32;
                    MoveWindow(
                        edit,
                        width - scaled(276, dpi),
                        scaled(101, dpi),
                        scaled(260, dpi),
                        scaled(36, dpi),
                        1,
                    );
                }
            }
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut paint: PAINTSTRUCT = mem::zeroed();
                let dc = BeginPaint(hwnd, &mut paint);
                let mut area: RECT = mem::zeroed();
                GetClientRect(hwnd, &mut area);
                let dpi = dpi(hwnd);
                if let Some(canvas) = Canvas::new(dc, area.right, area.bottom, dpi) {
                    state(|s| {
                        layout::draw(
                            &canvas,
                            s,
                            logical(area.right, dpi),
                            logical(area.bottom, dpi),
                        )
                    });
                }
                EndPaint(hwnd, &paint);
            }
            WM_LBUTTONDOWN => {
                end_rename(hwnd, true);
                let (x, y) = mouse_in_client(hwnd, l);
                let hit = state(|s| {
                    s.actions
                        .iter()
                        .rev()
                        .find(|(area, _)| area.contains(x, y))
                        .copied()
                })
                .flatten();
                if let Some((area, action)) = hit {
                    match action {
                        Action::Orbit => {
                            state(|s| s.drag = Some(Drag::Orbit { x, y }));
                            SetCapture(hwnd);
                        }
                        Action::Slider(field) => {
                            state(|s| {
                                s.drag = Some(Drag::Slider {
                                    before: s.character.clone(),
                                    field,
                                    area,
                                });
                                s.slide(field, area, x);
                            });
                            SetCapture(hwnd);
                            redraw(hwnd);
                        }
                        _ => activate(hwnd, action, area),
                    }
                }
            }
            WM_MOUSEMOVE => {
                let (x, y) = mouse_in_client(hwnd, l);
                if state(|s| s.move_mouse(x, y)) == Some(true) {
                    redraw(hwnd);
                }
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                let edited = state(State::finish_drag).unwrap_or(false);
                if msg == WM_LBUTTONUP && GetCapture() == hwnd {
                    ReleaseCapture();
                }
                if edited {
                    redraw(hwnd);
                }
            }
            WM_MOUSEWHEEL => {
                let (x, y) = mouse(l);
                let mut cursor = POINT { x, y };
                ScreenToClient(hwnd, &mut cursor);
                let dpi = dpi(hwnd);
                let (x, y) = (logical(cursor.x, dpi), logical(cursor.y, dpi));
                let delta = (w >> 16) as i16;
                if state(|s| {
                    if s.actions.iter().any(|(area, action)| {
                        matches!(action, Action::Orbit) && area.contains(x, y)
                    }) {
                        s.camera.zoom =
                            (s.camera.zoom * (1.13f32).powf(delta as f32 / 120.0)).clamp(0.70, 2.8);
                        s.frame = None;
                        true
                    } else {
                        false
                    }
                }) == Some(true)
                {
                    redraw(hwnd);
                }
            }
            WM_KEYDOWN => {
                let ctrl = GetKeyState(i32::from(VK_CONTROL)) < 0;
                let shift = GetKeyState(i32::from(VK_SHIFT)) < 0;
                let action = match (ctrl, shift, w as u16) {
                    (true, _, 0x4E) => Some(Action::New),
                    (true, _, 0x4F) => Some(Action::Open),
                    (true, false, 0x53) => Some(Action::Save),
                    (true, _, 0x45) => Some(Action::Export),
                    (true, false, 0x5A) => Some(Action::Undo),
                    (true, true, 0x5A) | (true, _, 0x59) => Some(Action::Redo),
                    (false, _, 0x31) => Some(Action::Front),
                    (false, _, 0x32) => Some(Action::Angle),
                    (false, _, 0x33) => Some(Action::Side),
                    (false, _, 0x34) => Some(Action::Portrait),
                    _ => None,
                };
                if ctrl && shift && w == 0x53 {
                    save(hwnd, true);
                    redraw(hwnd);
                }
                if let Some(action) = action {
                    activate(hwnd, action, Area::default());
                }
            }
            WM_CLOSE => {
                end_rename(hwnd, true);
                if may_leave(hwnd) {
                    DestroyWindow(hwnd);
                }
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, w, l),
        }
        0
    }
}

fn mouse(l: LPARAM) -> (i32, i32) {
    (
        (l & 0xffff) as i16 as i32,
        ((l >> 16) & 0xffff) as i16 as i32,
    )
}

fn dpi(hwnd: HWND) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 { 96 } else { dpi as i32 }
}

fn logical(pixels: i32, dpi: i32) -> i32 {
    (pixels * 96).div_euclid(dpi)
}

fn mouse_in_client(hwnd: HWND, l: LPARAM) -> (i32, i32) {
    let (x, y) = mouse(l);
    let dpi = dpi(hwnd);
    (logical(x, dpi), logical(y, dpi))
}

fn redraw(hwnd: HWND) {
    unsafe {
        InvalidateRect(hwnd, ptr::null(), 0);
    }
}

impl State {
    fn changed(&mut self) {
        self.mesh = None;
        self.frame = None;
        self.status.clear();
    }

    fn dirty(&self) -> bool {
        self.character != self.saved
    }

    fn remember(&mut self, before: Character) {
        if before != self.character {
            self.undo.push(before);
            if self.undo.len() > 64 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
    }

    fn edit_character(&mut self, edit: impl FnOnce(&mut Character)) {
        let before = self.character.clone();
        edit(&mut self.character);
        if before != self.character {
            self.remember(before);
            self.changed();
        }
    }

    fn replace(&mut self, character: Character, file: Option<PathBuf>) {
        self.saved = character.clone();
        self.character = character;
        self.file = file;
        self.undo.clear();
        self.redo.clear();
        self.camera = Camera::default();
        self.changed();
    }

    fn move_mouse(&mut self, x: i32, y: i32) -> bool {
        match self.drag.as_mut() {
            Some(Drag::Orbit {
                x: previous_x,
                y: previous_y,
            }) => {
                self.camera.yaw = (self.camera.yaw - (x - *previous_x) as f32 * 0.009)
                    .rem_euclid(std::f32::consts::TAU);
                self.camera.pitch =
                    (self.camera.pitch + (y - *previous_y) as f32 * 0.009).clamp(-0.42, 0.65);
                *previous_x = x;
                *previous_y = y;
                self.frame = None;
            }
            Some(&mut Drag::Slider { field, area, .. }) => self.slide(field, area, x),
            None => return false,
        }
        true
    }

    fn slide(&mut self, field: Field, area: Area, x: i32) {
        let (_, _, min, max) = field.spec();
        let t = (x - area.x - 7) as f32 / (area.w - 14) as f32;
        field.set(
            &mut self.character,
            ((min + (max - min) * t) * 100.0).round() / 100.0,
        );
        self.changed();
    }

    fn finish_drag(&mut self) -> bool {
        let Some(drag) = self.drag.take() else {
            return false;
        };
        if let Drag::Slider { before, .. } = drag {
            self.remember(before);
        }
        self.frame = None;
        true
    }
}

fn activate(hwnd: HWND, action: Action, area: Area) {
    match action {
        Action::New => {
            if may_leave(hwnd) {
                state(|s| s.replace(Character::default(), None));
            }
        }
        Action::Open => {
            if may_leave(hwnd) {
                match pick_file(hwnd, FileDialog::Open, "") {
                    Ok(Some(path)) => match model::load(&path) {
                        Ok(character) => {
                            state(|s| s.replace(character, Some(path)));
                        }
                        Err(error) => show_error(hwnd, error),
                    },
                    Ok(None) => {}
                    Err(error) => show_error(hwnd, error),
                }
            }
        }
        Action::Save => {
            save(hwnd, false);
        }
        Action::Export => {
            let Some(character) = state(|s| s.character.clone()) else {
                return;
            };
            match pick_file(
                hwnd,
                FileDialog::Export,
                &suggested_name(&character.name, "glb"),
            ) {
                Ok(Some(path)) => match export(&path, &character, true) {
                    Ok(()) => {
                        state(|s| s.status = format!("Exported {}", file_name(&path)));
                    }
                    Err(error) => show_error(hwnd, error),
                },
                Ok(None) => {}
                Err(error) => show_error(hwnd, error),
            }
        }
        Action::Color(swatch) => {
            if let Some((current, mut colors)) =
                state(|s| (s.character.color(swatch), s.custom_colors))
            {
                match choose_color(hwnd, current, &mut colors) {
                    Ok(Some(color)) => {
                        state(|s| {
                            s.custom_colors = colors;
                            s.edit_character(|c| c.set_color(swatch, color));
                        });
                    }
                    Ok(None) => {}
                    Err(error) => show_error(hwnd, error),
                }
            }
        }
        Action::Rename => begin_rename(hwnd, area),
        _ => {
            state(|s| match action {
                Action::Undo => {
                    if let Some(before) = s.undo.pop() {
                        s.redo.push(mem::replace(&mut s.character, before));
                        s.changed();
                    }
                }
                Action::Redo => {
                    if let Some(after) = s.redo.pop() {
                        s.undo.push(mem::replace(&mut s.character, after));
                        s.changed();
                    }
                }
                Action::Preset(preset) => s.edit_character(|c| *c = Character::from_preset(preset)),
                Action::Tab(tab) => {
                    if s.tab != tab {
                        if tab == Tab::Face || s.tab == Tab::Face {
                            s.camera = Camera {
                                portrait: tab == Tab::Face,
                                ..Camera::default()
                            };
                            s.frame = None;
                        }
                        s.tab = tab;
                    }
                }
                Action::Hair(hair) => s.edit_character(|c| c.hair = hair),
                Action::FaceStyle(style) => s.edit_character(|c| c.face_style = style),
                Action::Outfit(outfit) => s.edit_character(|c| c.outfit = outfit),
                Action::Front | Action::Angle | Action::Side | Action::Portrait => {
                    s.camera = match action {
                        Action::Front => Camera {
                            yaw: 0.0,
                            ..Camera::default()
                        },
                        Action::Side => Camera {
                            yaw: std::f32::consts::FRAC_PI_2,
                            ..Camera::default()
                        },
                        Action::Portrait => Camera {
                            portrait: true,
                            ..Camera::default()
                        },
                        _ => Camera::default(),
                    };
                    s.frame = None;
                }
                _ => {}
            });
        }
    }
    redraw(hwnd);
}

fn may_leave(hwnd: HWND) -> bool {
    if state(|s| s.dirty()) != Some(true) {
        return true;
    }
    let answer = unsafe {
        MessageBoxW(
            hwnd,
            wide("Save changes to this character?").as_ptr(),
            wide("yy3DCharacter").as_ptr(),
            MB_YESNOCANCEL | MB_ICONQUESTION,
        )
    };
    match answer {
        IDYES => save(hwnd, false),
        IDNO => true,
        _ => false,
    }
}

fn save(hwnd: HWND, save_as: bool) -> bool {
    let Some((character, path)) = state(|s| (s.character.clone(), s.file.clone())) else {
        return false;
    };
    let path = if let Some(path) = path.filter(|_| !save_as) {
        path
    } else {
        match pick_file(
            hwnd,
            FileDialog::Save,
            &suggested_name(&character.name, "yychar"),
        ) {
            Ok(Some(path)) => path,
            Ok(None) => return false,
            Err(error) => {
                show_error(hwnd, error);
                return false;
            }
        }
    };
    match model::save(&path, &character, true) {
        Ok(()) => {
            state(|s| {
                s.status = format!("Saved {}", file_name(&path));
                s.saved = character;
                s.file = Some(path);
            });
            true
        }
        Err(error) => {
            show_error(hwnd, error);
            false
        }
    }
}

fn begin_rename(hwnd: HWND, area: Area) {
    let Some(name) = state(|s| s.character.name.clone()) else {
        return;
    };
    unsafe {
        let dpi = dpi(hwnd);
        let edit = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            wide("EDIT").as_ptr(),
            wide(&name).as_ptr(),
            WS_CHILD | WS_VISIBLE | (ES_AUTOHSCROLL as u32),
            scaled(area.x, dpi),
            scaled(area.y, dpi),
            scaled(area.w, dpi),
            scaled(area.h, dpi),
            hwnd,
            ptr::null_mut(),
            GetModuleHandleW(ptr::null()),
            ptr::null(),
        );
        if edit.is_null() {
            return;
        }
        let font = make_font(scaled(18, dpi), 600);
        state(|s| {
            s.edit = edit;
            s.edit_font = font;
        });
        SendMessageW(edit, WM_SETFONT, font as usize, 1);
        SendMessageW(edit, EM_SETLIMITTEXT, 128, 0);
        SetFocus(edit);
        SendMessageW(edit, EM_SETSEL, 0, -1);
    }
}

fn end_rename(hwnd: HWND, commit: bool) {
    let Some((edit, font)) = state(|s| {
        (
            mem::replace(&mut s.edit, ptr::null_mut()),
            mem::replace(&mut s.edit_font, ptr::null_mut()),
        )
    })
    .filter(|(edit, _)| !edit.is_null()) else {
        return;
    };
    let mut name = [0u16; 129];
    let len = unsafe { GetWindowTextW(edit, name.as_mut_ptr(), name.len() as i32) };
    unsafe {
        DestroyWindow(edit);
        DeleteObject(font);
        SetFocus(hwnd);
    }
    if commit {
        if let Ok(name) = String::from_utf16(&name[..len as usize]) {
            let mut character = state(|s| s.character.clone()).unwrap();
            character.name = name.trim().into();
            match character.validate() {
                Ok(()) => {
                    state(|s| s.edit_character(|c| *c = character));
                }
                Err(error) => show_error(hwnd, error),
            }
        }
    }
    redraw(hwnd);
}

fn suggested_name(name: &str, extension: &str) -> String {
    format!(
        "{}.{extension}",
        name.replace(['<', '>', ':', '"', '/', '\\', '|', '?', '*'], "_")
            .trim_end_matches([' ', '.'])
    )
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

fn show_error(hwnd: HWND, error: impl std::fmt::Display) {
    unsafe {
        MessageBoxW(
            hwnd,
            wide(&error.to_string()).as_ptr(),
            wide("yy3DCharacter").as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[derive(Clone, Copy)]
enum FileDialog {
    Open,
    Save,
    Export,
}

fn pick_file(hwnd: HWND, mode: FileDialog, suggested: &str) -> Result<Option<PathBuf>> {
    let (title, filter, extension) = match mode {
        FileDialog::Open => (
            "Open character project",
            "Character projects (*.yychar)\0*.yychar\0\0",
            "yychar",
        ),
        FileDialog::Save => (
            "Save character project",
            "Character projects (*.yychar)\0*.yychar\0\0",
            "yychar",
        ),
        FileDialog::Export => ("Export to Blender", "glTF Binary (*.glb)\0*.glb\0\0", "glb"),
    };
    let (title, filter, extension) = (wide(title), wide(filter), wide(extension));
    let mut path = vec![0u16; 32768];
    for (dest, ch) in path
        .iter_mut()
        .zip(std::ffi::OsStr::new(suggested).encode_wide())
    {
        *dest = ch;
    }
    unsafe {
        let flags = OFN_EXPLORER | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
        let mut dialog = OPENFILENAMEW {
            lStructSize: mem::size_of::<OPENFILENAMEW>() as u32,
            hwndOwner: hwnd,
            lpstrTitle: title.as_ptr(),
            lpstrFilter: filter.as_ptr(),
            nFilterIndex: 1,
            lpstrFile: path.as_mut_ptr(),
            nMaxFile: path.len() as u32,
            lpstrDefExt: extension.as_ptr(),
            Flags: flags
                | if matches!(mode, FileDialog::Open) {
                    OFN_FILEMUSTEXIST
                } else {
                    OFN_OVERWRITEPROMPT
                },
            ..mem::zeroed()
        };
        let success = if matches!(mode, FileDialog::Open) {
            GetOpenFileNameW(&mut dialog)
        } else {
            GetSaveFileNameW(&mut dialog)
        };
        if success != 0 {
            let length = path.iter().position(|&ch| ch == 0).unwrap_or(path.len());
            return Ok(Some(OsString::from_wide(&path[..length]).into()));
        }
        dialog_result()
    }
}

fn choose_color(hwnd: HWND, current: Color, custom: &mut [u32; 16]) -> Result<Option<Color>> {
    unsafe {
        let mut dialog = CHOOSECOLORW {
            lStructSize: mem::size_of::<CHOOSECOLORW>() as u32,
            hwndOwner: hwnd,
            rgbResult: u32::from_le_bytes([current.0[0], current.0[1], current.0[2], 0]),
            lpCustColors: custom.as_mut_ptr(),
            Flags: CC_FULLOPEN | CC_RGBINIT,
            ..mem::zeroed()
        };
        if ChooseColorW(&mut dialog) != 0 {
            let [r, g, b, _] = dialog.rgbResult.to_le_bytes();
            Ok(Some(Color([r, g, b])))
        } else {
            dialog_result()
        }
    }
}

fn dialog_result<T>() -> Result<Option<T>> {
    match unsafe { CommDlgExtendedError() } {
        0 => Ok(None),
        code => Err(format!("Windows dialog error 0x{code:X}").into()),
    }
}
