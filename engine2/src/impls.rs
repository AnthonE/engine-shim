//! Slots implemented by hand. A `pub unsafe fn` here named as a slot (the
//! managed field's name, slots.rs's NAMES) replaces that slot's stub; gen/
//! picks it up, so its arguments are the slot's, in order, typed as
//! slots.rs types them.
#![allow(non_snake_case)]

use std::ffi::{CStr, CString};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::Mutex;

/// A string for managed to read: native keeps it (leaked, as the engine's
/// own static strings are).
fn cstr(s: &str) -> usize {
    CString::new(s).unwrap().into_raw() as usize
}

/// A string managed handed over (UTF-8, NUL-terminated).
unsafe fn read(p: usize) -> String {
    if p == 0 { return String::new(); }
    unsafe { CStr::from_ptr(p as *const core::ffi::c_char) }.to_string_lossy().into_owned()
}

// ---- the process

static ROOT: Mutex<String> = Mutex::new(String::new());

pub unsafe fn global_Plat_SetCurrentDirectory(dir: usize) {
    *ROOT.lock().unwrap() = unsafe { read(dir) };
}

/// The game's folder (where s&box's `game` is), for finding its files.
pub fn game_root() -> String {
    let root = ROOT.lock().unwrap().clone();
    if root.is_empty() { ".".into() } else { root }
}

pub unsafe fn global_GetGameRootFolder() -> usize {
    let root = ROOT.lock().unwrap().clone();
    cstr(if root.is_empty() { "." } else { &root })
}

/// The engine's first start: the command line and the app system. Nothing
/// to start yet.
pub unsafe fn global_SourceEnginePreInit(_command_line: usize, _app_system: usize) -> i32 { 1 }

/// The engine's start proper.
pub unsafe fn global_SourceEngineInit(_app_system: usize) -> i32 { 1 }

// ---- the app system (CMaterialSystem2AppSystemDict): what kind of process
// this is, set by managed before the engine starts and read back after

// written out, not by a macro: gen/ finds these by their names in this
// file. Dedicated takes a value; the other three only switch on.
static DEDICATED: AtomicI32 = AtomicI32::new(0);
pub unsafe fn CMtrlSystm2ppSys_SetDedicatedServer(_self: usize, v: i32) { DEDICATED.store(v, Ordering::Relaxed) }
pub unsafe fn CMtrlSystm2ppSys_IsDedicatedServer(_self: usize) -> i32 { DEDICATED.load(Ordering::Relaxed) }
static TOOLS: AtomicI32 = AtomicI32::new(0);
pub unsafe fn CMtrlSystm2ppSys_SetInToolsMode(_self: usize) { TOOLS.store(1, Ordering::Relaxed) }
pub unsafe fn CMtrlSystm2ppSys_IsInToolsMode(_self: usize) -> i32 { TOOLS.load(Ordering::Relaxed) }
static TEST: AtomicI32 = AtomicI32::new(0);
pub unsafe fn CMtrlSystm2ppSys_SetInTestMode(_self: usize) { TEST.store(1, Ordering::Relaxed) }
pub unsafe fn CMtrlSystm2ppSys_IsInTestMode(_self: usize) -> i32 { TEST.load(Ordering::Relaxed) }
static STANDALONE: AtomicI32 = AtomicI32::new(0);
pub unsafe fn CMtrlSystm2ppSys_SetInStandaloneApp(_self: usize) { STANDALONE.store(1, Ordering::Relaxed) }
pub unsafe fn CMtrlSystm2ppSys_IsStandaloneApp(_self: usize) -> i32 { STANDALONE.load(Ordering::Relaxed) }

static APP_ID: AtomicU32 = AtomicU32::new(0);
pub unsafe fn CMtrlSystm2ppSys_SetSteamAppId(_self: usize, id: u32) { APP_ID.store(id, Ordering::Relaxed) }
/// MaterialSystem2AppSystemDictCreateInfo: its first field, what kind of
/// process this is (a console app: one that draws nothing).
static CREATED_AS: AtomicI32 = AtomicI32::new(0);
const IS_CONSOLE_APP: i32 = 1;
pub unsafe fn CMtrlSystm2ppSys_Create(info: usize) -> usize {
    if let Some(flags) = unsafe { rd::<i32>(info) } { CREATED_AS.store(flags, Ordering::Relaxed) }
    crate::handles::object()
}
pub unsafe fn CMtrlSystm2ppSys_IsConsoleApp(_self: usize) -> i32 {
    (DEDICATED.load(Ordering::Relaxed) != 0 || CREATED_AS.load(Ordering::Relaxed) & IS_CONSOLE_APP != 0) as i32
}
pub unsafe fn CMtrlSystm2ppSys_Init(_self: usize) -> i32 { 1 }
pub unsafe fn CMtrlSystm2ppSys_InitWithoutMaterialSystem(_self: usize) -> i32 { 1 }
pub unsafe fn CMtrlSystm2ppSys_InitFinishSetupMaterialSystem(_self: usize) -> i32 { 1 }
pub unsafe fn CMtrlSystm2ppSys_GetContentPath(_self: usize) -> usize { global_GetGameRootFolder() }

// ---- the frame

/// Managed wants out (Application.WantsExit: the window closed, `quit`):
/// the frame says so to the loop.
static EXIT_MAIN_LOOP: AtomicBool = AtomicBool::new(false);
pub unsafe fn g_pngnSrvcMgr_ExitMainLoop() { EXIT_MAIN_LOOP.store(true, Ordering::Relaxed) }

/// One engine frame: true to keep running. The engine paces the loop; the
/// stub at 60 Hz, as a dedicated server's default tick would.
pub unsafe fn global_SourceEngineFrame(_app_system: usize, _time: f64, _previous: f64) -> i32 {
    if EXIT_MAIN_LOOP.load(Ordering::Relaxed) { return 0; }
    crate::trace::mark("managed");
    crate::elo::TICK.fetch_add(1, Ordering::Relaxed);
    // everything but a server and a headless player draws: native's frame asks for
    // it (EngineLoop.OnClientOutput: the game's cameras, on Borealis), then for it
    // to be shown. How fast is managed's to say (its FrameRateLimit, or the display)
    if unsafe { CMtrlSystm2ppSys_IsConsoleApp(0) } == 0 {
        for (slot, stage) in [(crate::slots::M_Sandbox_EngineLoop_OnClientOutput, "output after"), (crate::slots::M_SandboxEngine_GameWindow_Present, "present")] {
            let f = crate::managed(slot);
            if f != 0 {
                let f: extern "C" fn() -> i32 = unsafe { std::mem::transmute(f) };
                f();
            }
            crate::trace::mark(stage);
        }
        crate::trace::frame_done();
        return 1;
    }
    pace_60hz();
    1
}

/// What's left of a 60th of a second since the last frame ended.
fn pace_60hz() {
    static LAST: Mutex<Option<std::time::Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if let Some(rest) = last.and_then(|l| std::time::Duration::from_micros(16_667).checked_sub(l.elapsed())) { std::thread::sleep(rest) }
    *last = Some(std::time::Instant::now());
}

// ---- images

/// Bytes a pixel takes in an ImageFormat (Source's numbering), or for a
/// block-compressed format the bytes a 4x4 block takes, negated.
fn format_bytes(format: i64) -> i32 {
    match format {
        0 | 1 | 11 | 12 | 15 | 41..=45 | 51 | 52 | 56 | 57 | 62 | 63..=67 | 80..=82 => 4, // the 8888s, BGRA1010102, D24S8s, D32
        2 | 3 | 46 | 47 => 3,
        4 | 16 | 17 | 18 | 20 | 49 | 53 | 59 | 60 | 83 => 2, // 565, 5551, 4444, 16-bit depth, RG1616's halves: no
        5 | 8 | 48 => 1,
        6 => 2,
        24 | 25 | 50 | 58 => 8,
        27 | 86 => 4,
        28 => 12,
        29 | 91 => 16,
        13 | 19 | 87 | 88 => -8, // DXT1, DXT1_ONEBITALPHA, ETC2 RGB, R11
        14 | 78 | 84 | 85 | 89 | 90 => -16, // DXT3, DXT5, BC6H, BC7, ETC2 RGBA, RG11
        _ => 4,
    }
}

fn level_bytes(w: i32, h: i32, d: i32, format: i64) -> i32 {
    let b = format_bytes(format);
    if b > 0 { w.max(1) * h.max(1) * d.max(1) * b } else { ((w.max(1) + 3) / 4) * ((h.max(1) + 3) / 4) * d.max(1) * -b }
}

fn mem_required(w: i32, h: i32, d: i32, mips: i32, format: i64) -> i32 {
    (0..mips.max(1)).map(|l| level_bytes(w >> l, h >> l, d >> l, format)).sum()
}

/// (width, height, depth, format, with every mip down to 1x1)
pub unsafe fn ImageLoader_GetMemRequired(w: i32, h: i32, d: i32, format: i64, mipmap: i32) -> i32 {
    let mips = if mipmap != 0 { 32 - (w.max(h).max(1) as u32).leading_zeros() as i32 } else { 1 };
    mem_required(w, h, d, mips, format)
}

/// (width, height, depth, mip levels, format)
pub unsafe fn ImageLoader_GetMemRequired_1(w: i32, h: i32, d: i32, mips: i32, format: i64) -> i32 {
    mem_required(w, h, d, mips, format)
}

// ---- a client's window: window.rs, as SDL3 answers s&box (and, built
// without a renderer, no window at all)

#[cfg(feature = "render")]
use crate::window as win;
#[cfg(not(feature = "render"))]
mod win {
    pub fn create(_: &str, _: i32, _: i32, _: i64, _: bool) -> usize { set_error("built without a renderer: no windows"); 0 }
    pub fn destroy(_: usize) {}
    pub fn poll(_: usize) -> bool { false }
    pub fn window_of_event(_: usize) -> usize { 0 }
    pub fn size(_: usize) -> (i32, i32) { (0, 0) }
    pub fn flags(_: usize) -> i64 { 0 }
    pub fn keyboard_focus() -> usize { 0 }
    pub fn mouse_focus() -> usize { 0 }
    pub fn show(_: usize, _: bool) -> bool { false }
    pub fn set_relative(_: usize, _: bool) -> bool { false }
    pub fn relative(_: usize) -> bool { false }
    pub fn show_pixels(_: usize, _: &[u8], _: u32, _: u32) -> bool { false }
    pub fn create_swap_chain(_: usize) -> usize { 0 }
    pub fn window_of_swap_chain(_: usize) -> usize { 0 }
    pub fn draw_camera(_: usize, _: usize) {}
    pub fn present(_: usize) -> bool { true }
    pub fn take_presented() -> bool { false }
    pub fn set_error(_: &str) {}
    pub fn error_ptr() -> usize { c"".as_ptr() as usize }
    pub fn key_name(_: u32) -> String { String::new() }
    pub fn keycode(s: u32) -> u32 { s | (1 << 30) }
    pub fn modifiers() -> u16 { 0 }
    pub fn set_title(_: usize, _: &str) -> bool { false }
    pub fn set_size(_: usize, _: i32, _: i32) -> bool { false }
    pub fn position(_: usize) -> (i32, i32) { (0, 0) }
    pub fn set_position(_: usize, _: i32, _: i32) -> bool { false }
    pub fn set_fullscreen(_: usize, _: bool) -> bool { false }
    pub fn set_bordered(_: usize, _: bool) -> bool { false }
    pub fn set_resizable(_: usize, _: bool) -> bool { false }
    pub fn raise(_: usize) -> bool { false }
    pub fn warp_mouse(_: usize, _: f32, _: f32) {}
    pub fn mouse_state() -> (u32, f32, f32) { (0, 0.0, 0.0) }
    pub fn has_software_surface(_: usize) -> bool { false }
    pub fn release_software_surface(_: usize) -> bool { false }
    pub fn set_text_input(_: usize, _: bool) -> bool { false }
    pub fn set_cursor_visible(_: bool) {}
    pub fn monitor() -> (i32, i32, u32) { (1920, 1080, 60_000) }
    pub fn any() -> bool { false }
    pub fn graphics() -> bool { false }
}

unsafe fn put<T>(p: usize, v: T) { if p != 0 { unsafe { *(p as *mut T) = v } } }

/// The startup window comes first. Managed makes it, with the SDL3 beside
/// this library: native's part is to have started SDL's video.
pub unsafe fn global_SourceEngineInitStartupWindow(_app: usize) -> i32 { start_sdl_video() as i32 }

#[cfg(unix)]
fn start_sdl_video() -> bool {
    extern "C" {
        fn dlopen(name: *const core::ffi::c_char, flags: i32) -> usize;
        fn dlsym(lib: usize, name: *const core::ffi::c_char) -> usize;
    }
    const RTLD_NOW: i32 = 2;
    const SDL_INIT_VIDEO: u32 = 0x20;
    let beside = format!("{}/bin/linuxsteamrt64/libSDL3.so.0", game_root());
    // the same file managed loads, so the same SDL
    let lib = [beside.as_str(), "libSDL3.so.0"].iter().find_map(|n| {
        let n = CString::new(*n).ok()?;
        Some(unsafe { dlopen(n.as_ptr(), RTLD_NOW) }).filter(|&l| l != 0)
    });
    let init = lib.map(|l| unsafe { dlsym(l, c"SDL_InitSubSystem".as_ptr()) }).unwrap_or(0);
    if init == 0 {
        crate::trace::note("window: no SDL3 beside us (tools/setup.sh fetches it)");
        return false;
    }
    let init: extern "C" fn(u32) -> bool = unsafe { std::mem::transmute(init) };
    init(SDL_INIT_VIDEO)
}
/// (Windows': not tried yet. Managed says what SDL does.)
#[cfg(not(unix))]
fn start_sdl_video() -> bool { true }
pub unsafe fn globalSdl_InitSubSystem(_flags: i64) -> i32 { 1 }
pub unsafe fn globalSdl_SetHint(_name: usize, _value: usize) -> i32 { 1 }
pub unsafe fn globalSdl_GetError() -> usize { win::error_ptr() }
pub unsafe fn globalSdl_GetCurrentVideoDriver() -> usize { cstr(if std::env::var("WAYLAND_DISPLAY").is_ok() { "wayland" } else { "x11" }) }
pub unsafe fn globalSdl_DelayPrecise(ns: u64) { std::thread::sleep(std::time::Duration::from_nanos(ns)) }

pub unsafe fn globalSdl_CreateWindow(title: usize, w: i32, h: i32, flags: i64) -> usize { win::create(&unsafe { read(title) }, w, h, flags, false) }
/// The splash: a window whose software surface managed draws into first.
pub unsafe fn globalSdl_CreateStartupWindow(title: usize, w: i32, h: i32, flags: i64) -> usize { win::create(&unsafe { read(title) }, w, h, flags, true) }
pub unsafe fn globalSdl_DestroyWindow(w: usize) { win::destroy(w) }
pub unsafe fn globalSdl_SetWindowTitle(w: usize, title: usize) -> i32 { win::set_title(w, &unsafe { read(title) }) as i32 }
pub unsafe fn globalSdl_ShowWindow(w: usize) -> i32 { win::show(w, true) as i32 }
pub unsafe fn globalSdl_HideWindow(w: usize) -> i32 { win::show(w, false) as i32 }
pub unsafe fn globalSdl_RaiseWindow(w: usize) -> i32 { win::raise(w) as i32 }
pub unsafe fn globalSdl_RestoreWindow(w: usize) -> i32 { (win::flags(w) != 0) as i32 }
pub unsafe fn globalSdl_SyncWindow(w: usize) -> i32 { (win::flags(w) != 0) as i32 }
pub unsafe fn globalSdl_GetWindowFlags(w: usize) -> i64 { win::flags(w) }
pub unsafe fn globalSdl_GetWindowSize(w: usize, x: usize, y: usize) -> i32 {
    let (a, b) = win::size(w);
    unsafe { put(x, a); put(y, b) };
    (a > 0) as i32
}
pub unsafe fn globalSdl_GetWindowSizeInPixels(w: usize, x: usize, y: usize) -> i32 { unsafe { globalSdl_GetWindowSize(w, x, y) } }
pub unsafe fn globalSdl_SetWindowSize(w: usize, x: i32, y: i32) -> i32 { win::set_size(w, x, y) as i32 }
pub unsafe fn globalSdl_GetWindowPosition(w: usize, x: usize, y: usize) -> i32 {
    let (a, b) = win::position(w);
    unsafe { put(x, a); put(y, b) };
    (win::flags(w) != 0) as i32
}
pub unsafe fn globalSdl_SetWindowPosition(w: usize, x: i32, y: i32) -> i32 { win::set_position(w, x, y) as i32 }
pub unsafe fn globalSdl_SetWindowBordered(w: usize, on: i32) -> i32 { win::set_bordered(w, on != 0) as i32 }
pub unsafe fn globalSdl_SetWindowResizable(w: usize, on: i32) -> i32 { win::set_resizable(w, on != 0) as i32 }
pub unsafe fn globalSdl_SetWindowFullscreen(w: usize, on: i32) -> i32 { win::set_fullscreen(w, on != 0) as i32 }
pub unsafe fn globalSdl_SetWindowFullscreenMode(w: usize, _mode: usize) -> i32 { (win::flags(w) != 0) as i32 }
pub unsafe fn globalSdl_SetWindowMinimumSize(w: usize, _x: i32, _y: i32) -> i32 { (win::flags(w) != 0) as i32 }
pub unsafe fn globalSdl_GetWindowPixelDensity(_w: usize) -> f32 { 1.0 }
pub unsafe fn globalSdl_GetWindowDisplayScale(_w: usize) -> f32 { 1.0 }
pub unsafe fn globalSdl_GetDisplayContentScale(_d: u32) -> f32 { 1.0 }
pub unsafe fn globalSdl_GetDisplayForWindow(_w: usize) -> u32 { 1 }
pub unsafe fn globalSdl_GetPrimaryDisplay() -> u32 { 1 }
pub unsafe fn globalSdl_GetDisplayForPoint(_p: usize) -> u32 { 1 }
/// One display, its id 1, in a list that ends with 0 (SDL_free's to free: never).
pub unsafe fn globalSdl_GetDisplays(count: usize) -> usize {
    static ONE: [u32; 2] = [1, 0];
    unsafe { put(count, 1i32) };
    ONE.as_ptr() as usize
}
pub unsafe fn globalSdl_Free(_p: usize) {}
pub unsafe fn globalSdl_GetDisplayBounds(_d: u32, rect: usize) -> i32 {
    let (w, h, _) = win::monitor();
    unsafe { put(rect, [0i32, 0, w, h]) };
    1
}
pub unsafe fn globalSdl_GetDisplayUsableBounds(d: u32, rect: usize) -> i32 { unsafe { globalSdl_GetDisplayBounds(d, rect) } }
/// SDL_DisplayMode: display, format, w, h, density, refresh, its fraction, internal.
fn display_mode() -> usize {
    #[repr(C)]
    struct Mode { display: u32, format: u32, w: i32, h: i32, density: f32, refresh: f32, num: i32, den: i32, internal: usize }
    static M: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *M.get_or_init(|| {
        let (w, h, mhz) = win::monitor();
        Box::into_raw(Box::new(Mode { display: 1, format: 0x16362004, w, h, density: 1.0, refresh: mhz as f32 / 1000.0, num: mhz as i32, den: 1000, internal: 0 })) as usize
    })
}
pub unsafe fn globalSdl_GetDesktopDisplayMode(_d: u32) -> usize { display_mode() }
pub unsafe fn globalSdl_GetCurrentDisplayMode(_d: u32) -> usize { display_mode() }

pub unsafe fn globalSdl_PollEvent(out: usize) -> i32 { win::poll(out) as i32 }
pub unsafe fn globalSdl_GetWindowFromEvent(e: usize) -> usize { win::window_of_event(e) }
pub unsafe fn globalSdl_GetKeyboardFocus() -> usize { win::keyboard_focus() }
pub unsafe fn globalSdl_GetMouseFocus() -> usize { win::mouse_focus() }
pub unsafe fn globalSdl_GetMouseState(x: usize, y: usize) -> u32 {
    let (b, a, c) = win::mouse_state();
    unsafe { put(x, a); put(y, c) };
    b
}
pub unsafe fn globalSdl_GetGlobalMouseState(x: usize, y: usize) -> u32 { unsafe { globalSdl_GetMouseState(x, y) } }
pub unsafe fn globalSdl_SetWindowRelativeMouseMode(w: usize, on: i32) -> i32 { win::set_relative(w, on != 0) as i32 }
pub unsafe fn globalSdl_GetWindowRelativeMouseMode(w: usize) -> i32 { win::relative(w) as i32 }
pub unsafe fn globalSdl_WarpMouseInWindow(w: usize, x: f32, y: f32) { win::warp_mouse(w, x, y) }
pub unsafe fn globalSdl_CaptureMouse(_on: i32) -> i32 { 1 }
pub unsafe fn globalSdl_ShowCursor() -> i32 { win::set_cursor_visible(true); 1 }
pub unsafe fn globalSdl_HideCursor() -> i32 { win::set_cursor_visible(false); 1 }
pub unsafe fn globalSdl_CreateSystemCursor(_kind: i64) -> usize { crate::handles::object() }
pub unsafe fn globalSdl_SetCursor(_cursor: usize) -> i32 { 1 }
pub unsafe fn globalSdl_GetModState() -> u32 { win::modifiers() as u32 }
pub unsafe fn globalSdl_GetKeyFromScancode(scancode: i32, _mods: u32, _event: i32) -> u32 { win::keycode(scancode.max(0) as u32) }
pub unsafe fn globalSdl_GetKeyName(key: u32) -> usize { cstr(&win::key_name(key)) }
pub unsafe fn globalSdl_StartTextInput(w: usize) -> i32 { win::set_text_input(w, true) as i32 }
pub unsafe fn globalSdl_StopTextInput(w: usize) -> i32 { win::set_text_input(w, false) as i32 }
pub unsafe fn globalSdl_DisableScreenSaver() -> i32 { 1 }

/// The splash's software surface: managed fills it, then hands the window
/// to Vulkan (here, a swap chain on the same window).
pub unsafe fn globalSdl_WindowHasSurface(w: usize) -> i32 { win::has_software_surface(w) as i32 }
pub unsafe fn globalSdl_DestroyWindowSurface(w: usize) -> i32 { win::release_software_surface(w) as i32 }
pub unsafe fn globalSdl_FillWindowColor(w: usize, r: u8, g: u8, b: u8, a: u8) -> i32 {
    let (x, y) = win::size(w);
    if x <= 0 || y <= 0 { return 0; }
    let px: Vec<u8> = [r, g, b, a].repeat((x * y) as usize);
    win::show_pixels(w, &px, x as u32, y as u32) as i32
}
pub unsafe fn globalSdl_PresentWindowPixels(w: usize, width: i32, height: i32, pixels: usize, pitch: i32) -> i32 {
    if pixels == 0 || width <= 0 || height <= 0 { return 0; }
    // rows of `pitch` bytes, 32-bit pixels (SDL's ARGB8888 as managed writes it: B, G, R, A in memory)
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height as usize {
        let line = unsafe { core::slice::from_raw_parts((pixels + row * pitch as usize) as *const u8, (width * 4) as usize) };
        for p in line.chunks_exact(4) { rgba.extend_from_slice(&[p[2], p[1], p[0], 255]); }
    }
    win::show_pixels(w, &rgba, width as u32, height as u32) as i32
}

// the swap chain: a window the main camera draws to (window.rs)

// ---- the render device's data (gpu.rs): render attributes, GPU buffers,
// bindless indices, scene views and managed layers, render contexts

use crate::gpu::{self, Val};
use crate::slots::{S_Matrix, S_Vector2, S_Vector4};

unsafe fn rd<T: Copy>(p: usize) -> Option<T> { if p == 0 { None } else { Some(unsafe { std::ptr::read_unaligned(p as *const T) }) } }

pub unsafe fn CRndrttrbts_Create() -> usize { gpu::new_attrs() }
pub unsafe fn CRndrttrbts_DeleteThis(a: usize) { gpu::device().attrs.remove(&a); }
pub unsafe fn CRndrttrbts_Clear(a: usize, _b: i32, _c: i32) { gpu::clear(a) }
pub unsafe fn CRndrttrbts_IsEmpty(a: usize) -> i32 { gpu::device().attrs.get(&a).is_none_or(|x| x.values.is_empty()) as i32 }
pub unsafe fn CRndrttrbts_SetParent(a: usize, parent: usize) { gpu::set_parent(a, parent) }
pub unsafe fn CRndrttrbts_MergeToPtr(a: usize, into: usize) { gpu::merge(a, into) }
pub unsafe fn CRndrttrbts_AreEqual(a: usize, b: usize, _x: i32) -> i32 {
    let d = gpu::device();
    (gpu::flatten(&d, a) == gpu::flatten(&d, b)) as i32
}
pub unsafe fn CRndrttrbts_SetFloatValue(a: usize, k: S_Sandbox_StringToken, v: f32) { gpu::set(a, k.f_Value, Val::Float(v)) }
pub unsafe fn CRndrttrbts_GetFloatValue(a: usize, k: S_Sandbox_StringToken, d: f32) -> f32 { match gpu::get(a, k.f_Value) { Some(Val::Float(v)) => v, _ => d } }
pub unsafe fn CRndrttrbts_SetIntValue(a: usize, k: S_Sandbox_StringToken, v: i32) { gpu::set(a, k.f_Value, Val::Int(v)) }
pub unsafe fn CRndrttrbts_GetIntValue(a: usize, k: S_Sandbox_StringToken, d: i32) -> i32 { match gpu::get(a, k.f_Value) { Some(Val::Int(v)) => v, _ => d } }
pub unsafe fn CRndrttrbts_SetComboValue(a: usize, k: S_Sandbox_StringToken, v: u8) { gpu::set(a, k.f_Value, Val::Combo(v)) }
pub unsafe fn CRndrttrbts_GetComboValue(a: usize, k: S_Sandbox_StringToken, d: u8) -> u8 { match gpu::get(a, k.f_Value) { Some(Val::Combo(v)) => v, _ => d } }
pub unsafe fn CRndrttrbts_SetBoolValue(a: usize, k: S_Sandbox_StringToken, v: i32) { gpu::set(a, k.f_Value, Val::Bool(v != 0)) }
pub unsafe fn CRndrttrbts_GetBoolValue(a: usize, k: S_Sandbox_StringToken, d: i32) -> i32 { match gpu::get(a, k.f_Value) { Some(Val::Bool(v)) => v as i32, _ => d } }
pub unsafe fn CRndrttrbts_SetVector2DValue(a: usize, k: S_Sandbox_StringToken, v: usize) {
    if let Some(v) = unsafe { rd::<[f32; 2]>(v) } { gpu::set(a, k.f_Value, Val::Vec2(v)) }
}
pub unsafe fn CRndrttrbts_SetVectorValue(a: usize, k: S_Sandbox_StringToken, v: usize) {
    if let Some(v) = unsafe { rd::<[f32; 3]>(v) } { gpu::set(a, k.f_Value, Val::Vec3(v)) }
}
pub unsafe fn CRndrttrbts_GetVectorValue(a: usize, k: S_Sandbox_StringToken, d: usize) -> S_Vector3 {
    let v = match gpu::get(a, k.f_Value) { Some(Val::Vec3(v)) => v, _ => unsafe { rd::<[f32; 3]>(d) }.unwrap_or_default() };
    unsafe { std::mem::transmute(v) }
}
pub unsafe fn CRndrttrbts_SetVector4DValue(a: usize, k: S_Sandbox_StringToken, v: usize) {
    if let Some(v) = unsafe { rd::<[f32; 4]>(v) } { gpu::set(a, k.f_Value, Val::Vec4(v)) }
}
pub unsafe fn CRndrttrbts_GetVector4DValue(a: usize, k: S_Sandbox_StringToken, d: usize) -> S_Vector4 {
    let v = match gpu::get(a, k.f_Value) { Some(Val::Vec4(v)) => v, _ => unsafe { rd::<[f32; 4]>(d) }.unwrap_or_default() };
    unsafe { std::mem::transmute(v) }
}
pub unsafe fn CRndrttrbts_SetVMatrixValue(a: usize, k: S_Sandbox_StringToken, v: usize) {
    if let Some(v) = unsafe { rd::<[f32; 16]>(v) } { gpu::set(a, k.f_Value, Val::Matrix(v)) }
}
pub unsafe fn CRndrttrbts_GetVMatrixValue(a: usize, k: S_Sandbox_StringToken, d: usize) -> S_Matrix {
    let v = match gpu::get(a, k.f_Value) { Some(Val::Matrix(v)) => v, _ => unsafe { rd::<[f32; 16]>(d) }.unwrap_or_default() };
    unsafe { std::mem::transmute(v) }
}
pub unsafe fn CRndrttrbts_SetIntVector4DValue(a: usize, k: S_Sandbox_StringToken, x: i32, y: i32, z: i32, w: i32) { gpu::set(a, k.f_Value, Val::IntVec4([x, y, z, w])) }
pub unsafe fn CRndrttrbts_SetStringValue(a: usize, k: S_Sandbox_StringToken, v: usize) { gpu::set(a, k.f_Value, Val::String(unsafe { read(v) })) }
pub unsafe fn CRndrttrbts_SetSamplerValue(a: usize, k: S_Sandbox_StringToken, v: usize) { gpu::set(a, k.f_Value, Val::Sampler(v)) }
pub unsafe fn CRndrttrbts_SetPtrValue(a: usize, k: S_Sandbox_StringToken, v: usize) { gpu::set(a, k.f_Value, Val::Ptr(v)) }
pub unsafe fn CRndrttrbts_DeleteFloatValue(a: usize, k: S_Sandbox_StringToken) { gpu::delete(a, k.f_Value) }
pub unsafe fn CRndrttrbts_DeleteIntValue(a: usize, k: S_Sandbox_StringToken) { gpu::delete(a, k.f_Value) }
pub unsafe fn CRndrttrbts_DeleteVector2DValue(a: usize, k: S_Sandbox_StringToken) { gpu::delete(a, k.f_Value) }
pub unsafe fn CRndrttrbts_DeleteVector4DValue(a: usize, k: S_Sandbox_StringToken) { gpu::delete(a, k.f_Value) }


pub static CAMERA_IDS: Mutex<std::collections::BTreeMap<usize, i32>> = Mutex::new(std::collections::BTreeMap::new());
pub fn camera_id(camera: usize) -> i32 { CAMERA_IDS.lock().unwrap().get(&camera).copied().unwrap_or(0) }


/// Where a context draws in its target. One with no size (a layer whose
/// viewport managed never set) leaves it as it was.
fn set_viewport(ctx: usize, v: [i32; 4]) {
    if v[2] > 0 && v[3] > 0 { gpu::with_context(ctx, |c| c.viewport = v) }
}
pub unsafe fn CFrustum_GetCameraPosition(_f: usize) -> S_Vector3 {
    let p = crate::sprites::eye().map(|e| e.position).unwrap_or_default();
    S_Vector3 { f__vec: crate::slots::S_System_Numerics_Vector3 { f_X: p[0], f_Y: p[1], f_Z: p[2] } }
}
pub unsafe fn CFrustum_GetCameraAngles(_f: usize) -> crate::slots::S_Angles {
    let [pitch, yaw, roll] = crate::sprites::eye().map(|e| e.angles).unwrap_or_default();
    crate::slots::S_Angles { f_pitch: pitch, f_yaw: yaw, f_roll: roll }
}

// ---- sound: audio.rs. Managed mixes; native reads its sounds, keeps its
// buffers, paces it and takes the mix.

use crate::audio;



// a sound (CSfxTable), and its resource (VSound_t): the same object here
fn sfx<T>(p: usize, f: impl FnOnce(&audio::Sound) -> T, otherwise: T) -> T { audio::sound(p).map(|s| f(&s)).unwrap_or(otherwise) }
/// Its samples as 16-bit: mono (channels averaged), or as recorded, interleaved.
unsafe fn samples16(p: usize, out: usize, n: u32, interleaved: bool) -> i32 {
    let Some(s) = audio::sound(p).filter(|s| !s.failed) else { return 0 };
    if out == 0 { return 0; }
    let out = unsafe { core::slice::from_raw_parts_mut(out as *mut i16, n as usize) };
    let keep = interleaved && s.channels == 2;
    let ch = s.channels.max(1);
    let it: Box<dyn Iterator<Item = f32>> = if keep { Box::new(s.data.iter().copied()) } else { Box::new(s.data.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32)) };
    for (o, x) in out.iter_mut().zip(it) { *o = (x.clamp(-1.0, 1.0) * 32767.0) as i16; }
    1
}

// a voice's place in its sound (CAudioMixer)
fn mixer<T>(p: usize, f: impl FnOnce(&mut audio::Mixer) -> T, otherwise: T) -> T { audio::with_mixer(p, f).unwrap_or(otherwise) }

// mix buffers: 512 floats, managed's to fill through their pointer
// Steam Audio's effects: where a sound comes from (audio.rs; what's in its
// way and its room are muffle.rs and reverb.rs); pathing adds nothing
pub unsafe fn CBinauralEffect_Create() -> usize { audio::new_effect() }
pub unsafe fn CBinauralEffect_Dispose(p: usize) { unsafe { audio::free_effect(p) } }
pub unsafe fn CBinauralEffect_Apply(p: usize, direction: usize, blend: f32, _nearest: i32, input: usize, output: usize) {
    let (Some(e), Some(i), Some(mut o)) = (unsafe { audio::effect(p) }, unsafe { audio::view(input) }, unsafe { audio::view(output) }) else { return };
    let d = if direction == 0 { [1.0, 0.0, 0.0] } else { let v = phys::vec(unsafe { *(direction as *const S_Vector3) }); [v.x, v.y, v.z] };
    audio::binaural(e, d, blend, &i, &mut o);
    unsafe { audio::give_back(output, &o) }
}
pub unsafe fn CPathEffect_Create() -> usize { audio::new_effect() }
pub unsafe fn CPathEffect_Dispose(p: usize) { unsafe { audio::free_effect(p) } }
/// A room's DSP preset (Valve's, not open): the sound goes through as it is.
pub unsafe fn DspInstance_ProcessChannel(_p: usize, input: usize, output: usize, _channel: i32) {
    if input != 0 && output != 0 { unsafe { core::ptr::copy(input as *const f32, output as *mut f32, audio::SAMPLES) } }
}

// what's played, decoded and said (sound.rs). An object here is its own box
use crate::sound;
pub unsafe fn CDirectEffect_Create() -> usize { boxed(Some(crate::muffle::Direct::default())) }
pub unsafe fn CDirectEffect_Dispose(p: usize) { unsafe { unbox::<crate::muffle::Direct>(p) } }
#[allow(clippy::too_many_arguments)]
pub unsafe fn CDirectEffect_Apply(p: usize, distance: f32, air0: f32, air1: f32, air2: f32, occlusion: f32, t0: f32, t1: f32, t2: f32, input: usize, output: usize) {
    let (Some(d), Some(i), Some(mut o)) = (unsafe { at_box::<crate::muffle::Direct>(p) }, unsafe { audio::view(input) }, unsafe { audio::view(output) }) else { return };
    d.run(distance, [air0, air1, air2], occlusion, [t0, t1, t2], &i, &mut o);
    unsafe { audio::give_back(output, &o) }
}
pub unsafe fn CReverbEffect_Create() -> usize { boxed(Some(crate::reverb::Reverb::default())) }
pub unsafe fn CReverbEffect_Dispose(p: usize) { unsafe { unbox::<crate::reverb::Reverb>(p) } }
pub unsafe fn CReverbEffect_Apply(p: usize, low: f32, mid: f32, high: f32, input: usize, output: usize) {
    let (Some(r), Some(i), Some(mut o)) = (unsafe { at_box::<crate::reverb::Reverb>(p) }, unsafe { audio::view(input) }, unsafe { audio::view(output) }) else { return };
    r.apply([low, mid, high], &i, &mut o);
    unsafe { audio::give_back(output, &o) }
}
fn boxed<T>(t: Option<T>) -> usize { t.map_or(0, |t| Box::into_raw(Box::new(t)) as usize) }
unsafe fn unbox<T>(p: usize) { if p != 0 { drop(unsafe { Box::from_raw(p as *mut T) }) } }
unsafe fn at_box<'a, T>(p: usize) -> Option<&'a mut T> { unsafe { (p as *mut T).as_mut() } }
/// `n` of managed's, or none.
unsafe fn lent<'a, T>(p: usize, n: i32) -> &'a [T] { if p == 0 || n <= 0 { &[] } else { unsafe { core::slice::from_raw_parts(p as *const T, n as usize) } } }
unsafe fn lent_mut<'a, T>(p: usize, n: i32) -> &'a mut [T] { if p == 0 || n <= 0 { &mut [] } else { unsafe { core::slice::from_raw_parts_mut(p as *mut T, n as usize) } } }

pub unsafe fn AudioNative_Initialize() -> i32 { sound::start() as i32 }
pub unsafe fn AudioNative_Shutdown() { sound::stop() }
pub unsafe fn AudioNative_Open(device: u32, rate: i32) -> usize { sound::open(device, rate) }
pub unsafe fn AudioNative_Close(p: usize) { sound::close(p) }
pub unsafe fn AudioNative_Resume(p: usize) -> i32 { sound::resume(p) as i32 }
pub unsafe fn AudioNative_QueuedFrames(p: usize) -> i32 { sound::queued(p) }
pub unsafe fn AudioNative_Submit(p: usize, samples: usize, frames: i32) { unsafe { sound::submit(p, samples, frames) } }
pub unsafe fn AudioNative_ClearBuffer(p: usize) { sound::clear(p) }
pub unsafe fn AudioNative_GetDevices(count: usize) -> usize { let mut n = 0; let p = sound::devices(&mut n); unsafe { out(count, if p == 0 { 0 } else { n }) }; p }
pub unsafe fn AudioNative_FreeDevices(p: usize) { sound::free(p) }
pub unsafe fn AudioNative_DeviceName(id: u32) -> Data { returned_text(&sound::device_name(id)) }

pub unsafe fn AudioRead_Begin(path: usize) -> usize { boxed(Some(sound::Read::begin(unsafe { read(path) }))) }
pub unsafe fn AudioRead_IsComplete(p: usize) -> i32 { unsafe { at_box::<sound::Read>(p) }.is_none_or(|r| r.done().is_some()) as i32 }
pub unsafe fn AudioRead_Size(p: usize) -> i32 { unsafe { at_box::<sound::Read>(p) }.and_then(|r| r.done().map(|b| b.len() as i32)).unwrap_or(0) }
pub unsafe fn AudioRead_CopyTo(p: usize, into: usize, n: i32) -> i32 {
    let Some(b) = unsafe { at_box::<sound::Read>(p) }.and_then(|r| r.done()).filter(|b| into != 0 && b.len() == n.max(0) as usize) else { return 0 };
    unsafe { lent_mut(into, n) }.copy_from_slice(b);
    1
}
pub unsafe fn AudioRead_Dispose(p: usize) { unsafe { unbox::<sound::Read>(p) } }

/// Its bytes are managed's, kept where they are for as long as the decoder is.
#[allow(clippy::too_many_arguments)]
pub unsafe fn AudioDecoder_Open(format: i32, rate: i32, channels: i32, frames: i32, data: usize, bytes: i32, header: usize, header_size: i32, seek: usize, count: i32) -> usize {
    boxed(unsafe { sound::Decoder::open(format, rate, channels, frames, lent(data, bytes), lent(header, header_size), lent(seek, count)) })
}
pub unsafe fn AudioDecoder_Seek(p: usize, frame: i32) -> i32 { unsafe { at_box::<sound::Decoder>(p) }.is_some_and(|d| d.seek(frame.max(0) as usize)) as i32 }
pub unsafe fn AudioDecoder_Read(p: usize, into: usize, frames: i32) -> i32 { unsafe { at_box::<sound::Decoder>(p) }.map_or(0, |d| { let c = d.channels(); d.read(unsafe { lent_mut(into, frames.saturating_mul(c)) }) as i32 }) }
pub unsafe fn AudioDecoder_Dispose(p: usize) { unsafe { unbox::<sound::Decoder>(p) } }

pub unsafe fn OpusDecoder_Open(rate: i32, channels: i32) -> usize { boxed(sound::Live::new(rate, channels)) }
pub unsafe fn OpusDecoder_Decode(p: usize, packet: usize, bytes: i32, into: usize, most: i32) -> i32 { unsafe { at_box::<sound::Live>(p) }.map_or(-1, |d| { let c = d.channels(); unsafe { d.decode(lent(packet, bytes), lent_mut(into, most.saturating_mul(c))) } }) }
pub unsafe fn OpusDecoder_Close(p: usize) { unsafe { unbox::<sound::Live>(p) } }

pub unsafe fn VoiceGlue_GetRecordingDeviceCount() -> i32 { sound::microphones().len() as i32 }
pub unsafe fn VoiceGlue_GetRecordingDeviceName(i: i32) -> Data { returned_text(&at(&sound::microphones(), i).map(|&m| sound::device_name(m)).unwrap_or_default()) }
pub unsafe fn VoiceGlue_GetDefaultRecordingDeviceName() -> Data { returned_text(&sound::default_microphone()) }
pub unsafe fn VoiceGlue_OpenCapture(name: usize, rate: i32) -> usize { sound::listen(&unsafe { read(name) }, rate) }
pub unsafe fn VoiceGlue_CloseCapture(p: usize) { sound::close(p) }
pub unsafe fn VoiceGlue_ReadCapture(p: usize, into: usize, most: i32) -> i32 { sound::heard(p, into, most) }
pub unsafe fn VoiceGlue_CreateEncoder(rate: i32, bitrate: i32) -> usize { boxed(sound::Encoder::new(rate, bitrate)) }
pub unsafe fn VoiceGlue_DestroyEncoder(p: usize) { unsafe { unbox::<sound::Encoder>(p) } }
pub unsafe fn VoiceGlue_Encode(p: usize, samples: usize, n: i32, into: usize, most: i32) -> i32 { unsafe { at_box::<sound::Encoder>(p) }.map_or(-1, |e| unsafe { e.encode(lent(samples, n), lent_mut(into, most)) }) }
pub unsafe fn VoiceGlue_CreateDecoder(rate: i32) -> usize { boxed(sound::Live::new(rate, 1)) }
pub unsafe fn VoiceGlue_DestroyDecoder(p: usize) { unsafe { unbox::<sound::Live>(p) } }
pub unsafe fn VoiceGlue_Decode(p: usize, data: usize, bytes: i32, into: usize, most: i32) -> i32 { unsafe { OpusDecoder_Decode(p, data, bytes, into, most) } }

/// A whole file decoded for managed (SoundFile.FromMp3, FromOgg): 16-bit samples.
#[derive(Default)]
struct Pcm { bytes: Vec<u8> }
pub unsafe fn CSmplPCMWvDt_Create() -> usize { boxed(Some(Pcm::default())) }
pub unsafe fn CSmplPCMWvDt_Dispose(p: usize) { unsafe { unbox::<Pcm>(p) } }
unsafe fn parsed(p: usize, s: Option<(u32, usize, Vec<i16>)>) -> i32 {
    let (Some(pcm), Some((rate, channels, samples))) = (unsafe { at_box::<Pcm>(p) }, s) else { return 0 };
    let frames = samples.len() / channels.max(1);
    if frames == 0 || rate == 0 { return 0; }
    use crate::slots::*;
    for (key, v) in [(PROP__CSmplPCMWvDt_m_nFormat, 1), (PROP__CSmplPCMWvDt_m_nSampleRate, rate), (PROP__CSmplPCMWvDt_m_nChannels, channels as u32), (PROP__CSmplPCMWvDt_m_nSampleCount, frames as u32), (PROP__CSmplPCMWvDt_m_nBits, 16)] { crate::state::set(p, key, v); }
    crate::state::set(p, PROP__CSmplPCMWvDt_m_flDuration, frames as f32 / rate as f32);
    pcm.bytes = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    1
}
pub unsafe fn CSmplPCMWvDt_ParseMP3File(p: usize, data: usize, n: i32) { unsafe { parsed(p, sound::mp3(lent(data, n))) }; }
pub unsafe fn CSmplPCMWvDt_ParseOGGFile(p: usize, data: usize, n: i32) -> i32 { unsafe { parsed(p, sound::vorbis(lent(data, n))) } }
pub unsafe fn CSmplPCMWvDt_TakePCMData(p: usize) -> Data { returned_bytes(unsafe { at_box::<Pcm>(p) }.map(|p| std::mem::take(&mut p.bytes)).unwrap_or_default()) }

/// Pathing, which managed doesn't ask for: nothing added (silent, never stale).
unsafe fn silent(output: usize) {
    let Some(mut o) = (unsafe { audio::view(output) }) else { return };
    for b in o.bufs.iter_mut() { b.0.fill(0.0) }
    unsafe { audio::give_back(output, &o) }
}
pub unsafe fn CPathEffect_Apply(_p: usize, _a: f32, _b: f32, _c: f32, _d: f32, _e: f32, _f: f32, _g: f32, _input: usize, output: usize) { unsafe { silent(output) } }

/// managed's memcpy (MixBuffer.CopyFrom): as V_memcpy, overlap tolerated.
pub unsafe fn NativeLowLevel_Copy(dest: usize, src: usize, count: i64) {
    if dest == 0 || src == 0 || count <= 0 { return; }
    unsafe { core::ptr::copy(src as *const u8, dest as *mut u8, count as usize) }
}


/// What the engine would show in a box: on a server, a line on stderr.
pub unsafe fn global_Plat_MessageBox(title: usize, text: usize) {
    let (t, x) = unsafe { (read(title), read(text)) };
    eprintln!("engine2: message box: {t}: {x}");
    crate::trace::note(&format!("Plat_MessageBox: {t}: {x}"));
}

/// The engine ends the process when it can't go on (a failed start
/// included): so does this.
pub unsafe fn global_Plat_ExitProcess(code: i32) {
    crate::trace::note(&format!("Plat_ExitProcess({code})"));
    std::process::exit(code);
}

// ---- rendering: the empty device, the one Facepunch's engine runs a
// server on (Graphics.Initialize skips the GPU's work for it)

const RENDER_DEVICE_API_EMPTY: i64 = 2;
const RENDER_DEVICE_API_VULKAN: i64 = 1;

// ---- compiled resources: a game's JSON resources (scenes, prefabs, its own
// GameResource types) are read as `<name>_c`. Ours is the JSON itself, as
// tools/compile.sh writes it; one compiled by s&box (a package downloaded
// from sbox.game) is Source 2's container, its JSON the DATA block.

thread_local! {
    /// The last JSON handed back, kept until the next call on this thread
    /// (managed copies it into a string straight away).
    static LAST_JSON: std::cell::RefCell<CString> = std::cell::RefCell::new(CString::default());
}

/// The JSON in a compiled resource: the file itself, or its container's DATA block.
fn resource_json(bytes: &[u8]) -> Option<&[u8]> {
    fn json(b: &[u8]) -> Option<&[u8]> {
        let start = b.iter().position(|c| !c.is_ascii_whitespace())?;
        let end = b.iter().rposition(|&c| c != 0 && !c.is_ascii_whitespace())? + 1;
        matches!(b[start], b'{' | b'[').then(|| &b[start..end])
    }
    json(bytes).or_else(|| json(resource_block(bytes, b"DATA")?))
}

/// The block of a compiled resource's container by its tag (DATA, a
/// GameResource's binary blob...): none in plain JSON or anything else.
fn resource_block<'a>(bytes: &'a [u8], tag: &[u8; 4]) -> Option<&'a [u8]> {
    let u32_at = |at: usize| bytes.get(at..at + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
    // the header: the file's size, a 12-byte header, a version, then the block list
    if bytes.get(4..6) != Some(&12u16.to_le_bytes()[..]) || u32_at(0)? > bytes.len() { return None; }
    let (list, count) = (8 + u32_at(8)?, u32_at(12)?);
    (0..count.min(64)).find_map(|i| {
        let at = list + 12 * i;
        if bytes.get(at..at + 4)? != tag { return None; }
        let start = at + 4 + u32_at(at + 4)?;
        bytes.get(start..start + u32_at(at + 8)?)
    })
}

fn json_returned(json: &[u8]) -> usize {
    let Ok(s) = CString::new(json) else { return 0 };
    LAST_JSON.with(|l| {
        *l.borrow_mut() = s;
        l.borrow().as_ptr() as usize
    })
}

pub unsafe fn EngineGlue_ReadCompiledResourceFileJson(data: Data) -> usize {
    if data.f_data == 0 || data.f_byteLength <= 0 { return 0; }
    let bytes = unsafe { core::slice::from_raw_parts(data.f_data as *const u8, data.f_byteLength as usize) };
    resource_json(bytes).map(json_returned).unwrap_or(0)
}

/// As above, the file found by the engine's file system.
pub unsafe fn EngineGlue_ReadCompiledResourceFileJsonFromFilesystem(name: usize) -> usize {
    let name = unsafe { read(name) };
    crate::fs::read_compiled(&name).and_then(|b| resource_json(&b).map(json_returned)).unwrap_or(0)
}

/// A named block inside a compiled resource, where it lies in managed's
/// buffer (which managed copies from before letting go).
pub unsafe fn EngineGlue_ReadCompiledResourceFileBlock(name: usize, data: usize, len: i32, size: usize) -> usize {
    if size != 0 { unsafe { *(size as *mut i32) = 0 }; }
    if data == 0 || len <= 0 { return 0; }
    let name = unsafe { read(name) };
    let Ok(tag) = <[u8; 4]>::try_from(name.as_bytes().get(..4).unwrap_or_default()) else { return 0 };
    let bytes = unsafe { core::slice::from_raw_parts(data as *const u8, len as usize) };
    let Some(block) = resource_block(bytes, &tag) else { return 0 };
    if size != 0 { unsafe { *(size as *mut i32) = block.len() as i32 }; }
    block.as_ptr() as usize
}

/// A string returned to managed, kept until the next on this thread
/// (managed copies it straight away, as SafeReturnString's callers do).
fn returned(s: String) -> usize {
    thread_local! {
        static LAST: std::cell::RefCell<CString> = std::cell::RefCell::new(CString::default());
    }
    let s = CString::new(s.replace('\0', "")).unwrap_or_default();
    LAST.with(|l| {
        *l.borrow_mut() = s;
        l.borrow().as_ptr() as usize
    })
}

// ---- LZ4: what s&box compresses its packets and saved data with, in the C
// library's block and frame formats (lz4_flex). HC compresses as the fast
// mode does: valid LZ4, a little larger.

unsafe fn bytes<'a>(p: usize, n: i32) -> &'a [u8] {
    if p == 0 || n <= 0 { &[] } else { unsafe { core::slice::from_raw_parts(p as *const u8, n as usize) } }
}
unsafe fn bytes_mut<'a>(p: usize, n: i32) -> &'a mut [u8] {
    if p == 0 || n <= 0 { &mut [] } else { unsafe { core::slice::from_raw_parts_mut(p as *mut u8, n as usize) } }
}

pub unsafe fn LZ4Glue_CompressBound(n: i32) -> i32 { lz4_flex::block::get_maximum_output_size(n.max(0) as usize) as i32 }
/// The compressed size, or 0: LZ4's own failure.
pub unsafe fn LZ4Glue_Compress(src: usize, dst: usize, n: i32, cap: i32) -> i32 {
    lz4_flex::block::compress_into(unsafe { bytes(src, n) }, unsafe { bytes_mut(dst, cap) }).map_or(0, |n| n as i32)
}
pub unsafe fn LZ4Glue_CompressHC(src: usize, dst: usize, n: i32, cap: i32, _level: i32) -> i32 {
    unsafe { LZ4Glue_Compress(src, dst, n, cap) }
}
/// The decompressed size, or negative.
pub unsafe fn LZ4Glue_Decompress(src: usize, dst: usize, n: i32, cap: i32) -> i32 {
    lz4_flex::block::decompress_into(unsafe { bytes(src, n) }, unsafe { bytes_mut(dst, cap) }).map_or(-1, |n| n as i32)
}

/// The most a frame of `n` bytes can take: a header, a size per 64 KiB
/// block, the blocks (stored, at worst), the end mark.
pub unsafe fn LZ4Glue_CompressFrameBound(n: i32) -> i32 {
    let n = n.max(0) as usize;
    (19 + 4 * (n / 65_536 + 1) + lz4_flex::block::get_maximum_output_size(n) + 4) as i32
}
/// A frame carrying its content size (DecompressFrame reads it back), or 0.
pub unsafe fn LZ4Glue_CompressFrame(src: usize, dst: usize, n: i32, cap: i32, _level: i32) -> i32 {
    use lz4_flex::frame::{BlockSize, FrameEncoder, FrameInfo};
    use std::io::Write;
    let input = unsafe { bytes(src, n) };
    let info = FrameInfo::new().block_size(BlockSize::Max64KB).content_size(Some(input.len() as u64));
    let mut e = FrameEncoder::with_frame_info(info, Vec::with_capacity(input.len() / 2 + 64));
    let Some(frame) = e.write_all(input).ok().and_then(|_| e.finish().ok()) else { return 0 };
    let out = unsafe { bytes_mut(dst, cap) };
    if frame.len() > out.len() { return 0; }
    out[..frame.len()].copy_from_slice(&frame);
    frame.len() as i32
}
/// The size a frame's header says it holds: 0 if it doesn't say, -1 if
/// it's not a frame.
pub unsafe fn LZ4Glue_GetFrameContentSize(src: usize, n: i32) -> i64 {
    let b = unsafe { bytes(src, n) };
    if b.len() < 7 || b[..4] != 0x184D_2204u32.to_le_bytes() { return -1; }
    if b[4] & 0x08 == 0 { return 0; }
    b.get(6..14).map_or(-1, |c| u64::from_le_bytes(c.try_into().unwrap()) as i64)
}
/// The decompressed size, or negative (not a frame, or more than `cap`).
pub unsafe fn LZ4Glue_DecompressFrame(src: usize, dst: usize, n: i32, cap: i32) -> i32 {
    use std::io::Read;
    let mut d = lz4_flex::frame::FrameDecoder::new(unsafe { bytes(src, n) });
    let out = unsafe { bytes_mut(dst, cap) };
    let mut at = 0;
    loop {
        match d.read(&mut out[at..]) {
            Ok(0) if at < out.len() => return at as i32,
            Ok(0) => {
                // full: anything left over is too much
                let mut more = [0u8; 1];
                return if matches!(d.read(&mut more), Ok(0)) { at as i32 } else { -1 };
            }
            Ok(k) => at += k,
            Err(_) => return -1,
        }
    }
}

// ---- connections (Steam.Networking): net.rs, over our own transport

use crate::net::{self, Net};
use crate::slots::{
    S_Sandbox_InteropData as Data, S_Sandbox_Network_HSteamListenSocket as Socket, S_Sandbox_Network_HSteamNetConnection as Conn,
    S_Sandbox_Network_HSteamNetPollGroup as Group, S_Sandbox_Network_SteamConnectionStats as Stats,
};

fn net() -> &'static Net {
    static NET: std::sync::OnceLock<Net> = std::sync::OnceLock::new();
    NET.get_or_init(|| Net::new(crate::steam::identity()))
}

/// Sandbox.SteamApi.Callbacks' connection callbacks, as net.rs tells them.
struct SteamCallbacks;

impl net::Managed for SteamCallbacks {
    fn should_accept(&self, socket: u32, conn: u32) -> bool {
        let f = crate::managed(crate::slots::M_SndbxStmp_Callbacks_ShouldAcceptConnection);
        if f == 0 { return false; }
        let f: extern "C" fn(Socket, Conn) -> i32 = unsafe { std::mem::transmute(f) };
        f(Socket { f_Id: socket }, Conn { f_Id: conn }) != 0
    }
    fn on_socket_connection(&self, socket: u32, conn: u32) {
        let f = crate::managed(crate::slots::M_SndbxStmp_Callbacks_SocketConnected);
        if f == 0 { return; }
        let f: extern "C" fn(Socket, Conn) = unsafe { std::mem::transmute(f) };
        f(Socket { f_Id: socket }, Conn { f_Id: conn })
    }
    fn on_socket_disconnection(&self, socket: u32, conn: u32, reason: i32, text: &str) {
        let f = crate::managed(crate::slots::M_SndbxStmp_Callbacks_SocketDisconnected);
        if f == 0 { return; }
        let f: extern "C" fn(Socket, Conn, i32, i32, *const core::ffi::c_char) = unsafe { std::mem::transmute(f) };
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        f(Socket { f_Id: socket }, Conn { f_Id: conn }, net().state(conn), reason, text.as_ptr())
    }
    fn on_disconnection(&self, conn: u32, reason: i32, text: &str) {
        let f = crate::managed(crate::slots::M_SndbxStmp_Callbacks_Disconnected);
        if f == 0 { return; }
        let f: extern "C" fn(Conn, i32, *const core::ffi::c_char) = unsafe { std::mem::transmute(f) };
        let text = CString::new(text.replace('\0', "")).unwrap_or_default();
        f(Conn { f_Id: conn }, reason, text.as_ptr())
    }
}

/// k_ESteamNetworkingAvailability_Current: nothing to wait for.
const AVAILABLE: i64 = 100;

pub unsafe fn StmNtwrkng_Sockets_IsAvailable() -> i32 { 1 }
pub unsafe fn StmNtwrkng_Sockets_Initialize(_timeout_seconds: i32, _dedicated: i32) -> i32 { 1 }
pub unsafe fn StmNtwrkng_Utils_GetRelayNetworkStatus(detail: usize) -> i64 {
    unsafe { put(detail, crate::trace::text(0)) };
    AVAILABLE
}
/// Our transport paces itself (QUIC's congestion control): taken, unused.
pub unsafe fn StmNtwrkng_Utils_SetSendRate(_bytes_per_second: i32) -> i32 { 1 }
pub unsafe fn StmNtwrkng_Sockets_UpdateSendRate(_conn: Conn, direct: i32, _sdr: i32, _applied: i32) -> i32 { direct }

/// A socket players reach by our identity: through the relay at
/// `ENGINE2_RELAY`, proven with our host key (`ENGINE2_HOST_KEY`). Without
/// both, it waits for connections nothing can bring.
pub unsafe fn StmNtwrkng_Sockets_CreateListenSocketP2P(vport: i32) -> Socket {
    let relay = std::env::var("ENGINE2_RELAY").ok().filter(|r| !r.is_empty());
    let f_Id = match (relay, crate::steam::host_key()) {
        (Some(relay), Some(key)) if crate::siwe::id_of(&crate::siwe::address_of_key(key)) == net().identity() => net().listen_relay(vport, &relay, key.clone()),
        (Some(_), _) => {
            crate::trace::note("net: ENGINE2_RELAY needs our identity to be our host key's (ENGINE2_HOST_KEY, and no ENGINE2_IDENTITY)");
            net().listen_id(vport)
        }
        _ => net().listen_id(vport),
    };
    Socket { f_Id }
}
pub unsafe fn StmNtwrkng_Sockets_CreateListenSocketIP(port: i32) -> Socket {
    Socket { f_Id: net().listen_ip(port.clamp(0, 65535) as u16) }
}
/// What a server that hides its address (net_hide_address, on by default)
/// listens on: Steam's relays stand in front of one. Nothing stands in front
/// of ours, so it is its own address, at the port the game server was given.
pub unsafe fn StmNtwrkng_Sockets_CreateListenSocketP2PFakeIP() -> Socket {
    Socket { f_Id: net().listen_ip(GAME_PORT.load(Ordering::Relaxed) as u16) }
}
pub unsafe fn StmNtwrkng_Sockets_CloseListenSocket(socket: Socket) { net().close_socket(socket.f_Id) }
pub unsafe fn StmNtwrkng_Sockets_GetListenSocketAddress(socket: Socket) -> usize { returned(net().socket_address(socket.f_Id)) }
/// Who a connection is from: the address without its port, what managed
/// counts their tries by (ConnectLimit).
pub unsafe fn StmNtwrkng_Sockets_GetRemoteAddress(conn: Conn) -> usize { returned(net().remote_ip(conn.f_Id)) }
pub unsafe fn StmNtwrkng_Sockets_GetIdentity() -> usize { returned(net().identity().to_string()) }

pub unsafe fn StmNtwrkng_Sockets_CreatePollGroup() -> Group { Group { f_Id: net().create_group() } }
pub unsafe fn StmNtwrkng_Sockets_DestroyPollGroup(group: Group) { net().destroy_group(group.f_Id) }
pub unsafe fn StmNtwrkng_Sockets_SetConnectionPollGroup(conn: Conn, group: Group) { net().set_group(conn.f_Id, group.f_Id) }

/// Messages into managed's array of pointers: how many.
unsafe fn hand_over(got: Vec<*mut net::Message>, out: usize) -> i32 {
    for (i, m) in got.iter().enumerate() {
        unsafe { *(out as *mut usize).add(i) = *m as usize };
    }
    got.len() as i32
}

pub unsafe fn StmNtwrkng_Sockets_ReceiveMessagesOnPollGroup(group: Group, out: usize, max: i32) -> i32 {
    if out == 0 || max <= 0 { return 0; }
    unsafe { hand_over(net().receive_group(group.f_Id, max as usize), out) }
}
pub unsafe fn StmNtwrkng_Sockets_ReceiveMessagesOnConnection(conn: Conn, out: usize, max: i32) -> i32 {
    if out == 0 || max <= 0 { return 0; }
    unsafe { hand_over(net().receive(conn.f_Id, max as usize), out) }
}

/// A peer by identity alone: straight to its address if a server list
/// names it (serverlist.rs), else through the relay at `ENGINE2_RELAY`.
pub unsafe fn StmNtwrkng_Sockets_ConnectP2P(id: u64, vport: i32) -> Conn {
    if let Some(addr) = crate::serverlist::address_of(id) {
        crate::trace::note(&format!("net: {id} is at {addr}, as its server list says"));
        return Conn { f_Id: net().connect(&addr, vport) };
    }
    match std::env::var("ENGINE2_RELAY").ok().filter(|r| !r.is_empty()) {
        Some(relay) => Conn { f_Id: net().connect_via(&relay, id, vport) },
        None => {
            crate::trace::note(&format!("net: no ENGINE2_RELAY to reach {id}:{vport} through"));
            Conn { f_Id: 0 }
        }
    }
}
pub unsafe fn StmNtwrkng_Sockets_ConnectByIPAddress(address: usize) -> Conn {
    Conn { f_Id: net().connect(&unsafe { read(address) }, 0) }
}
pub unsafe fn StmNtwrkng_Sockets_CloseConnection(conn: Conn, reason: i32, text: usize) {
    net().close_connection(conn.f_Id, reason, &unsafe { read(text) })
}
/// Closed without waiting for what's unsent: ours never waits on it.
pub unsafe fn StmNtwrkng_Sockets_DropConnection(conn: Conn, reason: i32, text: usize) {
    net().close_connection(conn.f_Id, reason, &unsafe { read(text) })
}

/// A message to send, managed's bytes copied into it.
pub unsafe fn StmNtwrkng_Utils_AllocateMessage(conn: Conn, payload: Data, flags: i64) -> usize {
    let bytes = if payload.f_data == 0 || payload.f_byteLength <= 0 { Vec::new() } else { unsafe { core::slice::from_raw_parts(payload.f_data as *const u8, payload.f_byteLength as usize) }.to_vec() };
    net::message(conn.f_Id, net::send_flags(flags), 0, bytes) as usize
}
/// A message's bytes, their number, its connection and who it is from.
pub unsafe fn StmNtwrkng_Messages_GetMessageData(message: usize, size: usize, conn: usize, from: usize) -> usize {
    if message == 0 {
        unsafe { put(size, 0i32); put(conn, 0u32); put(from, 0u64) };
        return 0;
    }
    let m = unsafe { &*(message as *const net::Message) };
    unsafe { put(size, m.size); put(conn, m.conn); put(from, m.identity) };
    m.data as usize
}
pub unsafe fn StmNtwrkng_Messages_ReleaseMessages(messages: usize, count: i32) {
    if messages == 0 { return; }
    for i in 0..count.max(0) as usize { unsafe { net::release(*(messages as *const *mut net::Message).add(i)) } }
}
/// Messages from AllocateMessage, sent and released: the send takes them.
/// Each one's result, where asked for: 1, or a refusal's EResult, negated.
pub unsafe fn StmNtwrkng_Sockets_SendMessages(messages: usize, count: i32, results: usize) {
    if messages == 0 { return; }
    for i in 0..count.max(0) as usize {
        let m = unsafe { *(messages as *const *mut net::Message).add(i) };
        if m.is_null() { continue; }
        let (conn, flags) = unsafe { ((*m).conn, (*m).flags) };
        let r = net().send(conn, flags, unsafe { net::message_bytes(m) });
        if results != 0 { unsafe { *(results as *mut i64).add(i) = if r == 1 { 1 } else { -r } } }
        unsafe { net::release(m) };
    }
}
/// What we know of a connection: that it's up. Its quality reads as unknown
/// (negative), as Steam's does until it has measured some.
pub unsafe fn StmNtwrkng_Sockets_GetConnectionStats(_conn: Conn) -> Stats {
    Stats { f_ConnectionQuality: -1.0, f_ConnectionQualityRemote: -1.0, ..unsafe { core::mem::zeroed() } }
}

// ---- Steam's game server and user, and their callbacks: steam.rs

/// Sandbox.SteamApi.Callbacks, for each answer queued.
fn dispatch() {
    use crate::slots::*;
    crate::steam::run_callbacks(|e| match e {
        crate::steam::Event::ServersConnected => {
            let f = crate::managed(M_SndbxStmp_Callbacks_SteamServersConnected);
            if f == 0 { return; }
            let f: extern "C" fn() = unsafe { std::mem::transmute(f) };
            f()
        }
        crate::steam::Event::Auth { player, response, owner, server } => {
            let f = crate::managed(M_SndbxStmp_Callbacks_ValidateAuthTicket);
            if f == 0 { return; }
            let f: extern "C" fn(u64, i64, u64, i32) = unsafe { std::mem::transmute(f) };
            f(player, response as i64, owner, server as i32)
        }
        crate::steam::Event::Rules(request) => {
            let f = crate::managed(M_SndbxStmp_Callbacks_ServerRulesReceived);
            if f == 0 { return; }
            let f: extern "C" fn(u64, *const core::ffi::c_char) = unsafe { std::mem::transmute(f) };
            f(request, c"".as_ptr())
        }
    });
}

/// The engine loop's, on the main thread: Steam's answers, then
/// connections', then the server lists'.
pub unsafe fn Steam_Runtime_RunCallbacks() {
    dispatch();
    net().run_callbacks(&SteamCallbacks);
    if let Some(m) = server_list_managed() { crate::serverlist::pump(&m) }
}

// ---- the server browser: serverlist.rs

/// Sandbox.Services.ServerList's callbacks, if managed gave them.
fn server_list_managed() -> Option<crate::serverlist::Managed> {
    use crate::slots::*;
    let (b, c) = (crate::managed(M_SndbxSrvcs_ServerList_OnServerResponded), crate::managed(M_SndbxSrvcs_ServerList_OnFinished));
    if b == 0 || c == 0 { return None; }
    unsafe { Some(crate::serverlist::Managed { responded: std::mem::transmute::<usize, extern "C" fn(u32, *const core::ffi::c_char)>(b), finished: std::mem::transmute::<usize, extern "C" fn(u32)>(c) }) }
}
pub unsafe fn StmMtchmkng_ServerList_Create(owner: u32) -> usize { crate::serverlist::create(owner) }
pub unsafe fn StmMtchmkng_ServerList_Destroy(list: usize) { crate::serverlist::destroy(list) }
pub unsafe fn StmMtchmkng_ServerList_AddFilter(list: usize, key: usize, value: usize) {
    crate::serverlist::add_filter(list, &unsafe { read(key) }, &unsafe { read(value) })
}
/// The internet's servers are the lists' (ENGINE2_SERVER_LIST); nobody looks
/// on the local network, so that query finishes with none.
pub unsafe fn StmMtchmkng_ServerList_StartQuery(list: usize, lan: i32) { crate::serverlist::start(list, lan != 0) }
/// A server's rules (its addons): ours give none, and managed waits for an
/// answer, so it gets an empty one.
pub unsafe fn StmMtchmkng_ServerList_RequestRules(_address: u32, _port: i32, request: u64) {
    crate::steam::queue(crate::steam::Event::Rules(request))
}

/// Logged on, a server is open for business: its status answers, and on a
/// title that sells copies, the roster is swept (elo.rs).
fn open_for_business() {
    crate::steam::log_on();
    crate::elo::announce();
    crate::elo::serve_status(|| net().players(), crate::steam::online);
    crate::elo::sweep(crate::steam::roster, |player| net().kick(player, KICK_NO_COPY, "you no longer hold a copy of this game"));
}

/// k_ESteamNetConnectionEnd_App_Min: an end the application names.
const KICK_NO_COPY: i32 = 1000;

/// Whether managed has brought a game server up: until it has, it isn't
/// there to be named or logged on.
static GAME_SERVER: AtomicBool = AtomicBool::new(false);
pub unsafe fn Steam_GameServer_IsAvailable() -> i32 { GAME_SERVER.load(Ordering::Relaxed) as i32 }
static GAME_PORT: AtomicU32 = AtomicU32::new(27015);
pub unsafe fn Steam_GameServer_Initialize(port: i32, _query_port: i32, _version: usize) {
    GAME_PORT.store(port.clamp(0, 65535) as u32, Ordering::Relaxed);
    GAME_SERVER.store(true, Ordering::Relaxed)
}
pub unsafe fn Steam_GameServer_Shutdown() {
    crate::steam::log_off();
    GAME_SERVER.store(false, Ordering::Relaxed)
}
pub unsafe fn Steam_GameServer_LogOn(_token: usize) { open_for_business() }
pub unsafe fn Steam_GameServer_LogOff() { crate::steam::log_off() }
pub unsafe fn Steam_GameServer_IsLoggedOn() -> i32 { crate::steam::logged_on() as i32 }
pub unsafe fn Steam_GameServer_GetSteamId() -> u64 { crate::steam::identity() }
/// Where Workshop items would install: there's no Workshop here, and
/// nothing to set up for it.
pub unsafe fn Steam_Workshop_InitWorkshopForGameServer(_folder: usize) -> i32 { 1 }

// what the server list shows: the Elo Pros shard row (elo.rs)
pub unsafe fn Steam_GameServer_SetServerName(name: usize) {
    let name = unsafe { read(name) };
    crate::elo::describe(|s| s.name = name)
}
pub unsafe fn Steam_GameServer_SetMapName(map: usize) {
    let map = unsafe { read(map) };
    crate::elo::describe(|s| s.map = map)
}
pub unsafe fn Steam_GameServer_SetGameTags(tags: usize) {
    let tags = unsafe { read(tags) };
    crate::elo::describe(|s| s.tags = tags)
}
pub unsafe fn Steam_GameServer_SetPasswordProtected(on: i32) { crate::elo::describe(|s| s.password = on != 0) }
/// All of it at once, before the server logs on.
pub unsafe fn Steam_GameServer_SetAdvertisement(game: usize, name: usize, map: usize, max: i32, password: i32, tags: usize) {
    let (game, name, map, tags) = unsafe { (read(game), read(name), read(map), read(tags)) };
    crate::elo::describe(|s| *s = crate::elo::Server { name, map, max_players: max, game, tags, password: password != 0 })
}

/// A ticket for us: a sign-in for the server we joined, over the nonce it
/// sent. (`target` is the identity we dialled; the sign-in names its address.)
pub unsafe fn Steam_Auth_GetTicket(_target: u64, handle: usize) -> Data {
    thread_local! {
        static LAST: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    unsafe { put(handle, crate::steam::next_ticket_handle()) };
    let t = crate::steam::ticket(net().challenge());
    LAST.with(|l| {
        *l.borrow_mut() = t;
        let b = l.borrow();
        crate::trace::data(b.as_ptr() as usize, b.len())
    })
}
pub unsafe fn Steam_Auth_BeginSession(player: u64, ticket: usize, len: i32) -> i64 {
    let t = if ticket == 0 || len <= 0 { &[][..] } else { unsafe { core::slice::from_raw_parts(ticket as *const u8, len as usize) } };
    crate::steam::begin_auth(player, t, unsafe { Steam_GameServer_IsAvailable() } != 0)
}
pub unsafe fn Steam_Auth_EndSession(player: u64) { crate::steam::end_auth(player) }

/// Steam's word filter: there's none here, so what was said is what's shown.
pub unsafe fn Steam_Utils_FilterText(_context: i64, _from: u64, text: usize) -> usize { returned(unsafe { read(text) }) }

pub unsafe fn Steam_User_IsAvailable() -> i32 { 1 }
pub unsafe fn Steam_User_IsLoggedOn() -> i32 { 1 }
pub unsafe fn Steam_User_GetSteamId() -> u64 { crate::steam::identity() }
/// There, with nobody in it: managed asks our name of it.
pub unsafe fn Steam_Friends_IsAvailable() -> i32 { 1 }

// ---- memory the two sides pass each other (InteropData): the C heap's

extern "C" {
    fn malloc(n: usize) -> *mut core::ffi::c_void;
    fn free(p: *mut core::ffi::c_void);
}
pub unsafe fn glblntrpMmry_Alloc(n: u64) -> usize { unsafe { malloc((n as usize).max(1)) as usize } }
pub unsafe fn glblntrpMmry_Free(p: usize) { unsafe { free(p as *mut core::ffi::c_void) } }

// ---- physics: physics.rs, Rapier where s&box's native engine has Box3D.
// Worlds, bodies and shapes are handle objects of their own (made here,
// registered with managed, freed when gone); a pointer is one of them.

use crate::physics::{self as phys, Geometry};
use crate::slots::{S_BBox, S_Capsule, S_PhysicsTrace_Result, S_Rotation, S_Sandbox_Sphere, S_Sandbox_StringToken, S_Transform, S_Vector3};

fn freed(gone: Vec<usize>) {
    for p in gone { crate::handles::free(p); }
}

fn b(v: i32) -> bool { v != 0 }

pub unsafe fn g_pPhysicsSystem_NumWorlds() -> i32 { phys::world_count() }


/// (Ours steps on the thread that asks it to, pool or none.)
pub unsafe fn g_pPhysicsSystem_CreateWorldWithThreading(_use_thread_pool: i32) -> i32 {
    let w = crate::handles::object();
    phys::create_world(w);
    crate::handles::register(w, "PhysicsWorld", &[])
}

pub unsafe fn g_pPhysicsSystem_DestroyWorld(world: usize) { freed(phys::destroy_world(world)) }

// the world

fn add_body(world: usize, s: &phys::BodySettings) -> i32 {
    let body = crate::handles::object();
    phys::add_body(world, body, s);
    crate::handles::register(body, "PhysicsBody", &[world])
}

pub unsafe fn IPhysicsWorld_AddBody(world: usize) -> i32 { add_body(world, &phys::BodySettings::default()) }
pub unsafe fn IPhysicsWorld_AddBody_1(world: usize, settings: usize) -> i32 {
    add_body(world, &unsafe { phys::read::<phys::BodySettings>(settings) })
}
pub unsafe fn IPhysicsWorld_RemoveBody(_world: usize, body: usize) { freed(phys::remove_body(body)) }
pub unsafe fn IPhysicsWorld_GetWorldReferenceBody(world: usize) -> i32 { crate::handles::of(phys::reference_body(world)) }
pub unsafe fn IPhysicsWorld_SetWorldReferenceBody(world: usize, body: usize) { phys::set_reference_body(world, body) }
pub unsafe fn IPhysicsWorld_SetGravity(world: usize, g: usize) { phys::set_gravity(world, unsafe { phys::read_vec(g) }) }
pub unsafe fn IPhysicsWorld_GetGravity(world: usize) -> S_Vector3 { phys::v3(phys::gravity(world)) }
pub unsafe fn IPhysicsWorld_SetSimulation(world: usize, mode: i64) { phys::set_simulation(world, mode) }
pub unsafe fn IPhysicsWorld_GetSimulation(world: usize) -> i64 { phys::simulation(world) }
pub unsafe fn IPhysicsWorld_EnableSleeping(world: usize) { phys::set_sleeping(world, true) }
pub unsafe fn IPhysicsWorld_DisableSleeping(world: usize) { phys::set_sleeping(world, false) }
pub unsafe fn IPhysicsWorld_IsSleepingEnabled(world: usize) -> i32 { phys::sleeping(world) as i32 }
pub unsafe fn IPhysicsWorld_SetMaximumLinearSpeed(world: usize, speed: f32) { phys::set_max_speed(world, speed) }
pub unsafe fn IPhysicsWorld_SetCollisionRulesFromJson(world: usize, json: usize) { phys::set_rules(world, &unsafe { read(json) }) }
pub unsafe fn IPhysicsWorld_ManagedObject(world: usize) -> i32 { crate::handles::of(world) }

/// One step, then each body that moved is told to managed
/// (PhysicsEngine.OnActive): where it is, how fast, whether it fell asleep;
/// and each joint that broke (PhysicsEngine.OnPhysicsJointBreak).
pub unsafe fn IPhysicsWorld_StepSimulation(world: usize, dt: f32, steps: i32) {
    let stepped = phys::step(world, dt, steps);
    let f = crate::managed(crate::slots::M_SandboxPhysics_PhysicsEngine_OnActive);
    if f != 0 {
        let on_active: extern "C" fn(i32, S_Transform, S_Vector3, S_Vector3, i32, i32) = unsafe { std::mem::transmute(f) };
        for a in stepped.active {
            let h = crate::handles::of(a.body);
            if h > 0 { on_active(h, a.transform, phys::v3(a.velocity), phys::v3(a.angular_velocity), a.fell_asleep as i32, 0); }
        }
    }
    let f = crate::managed(crate::slots::M_SandboxPhysics_PhysicsEngine_OnPhysicsJointBreak);
    if f != 0 {
        let on_break: extern "C" fn(i32) = unsafe { std::mem::transmute(f) };
        for j in stepped.broken {
            let h = crate::handles::of(j);
            if h > 0 { on_break(h); }
        }
    }
}

/// What touched what since last asked, handed to managed's delegate.
pub unsafe fn IPhysicsWorld_ProcessIntersections(world: usize, f: usize) {
    let events = phys::take_intersections(world);
    if f == 0 || events.is_empty() { return; }
    let deliver: extern "C" fn(*const phys::Intersection, i32) = unsafe { std::mem::transmute(f) };
    deliver(events.as_ptr(), events.len() as i32);
}

// queries: the shapes in a sphere, a box, the hull of some points

static QUERIES: Mutex<Vec<(usize, Vec<usize>)>> = Mutex::new(Vec::new());

fn query_into(result: usize, found: Vec<usize>) {
    let mut q = QUERIES.lock().unwrap();
    match q.iter_mut().find(|(p, _)| *p == result) {
        Some((_, v)) => v.extend(found),
        None => q.push((result, found)),
    }
}

/// Managed's sets to include (1 static, 2 dynamic, 4 keyframed) as the ones a trace leaves out.
fn left_out(sets: u16) -> u16 { !sets & 7 }

pub unsafe fn CQueryResult_Create() -> usize {
    let p = crate::handles::object();
    QUERIES.lock().unwrap().push((p, Vec::new()));
    p
}
pub unsafe fn CQueryResult_DeleteThis(result: usize) { QUERIES.lock().unwrap().retain(|(p, _)| *p != result) }
pub unsafe fn CQueryResult_RemoveAll(result: usize) {
    if let Some((_, v)) = QUERIES.lock().unwrap().iter_mut().find(|(p, _)| *p == result) { v.clear(); }
}
pub unsafe fn CQueryResult_Count(result: usize) -> i32 {
    QUERIES.lock().unwrap().iter().find(|(p, _)| *p == result).map(|(_, v)| v.len() as i32).unwrap_or(0)
}
pub unsafe fn CQueryResult_Element(result: usize, i: i32) -> i32 {
    let shape = QUERIES.lock().unwrap().iter().find(|(p, _)| *p == result).and_then(|(_, v)| v.get(i as usize).copied()).unwrap_or(0);
    crate::handles::of(shape)
}

pub unsafe fn IPhysicsWorld_Query(world: usize, result: usize, center: usize, radius: f32, sets: u16) {
    let at = rapier3d::math::Pose::from_translation(unsafe { phys::read_vec(center) });
    query_into(result, phys::query(world, rapier3d::parry::shape::SharedShape::ball(radius.max(0.0)), at, left_out(sets)));
}
pub unsafe fn IPhysicsWorld_Query_1(world: usize, result: usize, bounds: usize, sets: u16) {
    let Some(b) = (bounds != 0).then(|| unsafe { core::ptr::read_unaligned(bounds as *const S_BBox) }) else { return };
    let (mins, maxs) = (phys::vec(b.f_Mins), phys::vec(b.f_Maxs));
    let half = ((maxs - mins) * 0.5).abs().max(rapier3d::math::Vector::splat(1e-3));
    let at = rapier3d::math::Pose::from_translation((mins + maxs) * 0.5);
    query_into(result, phys::query(world, rapier3d::parry::shape::SharedShape::cuboid(half.x, half.y, half.z), at, left_out(sets)));
}
pub unsafe fn IPhysicsWorld_Query_2(world: usize, result: usize, points: usize, n: i32, sets: u16) {
    let Some(hull) = rapier3d::parry::shape::SharedShape::convex_hull(&unsafe { phys::read_points(points, n) }) else { return };
    query_into(result, phys::query(world, hull, rapier3d::math::Pose::IDENTITY, left_out(sets)));
}

// bodies

pub unsafe fn IPhysicsBody_SetGravityScale(body: usize, s: f32) { phys::set_gravity_scale(body, s) }
pub unsafe fn IPhysicsBody_GetGravityScale(body: usize) -> f32 { phys::with_body(body, |b, _| b.gravity_scale).unwrap_or(1.0) }
pub unsafe fn IPhysicsBody_IsGravityEnabled(body: usize) -> i32 { phys::with_body(body, |b, _| b.gravity).unwrap_or(true) as i32 }
pub unsafe fn IPhysicsBody_EnableGravity(body: usize, on: i32) { phys::set_gravity_enabled(body, b(on)) }
pub unsafe fn IPhysicsBody_SetMass(body: usize, m: f32) { phys::set_mass(body, (m > 0.0).then_some(m)) }
pub unsafe fn IPhysicsBody_GetMass(body: usize) -> f32 { phys::with_body(body, |_, rb| rb.mass()).unwrap_or(0.0) }
pub unsafe fn IPhysicsBody_GetMassCenter(body: usize) -> S_Vector3 { phys::v3(phys::with_body(body, |_, rb| rb.center_of_mass()).unwrap_or_default()) }
pub unsafe fn IPhysicsBody_GetLocalMassCenter(body: usize) -> S_Vector3 { phys::v3(phys::with_body(body, |_, rb| rb.local_center_of_mass()).unwrap_or_default()) }
pub unsafe fn IPhysicsBody_SetLocalMassCenter(body: usize, c: usize) { phys::set_local_mass_center(body, unsafe { phys::read_vec(c) }) }
pub unsafe fn IPhysicsBody_SetOverrideMassCenter(body: usize, on: i32) { phys::set_override_mass_center(body, b(on)) }
pub unsafe fn IPhysicsBody_GetOverrideMassCenter(body: usize) -> i32 { phys::with_body(body, |b, _| b.mass_center.is_some()).unwrap_or(false) as i32 }
pub unsafe fn IPhysicsBody_SetPosition(body: usize, v: usize) { phys::set_transform(body, Some(unsafe { phys::read_vec(v) }), None) }
pub unsafe fn IPhysicsBody_GetPosition(body: usize) -> S_Vector3 { phys::v3(phys::with_body(body, |_, rb| rb.translation()).unwrap_or_default()) }
pub unsafe fn IPhysicsBody_SetOrientation(body: usize, q: usize) { phys::set_transform(body, None, Some(unsafe { phys::read_rot(q) })) }
pub unsafe fn IPhysicsBody_GetOrientation(body: usize) -> S_Rotation { phys::rot(phys::with_body(body, |_, rb| *rb.rotation()).unwrap_or_default()) }
pub unsafe fn IPhysicsBody_SetTransform(body: usize, v: usize, q: usize) {
    phys::set_transform(body, Some(unsafe { phys::read_vec(v) }), Some(unsafe { phys::read_rot(q) }))
}
pub unsafe fn IPhysicsBody_GetTransform(body: usize) -> S_Transform {
    let p = phys::with_body(body, |_, rb| *rb.position()).unwrap_or(rapier3d::math::Pose::IDENTITY);
    S_Transform { f_Position: phys::v3(p.translation), f_Scale: phys::v3(rapier3d::math::Vector::ONE), f_Rotation: phys::rot(p.rotation) }
}
pub unsafe fn IPhysicsBody_SetLinearVelocity(body: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    phys::with_body_mut(body, |_, rb| rb.set_linvel(v, true));
}
pub unsafe fn IPhysicsBody_GetLinearVelocity(body: usize) -> S_Vector3 { phys::v3(phys::with_body(body, |_, rb| rb.linvel()).unwrap_or_default()) }
pub unsafe fn IPhysicsBody_GetVelocityAtPoint(body: usize, p: usize) -> S_Vector3 {
    let p = unsafe { phys::read_vec(p) };
    phys::v3(phys::with_body(body, |_, rb| rb.velocity_at_point(p)).unwrap_or_default())
}
pub unsafe fn IPhysicsBody_AddLinearVelocity(body: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    phys::with_body_mut(body, |_, rb| rb.set_linvel(rb.linvel() + v, true));
}
pub unsafe fn IPhysicsBody_SetAngularVelocity(body: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    phys::with_body_mut(body, |_, rb| rb.set_angvel(v, true));
}
pub unsafe fn IPhysicsBody_GetAngularVelocity(body: usize) -> S_Vector3 { phys::v3(phys::with_body(body, |_, rb| rb.angvel()).unwrap_or_default()) }
pub unsafe fn IPhysicsBody_Wake(body: usize) { phys::set_sleeping_body(body, false) }
pub unsafe fn IPhysicsBody_Sleep(body: usize) { phys::set_sleeping_body(body, true) }
pub unsafe fn IPhysicsBody_IsSleeping(body: usize) -> i32 { phys::with_body(body, |_, rb| rb.is_sleeping()).unwrap_or(false) as i32 }
pub unsafe fn IPhysicsBody_EnableAutoSleeping(body: usize) { phys::set_auto_sleep(body, true) }
pub unsafe fn IPhysicsBody_DisableAutoSleeping(body: usize) { phys::set_auto_sleep(body, false) }
pub unsafe fn IPhysicsBody_SetSleepThreshold(body: usize, t: f32) { phys::set_sleep_threshold(body, t) }
pub unsafe fn IPhysicsBody_GetSleepThreshold(body: usize) -> f32 { phys::with_body(body, |b, _| b.sleep_threshold).unwrap_or(0.0) }
pub unsafe fn IPhysicsBody_EnableTouchEvents(body: usize) { phys::set_touch_events(body, true) }
pub unsafe fn IPhysicsBody_DisableTouchEvents(body: usize) { phys::set_touch_events(body, false) }
pub unsafe fn IPhysicsBody_IsTouchEventEnabled(body: usize) -> i32 { phys::with_body(body, |b, _| b.touch_events).unwrap_or(false) as i32 }
pub unsafe fn IPhysicsBody_GetType(body: usize) -> i64 { phys::body_kind(body) }
pub unsafe fn IPhysicsBody_SetType(body: usize, kind: i64) { phys::set_body_kind(body, kind) }
pub unsafe fn IPhysicsBody_GetShapeCount(body: usize) -> i32 { phys::shapes_of_body(body).len() as i32 }
pub unsafe fn IPhysicsBody_GetShape(body: usize, i: i32) -> i32 {
    crate::handles::of(phys::shapes_of_body(body).get(i as usize).copied().unwrap_or(0))
}

/// A new shape on `body`: its handle, or 0 if it can't be made.
fn add_shape(body: usize, g: Geometry, settings: usize) -> i32 {
    add_shape_of(body, g, &[], settings)
}

/// A shape whose triangles (or a height field's samples) have materials.
fn add_shape_of(body: usize, g: Geometry, materials: &[u8], settings: usize) -> i32 {
    let s = unsafe { phys::read::<phys::ShapeSettings>(settings) };
    let shape = crate::handles::object();
    if !phys::add_shape(body, shape, &g, &s, materials) { return 0; }
    crate::handles::register(shape, "PhysicsShape", &[body, phys::world_of_body(body)])
}

fn pose_of(position: usize, rotation: usize) -> rapier3d::math::Pose {
    rapier3d::math::Pose::from_parts(unsafe { phys::read_vec(position) }, unsafe { phys::read_rot(rotation) })
}

/// `n` indices as triangles.
unsafe fn read_triangles(p: usize, n: i32) -> Vec<[u32; 3]> {
    if p == 0 || n < 3 { return Vec::new(); }
    let s = unsafe { core::slice::from_raw_parts(p as *const u32, n as usize) };
    s.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect()
}

pub unsafe fn IPhysicsBody_AddSphereShape(body: usize, center: usize, radius: f32, settings: usize) -> i32 {
    add_shape(body, Geometry::Sphere(unsafe { phys::read_vec(center) }, radius), settings)
}
pub unsafe fn IPhysicsBody_AddCapsuleShape(body: usize, a: usize, b: usize, radius: f32, settings: usize) -> i32 {
    add_shape(body, Geometry::Capsule(unsafe { phys::read_vec(a) }, unsafe { phys::read_vec(b) }, radius), settings)
}
pub unsafe fn IPhysicsBody_AddBoxShape(body: usize, position: usize, rotation: usize, extent: usize, settings: usize) -> i32 {
    add_shape(body, Geometry::Box(pose_of(position, rotation), unsafe { phys::read_vec(extent) }), settings)
}
pub unsafe fn IPhysicsBody_AddHullShape(body: usize, position: usize, rotation: usize, n: i32, points: usize, settings: usize) -> i32 {
    add_shape(body, Geometry::Hull(pose_of(position, rotation), unsafe { phys::read_points(points, n) }), settings)
}
pub unsafe fn IPhysicsBody_AddMeshShape(body: usize, nv: i32, vertices: usize, ni: i32, indices: usize, _materials: i32, settings: usize) -> i32 {
    let g = Geometry::Mesh(rapier3d::math::Pose::IDENTITY, unsafe { phys::read_points(vertices, nv) }, unsafe { read_triangles(indices, ni) });
    add_shape(body, g, settings)
}
pub unsafe fn IPhysicsBody_AddHeightFieldShape(body: usize, heights: usize, materials: usize, x: i32, y: i32, spacing: f32, scale: f32, _n: i32, settings: usize) -> i32 {
    if heights == 0 || x < 2 || y < 2 { return 0; }
    let h = unsafe { core::slice::from_raw_parts(heights as *const u16, (x * y) as usize) }.to_vec();
    let m = if materials == 0 { &[][..] } else { unsafe { core::slice::from_raw_parts(materials as *const u8, (x * y) as usize) } };
    add_shape_of(body, Geometry::Height(h, x as usize, y as usize, spacing, scale), m, settings)
}
pub unsafe fn IPhysicsBody_RemoveShape(_body: usize, shape: usize) {
    if phys::remove_shape(shape) { crate::handles::free(shape); }
}
pub unsafe fn IPhysicsBody_PurgeShapes(body: usize) {
    for s in phys::shapes_of_body(body) {
        if phys::remove_shape(s) { crate::handles::free(s); }
    }
}
pub unsafe fn IPhysicsBody_ApplyLinearImpulse(body: usize, i: usize) {
    let i = unsafe { phys::read_vec(i) };
    phys::with_body_mut(body, |_, rb| rb.apply_impulse(i, true));
}
pub unsafe fn IPhysicsBody_ApplyLinearImpulseAtWorldSpace(body: usize, i: usize, at: usize) {
    let (i, at) = (unsafe { phys::read_vec(i) }, unsafe { phys::read_vec(at) });
    phys::with_body_mut(body, |_, rb| rb.apply_impulse_at_point(i, at, true));
}
pub unsafe fn IPhysicsBody_ApplyAngularImpulse(body: usize, i: usize) {
    let i = unsafe { phys::read_vec(i) };
    phys::with_body_mut(body, |_, rb| rb.apply_torque_impulse(i, true));
}
pub unsafe fn IPhysicsBody_ApplyForce(body: usize, f: usize) {
    let f = unsafe { phys::read_vec(f) };
    phys::with_body_mut(body, |_, rb| rb.add_force(f, true));
}
pub unsafe fn IPhysicsBody_ApplyForceAt(body: usize, f: usize, at: usize) {
    let (f, at) = (unsafe { phys::read_vec(f) }, unsafe { phys::read_vec(at) });
    phys::with_body_mut(body, |_, rb| rb.add_force_at_point(f, at, true));
}
pub unsafe fn IPhysicsBody_ApplyTorque(body: usize, t: usize) {
    let t = unsafe { phys::read_vec(t) };
    phys::with_body_mut(body, |_, rb| rb.add_torque(t, true));
}
pub unsafe fn IPhysicsBody_ClearForces(body: usize) { phys::with_body_mut(body, |_, rb| rb.reset_forces(false)); }
pub unsafe fn IPhysicsBody_ClearTorque(body: usize) { phys::with_body_mut(body, |_, rb| rb.reset_torques(false)); }
pub unsafe fn IPhysicsBody_Enable(body: usize) { phys::with_body_mut(body, |_, rb| rb.set_enabled(true)); }
pub unsafe fn IPhysicsBody_Disable(body: usize) { phys::with_body_mut(body, |_, rb| rb.set_enabled(false)); }
pub unsafe fn IPhysicsBody_IsEnabled(body: usize) -> i32 { phys::with_body(body, |_, rb| rb.is_enabled()).unwrap_or(false) as i32 }
pub unsafe fn IPhysicsBody_BuildMass(body: usize) { phys::build_mass(body) }
pub unsafe fn IPhysicsBody_SetMassUpdatesDeferred(body: usize, defer: i32) -> i32 { phys::defer_mass(body, b(defer)) as i32 }
pub unsafe fn IPhysicsBody_SetLinearDamping(body: usize, d: f32) { phys::with_body_mut(body, |_, rb| rb.set_linear_damping(d)); }
pub unsafe fn IPhysicsBody_GetLinearDamping(body: usize) -> f32 { phys::with_body(body, |_, rb| rb.linear_damping()).unwrap_or(0.0) }
pub unsafe fn IPhysicsBody_SetAngularDamping(body: usize, d: f32) { phys::with_body_mut(body, |_, rb| rb.set_angular_damping(d)); }
pub unsafe fn IPhysicsBody_GetAngularDamping(body: usize) -> f32 { phys::with_body(body, |_, rb| rb.angular_damping()).unwrap_or(0.0) }
pub unsafe fn IPhysicsBody_BuildBounds(body: usize) -> S_BBox { phys::body_bounds(body) }
/// What its shapes weigh for their volume, kilograms per cubic metre.
pub unsafe fn IPhysicsBody_GetDensity(body: usize) -> f32 { phys::body_density(body) }
pub unsafe fn IPhysicsBody_GetClosestPoint(body: usize, p: usize) -> S_Vector3 { phys::v3(phys::closest_point(body, unsafe { phys::read_vec(p) })) }
pub unsafe fn IPhysicsBody_SetMaterialIndex(body: usize, name: S_Sandbox_StringToken) { phys::set_body_surface(body, surface_named(name)) }
pub unsafe fn IPhysicsBody_SetTargetTransform(body: usize, position: usize, rotation: usize, dt: f32) {
    phys::set_target(body, pose_of(position, rotation), dt)
}
pub unsafe fn IPhysicsBody_CheckOverlap(body: usize, other: usize, at: usize) -> i32 {
    phys::penetration(body, other, unsafe { phys::read_pose(at) }).is_some() as i32
}
pub unsafe fn IPhysicsBody_ComputePenetration(body: usize, other: usize, at: usize, direction: usize, distance: usize) -> i32 {
    let Some((d, depth)) = phys::penetration(body, other, unsafe { phys::read_pose(at) }) else { return 0 };
    if direction != 0 { unsafe { core::ptr::write_unaligned(direction as *mut S_Vector3, phys::v3(d)) }; }
    if distance != 0 { unsafe { core::ptr::write_unaligned(distance as *mut f32, depth) }; }
    1
}
pub unsafe fn IPhysicsBody_GetLocalInertiaVector(body: usize) -> S_Vector3 { phys::v3(phys::principal_inertia(body).0) }
pub unsafe fn IPhysicsBody_GetLocalInertiaOrientation(body: usize) -> S_Rotation { phys::rot(phys::principal_inertia(body).1) }
pub unsafe fn IPhysicsBody_SetLocalInertia(body: usize, v: usize, q: usize) {
    phys::set_inertia(body, Some((unsafe { phys::read_vec(v) }, unsafe { phys::read_rot(q) })))
}
pub unsafe fn IPhysicsBody_ResetLocalInertia(body: usize) { phys::set_inertia(body, None) }
pub unsafe fn IPhysicsBody_ScaleInertia(body: usize, s: f32) { phys::scale_inertia(body, s) }
pub unsafe fn IPhysicsBody_ManagedObject(body: usize) -> i32 { crate::handles::of(body) }
pub unsafe fn IPhysicsBody_SetMotionLocks(body: usize, x: i32, y: i32, z: i32, pitch: i32, yaw: i32, roll: i32) {
    let locks = [x, y, z, pitch, yaw, roll].iter().enumerate().fold(0u32, |m, (i, &on)| if on != 0 { m | 1 << i } else { m });
    phys::set_motion_locks(body, locks)
}
pub unsafe fn IPhysicsBody_IsTouching(body: usize, other: usize, triggers: i32) -> i32 { phys::touching_body(body, other, b(triggers)) as i32 }
pub unsafe fn IPhysicsBody_IsTouching_1(body: usize, shape: usize, triggers: i32) -> i32 { phys::touching_shape(body, shape, b(triggers)) as i32 }
pub unsafe fn IPhysicsBody_SetBullet(body: usize, on: i32) { phys::with_body_mut(body, |_, rb| rb.enable_ccd(on != 0)); }

// surfaces (surfaces.rs): the controller is the one list of them

use crate::surfaces;

/// The surface a StringToken names: none (-1, the default) for a name no
/// surface has.
fn surface_named(name: S_Sandbox_StringToken) -> i32 {
    if name.f_Value == 0 { -1 } else { surfaces::by_hash(name.f_Value).unwrap_or(-1) }
}

static SURFACE_CONTROLLER: u64 = 0;

pub unsafe fn g_pPhysicsSystem_GetSurfacePropertyController() -> usize { &SURFACE_CONTROLLER as *const u64 as usize }
pub unsafe fn PhysSrfcPrprtyCn_GetSurfacePropCount(_c: usize) -> i32 { surfaces::count() }
pub unsafe fn PhysSrfcPrprtyCn_GetSurfaceProperty(_c: usize, i: i32) -> usize { surfaces::object(i) }
pub unsafe fn PhysSrfcPrprtyCn_AddProperty(_c: usize, name: usize, base: usize, description: usize) -> usize {
    surfaces::add(&unsafe { read(name) }, &unsafe { read(base) }, &unsafe { read(description) })
}
/// A surface's values: the shapes made of it take them at once.
pub unsafe fn CPhysSrfcPrprts_UpdatePhysics(p: usize, friction: f32, elasticity: f32, density: f32, rolling_resistance: f32, bounce_threshold: f32) {
    let props = surfaces::Props { friction, elasticity, density, rolling_resistance, bounce_threshold };
    if surfaces::update(p, props).is_some() { phys::surfaces_changed(); }
}
pub unsafe fn g_pPhysicsSystem_UpdateSurfaceProperties(_p: usize) { phys::surfaces_changed() }
pub unsafe fn Get__CPhysSrfcPrprts_m_name(p: usize) -> usize { surfaces::name_of(p) }
pub unsafe fn Get__CPhysSrfcPrprts_m_description(p: usize) -> usize { surfaces::description(p) }

// shapes

pub unsafe fn IPhysicsShape_AddCollisionFunctionMask(shape: usize, m: u8) { phys::set_mask(shape, |was| was | m) }
pub unsafe fn IPhysicsShape_RemoveCollisionFunctionMask(shape: usize, m: u8) { phys::set_mask(shape, |was| was & !m) }
pub unsafe fn IPhysicsShape_GetCollisionFunctionMask(shape: usize) -> u8 { phys::with_shape(shape, |s, _| s.mask).unwrap_or(0) }
pub unsafe fn IPhysicsShape_HasTag(shape: usize, tag: u32) -> i32 { phys::shape_tags(shape).contains(&tag) as i32 }
pub unsafe fn IPhysicsShape_AddTag(shape: usize, tag: u32) -> i32 {
    phys::edit_tags(shape, |t| !t.contains(&tag) && { t.push(tag); true }) as i32
}
pub unsafe fn IPhysicsShape_RemoveTag(shape: usize, tag: u32) -> i32 {
    phys::edit_tags(shape, |t| {
        let n = t.len();
        t.retain(|&x| x != tag);
        t.len() != n
    }) as i32
}
pub unsafe fn IPhysicsShape_ClearTags(shape: usize) -> i32 {
    phys::edit_tags(shape, |t| {
        let had = !t.is_empty();
        t.clear();
        had
    }) as i32
}
pub unsafe fn IPhysicsShape_SetSurfaceIndex(shape: usize, index: i32, part: i32) { phys::set_surface(shape, part.max(0), index) }
pub unsafe fn IPhysicsShape_SetMaterialIndex(shape: usize, name: S_Sandbox_StringToken) { phys::set_surface(shape, -1, surface_named(name)) }
pub unsafe fn IPhysicsShape_GetMaterialName(shape: usize) -> usize { surfaces::name(phys::surface(shape)) }
pub unsafe fn IPhysicsShape_GetType(shape: usize) -> i64 { phys::shape_kind(shape) }
pub unsafe fn IPhysicsShape_UpdateMeshShape(shape: usize, nv: i32, vertices: usize, ni: i32, indices: usize) {
    phys::update_shape(shape, &Geometry::Mesh(rapier3d::math::Pose::IDENTITY, unsafe { phys::read_points(vertices, nv) }, unsafe { read_triangles(indices, ni) }))
}
pub unsafe fn IPhysicsShape_UpdateSphereShape(shape: usize, center: usize, radius: f32) {
    phys::update_shape(shape, &Geometry::Sphere(unsafe { phys::read_vec(center) }, radius))
}
pub unsafe fn IPhysicsShape_UpdateCapsuleShape(shape: usize, a: usize, b: usize, radius: f32) {
    phys::update_shape(shape, &Geometry::Capsule(unsafe { phys::read_vec(a) }, unsafe { phys::read_vec(b) }, radius))
}
pub unsafe fn IPhysicsShape_UpdateHullShape(shape: usize, position: usize, rotation: usize, n: i32, points: usize) {
    phys::update_shape(shape, &Geometry::Hull(pose_of(position, rotation), unsafe { phys::read_points(points, n) }))
}
pub unsafe fn IPhysicsShape_UpdateBoxShape(shape: usize, center: usize, rotation: usize, extents: usize) {
    phys::update_shape(shape, &Geometry::Box(pose_of(center, rotation), unsafe { phys::read_vec(extents) }))
}
pub unsafe fn IPhysicsShape_ManagedObject(shape: usize) -> i32 { crate::handles::of(shape) }
pub unsafe fn IPhysicsShape_SetTrigger(shape: usize, on: i32) { phys::set_trigger(shape, b(on)) }
pub unsafe fn IPhysicsShape_IsTrigger(shape: usize) -> i32 { phys::with_shape(shape, |s, _| s.trigger).unwrap_or(false) as i32 }
/// Lent to managed until the next one asked for on this thread: it copies them.
pub unsafe fn IPhysicsShape_GetTriangulation(shape: usize, vertices: usize, indices: usize) {
    thread_local! {
        static LAST: std::cell::RefCell<(Vec<S_Vector3>, Vec<u32>)> = const { std::cell::RefCell::new((Vec::new(), Vec::new())) };
    }
    let (v, i) = phys::triangulation(shape);
    LAST.with(|l| {
        *l.borrow_mut() = (v.into_iter().map(phys::v3).collect(), i);
        let b = l.borrow();
        unsafe {
            put(vertices, crate::trace::data(b.0.as_ptr() as usize, std::mem::size_of_val(&b.0[..])));
            put(indices, crate::trace::data(b.1.as_ptr() as usize, std::mem::size_of_val(&b.1[..])));
        }
    })
}
pub unsafe fn IPhysicsShape_AsSphere(shape: usize) -> S_Sandbox_Sphere { phys::as_sphere(shape) }
pub unsafe fn IPhysicsShape_AsCapsule(shape: usize) -> S_Capsule { phys::as_capsule(shape) }
pub unsafe fn IPhysicsShape_SetFriction(shape: usize, f: f32) { phys::set_friction(shape, f) }
pub unsafe fn IPhysicsShape_GetFriction(shape: usize) -> f32 { phys::friction(shape) }
pub unsafe fn IPhysicsShape_SetLocalVelocity(shape: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    phys::with_shape_mut(shape, false, |s, _| s.local_velocity = v);
}
pub unsafe fn IPhysicsShape_GetLocalVelocity(shape: usize) -> S_Vector3 { phys::v3(phys::with_shape(shape, |s, _| s.local_velocity).unwrap_or_default()) }
pub unsafe fn IPhysicsShape_SetElasticity(shape: usize, e: f32) { phys::set_elasticity(shape, e) }
pub unsafe fn IPhysicsShape_SetRollingResistance(shape: usize, r: f32) { phys::set_rolling_resistance(shape, r) }
pub unsafe fn IPhysicsShape_SetIgnoreTraces(shape: usize, on: i32) { phys::with_shape_mut(shape, false, |s, _| s.ignore_traces = on != 0); }
pub unsafe fn IPhysicsShape_SetHasNoMass(shape: usize, on: i32) { phys::with_shape_mut(shape, true, |s, _| s.no_mass = on != 0); }
pub unsafe fn IPhysicsShape_BuildBounds(shape: usize) -> S_BBox { phys::shape_bounds(shape, false) }
pub unsafe fn IPhysicsShape_LocalBounds(shape: usize) -> S_BBox { phys::shape_bounds(shape, true) }
pub unsafe fn IPhysicsShape_IsTouching(shape: usize, other: usize, triggers: i32) -> i32 { phys::shape_touching(shape, other, b(triggers)) as i32 }

// joints: physics/joints.rs. What a setter means can depend on the kind
// (an angular spring is a hinge's target, a weld's softness), as in
// managed's own 2D joints.

use crate::physics::joints::{self as joint, Drive, Kind};

fn add_joint(world: usize, kind: Kind, body1: usize, body2: usize, frame1: usize, frame2: usize) -> i32 {
    let j = crate::handles::object();
    let (f1, f2) = (unsafe { phys::read_pose(frame1) }, unsafe { phys::read_pose(frame2) });
    if !joint::add_joint(world, j, kind, body1, body2, f1, f2) { return 0; }
    crate::handles::register(j, "PhysicsJoint", &[world, body1, body2])
}

pub unsafe fn IPhysicsWorld_AddWeldJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Weld, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddSpringJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Spring, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddRevoluteJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Revolute, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddPrismaticJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Prismatic, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddSphericalJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Spherical, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddMotorJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Motor, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddWheelJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Wheel, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddParallelJoint(w: usize, a: usize, b: usize, fa: usize, fb: usize) -> i32 { add_joint(w, Kind::Parallel, a, b, fa, fb) }
pub unsafe fn IPhysicsWorld_AddFilterJoint(w: usize, a: usize, b: usize) -> i32 { add_joint(w, Kind::Filter, a, b, 0, 0) }
pub unsafe fn IPhysicsWorld_RemoveJoint(_world: usize, j: usize) {
    if joint::remove_joint(j) { crate::handles::free(j); }
}

fn kind(j: usize) -> Option<Kind> { joint::with_joint(j, |j| j.kind) }

/// A turn's angle about z, in radians (a hinge's target from a rotation).
fn yaw(q: rapier3d::math::Rotation) -> f32 { 2.0 * q.z.atan2(q.w) }

pub unsafe fn IPhysicsJoint_GetBody1(j: usize) -> i32 { crate::handles::of(joint::with_joint(j, |j| j.body1).unwrap_or(0)) }
pub unsafe fn IPhysicsJoint_GetBody2(j: usize) -> i32 { crate::handles::of(joint::with_joint(j, |j| j.body2).unwrap_or(0)) }

unsafe fn write_frame(f: rapier3d::math::Pose, position: usize, rotation: usize) {
    if position != 0 { unsafe { core::ptr::write_unaligned(position as *mut S_Vector3, phys::v3(f.translation)) }; }
    if rotation != 0 { unsafe { core::ptr::write_unaligned(rotation as *mut S_Rotation, phys::rot(f.rotation)) }; }
}
pub unsafe fn IPhysicsJoint_GetLocalFrameA(j: usize, position: usize, rotation: usize) {
    if let Some(f) = joint::with_joint(j, |j| j.frame1) { unsafe { write_frame(f, position, rotation) } }
}
pub unsafe fn IPhysicsJoint_GetLocalFrameB(j: usize, position: usize, rotation: usize) {
    if let Some(f) = joint::with_joint(j, |j| j.frame2) { unsafe { write_frame(f, position, rotation) } }
}
pub unsafe fn IPhysicsJoint_SetLocalFrameA(j: usize, position: usize, rotation: usize) {
    let f = pose_of(position, rotation);
    joint::edit_joint(j, |j| j.frame1 = f);
}
pub unsafe fn IPhysicsJoint_SetLocalFrameB(j: usize, position: usize, rotation: usize) {
    let f = pose_of(position, rotation);
    joint::edit_joint(j, |j| j.frame2 = f);
}
pub unsafe fn IPhysicsJoint_SetEnableCollision(j: usize, on: i32) { joint::edit_joint(j, |j| j.collide = on != 0); }
pub unsafe fn IPhysicsJoint_IsCollisionEnabled(j: usize) -> i32 { joint::with_joint(j, |j| j.collide).unwrap_or(false) as i32 }
pub unsafe fn IPhysicsJoint_GetType(j: usize) -> i64 { kind(j).map(Kind::native).unwrap_or(0) }

/// A slider's: frequency, damping, target. A weld's or a spring's: PhysicsSpring.
pub unsafe fn IPhysicsJoint_SetLinearSpring(j: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    joint::edit_joint(j, |j| {
        j.linear_spring = v;
        if j.kind == Kind::Prismatic { j.drive = Drive::Spring(v.z, v.x, v.y); }
    });
}
pub unsafe fn IPhysicsJoint_GetLinearSpring(j: usize) -> S_Vector3 { phys::v3(joint::with_joint(j, |j| j.linear_spring).unwrap_or_default()) }
/// A hinge's: target angle, frequency, damping. A weld's: PhysicsSpring.
pub unsafe fn IPhysicsJoint_SetAngularSpring(j: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    joint::edit_joint(j, |j| {
        j.angular_spring = v;
        if j.kind == Kind::Revolute { j.drive = Drive::Spring(v.x, v.y, v.z); }
    });
}
pub unsafe fn IPhysicsJoint_GetAngularSpring(j: usize) -> S_Vector3 { phys::v3(joint::with_joint(j, |j| j.angular_spring).unwrap_or_default()) }
pub unsafe fn IPhysicsJoint_SetAngularMotor(j: usize, speed: f32, most: f32) {
    joint::edit_joint(j, |j| if j.kind == Kind::Revolute { j.drive = Drive::Velocity(speed, most) });
}
pub unsafe fn IPhysicsJoint_SetLinearMotor(j: usize, speed: f32, most: f32) {
    joint::edit_joint(j, |j| if j.kind == Kind::Prismatic { j.drive = Drive::Velocity(speed, most) });
}
/// A spring's shortest, a hinge's lowest angle (radians), a slider's least travel.
pub unsafe fn IPhysicsJoint_SetMinLength(j: usize, v: f32) {
    joint::edit_joint(j, |j| {
        j.min = v;
        j.limited = if j.kind == Kind::Revolute { j.max > v } else { true };
    });
}
pub unsafe fn IPhysicsJoint_GetMinLength(j: usize) -> f32 { joint::with_joint(j, |j| j.min).unwrap_or(0.0) }
pub unsafe fn IPhysicsJoint_SetMaxLength(j: usize, v: f32) {
    joint::edit_joint(j, |j| {
        j.max = v;
        j.limited = if j.kind == Kind::Revolute { v > j.min } else { true };
    });
}
pub unsafe fn IPhysicsJoint_GetMaxLength(j: usize) -> f32 { joint::with_joint(j, |j| j.max).unwrap_or(0.0) }
pub unsafe fn IPhysicsJoint_SetMinForce(j: usize, v: f32) { joint::edit_joint(j, |j| j.min_force = v); }
pub unsafe fn IPhysicsJoint_GetMinForce(j: usize) -> f32 { joint::with_joint(j, |j| j.min_force).unwrap_or(f32::MIN) }
pub unsafe fn IPhysicsJoint_SetMaxForce(j: usize, v: f32) { joint::edit_joint(j, |j| j.max_force = v); }
pub unsafe fn IPhysicsJoint_GetMaxForce(j: usize) -> f32 { joint::with_joint(j, |j| j.max_force).unwrap_or(f32::MAX) }
pub unsafe fn IPhysicsJoint_SetFriction(j: usize, mu: f32) { joint::edit_joint(j, |j| j.drive = Drive::Friction(mu)); }
pub unsafe fn IPhysicsJoint_SetSwingLimit(j: usize, degrees: f32) { joint::edit_joint(j, |j| j.swing = degrees); }
pub unsafe fn IPhysicsJoint_SetSwingLimitEnabled(j: usize, on: i32) { joint::edit_joint(j, |j| j.swing_limited = on != 0); }
pub unsafe fn IPhysicsJoint_SetTwistLimits(j: usize, lower: f32, upper: f32) {
    joint::edit_joint(j, |j| {
        j.min = lower.to_radians();
        j.max = upper.to_radians();
    });
}
pub unsafe fn IPhysicsJoint_SetTwistLimitEnabled(j: usize, on: i32) {
    joint::edit_joint(j, |j| if j.kind == Kind::Spherical { j.twist_limited = on != 0 } else { j.limited = on != 0 });
}
pub unsafe fn IPhysicsJoint_SetLinearLimits(j: usize, lower: f32, upper: f32) {
    joint::edit_joint(j, |j| {
        j.min = lower;
        j.max = upper;
    });
}
pub unsafe fn IPhysicsJoint_SetLinearLimitEnabled(j: usize, on: i32) { joint::edit_joint(j, |j| j.limited = on != 0); }
pub unsafe fn IPhysicsJoint_GetAngle(j: usize) -> f32 { joint::joint_angle(j, rapier3d::math::Vector::Z) }
pub unsafe fn IPhysicsJoint_GetLinearImpulse(j: usize) -> f32 { joint::joint_forces(j).0 }
pub unsafe fn IPhysicsJoint_GetAngularImpulse(j: usize) -> f32 { joint::joint_forces(j).1 }
pub unsafe fn IPhysicsJoint_GetMaxLinearImpulse(j: usize) -> f32 { joint::with_joint(j, |j| j.max_linear).unwrap_or(f32::MAX) }
pub unsafe fn IPhysicsJoint_GetMaxAngularImpulse(j: usize) -> f32 { joint::with_joint(j, |j| j.max_angular).unwrap_or(f32::MAX) }
/// A break threshold; nothing (zero) is unbreakable.
pub unsafe fn IPhysicsJoint_SetMaxLinearImpulse(j: usize, v: f32) { joint::edit_joint(j, |j| j.max_linear = if v > 0.0 { v } else { f32::MAX }); }
pub unsafe fn IPhysicsJoint_SetMaxAngularImpulse(j: usize, v: f32) { joint::edit_joint(j, |j| j.max_angular = if v > 0.0 { v } else { f32::MAX }); }
pub unsafe fn IPhysicsJoint_SetMotorVelocity(j: usize, v: usize, most: f32) {
    let v = unsafe { phys::read_vec(v) };
    joint::edit_joint(j, |j| match j.kind {
        Kind::Spherical => {
            j.ball_target = None;
            j.ball_motor = Some((v, most));
        }
        Kind::Revolute => j.drive = Drive::Velocity(v.z, most),
        _ => {}
    });
}
pub unsafe fn IPhysicsJoint_SetTargetRotation(j: usize, q: usize, hz: f32, zeta: f32) {
    let q = unsafe { phys::read_rot(q) };
    joint::edit_joint(j, |j| match j.kind {
        Kind::Spherical => {
            j.ball_motor = None;
            j.ball_target = Some((q, hz, zeta));
        }
        Kind::Revolute => j.drive = Drive::Spring(yaw(q), hz, zeta),
        _ => {}
    });
}

// the motor joint (ControlJoint)

pub unsafe fn IPhysicsJoint_Motor_SetLinearVelocity(j: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    joint::edit_joint(j, |j| j.motor.linear_velocity = v);
}
pub unsafe fn IPhysicsJoint_Motor_SetAngularVelocity(j: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    joint::edit_joint(j, |j| j.motor.angular_velocity = v);
}
pub unsafe fn IPhysicsJoint_Motor_SetMaxVelocityForce(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.max_velocity_force = v); }
pub unsafe fn IPhysicsJoint_Motor_SetMaxVelocityTorque(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.max_velocity_torque = v); }
pub unsafe fn IPhysicsJoint_Motor_SetLinearHertz(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.linear_hertz = v); }
pub unsafe fn IPhysicsJoint_Motor_SetLinearDampingRatio(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.linear_damping = v); }
pub unsafe fn IPhysicsJoint_Motor_SetAngularHertz(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.angular_hertz = v); }
pub unsafe fn IPhysicsJoint_Motor_SetAngularDampingRatio(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.angular_damping = v); }
pub unsafe fn IPhysicsJoint_Motor_SetMaxSpringForce(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.max_spring_force = v); }
pub unsafe fn IPhysicsJoint_Motor_SetMaxSpringTorque(j: usize, v: f32) { joint::edit_joint(j, |j| j.motor.max_spring_torque = v); }
fn motor(j: usize) -> joint::MotorJoint { joint::with_joint(j, |j| j.motor).unwrap_or_default() }
pub unsafe fn IPhysicsJoint_Motor_GetLinearVelocity(j: usize) -> S_Vector3 { phys::v3(motor(j).linear_velocity) }
pub unsafe fn IPhysicsJoint_Motor_GetAngularVelocity(j: usize) -> S_Vector3 { phys::v3(motor(j).angular_velocity) }
pub unsafe fn IPhysicsJoint_Motor_GetMaxVelocityForce(j: usize) -> f32 { motor(j).max_velocity_force }
pub unsafe fn IPhysicsJoint_Motor_GetMaxVelocityTorque(j: usize) -> f32 { motor(j).max_velocity_torque }
pub unsafe fn IPhysicsJoint_Motor_GetLinearHertz(j: usize) -> f32 { motor(j).linear_hertz }
pub unsafe fn IPhysicsJoint_Motor_GetLinearDampingRatio(j: usize) -> f32 { motor(j).linear_damping }
pub unsafe fn IPhysicsJoint_Motor_GetAngularHertz(j: usize) -> f32 { motor(j).angular_hertz }
pub unsafe fn IPhysicsJoint_Motor_GetAngularDampingRatio(j: usize) -> f32 { motor(j).angular_damping }
pub unsafe fn IPhysicsJoint_Motor_GetMaxSpringForce(j: usize) -> f32 { motor(j).max_spring_force }
pub unsafe fn IPhysicsJoint_Motor_GetMaxSpringTorque(j: usize) -> f32 { motor(j).max_spring_torque }

// the wheel joint: suspension along the frame's x, steering about it, spin about z

fn wheel(j: usize) -> joint::Wheel { joint::with_joint(j, |j| j.wheel).unwrap_or_default() }
pub unsafe fn IPhysicsJoint_Wheel_EnableSuspension(j: usize, on: i32) { joint::edit_joint(j, |j| j.wheel.suspension = on != 0); }
pub unsafe fn IPhysicsJoint_Wheel_IsSuspensionEnabled(j: usize) -> i32 { wheel(j).suspension as i32 }
pub unsafe fn IPhysicsJoint_Wheel_SetSuspensionHertz(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.suspension_hertz = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetSuspensionHertz(j: usize) -> f32 { wheel(j).suspension_hertz }
pub unsafe fn IPhysicsJoint_Wheel_SetSuspensionDampingRatio(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.suspension_damping = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetSuspensionDampingRatio(j: usize) -> f32 { wheel(j).suspension_damping }
pub unsafe fn IPhysicsJoint_Wheel_EnableSuspensionLimit(j: usize, on: i32) { joint::edit_joint(j, |j| j.wheel.suspension_limited = on != 0); }
pub unsafe fn IPhysicsJoint_Wheel_IsSuspensionLimitEnabled(j: usize) -> i32 { wheel(j).suspension_limited as i32 }
pub unsafe fn IPhysicsJoint_Wheel_GetLowerSuspensionLimit(j: usize) -> f32 { wheel(j).lower }
pub unsafe fn IPhysicsJoint_Wheel_GetUpperSuspensionLimit(j: usize) -> f32 { wheel(j).upper }
pub unsafe fn IPhysicsJoint_Wheel_SetSuspensionLimits(j: usize, lower: f32, upper: f32) {
    joint::edit_joint(j, |j| {
        j.wheel.lower = lower;
        j.wheel.upper = upper;
    });
}
pub unsafe fn IPhysicsJoint_Wheel_EnableSpinMotor(j: usize, on: i32) { joint::edit_joint(j, |j| j.wheel.spin = on != 0); }
pub unsafe fn IPhysicsJoint_Wheel_IsSpinMotorEnabled(j: usize) -> i32 { wheel(j).spin as i32 }
pub unsafe fn IPhysicsJoint_Wheel_SetSpinMotorSpeed(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.spin_speed = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetSpinMotorSpeed(j: usize) -> f32 { wheel(j).spin_speed }
pub unsafe fn IPhysicsJoint_Wheel_SetMaxSpinTorque(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.spin_torque = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetMaxSpinTorque(j: usize) -> f32 { wheel(j).spin_torque }
pub unsafe fn IPhysicsJoint_Wheel_EnableSteering(j: usize, on: i32) { joint::edit_joint(j, |j| j.wheel.steering = on != 0); }
pub unsafe fn IPhysicsJoint_Wheel_IsSteeringEnabled(j: usize) -> i32 { wheel(j).steering as i32 }
pub unsafe fn IPhysicsJoint_Wheel_SetSteeringHertz(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.steering_hertz = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetSteeringHertz(j: usize) -> f32 { wheel(j).steering_hertz }
pub unsafe fn IPhysicsJoint_Wheel_SetSteeringDampingRatio(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.steering_damping = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetSteeringDampingRatio(j: usize) -> f32 { wheel(j).steering_damping }
pub unsafe fn IPhysicsJoint_Wheel_SetMaxSteeringTorque(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.steering_torque = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetMaxSteeringTorque(j: usize) -> f32 { wheel(j).steering_torque }
pub unsafe fn IPhysicsJoint_Wheel_EnableSteeringLimit(j: usize, on: i32) { joint::edit_joint(j, |j| j.wheel.steering_limited = on != 0); }
pub unsafe fn IPhysicsJoint_Wheel_IsSteeringLimitEnabled(j: usize) -> i32 { wheel(j).steering_limited as i32 }
pub unsafe fn IPhysicsJoint_Wheel_GetLowerSteeringLimit(j: usize) -> f32 { wheel(j).steer_lower }
pub unsafe fn IPhysicsJoint_Wheel_GetUpperSteeringLimit(j: usize) -> f32 { wheel(j).steer_upper }
pub unsafe fn IPhysicsJoint_Wheel_SetSteeringLimits(j: usize, lower: f32, upper: f32) {
    joint::edit_joint(j, |j| {
        j.wheel.steer_lower = lower;
        j.wheel.steer_upper = upper;
    });
}
pub unsafe fn IPhysicsJoint_Wheel_SetTargetSteeringAngle(j: usize, v: f32) { joint::edit_joint(j, |j| j.wheel.target_steer = v); }
pub unsafe fn IPhysicsJoint_Wheel_GetTargetSteeringAngle(j: usize) -> f32 { wheel(j).target_steer }
pub unsafe fn IPhysicsJoint_Wheel_GetSpinSpeed(j: usize) -> f32 { joint::joint_spin(j, rapier3d::math::Vector::Z) }
pub unsafe fn IPhysicsJoint_Wheel_GetSteeringAngle(j: usize) -> f32 { joint::joint_angle(j, rapier3d::math::Vector::X) }
pub unsafe fn IPhysicsJoint_Wheel_GetSpinTorque(j: usize) -> f32 { joint::joint_forces(j).1 }
pub unsafe fn IPhysicsJoint_Wheel_GetSteeringTorque(j: usize) -> f32 { joint::joint_forces(j).1 }

// the parallel joint (UprightJoint): keeps the frames' z together

pub unsafe fn IPhysicsJoint_Parallel_SetHertz(j: usize, v: f32) { joint::edit_joint(j, |j| j.parallel.0 = v); }
pub unsafe fn IPhysicsJoint_Parallel_GetHertz(j: usize) -> f32 { joint::with_joint(j, |j| j.parallel.0).unwrap_or(0.0) }
pub unsafe fn IPhysicsJoint_Parallel_SetDampingRatio(j: usize, v: f32) { joint::edit_joint(j, |j| j.parallel.1 = v); }
pub unsafe fn IPhysicsJoint_Parallel_GetDampingRatio(j: usize) -> f32 { joint::with_joint(j, |j| j.parallel.1).unwrap_or(0.0) }
pub unsafe fn IPhysicsJoint_Parallel_SetMaxTorque(j: usize, v: f32) { joint::edit_joint(j, |j| j.parallel.2 = v); }
pub unsafe fn IPhysicsJoint_Parallel_GetMaxTorque(j: usize) -> f32 { joint::with_joint(j, |j| j.parallel.2).unwrap_or(0.0) }

// ---- models made at runtime: models.rs. Their collision (an editor mesh's,
// a procedural prop's) is what physics reads back and makes shapes of.

use crate::models::{self, Hull, Mesh, Obj};
use crate::slots::S_System_Guid;

pub unsafe fn CModelBuilder_Create() -> usize { models::make(Obj::Builder { physics: 0 }) }
pub unsafe fn CModelBuilder_DeleteThis(_builder: usize) {}
pub unsafe fn CModelBuilder_SetPhysics_Runtime(builder: usize, bodies: usize) {
    if let Some(Obj::Builder { physics }) = models::models().objs.get_mut(&builder) { *physics = bodies; }
}
pub unsafe fn CModelBuilder_CreateRuntimeModel(builder: usize, _name: usize, _strong: i32) -> usize { models::build(builder) }

// what a model built at runtime draws and is posed by: its render meshes
// (rendermesh.rs), bones, attachments, mesh groups and hitboxes (models.rs)
pub unsafe fn CModelBuilder_AddRunTimeMesh(builder: usize, mesh: usize, groups: u64, lods: i32) {
    if mesh != 0 { models::draft(builder, |d| d.meshes.push((mesh, groups, lods))) }
}
pub unsafe fn CModelBuilder_AddRunTimeBone(builder: usize, name: usize, parent: usize, pos: usize, rot: usize, _bounds: usize) {
    let (name, parent) = unsafe { (read(name), read(parent)) };
    let (pos, rot) = unsafe { (phys::vec(*(pos as *const S_Vector3)), phys::quat(*(rot as *const S_Rotation))) };
    models::draft(builder, |d| d.bones.push((name, parent, pos, rot)))
}
/// (Its influence is whole and it turns with its bone: the weight and
/// `ignore_rotation` are not kept yet.)
pub unsafe fn CModelBuilder_AddRunTimeAttachment(builder: usize, name: usize, parent: usize, pos: usize, rot: usize, _weight: f32, _ignore_rotation: i32) {
    let (name, parent) = unsafe { (read(name), read(parent)) };
    let (pos, rot) = unsafe { (phys::vec(*(pos as *const S_Vector3)), phys::quat(*(rot as *const S_Rotation))) };
    models::draft(builder, |d| d.attachments.push((name, parent, pos, rot)))
}
pub unsafe fn CModelBuilder_AddMeshGroup(builder: usize, name: usize) -> i32 {
    let name = unsafe { read(name) };
    let mut i = 0;
    models::draft(builder, |d| { d.groups.push(name); i = d.groups.len() as i32 - 1 });
    i
}
pub unsafe fn CModelBuilder_SetDefaultMeshGroupMask(builder: usize, mask: u64) { models::draft(builder, |d| d.default_mask = Some(mask)) }
pub unsafe fn CModelBuilder_SetLODSwitchDistance(builder: usize, lod: i32, distance: f32) { models::draft(builder, |d| d.lod_switch.push((lod, distance))) }
pub unsafe fn CModelBuilder_AddHitBox(builder: usize, set: usize, name: usize) -> usize {
    models::add_hitbox(builder, &unsafe { read(set) }, &unsafe { read(name) })
}
pub unsafe fn CBuilderHitBox_SetBoneName(h: usize, name: usize) { let n = unsafe { read(name) }; models::hitbox(h, |x| x.bone = n) }
pub unsafe fn CBuilderHitBox_SetSurface(h: usize, name: usize) { let n = unsafe { read(name) }; models::hitbox(h, |x| x.surface = n) }
pub unsafe fn CBuilderHitBox_AddTag(h: usize, tag: usize) { let t = unsafe { read(tag) }; models::hitbox(h, |x| x.tags.push(t)) }
pub unsafe fn CBuilderHitBox_SetBox(h: usize, mins: usize, maxs: usize) {
    let (a, b) = unsafe { (phys::vec(*(mins as *const S_Vector3)), phys::vec(*(maxs as *const S_Vector3))) };
    models::hitbox(h, |x| { x.shape = 0; x.min = a; x.max = b; x.radius = 0.0 })
}
pub unsafe fn CBuilderHitBox_SetSphere(h: usize, center: usize, radius: f32) {
    let c = unsafe { phys::vec(*(center as *const S_Vector3)) };
    models::hitbox(h, |x| { x.shape = 1; x.min = c; x.max = c; x.radius = radius })
}
pub unsafe fn CBuilderHitBox_SetCapsule(h: usize, a: usize, b: usize, radius: f32) {
    let (a, b) = unsafe { (phys::vec(*(a as *const S_Vector3)), phys::vec(*(b as *const S_Vector3))) };
    models::hitbox(h, |x| { x.shape = 2; x.min = a; x.max = b; x.radius = radius })
}

// MeshGlue's render meshes and their buffers, VertexLayout: rendermesh.rs

use crate::rendermesh as rmesh;


pub unsafe fn MeshGlue_CreateRenderMesh(material: usize, primitive: i32, name: usize) -> usize {
    rmesh::new_mesh(material, primitive, &unsafe { read(name) })
}
pub unsafe fn MeshGlue_SetMeshMaterial(mesh: usize, material: usize) { rmesh::with_mesh(mesh, |m| m.material = material) }
pub unsafe fn MeshGlue_SetMeshPrimType(mesh: usize, primitive: i32) { rmesh::with_mesh(mesh, |m| m.primitive = primitive) }
pub unsafe fn MeshGlue_SetMeshBounds(mesh: usize, mins: usize, maxs: usize) {
    let (a, b) = unsafe { (phys::vec(*(mins as *const S_Vector3)), phys::vec(*(maxs as *const S_Vector3))) };
    rmesh::with_mesh(mesh, |m| m.bounds = Some(([a.x, a.y, a.z], [b.x, b.y, b.z])))
}
pub unsafe fn MeshGlue_SetMeshUvDensity(mesh: usize, density: f32) { rmesh::with_mesh(mesh, |m| m.uv_density = density) }
pub unsafe fn MeshGlue_SetMeshVertexRange(mesh: usize, start: i32, count: i32) { rmesh::with_mesh(mesh, |m| m.vertex_range = (start, count)) }
pub unsafe fn MeshGlue_SetMeshIndexRange(mesh: usize, start: i32, count: i32) { rmesh::with_mesh(mesh, |m| m.index_range = (start, count)) }
pub unsafe fn MeshGlue_AddMeshDrawCall(mesh: usize, material: usize, primitive: i32, start_index: i32, index_count: i32, start_vertex: i32, vertex_count: i32) -> i32 {
    let mut n = 0;
    rmesh::with_mesh(mesh, |m| {
        m.draws.push(rmesh::DrawCall { material, primitive, start_index, index_count, start_vertex, vertex_count });
        n = m.draws.len() as i32 - 1;
    });
    n
}

/// A model by name, from its compiled file (models.rs).
pub unsafe fn Glue_Resources_GetModel(name: usize, _guid: S_System_Guid) -> usize { models::load(&unsafe { read(name) }) }
pub unsafe fn Glue_Resources_GetModelResourceName(model: usize) -> usize { cstr(&models::name_of(model).unwrap_or_default()) }

// the file system: fs.rs

pub unsafe fn g_pFllFlSystm_AddSymLink(path: usize, _path_id: usize, target: usize) { crate::fs::add_link(&unsafe { read(path) }, &unsafe { read(target) }) }
pub unsafe fn g_pFllFlSystm_RemoveSymLink(path: usize, _path_id: usize) { crate::fs::remove_link(&unsafe { read(path) }) }
pub unsafe fn g_pFllFlSystm_GetSymLink(path: usize, _path_id: usize) -> usize { cstr(&crate::fs::link(&unsafe { read(path) }).unwrap_or_default()) }
pub unsafe fn g_pFllFlSystm_AddProjectPath(ident: usize, path: usize) { crate::fs::add_project(&unsafe { read(ident) }, &unsafe { read(path) }) }
pub unsafe fn g_pFllFlSystm_AddCloudPath(ident: usize, path: usize) { crate::fs::add_cloud(&unsafe { read(ident) }, &unsafe { read(path) }) }
pub unsafe fn g_pFllFlSystm_ResetProjectPaths(cloud: i32) { crate::fs::reset_projects(cloud != 0) }

/// A model is itself: managed caches models by this.
pub unsafe fn CModel_GetBindingPtr(model: usize) -> usize { model }
pub unsafe fn CModel_GetPhysicsContainer(model: usize) -> usize { models::models().physics_of(model) }

/// A polygon's triangles: indices written to `out` (room for `max`), how many.
pub unsafe fn MeshGlue_TriangulatePolygon(points: usize, n: i32, out: usize, max: i32) -> i32 {
    let t = models::triangulate(&unsafe { phys::read_points(points, n) });
    let k = t.len().min(max.max(0) as usize);
    if out != 0 {
        for (i, &v) in t.iter().take(k).enumerate() { unsafe { core::ptr::write_unaligned((out as *mut i32).add(i), v as i32) }; }
    }
    k as i32
}

// a builder's bodies (CPhysBodyDescArray), and a model's (CPhysicsData)

pub unsafe fn CPhysBdyDscrry_Create(n: i32, joints: i32) -> usize { models::new_bodies(n, joints) }
pub unsafe fn CPhysBdyDscrry_DeleteThis(_bodies: usize) {}
pub unsafe fn CPhysBdyDscrry_Get(bodies: usize, i: i32) -> usize {
    models::models().bodies(bodies).and_then(|b| b.parts.get(i as usize).copied()).unwrap_or(0)
}
pub unsafe fn CPhysBdyDscrry_GetJoint(bodies: usize, i: i32) -> usize {
    models::models().bodies(bodies).and_then(|b| b.joints.get(i as usize).copied()).unwrap_or(0)
}
pub unsafe fn CPhysBdyDscrry_AddSurface(bodies: usize, surface: i32) {
    if let Some(b) = models::models().bodies(bodies) { b.surfaces.push(surface); }
}

pub unsafe fn CPhysicsData_GetBindingPtr(physics: usize) -> usize { physics }
/// The surfaces a model's shapes name by index: a built one's, or a model
/// file's, found by name (none yet: null, which managed reads as "default").
pub unsafe fn CPhysicsData_GetSurfacePropertiesCount(physics: usize) -> i32 {
    models::models().bodies(physics).map(|b| b.surfaces.len().max(b.surface_hashes.len()) as i32).unwrap_or(0)
}
/// The collision attributes its shapes name: each one's tags.
pub unsafe fn CPhysicsData_GetCollisionAttributeCount(physics: usize) -> i32 {
    models::models().bodies(physics).map(|b| b.attributes.len() as i32).unwrap_or(0)
}
pub unsafe fn CPhysicsData_GetTagCount(physics: usize, a: i32) -> i32 {
    models::models().bodies(physics).and_then(|b| b.attributes.get(a as usize).map(|t| t.len() as i32)).unwrap_or(0)
}
pub unsafe fn CPhysicsData_GetTag(physics: usize, a: i32, i: i32) -> usize {
    // the container lives as long as its model: its strings are where they are
    models::models().bodies(physics).and_then(|b| b.attributes.get(a as usize)?.get(i as usize).map(|t| t.as_ptr() as usize)).unwrap_or(c"".as_ptr() as usize)
}
/// Each of a part's shapes' collision attribute, in the order managed adds them.
pub unsafe fn VPhysXBodyPart_t_GetCollisionAttributeCount(p: usize) -> i32 { part(p, |x| x.collision_attributes.len() as i32) }
pub unsafe fn VPhysXBodyPart_t_GetCollisionAttributeIndex(p: usize, i: i32) -> u16 { part(p, |x| x.collision_attributes.get(i as usize).copied().unwrap_or(0)) }
/// A physics resource by name (a map's collision).
pub unsafe fn Glue_Resources_GetPhysics(name: usize, _guid: S_System_Guid) -> usize { models::load_physics(&unsafe { read(name) }) }

pub unsafe fn CPhysicsData_GetSurfaceProperties(physics: usize, i: i32) -> usize {
    let Ok(i) = usize::try_from(i) else { return 0 };
    let index = models::models().bodies(physics).and_then(|b| match b.surfaces.get(i) {
        Some(&s) => Some(s),
        None => b.surface_hashes.get(i).and_then(|&h| surfaces::by_hash(h)),
    });
    index.map(surfaces::object).unwrap_or(0)
}
pub unsafe fn CPhysicsData_GetPartCount(physics: usize) -> i32 {
    models::models().bodies(physics).map(|b| b.parts.len() as i32).unwrap_or(0)
}
pub unsafe fn CPhysicsData_GetPart(physics: usize, i: i32) -> usize { unsafe { CPhysBdyDscrry_Get(physics, i) } }
pub unsafe fn CPhysicsData_GetJointCount(physics: usize) -> i32 {
    models::models().bodies(physics).map(|b| b.joints.len() as i32).unwrap_or(0)
}
pub unsafe fn CPhysicsData_GetJoint(physics: usize, i: i32) -> usize { unsafe { CPhysBdyDscrry_GetJoint(physics, i) } }
pub unsafe fn CPhysicsData_GetGuid(_physics: usize) -> S_System_Guid { unsafe { core::mem::zeroed() } }
/// A model file's parts follow its bones: their names and bind poses.
pub unsafe fn CPhysicsData_GetBoneCount(physics: usize) -> i32 {
    models::models().bodies(physics).map(|b| b.bones.len() as i32).unwrap_or(0)
}
pub unsafe fn CPhysicsData_GetBoneName(physics: usize, i: i32) -> usize {
    cstr(&models::models().bodies(physics).and_then(|b| b.bones.get(i as usize).map(|x| x.0.clone())).unwrap_or_default())
}
pub unsafe fn CPhysicsData_GetBindPose(physics: usize, i: i32) -> S_Transform {
    let p = models::models().bodies(physics).and_then(|b| b.bones.get(i as usize).map(|x| x.1)).unwrap_or(rapier3d::math::Pose::IDENTITY);
    S_Transform { f_Position: phys::v3(p.translation), f_Scale: phys::v3(rapier3d::math::Vector::ONE), f_Rotation: phys::rot(p.rotation) }
}

// a body's description (CPhysBodyDesc), which is also the part it becomes (VPhysXBodyPart_t)

fn part<R: Default>(p: usize, f: impl FnOnce(&mut models::Part) -> R) -> R {
    models::models().part(p).map(f).unwrap_or_default()
}

/// A shape of a part: a new object, its pointer listed on the part.
fn add_to_part(p: usize, o: Obj, list: impl FnOnce(&mut models::Part) -> &mut Vec<usize>) {
    let ptr = models::make(o);
    part(p, |x| list(x).push(ptr));
}

pub unsafe fn CPhysBodyDesc_SetBoneName(p: usize, name: usize) {
    let name = unsafe { read(name) };
    part(p, |x| x.bone = name);
}
pub unsafe fn CPhysBodyDesc_SetSurface(p: usize, surface: S_Sandbox_StringToken) {
    let token: u32 = unsafe { core::mem::transmute(surface) };
    part(p, |x| x.surface = token);
}
pub unsafe fn CPhysBodyDesc_SetBindPose(p: usize, tx: usize) {
    let pose = unsafe { phys::read_pose(tx) };
    part(p, |x| x.bind_pose = pose);
}
pub unsafe fn CPhysBodyDesc_AddSphere(p: usize, sphere: usize) {
    let s = unsafe { core::ptr::read_unaligned(sphere as *const S_Sandbox_Sphere) };
    add_to_part(p, Obj::Sphere(phys::vec(s.f_Center), s.f_Radius), |x| &mut x.spheres);
}
pub unsafe fn CPhysBodyDesc_AddCapsule(p: usize, capsule: usize) {
    let c = unsafe { core::ptr::read_unaligned(capsule as *const S_Capsule) };
    add_to_part(p, Obj::Capsule(phys::vec(c.f_CenterA), phys::vec(c.f_CenterB), c.f_Radius), |x| &mut x.capsules);
}

/// The hull of `points` placed by `tx`, added to the part.
fn add_hull(p: usize, points: Vec<rapier3d::math::Vector>, tx: rapier3d::math::Pose) {
    let placed: Vec<_> = points.into_iter().map(|v| tx.transform_point(v)).collect();
    if let Some(h) = Hull::of(&placed) { add_to_part(p, Obj::Hull(h), |x| &mut x.hulls); }
}

pub unsafe fn CPhysBodyDesc_AddBox(p: usize, extents: usize, tx: usize) {
    let e = unsafe { phys::read_vec(extents) }.abs();
    let corners = (0..8).map(|i| rapier3d::math::Vector::new(if i & 1 == 0 { -e.x } else { e.x }, if i & 2 == 0 { -e.y } else { e.y }, if i & 4 == 0 { -e.z } else { e.z })).collect();
    add_hull(p, corners, unsafe { phys::read_pose(tx) });
}
pub unsafe fn CPhysBodyDesc_AddHull(p: usize, points: usize, n: i32, tx: usize) {
    add_hull(p, unsafe { phys::read_points(points, n) }, unsafe { phys::read_pose(tx) });
}
/// As AddHull: the simplification asked for is not done.
pub unsafe fn CPhysBodyDesc_AddHull_1(p: usize, points: usize, n: i32, tx: usize, _degrees: f32, _inches: f32, _faces: i32, _edges: i32, _verts: i32, _algo: i32) {
    add_hull(p, unsafe { phys::read_points(points, n) }, unsafe { phys::read_pose(tx) });
}
pub unsafe fn CPhysBodyDesc_AddMesh(p: usize, vertices: usize, nv: u32, indices: usize, ni: u32, materials: usize) {
    let triangles = unsafe { read_triangles(indices, ni as i32) };
    let materials = if materials == 0 { Vec::new() } else { unsafe { core::slice::from_raw_parts(materials as *const u8, triangles.len()) }.to_vec() };
    let mesh = Mesh { vertices: unsafe { phys::read_points(vertices, nv as i32) }, triangles, materials };
    add_to_part(p, Obj::Mesh(mesh), |x| &mut x.meshes);
}

pub unsafe fn Get__CPhysBodyDesc_m_flMass(p: usize) -> f32 { part(p, |x| x.mass) }
pub unsafe fn Set__CPhysBodyDesc_m_flMass(p: usize, v: f32) { part(p, |x| x.mass = v) }
pub unsafe fn Get__CPhysBodyDesc_m_flInertiaScale(p: usize) -> f32 { part(p, |x| x.inertia_scale) }
pub unsafe fn Set__CPhysBodyDesc_m_flInertiaScale(p: usize, v: f32) { part(p, |x| x.inertia_scale = v) }
pub unsafe fn Get__CPhysBodyDesc_m_flLinearDamping(p: usize) -> f32 { part(p, |x| x.linear_damping) }
pub unsafe fn Set__CPhysBodyDesc_m_flLinearDamping(p: usize, v: f32) { part(p, |x| x.linear_damping = v) }
pub unsafe fn Get__CPhysBodyDesc_m_flAngularDamping(p: usize) -> f32 { part(p, |x| x.angular_damping) }
pub unsafe fn Set__CPhysBodyDesc_m_flAngularDamping(p: usize, v: f32) { part(p, |x| x.angular_damping = v) }

pub unsafe fn VPhysXBodyPart_t_GetSphereCount(p: usize) -> i32 { part(p, |x| x.spheres.len() as i32) }
pub unsafe fn VPhysXBodyPart_t_GetSphere(p: usize, i: i32) -> usize { part(p, |x| x.spheres.get(i as usize).copied().unwrap_or(0)) }
pub unsafe fn VPhysXBodyPart_t_GetCapsuleCount(p: usize) -> i32 { part(p, |x| x.capsules.len() as i32) }
pub unsafe fn VPhysXBodyPart_t_GetCapsule(p: usize, i: i32) -> usize { part(p, |x| x.capsules.get(i as usize).copied().unwrap_or(0)) }
pub unsafe fn VPhysXBodyPart_t_GetHullCount(p: usize) -> i32 { part(p, |x| x.hulls.len() as i32) }
pub unsafe fn VPhysXBodyPart_t_GetHull(p: usize, i: i32) -> usize { part(p, |x| x.hulls.get(i as usize).copied().unwrap_or(0)) }
pub unsafe fn VPhysXBodyPart_t_GetMeshCount(p: usize) -> i32 { part(p, |x| x.meshes.len() as i32) }
pub unsafe fn VPhysXBodyPart_t_GetMesh(p: usize, i: i32) -> usize { part(p, |x| x.meshes.get(i as usize).copied().unwrap_or(0)) }
pub unsafe fn Get__VPhysXBodyPart_t_m_nFlags(p: usize) -> u32 { part(p, |x| x.flags) }
pub unsafe fn Set__VPhysXBodyPart_t_m_nFlags(p: usize, v: u32) { part(p, |x| x.flags = v) }
pub unsafe fn Get__VPhysXBodyPart_t_m_flMass(p: usize) -> f32 { part(p, |x| x.mass) }
pub unsafe fn Set__VPhysXBodyPart_t_m_flMass(p: usize, v: f32) { part(p, |x| x.mass = v) }
pub unsafe fn Get__VPhysXBodyPart_t_m_flInertiaScale(p: usize) -> f32 { part(p, |x| x.inertia_scale) }
pub unsafe fn Set__VPhysXBodyPart_t_m_flInertiaScale(p: usize, v: f32) { part(p, |x| x.inertia_scale = v) }
pub unsafe fn Get__VPhysXBodyPart_t_m_flLinearDamping(p: usize) -> f32 { part(p, |x| x.linear_damping) }
pub unsafe fn Set__VPhysXBodyPart_t_m_flLinearDamping(p: usize, v: f32) { part(p, |x| x.linear_damping = v) }
pub unsafe fn Get__VPhysXBodyPart_t_m_flAngularDamping(p: usize) -> f32 { part(p, |x| x.angular_damping) }
pub unsafe fn Set__VPhysXBodyPart_t_m_flAngularDamping(p: usize, v: f32) { part(p, |x| x.angular_damping = v) }
pub unsafe fn Get__VPhysXBodyPart_t_m_flGravityScale(p: usize) -> f32 { part(p, |x| x.gravity_scale) }
pub unsafe fn Set__VPhysXBodyPart_t_m_flGravityScale(p: usize, v: f32) { part(p, |x| x.gravity_scale = v) }
pub unsafe fn Get__VPhysXBodyPart_t_m_bOverrideMassCenter(p: usize) -> i32 { part(p, |x| x.override_mass_center as i32) }
pub unsafe fn Set__VPhysXBodyPart_t_m_bOverrideMassCenter(p: usize, v: i32) { part(p, |x| x.override_mass_center = v != 0) }
pub unsafe fn Get__VPhysXBodyPart_t_m_vMassCenterOverride(p: usize) -> S_Vector3 { phys::v3(part(p, |x| x.mass_center)) }
pub unsafe fn Set__VPhysXBodyPart_t_m_vMassCenterOverride(p: usize, v: usize) {
    let v = unsafe { phys::read_vec(v) };
    part(p, |x| x.mass_center = v)
}

// a part's shapes: spheres, capsules, hulls, meshes

pub unsafe fn Get__RnSphereDesc_t_m_Sphere(p: usize) -> S_Sandbox_Sphere {
    match models::models().objs.get(&p) {
        Some(Obj::Sphere(c, r)) => S_Sandbox_Sphere { f_Center: phys::v3(*c), f_Radius: *r },
        _ => S_Sandbox_Sphere { f_Center: phys::v3(rapier3d::math::Vector::ZERO), f_Radius: 0.0 },
    }
}
pub unsafe fn Get__RnCapsuleDesc_t_m_Capsule(p: usize) -> S_Capsule {
    match models::models().objs.get(&p) {
        Some(Obj::Capsule(a, b, r)) => S_Capsule { f_CenterA: phys::v3(*a), f_CenterB: phys::v3(*b), f_Radius: *r },
        _ => S_Capsule { f_CenterA: phys::v3(rapier3d::math::Vector::ZERO), f_CenterB: phys::v3(rapier3d::math::Vector::ZERO), f_Radius: 0.0 },
    }
}
/// A hull's (a mesh's) description is the hull (the mesh).
pub unsafe fn RnHullDesc_t_GetHull(p: usize) -> usize { p }
pub unsafe fn RnMeshDesc_t_GetMesh(p: usize) -> usize { p }

fn hull<R: Default>(p: usize, f: impl FnOnce(&Hull) -> R) -> R { models::models().hull(p).map(f).unwrap_or_default() }
fn mesh<R: Default>(p: usize, f: impl FnOnce(&Mesh) -> R) -> R { models::models().mesh(p).map(f).unwrap_or_default() }
fn bbox((lo, hi): (rapier3d::math::Vector, rapier3d::math::Vector)) -> S_BBox { S_BBox { f_Mins: phys::v3(lo), f_Maxs: phys::v3(hi) } }

pub unsafe fn RnHull_t_GetVertexCount(p: usize) -> i32 { hull(p, |h| h.points.len() as i32) }
pub unsafe fn RnHull_t_GetEdgeCount(p: usize) -> i32 { hull(p, |h| h.edges.len() as i32) }
pub unsafe fn RnHull_t_GetVertex(p: usize, i: i32) -> S_Vector3 { phys::v3(hull(p, |h| h.points.get(i as usize).copied().unwrap_or_default())) }
pub unsafe fn RnHull_t_GetEdgeVertex(p: usize, i: i32, a: usize, b: usize) {
    let (va, vb) = hull(p, |h| h.edges.get(i as usize).map(|&(x, y)| (h.points[x as usize], h.points[y as usize])).unwrap_or_default());
    if a != 0 { unsafe { core::ptr::write_unaligned(a as *mut S_Vector3, phys::v3(va)) }; }
    if b != 0 { unsafe { core::ptr::write_unaligned(b as *mut S_Vector3, phys::v3(vb)) }; }
}
pub unsafe fn RnHull_t_GetBbox(p: usize) -> S_BBox { bbox(hull(p, |h| h.bounds())) }
pub unsafe fn RnHull_t_GetCentroid(p: usize) -> S_Vector3 {
    phys::v3(hull(p, |h| h.points.iter().copied().sum::<rapier3d::math::Vector>() / h.points.len().max(1) as f32))
}
pub unsafe fn RnHull_t_GetMassCenter(p: usize) -> S_Vector3 { unsafe { RnHull_t_GetCentroid(p) } }

pub unsafe fn RnMesh_t_GetTriangleCount(p: usize) -> i32 { mesh(p, |m| m.triangles.len() as i32) }
pub unsafe fn RnMesh_t_GetVertexCount(p: usize) -> i32 { mesh(p, |m| m.vertices.len() as i32) }
pub unsafe fn RnMesh_t_GetVertex(p: usize, i: i32) -> S_Vector3 { phys::v3(mesh(p, |m| m.vertices.get(i as usize).copied().unwrap_or_default())) }
pub unsafe fn RnMesh_t_GetBbox(p: usize) -> S_BBox { bbox(mesh(p, |m| m.bounds())) }
/// How many materials a mesh's triangles name: one more than the highest.
pub unsafe fn RnMesh_t_GetMaterialCount(p: usize) -> i32 { mesh(p, |m| m.materials.iter().max().map(|&x| x as i32 + 1).unwrap_or(0)) }
pub unsafe fn RnMesh_t_GetTriangleMaterial(p: usize, i: i32) -> i32 { mesh(p, |m| m.materials.get(i as usize).map(|&x| x as i32).unwrap_or(0)) }
pub unsafe fn RnMesh_t_GetTriangleIndices(p: usize, i: i32, a: usize, b: usize, c: usize) {
    let t = mesh(p, |m| m.triangles.get(i as usize).copied().unwrap_or_default());
    for (out, v) in [(a, t[0]), (b, t[1]), (c, t[2])] {
        if out != 0 { unsafe { core::ptr::write_unaligned(out as *mut i32, v as i32) }; }
    }
}
pub unsafe fn RnMesh_t_GetTriangle(p: usize, i: i32, a: usize, b: usize, c: usize) {
    let t = mesh(p, |m| m.triangles.get(i as usize).map(|t| t.map(|k| m.vertices.get(k as usize).copied().unwrap_or_default())).unwrap_or_default());
    for (out, v) in [(a, t[0]), (b, t[1]), (c, t[2])] {
        if out != 0 { unsafe { core::ptr::write_unaligned(out as *mut S_Vector3, phys::v3(v)) }; }
    }
}

// a body given a model's hull or mesh, placed (and scaled) by a transform

/// A transform as where it puts things, and how it scales their points
/// first (no scale, or a zero one: none).
unsafe fn placed(tx: usize, points: Vec<rapier3d::math::Vector>) -> (rapier3d::math::Pose, Vec<rapier3d::math::Vector>) {
    if tx == 0 { return (rapier3d::math::Pose::IDENTITY, points); }
    let t = unsafe { core::ptr::read_unaligned(tx as *const S_Transform) };
    let s = phys::vec(t.f_Scale);
    let s = rapier3d::math::Vector::new(if s.x == 0.0 { 1.0 } else { s.x }, if s.y == 0.0 { 1.0 } else { s.y }, if s.z == 0.0 { 1.0 } else { s.z });
    let pose = rapier3d::math::Pose::from_parts(phys::vec(t.f_Position), phys::quat(t.f_Rotation));
    (pose, if s == rapier3d::math::Vector::ONE { points } else { points.into_iter().map(|p| p * s).collect() })
}

pub unsafe fn IPhysicsBody_AddHullShape_1(body: usize, h: usize, tx: usize, settings: usize) -> i32 {
    let (at, points) = unsafe { placed(tx, hull(h, |h| h.points.clone())) };
    add_shape(body, Geometry::Hull(at, points), settings)
}
/// A mesh as its hull.
pub unsafe fn IPhysicsBody_AddHullShape_2(body: usize, m: usize, tx: usize, settings: usize) -> i32 {
    let (at, points) = unsafe { placed(tx, mesh(m, |m| m.vertices.clone())) };
    add_shape(body, Geometry::Hull(at, points), settings)
}
pub unsafe fn IPhysicsBody_AddMeshShape_1(body: usize, m: usize, tx: usize, _materials: i32, settings: usize) -> i32 {
    let (vertices, triangles, materials) = mesh(m, |m| (m.vertices.clone(), m.triangles.clone(), m.materials.clone()));
    let (at, vertices) = unsafe { placed(tx, vertices) };
    add_shape_of(body, Geometry::Mesh(at, vertices, triangles), &materials, settings)
}

// traces

pub unsafe fn PhysicsTrace_Trace(request: usize) -> S_PhysicsTrace_Result {
    let r = unsafe { core::ptr::read_unaligned(request as *const phys::TraceRequest) };
    phys::trace(&r, false)[0]
}

static TRACE_RESULTS: Mutex<Vec<(usize, Vec<S_PhysicsTrace_Result>)>> = Mutex::new(Vec::new());

pub unsafe fn PhysicsTrace_TraceAll(request: usize, results: usize) {
    let r = unsafe { core::ptr::read_unaligned(request as *const phys::TraceRequest) };
    let hits = phys::trace(&r, true);
    let mut all = TRACE_RESULTS.lock().unwrap();
    match all.iter_mut().find(|(p, _)| *p == results) {
        Some((_, v)) => v.extend(hits),
        None => all.push((results, hits)),
    }
}

fn against(request: usize, target: rapier3d::parry::shape::SharedShape, centre: rapier3d::math::Vector, tx: usize) -> S_PhysicsTrace_Result {
    let r = unsafe { core::ptr::read_unaligned(request as *const phys::TraceRequest) };
    let at = unsafe { phys::read_pose(tx) } * rapier3d::math::Pose::from_translation(centre);
    phys::trace_against(&r, target, at)
}

pub unsafe fn PhysicsTrace_TraceAgainstCapsule(request: usize, capsule: usize, tx: usize) -> S_PhysicsTrace_Result {
    let c = unsafe { core::ptr::read_unaligned(capsule as *const S_Capsule) };
    let shape = rapier3d::parry::shape::SharedShape::capsule(phys::vec(c.f_CenterA), phys::vec(c.f_CenterB), c.f_Radius.max(0.0));
    against(request, shape, rapier3d::math::Vector::ZERO, tx)
}
pub unsafe fn PhysicsTrace_TraceAgainstBBox(request: usize, bbox: usize, tx: usize) -> S_PhysicsTrace_Result {
    let b = unsafe { core::ptr::read_unaligned(bbox as *const S_BBox) };
    let (mins, maxs) = (phys::vec(b.f_Mins), phys::vec(b.f_Maxs));
    let half = ((maxs - mins) * 0.5).abs().max(rapier3d::math::Vector::splat(1e-3));
    against(request, rapier3d::parry::shape::SharedShape::cuboid(half.x, half.y, half.z), (mins + maxs) * 0.5, tx)
}
pub unsafe fn PhysicsTrace_TraceAgainstSphere(request: usize, sphere: usize, tx: usize) -> S_PhysicsTrace_Result {
    let s = unsafe { core::ptr::read_unaligned(sphere as *const S_Sandbox_Sphere) };
    against(request, rapier3d::parry::shape::SharedShape::ball(s.f_Radius.max(0.0)), phys::vec(s.f_Center), tx)
}

// CUtlVector<PhysicsTrace.Result>, as TraceAll fills it

pub unsafe fn CtlVctrPhyscsTrc_Result_Create(_grow: i32, _capacity: i32) -> usize {
    let p = crate::handles::object();
    TRACE_RESULTS.lock().unwrap().push((p, Vec::new()));
    p
}
pub unsafe fn CtlVctrPhyscsTrc_Result_DeleteThis(v: usize) { TRACE_RESULTS.lock().unwrap().retain(|(p, _)| *p != v) }
pub unsafe fn CtlVctrPhyscsTrc_Result_Count(v: usize) -> i32 {
    TRACE_RESULTS.lock().unwrap().iter().find(|(p, _)| *p == v).map(|(_, r)| r.len() as i32).unwrap_or(0)
}
pub unsafe fn CtlVctrPhyscsTrc_Result_Element(v: usize, i: i32) -> S_PhysicsTrace_Result {
    let all = TRACE_RESULTS.lock().unwrap();
    match all.iter().find(|(p, _)| *p == v).and_then(|(_, r)| r.get(i as usize)) {
        Some(r) => *r,
        None => unsafe { core::mem::zeroed() },
    }
}
pub unsafe fn CtlVctrPhyscsTrc_Result_RemoveAll(v: usize) {
    if let Some((_, r)) = TRACE_RESULTS.lock().unwrap().iter_mut().find(|(p, _)| *p == v) { r.clear(); }
}

// CUtlVector<Vector> and CUtlVector<uint32>: managed's buffers that native
// fills (a shape's triangles) or reads

static VECTORS: Mutex<Vec<(usize, Vec<S_Vector3>)>> = Mutex::new(Vec::new());
static INDICES: Mutex<Vec<(usize, Vec<u32>)>> = Mutex::new(Vec::new());

fn vectors_set(v: usize, to: Vec<rapier3d::math::Vector>) {
    let to: Vec<S_Vector3> = to.into_iter().map(phys::v3).collect();
    let mut all = VECTORS.lock().unwrap();
    match all.iter_mut().find(|(p, _)| *p == v) {
        Some((_, x)) => *x = to,
        None => all.push((v, to)),
    }
}

fn indices_set(v: usize, to: Vec<u32>) {
    let mut all = INDICES.lock().unwrap();
    match all.iter_mut().find(|(p, _)| *p == v) {
        Some((_, x)) => *x = to,
        None => all.push((v, to)),
    }
}

pub unsafe fn CtlVctrVctr_Create(_grow: i32, _capacity: i32) -> usize {
    let p = crate::handles::object();
    VECTORS.lock().unwrap().push((p, Vec::new()));
    p
}
pub unsafe fn CtlVctrVctr_DeleteThis(v: usize) { VECTORS.lock().unwrap().retain(|(p, _)| *p != v) }
pub unsafe fn CtlVctrVctr_Count(v: usize) -> i32 {
    VECTORS.lock().unwrap().iter().find(|(p, _)| *p == v).map(|(_, x)| x.len() as i32).unwrap_or(0)
}
pub unsafe fn CtlVctrVctr_SetCount(v: usize, n: i32) {
    if let Some((_, x)) = VECTORS.lock().unwrap().iter_mut().find(|(p, _)| *p == v) {
        x.resize(n.max(0) as usize, phys::v3(rapier3d::math::Vector::ZERO));
    }
}
pub unsafe fn CtlVctrVctr_Element(v: usize, i: i32) -> S_Vector3 {
    VECTORS.lock().unwrap().iter().find(|(p, _)| *p == v).and_then(|(_, x)| x.get(i as usize).copied()).unwrap_or(phys::v3(rapier3d::math::Vector::ZERO))
}
pub unsafe fn CtlVctrnt32_Create(_grow: i32, _capacity: i32) -> usize {
    let p = crate::handles::object();
    INDICES.lock().unwrap().push((p, Vec::new()));
    p
}
pub unsafe fn CtlVctrnt32_DeleteThis(v: usize) { INDICES.lock().unwrap().retain(|(p, _)| *p != v) }
pub unsafe fn CtlVctrnt32_Count(v: usize) -> i32 {
    INDICES.lock().unwrap().iter().find(|(p, _)| *p == v).map(|(_, x)| x.len() as i32).unwrap_or(0)
}
pub unsafe fn CtlVctrnt32_SetCount(v: usize, n: i32) {
    if let Some((_, x)) = INDICES.lock().unwrap().iter_mut().find(|(p, _)| *p == v) { x.resize(n.max(0) as usize, 0); }
}
pub unsafe fn CtlVctrnt32_Element(v: usize, i: i32) -> u32 {
    INDICES.lock().unwrap().iter().find(|(p, _)| *p == v).and_then(|(_, x)| x.get(i as usize).copied()).unwrap_or(0)
}

// ---- what a model file holds besides its collision (assets/model.rs): its
// bones, meshes and body groups, the hitboxes and attachments its meshes
// carry, its sequences. A model built at runtime has none of these yet.

use crate::animation::{self, Xf};
use crate::assets::kv3::Value;
use crate::assets::model::{HitBox, HitBoxSet, ModelFile};
use crate::models::Piece;
use crate::slots::{S_Color32, S_NativeEngine_AnimVariant};

fn file(model: usize) -> Option<&'static ModelFile> { models::file(model) }

/// A string for managed to read, kept once however often it's asked for.
fn interned(s: &str) -> usize {
    static ALL: Mutex<Option<std::collections::HashMap<String, CString>>> = Mutex::new(None);
    let mut all = ALL.lock().unwrap();
    let all = all.get_or_insert_with(Default::default);
    all.entry(s.to_string()).or_insert_with(|| CString::new(s.replace('\0', "")).unwrap()).as_ptr() as usize
}

fn ptr(s: &CStr) -> usize { s.as_ptr() as usize }

/// A value written where managed's out pointer points (nothing if null).
unsafe fn out<T>(p: usize, v: T) {
    if p != 0 { unsafe { core::ptr::write_unaligned(p as *mut T, v) }; }
}

fn at<T>(v: &[T], i: i32) -> Option<&T> {
    usize::try_from(i).ok().and_then(|i| v.get(i))
}

pub unsafe fn CModel_IsStrongHandleLoaded(_model: usize) -> i32 { 1 }
pub unsafe fn CModel_GetModelName(model: usize) -> usize { interned(&models::name_of(model).unwrap_or_default()) }
pub unsafe fn CModel_GetBaseModelName(model: usize) -> usize { unsafe { CModel_GetModelName(model) } }
/// No model here inherits from another.
pub unsafe fn CModel_GetBaseModel(_model: usize) -> usize { 0 }
pub unsafe fn CModel_IsTranslucent(_model: usize) -> i32 { 0 }
pub unsafe fn CModel_IsTranslucentTwoPass(_model: usize) -> i32 { 0 }
pub unsafe fn CModel_HasPhysics(model: usize) -> i32 {
    let mut m = models::models();
    let physics = m.physics_of(model);
    m.bodies(physics).is_some_and(|b| !b.parts.is_empty()) as i32
}
/// A model's key values under `name` (its `prop_data`, its `break_list`):
/// the value in the model file, where managed holds it until it asks for
/// it as JSON.
pub unsafe fn CModel_FindModelSubKey(model: usize, name: usize) -> usize {
    let name = unsafe { read(name) };
    let Some(v) = file(model).and_then(|f| f.key_values.as_ref()).and_then(|kv| kv.get(&name)) else { return 0 };
    let p = v as *const Value as usize;
    KEY_VALUES.lock().unwrap().insert(p);
    p
}

/// The KeyValues3 handed to managed (a model file's, which live for good):
/// only these are read back.
static KEY_VALUES: Mutex<std::collections::BTreeSet<usize>> = Mutex::new(std::collections::BTreeSet::new());

pub unsafe fn EngineGlue_KeyValues3ToJson(kv: usize) -> usize {
    said(kv, |v| {
        let mut s = String::new();
        crate::assets::kv3text::json(v, &mut s);
        returned(s)
    }).unwrap_or(0)
}
/// A KeyValues3 handed to managed, if `kv` is one.
use crate::kv3tree as tree;
fn kv3(kv: usize) -> Option<&'static Value> {
    KEY_VALUES.lock().unwrap().contains(&kv).then(|| unsafe { &*(kv as *const Value) })
}

/// One of its members (or an element), handed to managed as one too.
fn handed(v: Option<&'static Value>) -> usize {
    let Some(v) = v else { return 0 };
    let p = v as *const Value as usize;
    KEY_VALUES.lock().unwrap().insert(p);
    p
}

/// What a KeyValues3 says, whether it's lent as it is or built (kv3tree.rs).
fn said<R>(kv: usize, f: impl FnOnce(&Value) -> R) -> Option<R> {
    match kv3(kv) { Some(v) => Some(f(v)), None => tree::get(kv).as_ref().map(f) }
}
fn member<R>(kv: usize, name: usize, f: impl FnOnce(&Value) -> Option<R>) -> Option<R> {
    let name = unsafe { read(name) };
    match kv3(kv) { Some(v) => v.get(&name).and_then(f), None => tree::get(tree::member(kv, &name)).as_ref().and_then(f) }
}

fn kv3_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => (*b as i32).to_string(),
        Value::Int(i) => i.to_string(),
        Value::UInt(u) => u.to_string(),
        Value::Double(d) => d.to_string(),
        Value::Array(a) => a.iter().map(kv3_text).collect::<Vec<_>>().join(" "),
        _ => String::new(),
    }
}

fn kv3_number(v: &Value) -> Option<f64> {
    match v {
        Value::Bool(b) => Some(*b as i32 as f64),
        Value::String(s) => s.trim().parse().ok(),
        v => v.as_f64(),
    }
}

/// Three numbers: an array of them, or a string of them ("1 2 3").
fn kv3_vector(v: &Value) -> Option<S_Vector3> {
    let f: Vec<f32> = match v {
        Value::String(s) => s.split_whitespace().filter_map(|x| x.parse().ok()).collect(),
        v => v.floats(),
    };
    (f.len() >= 3).then(|| phys::v3(rapier3d::math::Vector::new(f[0], f[1], f[2])))
}

pub unsafe fn KeyValues3_GetType(kv: usize) -> i64 {
    said(kv, |v| match v {
        Value::Null => 1,
        Value::Bool(_) => 2,
        Value::Int(_) => 3,
        Value::UInt(_) => 4,
        Value::Double(_) => 5,
        Value::String(_) => 6,
        Value::Blob(_) => 7,
        Value::Array(_) => 8,
        Value::Object(_) => 9,
    }).unwrap_or(0)
}
fn number(kv: usize) -> f64 { said(kv, kv3_number).flatten().unwrap_or(0.0) }
pub unsafe fn KeyValues3_IsArray(kv: usize) -> i32 { said(kv, |v| matches!(v, Value::Array(_))).unwrap_or(false) as i32 }
pub unsafe fn KeyValues3_IsTable(kv: usize) -> i32 { said(kv, |v| matches!(v, Value::Object(_))).unwrap_or(false) as i32 }
pub unsafe fn KeyValues3_GetValueBool(kv: usize) -> i32 { (number(kv) != 0.0) as i32 }
pub unsafe fn KeyValues3_GetValueInt(kv: usize) -> i32 { number(kv) as i32 }
pub unsafe fn KeyValues3_GetValueInt64(kv: usize) -> i64 { said(kv, |v| v.as_i64()).flatten().unwrap_or_else(|| number(kv) as i64) }
pub unsafe fn KeyValues3_GetValueUint64(kv: usize) -> u64 { said(kv, |v| v.as_i64()).flatten().map(|i| i as u64).unwrap_or_else(|| number(kv) as u64) }
pub unsafe fn KeyValues3_GetValueFloat(kv: usize) -> f32 { number(kv) as f32 }
pub unsafe fn KeyValues3_GetValueDouble(kv: usize) -> f64 { number(kv) }
pub unsafe fn KeyValues3_GetValueString(kv: usize) -> usize { returned(said(kv, kv3_text).unwrap_or_default()) }
pub unsafe fn KeyValues3_GetValueVector(kv: usize) -> S_Vector3 { said(kv, kv3_vector).flatten().unwrap_or(phys::v3(rapier3d::math::Vector::ZERO)) }
/// A member as text; missing, empty.
pub unsafe fn KeyValues3_GetMemberString(kv: usize, name: usize) -> usize { returned(member(kv, name, |v| Some(kv3_text(v))).unwrap_or_default()) }
pub unsafe fn KeyValues3_GetMemberInt(kv: usize, name: usize, default: i32) -> i32 { member(kv, name, kv3_number).map(|n| n as i32).unwrap_or(default) }
pub unsafe fn KeyValues3_GetMemberFloat(kv: usize, name: usize, default: f32) -> f32 { member(kv, name, kv3_number).map(|n| n as f32).unwrap_or(default) }
pub unsafe fn KeyValues3_GetMemberVector(kv: usize, name: usize, default: usize) -> S_Vector3 {
    member(kv, name, kv3_vector).unwrap_or_else(|| unsafe { std::ptr::read_unaligned(default as *const S_Vector3) })
}
pub unsafe fn KeyValues3_GetMemberCount(kv: usize) -> i32 {
    match kv3(kv) { Some(Value::Object(o)) => o.len() as i32, Some(_) => 0, None if unsafe { KeyValues3_IsTable(kv) } != 0 => tree::len(kv) as i32, None => 0 }
}
pub unsafe fn KeyValues3_GetMember(kv: usize, i: i32) -> usize {
    let Ok(i) = usize::try_from(i) else { return 0 };
    match kv3(kv) { Some(Value::Object(o)) => handed(o.get(i).map(|m| &m.1)), Some(_) => 0, None => tree::member_at(kv, i).map_or(0, |m| m.1) }
}
pub unsafe fn KeyValues3_GetMemberName(kv: usize, i: i32) -> usize {
    let Ok(i) = usize::try_from(i) else { return returned(String::new()) };
    returned(match kv3(kv) { Some(Value::Object(o)) => o.get(i).map(|m| m.0.clone()), Some(_) => None, None => tree::member_at(kv, i).map(|m| m.0) }.unwrap_or_default())
}
pub unsafe fn KeyValues3_FindMember(kv: usize, name: usize) -> usize {
    let name = unsafe { read(name) };
    match kv3(kv) { Some(v) => handed(v.get(&name)), None => tree::member(kv, &name) }
}
pub unsafe fn KeyValues3_GetArrayLength(kv: usize) -> i32 {
    match kv3(kv) { Some(Value::Array(a)) => a.len() as i32, Some(_) => 0, None if unsafe { KeyValues3_IsArray(kv) } != 0 => tree::len(kv) as i32, None => 0 }
}
pub unsafe fn KeyValues3_GetArrayElement(kv: usize, i: i32) -> usize {
    let Ok(i) = usize::try_from(i) else { return 0 };
    match kv3(kv) { Some(Value::Array(a)) => handed(a.get(i)), Some(_) => 0, None => tree::element(kv, i) }
}

// ---- built by managed

pub unsafe fn KeyValues3_Create() -> usize { tree::make(Value::Null) }
pub unsafe fn KeyValues3_DeleteThis(kv: usize) { tree::delete(kv) }
pub unsafe fn KeyValues3_CopyFrom(kv: usize, from: usize) { if let Some(v) = said(from, Value::clone) { tree::set(kv, v) } }
pub unsafe fn KeyValues3_SetValueBool(kv: usize, v: i32) { tree::set(kv, Value::Bool(v != 0)) }
pub unsafe fn KeyValues3_SetValueString(kv: usize, v: usize) { tree::set(kv, Value::String(unsafe { read(v) })) }
/// A resource's name: its text here (what's written doesn't say it's one).
pub unsafe fn KeyValues3_SetValueResourceString(kv: usize, v: usize) { tree::set(kv, Value::String(unsafe { read(v) })) }
pub unsafe fn KeyValues3_SetValueInt(kv: usize, v: i32) { tree::set(kv, Value::Int(v as i64)) }
pub unsafe fn KeyValues3_SetValueInt64(kv: usize, v: i64) { tree::set(kv, Value::Int(v)) }
pub unsafe fn KeyValues3_SetValueUint64(kv: usize, v: u64) { tree::set(kv, Value::UInt(v)) }
pub unsafe fn KeyValues3_SetValueFloat(kv: usize, v: f32) { tree::set(kv, Value::Double(v as f64)) }
pub unsafe fn KeyValues3_SetValueDouble(kv: usize, v: f64) { tree::set(kv, Value::Double(v)) }
pub unsafe fn KeyValues3_SetMemberString(kv: usize, name: usize, v: usize) { tree::set(tree::member_or_new(kv, &unsafe { read(name) }), Value::String(unsafe { read(v) })) }
pub unsafe fn KeyValues3_SetMemberInt(kv: usize, name: usize, v: i32) { tree::set(tree::member_or_new(kv, &unsafe { read(name) }), Value::Int(v as i64)) }
pub unsafe fn KeyValues3_SetMemberFloat(kv: usize, name: usize, v: f32) { tree::set(tree::member_or_new(kv, &unsafe { read(name) }), Value::Double(v as f64)) }
pub unsafe fn KeyValues3_SetToEmptyArray(kv: usize) { tree::set(kv, Value::Array(Vec::new())) }
pub unsafe fn KeyValues3_SetToEmptyTable(kv: usize) { tree::set(kv, Value::Object(Vec::new())) }
pub unsafe fn KeyValues3_ArrayAddToTail(kv: usize) -> usize { tree::push(kv) }
pub unsafe fn KeyValues3_ArrayRemoveMultiple(kv: usize, from: i32, count: i32) { tree::remove(kv, from.max(0) as usize, count.max(0) as usize) }
pub unsafe fn KeyValues3_FindOrCreateMember(kv: usize, name: usize) -> usize { tree::member_or_new(kv, &unsafe { read(name) }) }

/// Bytes lent to managed, which copies them before it asks for others.
fn returned_bytes(b: Vec<u8>) -> Data {
    thread_local! {
        static LAST: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    LAST.with(|l| {
        *l.borrow_mut() = b;
        let l = l.borrow();
        crate::trace::data(l.as_ptr() as usize, l.len())
    })
}
fn returned_kv3(v: &Value) -> Data {
    returned_bytes(crate::assets::kv3::write(v).unwrap_or_else(|| { crate::trace::note("kv3: a tree with a blob in it isn't written"); Vec::new() }))
}

pub unsafe fn KeyValues3_Save(kv: usize) -> Data { said(kv, returned_kv3).unwrap_or_else(|| returned_bytes(Vec::new())) }
/// A block of binary KV3; null if it can't be read.
pub unsafe fn RsrcRdrGl_LoadKV3(data: usize, size: i32) -> usize {
    if data == 0 || size <= 0 { return 0; }
    match crate::assets::kv3::read(unsafe { std::slice::from_raw_parts(data as *const u8, size as usize) }) { Ok(v) => tree::make(v), Err(_) => 0 }
}
/// KV3 text; null if it isn't.
pub unsafe fn EngineGlue_LoadKeyValues3(text: usize) -> usize {
    crate::assets::kv3text::read(&unsafe { read(text) }).map(tree::make).unwrap_or(0)
}

/// A mesh of a model as its MDAT block says it: what it draws, and where its
/// attachments and bones are. One built at runtime is as its mesh is now.
pub unsafe fn MeshGlue_SerializeMeshData(model: usize, mesh: i32) -> Data {
    returned_kv3(&models::mesh_data(model, mesh.max(0) as usize).unwrap_or(Value::Null))
}
/// A model's DATA block: its meshes' masks, its groups and its skeleton.
pub unsafe fn MeshGlue_SerializeModelData(model: usize) -> Data {
    returned_kv3(&models::model_data(model).unwrap_or(Value::Null))
}

/// The graph a model names in its key values (`anim_graph_resource`).
pub unsafe fn CModel_GetAnimationGraph(model: usize) -> usize { file(model).map(crate::animgraph::of_model).unwrap_or(0) }
pub unsafe fn CModel_MeshTrace(_model: usize, _input: usize, _output: usize) -> i32 { 0 }

// bones

pub unsafe fn CModel_NumBones(model: usize) -> i32 { file(model).map(|f| f.bones.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_FindBoneIndex(model: usize, name: usize) -> i32 {
    let Some(f) = file(model) else { return -1 };
    let name = unsafe { read(name) };
    let i = f.bone(&name);
    if i < 0 && !f.bones.is_empty() { crate::trace::asked(&models::name_of(model).unwrap_or_default(), "bone", &name); }
    i
}
pub unsafe fn CModel_boneName(model: usize, i: i32) -> usize {
    file(model).and_then(|f| at(&f.bones, i)).map(|b| ptr(&b.name)).unwrap_or(ptr(c""))
}
pub unsafe fn CModel_boneParent(model: usize, i: i32) -> i32 { file(model).and_then(|f| at(&f.bones, i)).map(|b| b.parent).unwrap_or(-1) }
pub unsafe fn CModel_boneFlags(model: usize, i: i32) -> i64 { file(model).and_then(|f| at(&f.bones, i)).map(|b| b.flags).unwrap_or(0) }
/// A bone in bind pose, in the model's space.
pub unsafe fn CModel_GetBoneTransform(model: usize, i: i32) -> S_Transform {
    file(model).and_then(|f| at(&f.bones, i)).map(|b| Xf::of(b.model).managed()).unwrap_or(Xf::IDENTITY.managed())
}
pub unsafe fn CModel_bonePosParentSpace(model: usize, i: i32) -> S_Vector3 {
    phys::v3(file(model).and_then(|f| at(&f.bones, i)).map(|b| b.pos).unwrap_or_default())
}
pub unsafe fn CModel_boneRotParentSpace(model: usize, i: i32) -> S_Rotation {
    phys::rot(file(model).and_then(|f| at(&f.bones, i)).map(|b| b.rot).unwrap_or(rapier3d::math::Rotation::IDENTITY))
}
pub unsafe fn CModel_HasSkinnedMeshes(model: usize) -> i32 { file(model).is_some_and(|f| !f.bones.is_empty()) as i32 }
pub unsafe fn CModel_HasAnimationDrivenFlexes(_model: usize) -> i32 { 0 }
pub unsafe fn CModel_NumFlexControllers(_model: usize) -> i32 { 0 }
pub unsafe fn CModel_GetVisemeIndex(_model: usize, _viseme: usize) -> i32 { -1 }

// sequences and animations: their names

pub unsafe fn CModel_GetNumAnim(model: usize) -> i32 { file(model).map(|f| f.animations.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetAnimationName(model: usize, i: i32) -> usize {
    file(model).and_then(|f| at(&f.animations, i)).map(|a| ptr(a)).unwrap_or(ptr(c""))
}
pub unsafe fn CModel_GetSequenceNames(model: usize, names: usize) {
    let Some(f) = file(model) else { return };
    if let Some((_, v)) = STRINGS.lock().unwrap().iter_mut().find(|(p, _)| *p == names) {
        v.extend(f.sequences.iter().cloned());
    }
}

// CUtlVector<CUtlString>: a list of names managed asks native to fill

static STRINGS: Mutex<Vec<(usize, Vec<CString>)>> = Mutex::new(Vec::new());

pub unsafe fn CtlVctrCtlStrng_Create(_grow: i32, _capacity: i32) -> usize {
    let p = crate::handles::object();
    STRINGS.lock().unwrap().push((p, Vec::new()));
    p
}
pub unsafe fn CtlVctrCtlStrng_DeleteThis(v: usize) { STRINGS.lock().unwrap().retain(|(p, _)| *p != v) }
pub unsafe fn CtlVctrCtlStrng_Count(v: usize) -> i32 {
    STRINGS.lock().unwrap().iter().find(|(p, _)| *p == v).map(|(_, x)| x.len() as i32).unwrap_or(0)
}
pub unsafe fn CtlVctrCtlStrng_SetCount(v: usize, n: i32) {
    if let Some((_, x)) = STRINGS.lock().unwrap().iter_mut().find(|(p, _)| *p == v) { x.resize(n.max(0) as usize, CString::default()); }
}
pub unsafe fn CtlVctrCtlStrng_Element(v: usize, i: i32) -> usize {
    let all = STRINGS.lock().unwrap();
    // the list's own string, alive until managed deletes the list
    all.iter().find(|(p, _)| *p == v).and_then(|(_, x)| at(x, i)).map(|s| ptr(s)).unwrap_or(ptr(c""))
}

// meshes, their LODs and the groups that switch them

pub unsafe fn CModel_GetNumMeshes(model: usize) -> i32 { file(model).map(|f| f.meshes.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_HasSceneObjects(model: usize) -> i32 { file(model).is_some_and(|f| f.meshes.iter().any(|m| !m.objects.is_empty())) as i32 }
pub unsafe fn CModel_GetMeshName(model: usize, mesh: i32) -> usize {
    file(model).and_then(|f| at(&f.meshes, mesh)).map(|m| ptr(&m.name)).unwrap_or(ptr(c""))
}
pub unsafe fn CModel_GetNumSceneObjects(model: usize, mesh: i32) -> i32 {
    file(model).and_then(|f| at(&f.meshes, mesh)).map(|m| m.objects.len() as i32).unwrap_or(0)
}
pub unsafe fn CModel_GetNumDrawCalls(model: usize, mesh: i32, object: i32) -> i32 {
    file(model).and_then(|f| at(&f.meshes, mesh)).and_then(|m| at(&m.objects, object)).map(|o| o.draws.len() as i32).unwrap_or(0)
}
// A model's materials, as managed indexes them (Model.Materials,
// ModelRenderer.Materials): its first material group's, in order, each
// the material object of that name (camera::material: found or made by
// name, as Material.Load's). A model with no groups has its draw calls'
// materials, each once, in the order its meshes draw them.

/// The model's materials, in managed's order: material objects.
fn model_materials(f: &ModelFile) -> Vec<usize> {
    if let Some(first) = f.group_materials.first().filter(|g| !g.is_empty()) { return first.iter().map(|n| material_named(n)).collect(); }
    let mut out: Vec<usize> = Vec::new();
    for d in f.meshes.iter().flat_map(|m| &m.objects).flat_map(|o| &o.draws) {
        let m = draw_material(d);
        if m != 0 && !out.contains(&m) { out.push(m); }
    }
    out
}
fn material_named(name: &str) -> usize { if name.is_empty() { 0 } else { crate::camera::material(name) } }
/// A draw call's material: the object it was given, else the one its name finds.
fn draw_material(d: &crate::assets::model::DrawCall) -> usize { if d.material_object != 0 { d.material_object } else { material_named(&d.material) } }
pub unsafe fn CModel_GetMaterial(model: usize, mesh: i32, object: i32, draw: i32) -> usize {
    file(model).and_then(|f| at(&f.meshes, mesh).and_then(|m| at(&m.objects, object)).and_then(|o| at(&o.draws, draw)).map(draw_material)).unwrap_or(0)
}
/// A mesh's draw call, counted across its scene objects.
pub unsafe fn CModel_GetDrawCallMaterial(model: usize, mesh: i32, draw: i32) -> usize {
    file(model).and_then(|f| at(&f.meshes, mesh).and_then(|m| m.objects.iter().flat_map(|o| &o.draws).nth(draw.max(0) as usize)).map(draw_material)).unwrap_or(0)
}
pub unsafe fn CModel_GetMaterialIndexCount(model: usize) -> i32 { file(model).map(|f| model_materials(f).len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetMaterialByIndex(model: usize, i: i32) -> usize {
    file(model).and_then(|f| model_materials(f).get(i.max(0) as usize).copied()).unwrap_or(0)
}
pub unsafe fn CModel_GetMaterialInGroup(model: usize, group: i32, i: i32) -> usize {
    file(model).and_then(|f| at(&f.group_materials, group).and_then(|g| g.get(i.max(0) as usize)).map(|n| material_named(n))).unwrap_or(0)
}
pub unsafe fn CModel_GetNumMaterialsInGroup(model: usize, group: i32) -> i32 {
    file(model).and_then(|f| at(&f.group_materials, group).map(|g| g.len() as i32)).unwrap_or(0)
}
pub unsafe fn CModel_GetNumMaterialGroups(model: usize) -> i32 { file(model).map(|f| f.material_groups.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetMaterialGroupName(model: usize, i: i32) -> usize {
    file(model).and_then(|f| at(&f.material_groups, i)).map(|g| ptr(g)).unwrap_or(ptr(c""))
}
pub unsafe fn CModel_GetMaterialGroupIndex(model: usize, token: S_Sandbox_StringToken) -> i32 {
    file(model).and_then(|f| f.material_groups.iter().position(|g| crate::handles::murmur2(&g.to_string_lossy()) == token.f_Value)).map(|i| i as i32).unwrap_or(-1)
}
pub unsafe fn CModel_GetTotalMeshCounts(model: usize, vertices: usize, triangles: usize, draws: usize) {
    let (v, t, d) = file(model).map(|f| f.meshes.iter().map(|m| m.counts()).fold((0, 0, 0), |a, c| (a.0 + c.0, a.1 + c.1, a.2 + c.2))).unwrap_or_default();
    unsafe { out(vertices, v); out(triangles, t); out(draws, d); }
}
pub unsafe fn CModel_GetMeshInfo(model: usize, mesh: i32, vertices: usize, triangles: usize, draws: usize, lod_mask: usize, translucency: usize, min: usize, max: usize) {
    let f = file(model);
    let m = f.and_then(|f| at(&f.meshes, mesh));
    let (v, t, d) = m.map(|m| m.counts()).unwrap_or_default();
    let (lo, hi) = m.and_then(|m| m.bounds()).unwrap_or_default();
    let lod = f.and_then(|f| at(&f.lod_masks, mesh)).copied().unwrap_or(0) as i32;
    unsafe { out(vertices, v); out(triangles, t); out(draws, d); out(lod_mask, lod); out(translucency, 0i32); out(min, phys::v3(lo)); out(max, phys::v3(hi)); }
}
/// A draw call by its index across the mesh's scene objects.
pub unsafe fn CModel_GetDrawCallInfo(model: usize, mesh: i32, draw: i32, vertices: usize, indices: usize, primitive: usize, uv_density: usize, instances: usize, alpha: usize, start: usize, base: usize) {
    let d = file(model).and_then(|f| at(&f.meshes, mesh)).and_then(|m| m.objects.iter().flat_map(|o| &o.draws).nth(draw.max(0) as usize));
    unsafe {
        out(vertices, d.map(|d| d.vertices).unwrap_or(0));
        out(indices, d.map(|d| d.indices).unwrap_or(0));
        out(primitive, d.map(|d| d.primitive).unwrap_or(0));
        out(uv_density, d.map(|d| d.uv_density).unwrap_or(0.0));
        out(instances, d.map(|d| d.instances).unwrap_or(0));
        out(alpha, 0i32);
        out(start, d.map(|d| d.start_index).unwrap_or(0));
        out(base, d.map(|d| d.base_vertex).unwrap_or(0));
    }
}
pub unsafe fn CModel_ComputeMaxLODLevelUsedByModel(model: usize) -> i32 {
    let all = file(model).map(|f| f.lod_masks.iter().fold(0u64, |a, m| a | m)).unwrap_or(0);
    if all == 0 { 0 } else { 63 - all.leading_zeros() as i32 }
}
pub unsafe fn CModel_LODLevelForScreenSize(_model: usize, _width: f32, _scale: f32) -> i32 { 0 }
pub unsafe fn CModel_GetLODSwitchDistanceCount(model: usize) -> i32 { file(model).map(|f| f.lod_switch.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetLODSwitchDistance(model: usize, i: i32) -> f32 { file(model).and_then(|f| at(&f.lod_switch, i)).copied().unwrap_or(0.0) }

pub unsafe fn CModel_GetMeshBounds(model: usize) -> S_BBox { bbox(file(model).and_then(ModelFile::render_bounds).unwrap_or_default()) }
pub unsafe fn CModel_GetModelRenderBounds(model: usize) -> S_BBox { unsafe { CModel_GetMeshBounds(model) } }
/// What the model's collision covers: its parts' shapes, each in its bone's bind pose.
pub unsafe fn CModel_GetPhysicsBounds(model: usize) -> S_BBox {
    let mut m = models::models();
    let physics = m.physics_of(model);
    let Some(b) = m.bodies(physics).cloned() else { return bbox(Default::default()) };
    let mut points = Vec::new();
    for &p in &b.parts {
        let Some(part) = m.part(p).cloned() else { continue };
        let pose = b.bones.iter().find(|(n, _)| *n == part.bone).map(|x| x.1).unwrap_or(part.bind_pose);
        for &s in &part.spheres { if let Some(Obj::Sphere(c, r)) = m.objs.get(&s) { points.extend([*c - rapier3d::math::Vector::splat(*r), *c + rapier3d::math::Vector::splat(*r)].map(|x| pose * x)); } }
        for &s in &part.capsules { if let Some(Obj::Capsule(a, c, r)) = m.objs.get(&s) { let r = rapier3d::math::Vector::splat(*r); points.extend([*a - r, *a + r, *c - r, *c + r].map(|x| pose * x)); } }
        for &h in &part.hulls { if let Some(h) = m.hull(h) { points.extend(h.points.iter().map(|&x| pose * x)); } }
        for &h in &part.meshes { if let Some(h) = m.mesh(h) { points.extend(h.vertices.iter().map(|&x| pose * x)); } }
    }
    if points.is_empty() { return bbox(Default::default()); }
    bbox(points.iter().fold((rapier3d::math::Vector::splat(f32::MAX), rapier3d::math::Vector::splat(f32::MIN)), |(lo, hi), &p| (lo.min(p), hi.max(p))))
}

// body groups: a group's choices are mesh groups (`<group>_@<n>`)

pub unsafe fn CModel_GetNumMeshGroups(model: usize) -> i32 { file(model).map(|f| f.mesh_groups.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetDefaultMeshGroupMask(model: usize) -> u64 { file(model).map(|f| f.default_mask).unwrap_or(0) }
pub unsafe fn CModel_GetMeshGroupMaskForMesh(model: usize, mesh: i32) -> u64 { file(model).and_then(|f| at(&f.mesh_group_masks, mesh)).copied().unwrap_or(0) }
pub unsafe fn CModel_GetNumBodyParts(model: usize) -> i32 { file(model).map(|f| f.body_parts.len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetBodyPartForName(model: usize, name: usize) -> i32 {
    let n = unsafe { read(name) };
    file(model).and_then(|f| f.body_parts.iter().position(|p| p.name.to_bytes().eq_ignore_ascii_case(n.as_bytes()))).map(|i| i as i32).unwrap_or(-1)
}
pub unsafe fn CModel_GetBodyPartName(model: usize, part: i32) -> usize {
    file(model).and_then(|f| at(&f.body_parts, part)).map(|p| ptr(&p.name)).unwrap_or(ptr(c""))
}
pub unsafe fn CModel_GetNumBodyPartMeshes(model: usize, part: i32) -> i32 {
    file(model).and_then(|f| at(&f.body_parts, part)).map(|p| p.choices.len() as i32).unwrap_or(0)
}
pub unsafe fn CModel_GetBodyPartMask(model: usize, part: i32) -> u64 {
    file(model).and_then(|f| at(&f.body_parts, part)).map(|p| p.choices.iter().fold(0, |a, c| a | c.1)).unwrap_or(0)
}
pub unsafe fn CModel_GetBodyPartMeshMask(model: usize, part: i32, choice: i32) -> u64 {
    file(model).and_then(|f| at(&f.body_parts, part)).and_then(|p| at(&p.choices, choice)).map(|c| c.1).unwrap_or(0)
}
pub unsafe fn CModel_GetBodyPartMeshName(model: usize, part: i32, choice: i32) -> usize {
    file(model).and_then(|f| at(&f.body_parts, part)).and_then(|p| at(&p.choices, choice)).map(|c| ptr(&c.0)).unwrap_or(ptr(c""))
}
/// The choice of a body group that a mesh group mask selects.
pub unsafe fn CModel_FindMeshIndexForMask(model: usize, part: i32, mask: u64) -> i32 {
    file(model).and_then(|f| at(&f.body_parts, part)).and_then(|p| p.choices.iter().position(|c| c.1 & mask != 0)).map(|i| i as i32).unwrap_or(-1)
}

// hitboxes (CHitBoxSet, CHitBox): the model's own, by their addresses

fn hitbox_set(p: usize) -> Option<&'static HitBoxSet> {
    match models::piece(p) { Some(Piece::HitBoxSet(s)) => Some(s), _ => None }
}
fn hitbox(p: usize) -> Option<&'static HitBox> {
    match models::piece(p) { Some(Piece::HitBox(h)) => Some(h), _ => None }
}

pub unsafe fn CModel_GetHitboxSetCount(model: usize, mesh: i32) -> i32 { file(model).map(|f| f.hitbox_sets(mesh).len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetHitboxSetByIndex(model: usize, i: i32, mesh: i32) -> usize {
    file(model).and_then(|f| at(f.hitbox_sets(mesh), i)).map(|s| s as *const HitBoxSet as usize).unwrap_or(0)
}
pub unsafe fn CModel_FindHitboxSetIndexByName(model: usize, name: usize, mesh: i32) -> i32 {
    let n = unsafe { read(name) };
    file(model).and_then(|f| f.hitbox_sets(mesh).iter().position(|s| s.name.to_bytes().eq_ignore_ascii_case(n.as_bytes()))).map(|i| i as i32).unwrap_or(-1)
}
pub unsafe fn CModel_FindHitboxSetByName(model: usize, name: usize, mesh: i32) -> usize {
    let i = unsafe { CModel_FindHitboxSetIndexByName(model, name, mesh) };
    unsafe { CModel_GetHitboxSetByIndex(model, i, mesh) }
}
pub unsafe fn CModel_GetBoneIndexForHitbox(model: usize, h: usize) -> i32 {
    match (file(model), hitbox(h)) {
        (Some(f), Some(h)) => f.bone(&h.bone.to_string_lossy()),
        _ => -1,
    }
}

pub unsafe fn CHitBoxSet_numhitboxes(set: usize) -> i32 { hitbox_set(set).map(|s| s.boxes.len() as i32).unwrap_or(0) }
pub unsafe fn CHitBoxSet_pHitbox(set: usize, i: i32) -> usize { hitbox_set(set).and_then(|s| at(&s.boxes, i)).map(|h| h as *const HitBox as usize).unwrap_or(0) }
pub unsafe fn Get__CHitBoxSet_m_name(set: usize) -> usize { hitbox_set(set).map(|s| ptr(&s.name)).unwrap_or(ptr(c"")) }
pub unsafe fn Get__CHitBoxSet_m_SourceFilename(set: usize) -> usize { hitbox_set(set).map(|s| ptr(&s.source)).unwrap_or(ptr(c"")) }

pub unsafe fn CHitBox_GetTag(h: usize, i: i32) -> usize { hitbox(h).and_then(|h| at(&h.tags, i)).map(|t| ptr(t)).unwrap_or(ptr(c"")) }
pub unsafe fn Get__CHitBox_m_vMinBounds(h: usize) -> S_Vector3 { phys::v3(hitbox(h).map(|h| h.min).unwrap_or_default()) }
pub unsafe fn Get__CHitBox_m_vMaxBounds(h: usize) -> S_Vector3 { phys::v3(hitbox(h).map(|h| h.max).unwrap_or_default()) }
pub unsafe fn Get__CHitBox_m_name(h: usize) -> usize { hitbox(h).map(|h| ptr(&h.name)).unwrap_or(ptr(c"")) }
pub unsafe fn Get__CHitBox_m_sSurfaceProperty(h: usize) -> usize { hitbox(h).map(|h| ptr(&h.surface)).unwrap_or(ptr(c"")) }
pub unsafe fn Get__CHitBox_m_sBoneName(h: usize) -> usize { hitbox(h).map(|h| ptr(&h.bone)).unwrap_or(ptr(c"")) }
pub unsafe fn Get__CHitBox_m_flShapeRadius(h: usize) -> f32 { hitbox(h).map(|h| h.radius).unwrap_or(0.0) }
pub unsafe fn Get__CHitBox_m_nBoneNameHash(h: usize) -> u32 { hitbox(h).map(|h| h.bone_hash).unwrap_or(0) }
pub unsafe fn Get__CHitBox_m_cRenderColor(h: usize) -> S_Color32 {
    let [r, g, b, a] = hitbox(h).map(|h| h.color).unwrap_or_default();
    S_Color32 { f_r: r, f_g: g, f_b: b, f_a: a }
}
pub unsafe fn Get__CHitBox_m_nHitBoxIndex(h: usize) -> u16 { hitbox(h).map(|h| h.index).unwrap_or(0) }
pub unsafe fn Get__CHitBox_m_nShapeType(h: usize) -> u8 { hitbox(h).map(|h| h.shape).unwrap_or(0) }
pub unsafe fn Get__CHitBox_m_bTranslationOnly(h: usize) -> i32 { hitbox(h).is_some_and(|h| h.translation_only) as i32 }
pub unsafe fn Get__CHitBox_m_bVisible(h: usize) -> i32 { hitbox(h).is_some_and(|h| h.visible) as i32 }
pub unsafe fn Get__CHitBox_m_bForcedTransform(_h: usize) -> i32 { 0 }
pub unsafe fn Get__CHitBox_m_bSelected(_h: usize) -> i32 { 0 }

// attachments (CAttachment)

fn attachment(p: usize) -> Option<&'static crate::assets::model::Attachment> {
    match models::piece(p) { Some(Piece::Attachment(a)) => Some(a), _ => None }
}

pub unsafe fn CModel_GetNumAttachments(model: usize) -> i32 { file(model).map(|f| f.attachments().len() as i32).unwrap_or(0) }
pub unsafe fn CModel_GetAttachment(model: usize, i: i32) -> usize {
    file(model).and_then(|f| at(f.attachments(), i)).map(|a| a as *const _ as usize).unwrap_or(0)
}
pub unsafe fn CModel_GetAttachmentNameFromIndex(model: usize, i: i32) -> usize {
    file(model).and_then(|f| at(f.attachments(), i)).map(|a| ptr(&a.name)).unwrap_or(ptr(c""))
}
/// An attachment by its name's token, in the model's space, its bones in bind pose.
pub unsafe fn CModel_GetAttachmentTransform(model: usize, name: S_Sandbox_StringToken, tx: usize) -> i32 {
    let Some(f) = file(model) else { return 0 };
    let Some(a) = f.attachments().iter().find(|a| crate::handles::murmur2(&a.name.to_string_lossy()) == name.f_Value) else { return 0 };
    unsafe { out(tx, Xf::of(f.attachment_pose(a)).managed()) };
    1
}
pub unsafe fn Get__CAttachment_m_name(a: usize) -> usize { attachment(a).map(|a| ptr(&a.name)).unwrap_or(ptr(c"")) }
pub unsafe fn Get__CAttachment_m_nInfluences(a: usize) -> u8 { attachment(a).map(|a| a.influences.len() as u8).unwrap_or(0) }
pub unsafe fn Get__CAttachment_m_bIgnoreRotation(a: usize) -> i32 { attachment(a).is_some_and(|a| a.ignore_rotation) as i32 }
pub unsafe fn CAttachment_GetInfluenceName(a: usize, i: i32) -> usize {
    attachment(a).and_then(|a| at(&a.influences, i)).map(|x| ptr(&x.0)).unwrap_or(ptr(c""))
}
pub unsafe fn CAttachment_GetInfluenceOffset(a: usize, i: i32) -> S_Vector3 { phys::v3(attachment(a).and_then(|a| at(&a.influences, i)).map(|x| x.1).unwrap_or_default()) }
pub unsafe fn CAttachment_GetInfluenceRotation(a: usize, i: i32) -> S_Rotation {
    phys::rot(attachment(a).and_then(|a| at(&a.influences, i)).map(|x| x.2).unwrap_or(rapier3d::math::Rotation::IDENTITY))
}

// ---- models in the scene (SceneModel, CSceneAnimatableObject): their
// bones, animation.rs. Every model scene object is one.


// ---- tags: each scene object's (StringToken values), which a camera's
// render and exclude tags choose by (camera.rs). Each class has its own copy of the slots.



// what an object shows of its model: body groups (as mesh groups) and its skin

// ---- materials: one object per name, which remembers it (a client's
// renderer reads the file by it: camera.rs)

pub unsafe fn Glue_Resources_GetMaterial(path: usize, _guid: crate::slots::S_System_Guid) -> usize {
    crate::camera::material(&unsafe { read(path) })
}
pub unsafe fn IMaterial2_GetName(m: usize) -> usize { crate::camera::material_name_ptr(m) }
/// A material made from a shader (Material.FromShader, a compute shader's).
pub unsafe fn g_pMtrlSystm2_CreateRawMaterial(name: usize, shader: usize, _anonymous: i32) -> usize {
    let (name, shader) = unsafe { (read(name), read(shader)) };
    let m = crate::camera::material(&name);
    crate::camera::set_material_shader(m, &shader);
    m
}
/// A material copied (Material.CreateCopy: a line's default material).
pub unsafe fn g_pMtrlSystm2_CreateProceduralMaterialCopy(src: usize, _flags: i32, _anonymous: i32) -> usize { crate::camera::copy_material(src) }
/// A number, a vector or a colour set on a material by its parameter's name
/// (Material.Set: managed sends each as four floats), and read back.
pub unsafe fn IMaterial2_Set_1(m: usize, name: usize, v: usize) {
    if v == 0 { return; }
    let q = unsafe { core::ptr::read_unaligned(v as *const S_Vector4) }.f__vec;
    crate::camera::set_material_value(m, &unsafe { read(name) }, [q.f_X, q.f_Y, q.f_Z, q.f_W]);
}
pub unsafe fn IMaterial2_GetVector4(m: usize, name: usize) -> S_Vector4 {
    let [x, y, z, w] = crate::camera::material_value(m, &unsafe { read(name) }).unwrap_or_default();
    S_Vector4 { f__vec: crate::slots::S_System_Numerics_Vector4 { f_X: x, f_Y: y, f_Z: z, f_W: w } }
}
/// A texture: one object per name, which remembers it (a light probe
/// volume's are read by it).
pub unsafe fn Glue_Resources_GetTexture(path: usize, _guid: crate::slots::S_System_Guid) -> usize {
    crate::camera::texture(&unsafe { read(path) })
}
/// A material's string by name: its shader (`shader`, as its file says:
/// a sky is only a sky if it's a sky shader's), else the default.
pub unsafe fn IMaterial2_GetString(m: usize, name: usize, default: usize) -> usize {
    match unsafe { read(name) }.as_str() {
        "shader" => match crate::camera::material_shader(m) {
            Some(s) => returned(s),
            None => returned(unsafe { read(default) }),
        },
        _ => returned(unsafe { read(default) }),
    }
}

// ---- the sky and the sun (camera.rs draws them)

/// A directional light (a map's sun): which way it shines from, remembered.
pub unsafe fn g_pSceneSystem_CreateDirectionalLight(world: usize, direction: usize) -> i32 {
    let obj = crate::handles::object();
    crate::camera::add_sun(obj, unsafe { std::ptr::read_unaligned(direction as *const S_Vector3) });
    crate::handles::register(obj, "SceneLightObject", &[world])
}

/// Which of the lights a map's lightmaps name this one is, and how its
/// colour scales there (managed's map loader gives a map's lights theirs).
pub unsafe fn CScnLghtbjct_SetBakeLightIndex(light: usize, index: i32) { crate::camera::set_bake_index(light, index) }

/// A light probe volume's textures (managed's SceneLightProbe sets them
/// from the map's entity): its probes, the lights they name and how much
/// of each reaches them.
pub unsafe fn Set__CScnLghtPrbVlmbj_m_hLightProbeTexture(v: usize, t: usize) { crate::camera::set_probe_texture(v, 0, t) }
pub unsafe fn Set__CScnLghtPrbVlmbj_m_hLightProbeDirectLightIndicesTexture(v: usize, t: usize) { crate::camera::set_probe_texture(v, 1, t) }
pub unsafe fn Set__CScnLghtPrbVlmbj_m_hLightProbeDirectLightScalarsTexture(v: usize, t: usize) { crate::camera::set_probe_texture(v, 2, t) }

// ---- cameras: what managed asks to see (camera.rs)

/// The camera's view drawn into managed's bitmap (RGBA, four bytes a pixel).
pub unsafe fn CCameraRenderer_RenderToBitmap(camera: usize, pixels: usize, width: i32, height: i32, bpp: i32) {
    crate::camera::to_bitmap(camera, pixels, width, height, bpp)
}



// ---- AnimGraph 2 (anim2/): resources, builders, and a graph running on a model

use crate::anim2::{self, builder, def::Kind as Holds, run::{Aim, Val as Told}, Res, What};

fn returned_text(s: &str) -> Data { returned_bytes(s.as_bytes().to_vec()) }
/// A GUID as text; none, if it's all zeroes.
fn guid_text(g: S_System_Guid) -> String {
    if (g.f__a, g.f__b, g.f__c, g.f__d, g.f__k) == (0, 0, 0, 0, 0) { return String::new(); }
    format!("{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}", g.f__a, g.f__b, g.f__c, g.f__d, g.f__e, g.f__f, g.f__g, g.f__h, g.f__i, g.f__j, g.f__k)
}

pub unsafe fn EngineGlue_JsonToKeyValues3(json: usize) -> usize {
    match serde_json::from_str::<serde_json::Value>(&unsafe { read(json) }) { Ok(v) => tree::make(anim2::from_json(&v)), Err(_) => 0 }
}
/// Made by managed, not loaded by a name.
pub unsafe fn Glue_Resources_IsAnonymousResource(p: usize) -> i32 { anim2::is_built(p) as i32 }
pub unsafe fn Glue_Resources_GetAnimSkeleton(name: usize, _: S_System_Guid) -> usize { anim2::load(&unsafe { read(name) }, What::Skeleton) }
pub unsafe fn Glue_Resources_GetAnimClip(name: usize, _: S_System_Guid) -> usize { anim2::load(&unsafe { read(name) }, What::Clip) }
pub unsafe fn Glue_Resources_GetAnimGraph2(name: usize, _: S_System_Guid) -> usize { anim2::load(&unsafe { read(name) }, What::Graph) }
fn made_graph(name: &str, g: Result<anim2::run::Loaded, String>) -> usize {
    match g { Ok(g) => anim2::made(name, Res::Graph(std::sync::Arc::new(g))), Err(e) => { crate::trace::note(&format!("animation: {name}: {e}")); 0 } }
}
pub unsafe fn Glue_Resources_CreateCompiledAnimGraph2(name: usize, data: Data) -> usize {
    let name = unsafe { read(name) };
    let (at, n) = (data.f_data, data.f_byteLength);
    if at == 0 || n <= 0 { return 0; }
    let read = crate::assets::kv3::read(unsafe { std::slice::from_raw_parts(at as *const u8, n as usize) }).map_err(|e| format!("{e:?}"));
    made_graph(&name, read.and_then(|v| anim2::compiled(&name, &v)))
}
pub unsafe fn Glue_Resources_CreateBuiltAnimGraph2(name: usize, b: usize, root: i32) -> usize {
    let name = unsafe { read(name) };
    let Some(v) = builder::compile(b, root, "", "Default") else { return 0 };
    let Some((rig, clips, graphs)) = builder::with(b, |g| (g.rig.clone(), g.clips.clone(), g.graphs.clone())) else { return 0 };
    let g = anim2::linked(&name, &v, rig, &clips, &graphs);
    if let Err(e) = &g { let e = e.clone(); builder::with(b, |g| g.error = e); }
    made_graph(&name, g)
}

pub unsafe fn CGraphBuilder_Create() -> usize { builder::create() }
pub unsafe fn CGraphBuilder_DeleteThis(b: usize) { builder::delete(b) }
pub unsafe fn CGraphBuilder_GetErrorString(b: usize) -> Data { returned_text(&builder::with(b, |g| g.error.clone()).unwrap_or_default()) }
pub unsafe fn CGraphBuilder_Compile(b: usize, root: i32, model: usize, variation: usize) -> Data {
    let Some(v) = builder::compile(b, root, &unsafe { read(model) }, &unsafe { read(variation) }) else { return returned_bytes(Vec::new()) };
    // one that wouldn't run isn't compiled
    if let Err(e) = anim2::def::Graph::read("", &v) { builder::with(b, |g| g.error = e); return returned_bytes(Vec::new()); }
    returned_kv3(&v)
}
pub unsafe fn CGraphBuilder_AddAnimation(b: usize, path: usize, guid: S_System_Guid) -> i32 { let p = unsafe { read(path) }; builder::with(b, |g| g.add_animation(&p, &guid_text(guid))).unwrap_or(-1) }
pub unsafe fn CGraphBuilder_AddReferencedGraph(b: usize, path: usize, guid: S_System_Guid, variation: usize) -> i32 { let (p, v) = unsafe { (read(path), read(variation)) }; builder::with(b, |g| g.add_graph(&p, &guid_text(guid), &v)).unwrap_or(-1) }
pub unsafe fn CGraphBuilder_InternID(b: usize, name: usize) -> u32 { let n = unsafe { read(name) }; builder::with(b, |g| g.intern(&n)).unwrap_or(0) }
pub unsafe fn CGraphBuilder_SetSkeleton(b: usize, path: usize, guid: S_System_Guid) { let p = unsafe { read(path) }; builder::with(b, |g| g.set_skeleton(&p, &guid_text(guid))); }
pub unsafe fn CGraphBuilder_SetSkeletonResource(b: usize, s: usize) { let s = anim2::skeleton(s); builder::with(b, |g| g.rig = s); }
fn into_slot<T: Clone>(v: &mut Vec<Option<T>>, i: i32, t: Option<T>) { if let Ok(i) = usize::try_from(i) { if v.len() <= i { v.resize(i + 1, None); } v[i] = t; } }
pub unsafe fn CGraphBuilder_SetAnimationResource(b: usize, i: i32, c: usize) { let c = anim2::clip(c); builder::with(b, |g| into_slot(&mut g.clips, i, c)); }
pub unsafe fn CGraphBuilder_SetReferencedGraphResource(b: usize, i: i32, r: usize) { let r = anim2::graph(r); builder::with(b, |g| into_slot(&mut g.graphs, i, r)); }
pub unsafe fn CGraphBuilder_AddPersistentNode(b: usize, i: i32) { builder::with(b, |g| g.persistent.push(i)); }
pub unsafe fn CGraphBuilder_AddControlParameter(b: usize, name: usize) { let n = unsafe { read(name) }; builder::with(b, |g| { g.intern(&n); g.parameters.push(n) }); }
pub unsafe fn CGraphBuilder_AddParameterDescription(b: usize, name: usize, kind: i64, min: f32, max: f32) { let n = unsafe { read(name) }; builder::with(b, |g| g.described.push((n, kind, min, max, Vec::new()))); }
pub unsafe fn CGraphBuilder_AddParameterOption(b: usize, option: usize) { let o = unsafe { read(option) }; builder::with(b, |g| if let Some(d) = g.described.last_mut() { d.4.push(o) }); }
pub unsafe fn CGraphBuilder_AddVirtualParameter(b: usize, name: usize, i: i32) { let n = unsafe { read(name) }; builder::with(b, |g| { g.intern(&n); g.virtuals.push((n, i)) }); }
pub unsafe fn CGraphBuilder_AddExternalGraphSlot(b: usize, name: usize, i: i32) { let n = unsafe { read(name) }; builder::with(b, |g| g.graph_slots.push((n, i))); }
pub unsafe fn CGraphBuilder_AddExternalPoseSlot(b: usize, name: usize, i: i32) { let n = unsafe { read(name) }; builder::with(b, |g| g.pose_slots.push((n, i))); }
/// A float onto a node's list of them.
pub unsafe fn CtlVctrflt_Add(list: usize, v: f32) { if builder::is_part(list) { builder::push(list, v) } }

/// Transforms as managed has them, their scale as it is (0 adds none).
unsafe fn transforms(at: usize, n: i32) -> Vec<Xf> {
    (0..n.max(0) as usize).map(|i| {
        let t = unsafe { core::ptr::read_unaligned((at as *const S_Transform).add(i)) };
        Xf { scale: crate::physics::vec(t.f_Scale), ..Xf::from_managed(&t) }
    }).collect()
}
unsafe fn floats_at(at: usize, n: i32) -> Vec<f32> { (0..n.max(0) as usize).map(|i| unsafe { core::ptr::read_unaligned((at as *const f32).add(i)) }).collect() }

pub unsafe fn CnmSkltnBldr_Create() -> usize { builder::SKELETONS.add(Default::default()) }
pub unsafe fn CnmSkltnBldr_DeleteThis(b: usize) { builder::SKELETONS.take(b); }
pub unsafe fn CnmSkltnBldr_AddBone(b: usize, name: usize, parent: i32, at: usize) {
    let bone = unsafe { (read(name), parent, transforms(at, 1)[0]) };
    builder::SKELETONS.with(b, |s| s.bones.push(bone));
}
pub unsafe fn CnmSkltnBldr_AddFloatChannelSet(b: usize, name: usize) -> i32 { let n = unsafe { read(name) }; builder::SKELETONS.with(b, |s| { s.sets.push(n); s.sets.len() as i32 - 1 }).unwrap_or(-1) }
pub unsafe fn CnmSkltnBldr_AddFloatChannel(b: usize, set: i32, name: usize) -> i32 { let n = unsafe { read(name) }; builder::SKELETONS.with(b, |s| { let ok = set >= 0 && (set as usize) < s.sets.len(); if ok { s.channels.push((set as usize, n)); } ok as i32 }).unwrap_or(0) }
pub unsafe fn CnmSkltnBldr_AddBoneMask(b: usize, name: usize, weights: usize, n: i32, others: f32) -> i32 { let m = unsafe { (read(name), floats_at(weights, n), others) }; builder::SKELETONS.with(b, |s| s.masks.push(m)).is_some() as i32 }
pub unsafe fn CnmSkltnBldr_CreateResource(b: usize, name: usize, low: i32, prop: i32, compiled: usize) -> usize {
    let name = unsafe { read(name) };
    let s = if compiled != 0 { said(compiled, |v| anim2::res::Skeleton::read(&name, v)).flatten() } else { builder::SKELETONS.with(b, |s| s.finish(&name, low, prop != 0)).flatten() };
    s.map_or(0, |s| anim2::made(&name, Res::Skeleton(std::sync::Arc::new(s))))
}

pub unsafe fn CAnimClipBuilder_Create(s: usize) -> usize { builder::CLIPS.add(builder::Frames { rig: anim2::skeleton(s), ..Default::default() }) }
pub unsafe fn CAnimClipBuilder_DeleteThis(b: usize) { builder::CLIPS.take(b); }
pub unsafe fn CAnimClipBuilder_AddFrame(b: usize, bones: usize, n: i32, root: usize) -> i32 {
    let (bones, root) = unsafe { (transforms(bones, n), transforms(root, 1)[0]) };
    builder::CLIPS.with(b, |c| { let ok = c.rig.as_ref().is_some_and(|r| r.bones.len() == bones.len()); if ok { c.bones.push(bones); c.root.push(root); } ok as i32 }).unwrap_or(0)
}
pub unsafe fn CAnimClipBuilder_AddFloatChannelTrack(b: usize, set: usize, channel: usize, values: usize, n: i32) -> i32 {
    let (set, channel, v) = unsafe { (crate::string_token(&read(set)), crate::string_token(&read(channel)), floats_at(values, n)) };
    builder::CLIPS.with(b, |c| { let k = c.rig.as_ref().and_then(|r| r.channel(set, channel)).filter(|_| v.len() == c.bones.len()); if let Some(k) = k { c.channels.push((k, v)); } k.is_some() as i32 }).unwrap_or(0)
}
pub unsafe fn CAnimClipBuilder_AddSyncEvent(b: usize, time: f32, name: usize) { let id = anim2::res::id_of(&unsafe { read(name) }); builder::CLIPS.with(b, |c| c.sync.push((id, time))); }
pub unsafe fn CAnimClipBuilder_AddManagedEvent(b: usize, time: f32, duration: f32, kind: usize, json: usize) {
    let data = Value::Object(vec![("Type".into(), Value::String(unsafe { read(kind) })), ("Data".into(), Value::String(unsafe { read(json) }))]);
    builder::CLIPS.with(b, |c| c.events.push(anim2::res::ClipEvent { start: time, duration, name: c"AE_MANAGED_EVENT".into(), data }));
}
pub unsafe fn CAnimClipBuilder_CreateResource(b: usize, name: usize, skeleton: usize, fps: f32, additive: i32, hold: i32, compiled: usize) -> usize {
    let (name, skeleton) = unsafe { (read(name), read(skeleton)) };
    let made = if compiled != 0 {
        let rig = builder::CLIPS.with(b, |c| c.rig.clone()).flatten();
        said(compiled, |v| anim2::res::Clip::read(&name, v, |_| rig.clone())).flatten().filter(|c| c.bound())
    } else { builder::CLIPS.take(b).and_then(|c| c.finish(&name, &skeleton, fps, additive != 0, hold != 0)) };
    made.map_or(0, |c| anim2::made(&name, Res::Clip(std::sync::Arc::new(c))))
}

fn managed_xf(x: Option<Xf>) -> S_Transform { x.unwrap_or(Xf { scale: rapier3d::math::Vector::ZERO, ..Xf::IDENTITY }).managed() }

pub unsafe fn CnmSkltnRsrc_DestroyStrongHandle(p: usize) { anim2::release(p) }
pub unsafe fn CnmSkltnRsrc_IsStrongHandleValid(p: usize) -> i32 { anim2::is(p) as i32 }
pub unsafe fn CnmSkltnRsrc_IsError(p: usize) -> i32 { !anim2::is(p) as i32 }
pub unsafe fn CnmSkltnRsrc_IsStrongHandleLoaded(p: usize) -> i32 { anim2::is(p) as i32 }
pub unsafe fn CnmSkltnRsrc_CopyStrongHandle(p: usize) -> usize { anim2::copy(p) }
pub unsafe fn CnmSkltnRsrc_GetBindingPtr(p: usize) -> usize { p }
pub unsafe fn CnmSkltnRsrc_GetNumBones(p: usize) -> i32 { anim2::skeleton(p).map_or(0, |s| s.bones.len() as i32) }
pub unsafe fn CnmSkltnRsrc_HasFloatChannel(p: usize, set: usize, channel: usize) -> i32 { let (a, b) = unsafe { (read(set), read(channel)) }; anim2::skeleton(p).is_some_and(|s| s.channel(crate::string_token(&a), crate::string_token(&b)).is_some()) as i32 }
pub unsafe fn CnmSkltnRsrc_GetLowLODBoneCount(p: usize) -> i32 { anim2::skeleton(p).map_or(0, |s| s.low_lod as i32) }
pub unsafe fn CnmSkltnRsrc_GetBoneName(p: usize, i: i32) -> Data { returned_text(anim2::skeleton(p).as_ref().and_then(|s| at(&s.bones, i)).map_or("", |s| s)) }
pub unsafe fn CnmSkltnRsrc_GetParentBoneIndex(p: usize, i: i32) -> i32 { anim2::skeleton(p).and_then(|s| at(&s.parents, i).copied()).unwrap_or(-1) }
pub unsafe fn CnmSkltnRsrc_GetBoneParentSpaceTransformS2(p: usize, i: i32) -> S_Transform { managed_xf(anim2::skeleton(p).and_then(|s| at(&s.reference, i).copied())) }
pub unsafe fn CnmSkltnRsrc_GetBoneModelSpaceTransformS2(p: usize, i: i32) -> S_Transform { managed_xf(anim2::skeleton(p).and_then(|s| at(&s.model, i).copied())) }
pub unsafe fn CnmSkltnRsrc_IsPropSkeleton(p: usize) -> i32 { anim2::skeleton(p).is_some_and(|s| s.prop) as i32 }
pub unsafe fn CnmSkltnRsrc_HasSyntheticRootBone(_: usize) -> i32 { 0 }
pub unsafe fn CnmSkltnRsrc_GetNumSecondarySkeletons(_: usize) -> i32 { 0 }
pub unsafe fn CnmSkltnRsrc_GetNumMaskDefinitions(p: usize) -> i32 { anim2::skeleton(p).map_or(0, |s| s.masks.len() as i32) }
pub unsafe fn CnmSkltnRsrc_GetMaskDefinitionName(p: usize, i: i32) -> Data { returned_text(anim2::skeleton(p).as_ref().and_then(|s| at(&s.masks, i)).map_or("", |m| &m.name)) }

pub unsafe fn CnmClpRsrc_DestroyStrongHandle(p: usize) { anim2::release(p) }
pub unsafe fn CnmClpRsrc_IsStrongHandleValid(p: usize) -> i32 { anim2::is(p) as i32 }
pub unsafe fn CnmClpRsrc_IsError(p: usize) -> i32 { !anim2::is(p) as i32 }
pub unsafe fn CnmClpRsrc_IsStrongHandleLoaded(p: usize) -> i32 { anim2::is(p) as i32 }
pub unsafe fn CnmClpRsrc_CopyStrongHandle(p: usize) -> usize { anim2::copy(p) }
pub unsafe fn CnmClpRsrc_GetBindingPtr(p: usize) -> usize { p }
pub unsafe fn CnmClpRsrc_GetNumFrames(p: usize) -> i32 { anim2::clip(p).map_or(0, |c| c.frames as i32) }
pub unsafe fn CnmClpRsrc_GetDuration(p: usize) -> f32 { anim2::clip(p).map_or(0.0, |c| c.duration) }
pub unsafe fn CnmClpRsrc_GetFPS(p: usize) -> f32 { anim2::clip(p).map_or(0.0, |c| c.fps()) }
pub unsafe fn CnmClpRsrc_IsAdditive(p: usize) -> i32 { anim2::clip(p).is_some_and(|c| c.additive) as i32 }
pub unsafe fn CnmClpRsrc_GetNumTracks(p: usize) -> i32 { anim2::clip(p).map_or(0, |c| c.bones[0].len() as i32) }
pub unsafe fn CnmClpRsrc_GetNumSyncEvents(p: usize) -> i32 { anim2::clip(p).map_or(0, |c| c.sync.len() as i32) }
pub unsafe fn CnmClpRsrc_GetNumEvents(p: usize) -> i32 { anim2::clip(p).map_or(0, |c| c.events.len() as i32) }
pub unsafe fn CnmClpRsrc_GetEventName(p: usize, i: i32) -> Data { returned_text(&anim2::clip(p).and_then(|c| at(&c.events, i).map(|e| e.name.to_string_lossy().into_owned())).unwrap_or_default()) }
pub unsafe fn CnmClpRsrc_GetEventData(p: usize, i: i32, start: usize, duration: usize) -> usize {
    let Some(c) = anim2::clip(p) else { return 0 };
    let Some(e) = at(&c.events, i) else { return 0 };
    unsafe { out(start, e.start * c.duration); out(duration, e.duration * c.duration) };
    // the same one each time it's asked for
    static MADE: Mutex<Vec<((usize, i32), usize)>> = Mutex::new(Vec::new());
    let mut m = MADE.lock().unwrap();
    if let Some((_, kv)) = m.iter().find(|(k, _)| *k == (p, i)) { return *kv; }
    let kv = tree::make(e.data.clone());
    m.push(((p, i), kv));
    kv
}
pub unsafe fn CnmClpRsrc_GetSkeletonName(p: usize) -> Data { returned_text(&anim2::clip(p).map(|c| c.skeleton_name.clone()).unwrap_or_default()) }
pub unsafe fn CnmClpRsrc_GetSkeleton(p: usize) -> usize { anim2::clip(p).and_then(|c| c.skeleton.clone()).map_or(0, |s| anim2::object_of(&s)) }
pub unsafe fn CnmClpRsrc_IsBound(p: usize) -> i32 { anim2::clip(p).is_some_and(|c| c.bound()) as i32 }
pub unsafe fn CnmClpRsrc_GetFloatChannelValue(p: usize, t: f32, set: usize, channel: usize, dest: usize) -> i32 {
    let (a, b) = unsafe { (crate::string_token(&read(set)), crate::string_token(&read(channel))) };
    let v = anim2::clip(p).and_then(|c| c.channel(t, c.skeleton.as_ref()?.channel(a, b)?));
    unsafe { out(dest, v.unwrap_or(0.0)) };
    v.is_some() as i32
}
pub unsafe fn CnmClpRsrc_GetBoneParentSpaceTransformS2(p: usize, t: f32, i: i32) -> S_Transform { managed_xf(anim2::clip(p).and_then(|c| c.bone(t, usize::try_from(i).ok()?))) }
pub unsafe fn CnmClpRsrc_GetRootMotionTransformS2(p: usize, t: f32) -> S_Transform { managed_xf(anim2::clip(p).map(|c| c.root_at(t))) }
pub unsafe fn CnmClpRsrc_GetAverageLinearVelocity(p: usize) -> f32 { anim2::clip(p).map_or(0.0, |c| c.speed()) }

pub unsafe fn CnmGrph2Rsrc_DestroyStrongHandle(p: usize) { anim2::release(p) }
pub unsafe fn CnmGrph2Rsrc_IsStrongHandleValid(p: usize) -> i32 { anim2::is(p) as i32 }
pub unsafe fn CnmGrph2Rsrc_IsError(p: usize) -> i32 { !anim2::is(p) as i32 }
pub unsafe fn CnmGrph2Rsrc_IsStrongHandleLoaded(p: usize) -> i32 { anim2::is(p) as i32 }
pub unsafe fn CnmGrph2Rsrc_CopyStrongHandle(p: usize) -> usize { anim2::copy(p) }
pub unsafe fn CnmGrph2Rsrc_GetBindingPtr(p: usize) -> usize { p }
pub unsafe fn CnmGrph2Rsrc_GetNumAnimationSlots(p: usize) -> i32 { anim2::graph(p).map_or(0, |g| g.graph.clips.len() as i32) }
pub unsafe fn CnmGrph2Rsrc_GetAnimationSlotName(p: usize, i: i32) -> Data { returned_text(&anim2::graph(p).and_then(|g| at(&g.graph.clips, i).map(|v| anim2::path_of(v).to_string())).unwrap_or_default()) }
pub unsafe fn CnmGrph2Rsrc_GetVariationID(p: usize) -> Data { returned_text(&anim2::graph(p).map(|g| g.graph.variation.to_string_lossy().into_owned()).unwrap_or_default()) }
pub unsafe fn CnmGrph2Rsrc_GetModelName(p: usize) -> Data { returned_text(&anim2::graph(p).map(|g| g.graph.model.to_string_lossy().into_owned()).unwrap_or_default()) }
fn described<R>(p: usize, i: i32, f: impl FnOnce(&anim2::def::Described) -> R) -> Option<R> { anim2::graph(p).and_then(|g| at(&g.graph.described, i).map(f)) }
pub unsafe fn CnmGrph2Rsrc_GetNumParameters(p: usize) -> i32 { anim2::graph(p).map_or(0, |g| g.graph.described.len() as i32) }
pub unsafe fn CnmGrph2Rsrc_GetParameterName(p: usize, i: i32) -> Data { returned_text(&described(p, i, |d| d.name.to_string_lossy().into_owned()).unwrap_or_default()) }
pub unsafe fn CnmGrph2Rsrc_GetParameterType(p: usize, i: i32) -> i32 { described(p, i, |d| d.kind).unwrap_or(0) }
pub unsafe fn CnmGrph2Rsrc_GetParameterMin(p: usize, i: i32) -> f32 { described(p, i, |d| d.min).unwrap_or(0.0) }
pub unsafe fn CnmGrph2Rsrc_GetParameterMax(p: usize, i: i32) -> f32 { described(p, i, |d| d.max).unwrap_or(0.0) }
pub unsafe fn CnmGrph2Rsrc_GetParameterOptionCount(p: usize, i: i32) -> i32 { described(p, i, |d| d.options.len() as i32).unwrap_or(0) }
pub unsafe fn CnmGrph2Rsrc_GetParameterOption(p: usize, i: i32, o: i32) -> Data { returned_text(&described(p, i, |d| at(&d.options, o).map(|s| s.to_string_lossy().into_owned())).flatten().unwrap_or_default()) }

pub unsafe fn CMdlnmtnnstnc_SetAnimGraph2(obj: usize, g: usize) { animation::set_graph2(obj, g) }
pub unsafe fn CMdlnmtnnstnc_SetAnimGraph2ControllerCreatedCallback(obj: usize, callback: usize) { animation::with(obj, |p| p.on_controller = callback); }
/// What managed talks to a running graph through: the instance itself.
pub unsafe fn CMdlnmtnnstnc_GetAnimGraph2Controller(obj: usize) -> usize { if animation::with_graph2(obj, |_| ()).is_some() { obj } else { 0 } }
pub unsafe fn CMdlnmtnnstnc_GetAnimGraph2UpdateTimeMs(obj: usize) -> f32 { animation::with_graph2(obj, |g| g.took).unwrap_or(0.0) }
pub unsafe fn CMdlnmtnnstnc_GetRootMotion(obj: usize) -> S_Transform { animation::with(obj, |p| p.root).unwrap_or(Xf::IDENTITY).managed() }

fn running<R>(obj: usize, f: impl FnOnce(&mut anim2::run::Instance) -> R) -> Option<R> { animation::with_graph2(obj, |g| f(&mut g.it)) }
fn set_param(obj: usize, name: S_Sandbox_StringToken, v: Told) -> i32 { running(obj, |g| g.set(name.f_Value, v)).unwrap_or(false) as i32 }
fn param(obj: usize, name: S_Sandbox_StringToken) -> Told { running(obj, |g| g.parameter(name.f_Value).map(|i| g.params[i].clone())).flatten().unwrap_or(Told::None) }

pub unsafe fn CnmGrph2Cntrllr_GetControlParameterIndex(c: usize, name: S_Sandbox_StringToken) -> i32 { running(c, |g| g.parameter(name.f_Value)).flatten().map_or(-1, |i| i as i32) }
pub unsafe fn CnmGrph2Cntrllr_GetControlParameterType(c: usize, i: i32) -> i64 { running(c, |g| at(&g.g.graph.parameters, i).map(|p| p.1)).flatten().unwrap_or(Holds::Unknown) as i64 }
pub unsafe fn CnmGrph2Cntrllr_GetControlParameterIDHash(c: usize, i: i32) -> u32 { running(c, |g| at(&g.g.graph.parameters, i).map(|p| p.0)).flatten().unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_SetParamFloat(c: usize, name: S_Sandbox_StringToken, v: f32) -> i32 { set_param(c, name, Told::Float(v)) }
pub unsafe fn CnmGrph2Cntrllr_SetParamBool(c: usize, name: S_Sandbox_StringToken, v: i32) -> i32 { set_param(c, name, Told::Bool(v != 0)) }
pub unsafe fn CnmGrph2Cntrllr_SetParamID(c: usize, name: S_Sandbox_StringToken, v: S_Sandbox_StringToken) -> i32 { set_param(c, name, Told::Id(v.f_Value)) }
pub unsafe fn CnmGrph2Cntrllr_SetParamVector(c: usize, name: S_Sandbox_StringToken, v: usize) -> i32 { set_param(c, name, Told::Vector(crate::physics::vec(unsafe { core::ptr::read_unaligned(v as *const S_Vector3) }))) }
pub unsafe fn CnmGrph2Cntrllr_SetParamTarget(c: usize, name: S_Sandbox_StringToken, v: usize, set: i32, bone: i32, id: S_Sandbox_StringToken) -> i32 {
    let mut t = Aim::default();
    if set != 0 { if bone != 0 { t.bone = Some(id.f_Value) } else if v != 0 { t.at = Some(Xf::from_managed(&unsafe { core::ptr::read_unaligned(v as *const S_Transform) })) } }
    set_param(c, name, Told::Target(t))
}
pub unsafe fn CnmGrph2Cntrllr_GetParamFloat(c: usize, name: S_Sandbox_StringToken) -> f32 { match param(c, name) { Told::Float(f) => f, _ => 0.0 } }
pub unsafe fn CnmGrph2Cntrllr_GetParamBool(c: usize, name: S_Sandbox_StringToken) -> i32 { matches!(param(c, name), Told::Bool(true)) as i32 }
pub unsafe fn CnmGrph2Cntrllr_GetParamVector(c: usize, name: S_Sandbox_StringToken) -> S_Vector3 { crate::physics::v3(match param(c, name) { Told::Vector(v) => v, _ => rapier3d::math::Vector::ZERO }) }
pub unsafe fn CnmGrph2Cntrllr_GetParamTarget(c: usize, name: S_Sandbox_StringToken, dest: usize) -> i32 {
    match param(c, name) { Told::Target(Aim { at: Some(x), .. }) => { unsafe { out(dest, x.managed()) }; 1 } _ => { unsafe { out(dest, Xf::IDENTITY.managed()) }; 0 } }
}
pub unsafe fn CnmGrph2Cntrllr_ResetControlParameters(c: usize) { running(c, |g| for i in 0..g.params.len() { g.reset_parameter(i) }); }
pub unsafe fn CnmGrph2Cntrllr_ResetControlParameter(c: usize, name: S_Sandbox_StringToken) -> i32 { running(c, |g| g.parameter(name.f_Value).map(|i| g.reset_parameter(i))).flatten().is_some() as i32 }
pub unsafe fn CnmGrph2Cntrllr_TriggerParamBool(c: usize, name: S_Sandbox_StringToken) -> i32 { running(c, |g| g.pulse(name.f_Value)).unwrap_or(false) as i32 }
pub unsafe fn CnmGrph2Cntrllr_IsParamBoolTriggerPending(c: usize, name: S_Sandbox_StringToken) -> i32 { running(c, |g| g.parameter(name.f_Value).is_some_and(|i| g.pulsed[i])).unwrap_or(false) as i32 }
pub unsafe fn CnmGrph2Cntrllr_IsTagActive(c: usize, tag: S_Sandbox_StringToken) -> i32 { running(c, |g| g.tagged(tag.f_Value)).unwrap_or(false) as i32 }
pub unsafe fn CnmGrph2Cntrllr_GetFloatChannelValue(c: usize, set: S_Sandbox_StringToken, channel: S_Sandbox_StringToken, dest: usize) -> i32 {
    let v = running(c, |g| g.g.skeleton.as_ref()?.channel(set.f_Value, channel.f_Value).and_then(|i| g.pose.channels.get(i).copied())).flatten();
    unsafe { out(dest, v.unwrap_or(0.0)) };
    v.is_some() as i32
}
fn graph_slot(g: &anim2::run::Instance, slot: u32) -> Option<usize> { g.g.graph.slots.iter().find(|s| s.0 == slot).map(|s| s.1) }
pub unsafe fn CnmGrph2Cntrllr_HasExternalGraphSlot(c: usize, slot: S_Sandbox_StringToken) -> i32 { running(c, |g| graph_slot(g, slot.f_Value)).flatten().is_some() as i32 }
pub unsafe fn CnmGrph2Cntrllr_IsExternalGraphSlotConnected(c: usize, slot: S_Sandbox_StringToken) -> i32 { running(c, |g| g.external.contains_key(&slot.f_Value)).unwrap_or(false) as i32 }
pub unsafe fn CnmGrph2Cntrllr_ConnectExternalGraph(c: usize, slot: S_Sandbox_StringToken, graph: usize) -> i32 {
    let Some(l) = anim2::graph(graph) else { return 0 };
    running(c, |g| graph_slot(g, slot.f_Value).map(|_| g.external.insert(slot.f_Value, l))).flatten().is_some() as i32
}
pub unsafe fn CnmGrph2Cntrllr_DisconnectExternalGraph(c: usize, slot: S_Sandbox_StringToken) -> i32 { running(c, |g| g.external.remove(&slot.f_Value).is_some()).unwrap_or(false) as i32 }
pub unsafe fn CnmGrph2Cntrllr_GetExternalGraphTiming(c: usize, slot: S_Sandbox_StringToken, duration: usize, time: usize, active: usize) -> i32 {
    let Some((d, t, a)) = running(c, |g| { let i = graph_slot(g, slot.f_Value).filter(|_| g.external.contains_key(&slot.f_Value))?; Some((g.st[i].duration, g.st[i].time, g.active(i))) }).flatten() else { return 0 };
    unsafe { out(duration, d); out(time, t); out(active, a as i32) };
    1
}
// what a node is doing, for managed's GraphDebug
fn node<R>(c: usize, i: i32, f: impl FnOnce(&anim2::run::Instance, usize) -> Option<R>) -> Option<R> { running(c, |g| usize::try_from(i).ok().filter(|&i| i < g.st.len()).and_then(|i| f(g, i))).flatten() }
pub unsafe fn CnmGrph2Cntrllr_IsGraphNodeActive(c: usize, i: i32) -> i32 { node(c, i, |g, i| Some(g.active(i))).unwrap_or(false) as i32 }
#[allow(clippy::too_many_arguments)]
pub unsafe fn CnmGrph2Cntrllr_GetNodeDebugInfo(c: usize, i: i32, flags: usize, kind: usize, duration: usize, time: usize, previous: usize, events: usize, event: usize, through: usize) -> i32 {
    node(c, i, |g, i| {
        let (s, pose, on) = (&g.st[i], g.g.graph.kind(i) == Holds::Pose, g.active(i));
        let p = s.track.pos(s.time);
        let k = (p as usize).min(s.track.count() - 1);
        unsafe {
            out(flags, on as i32 | (on as i32) << 1 | ((on && (!pose || s.valid || s.duration == 0.0)) as i32) << 2);
            out(kind, g.g.graph.kind(i) as i32);
            out(duration, s.duration); out(time, s.time); out(previous, s.previous);
            out(events, if pose { s.track.count() as i32 } else { 0 }); out(event, k as i32); out(through, p - k as f32);
        }
        Some(1)
    }).unwrap_or(0)
}
#[allow(clippy::too_many_arguments)]
pub unsafe fn CnmGrph2Cntrllr_GetNodeDebugValue(c: usize, i: i32, b: usize, f: usize, id: usize, v: usize, target: usize, flags: usize, bone: usize) -> i32 {
    let Some(val) = node(c, i, |g, i| g.value(i).cloned()) else { return 0 };
    unsafe { out(b, 0i32); out(f, 0f32); out(id, 0u32); out(v, crate::physics::v3(rapier3d::math::Vector::ZERO)); out(target, Xf::IDENTITY.managed()); out(flags, 0i32); out(bone, 0u32) };
    match val {
        Told::Bool(x) => unsafe { out(b, x as i32) },
        Told::Float(x) => unsafe { out(f, x) },
        Told::Id(x) => unsafe { out(id, x) },
        Told::Vector(x) => unsafe { out(v, crate::physics::v3(x)) },
        Told::Target(t) => unsafe { out(target, t.at.unwrap_or(Xf::IDENTITY).managed()); out(flags, (t.at.is_some() || t.bone.is_some()) as i32 | (t.bone.is_some() as i32) << 1); out(bone, t.bone.unwrap_or(0)) },
        _ => return 0,
    }
    1
}
pub unsafe fn CnmGrph2Cntrllr_GetDebugIDName(c: usize, id: S_Sandbox_StringToken) -> Data { returned_text(&running(c, |g| g.name(id.f_Value)).flatten().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()) }
pub unsafe fn CnmGrph2Cntrllr_GetSyncTrackEvent(c: usize, i: i32, event: i32, id: usize, start: usize, duration: usize) -> i32 {
    node(c, i, |g, i| { let (n, s, d) = g.st[i].track.event(usize::try_from(event).ok()?)?; unsafe { out(id, n); out(start, s); out(duration, d) }; Some(1) }).unwrap_or(0)
}
pub unsafe fn CnmGrph2Cntrllr_GetStateMachineTransitionState(c: usize, i: i32, active: usize, source: usize, taken: usize, progress: usize) -> i32 {
    node(c, i, |g, i| {
        let m = g.machine(i)?;
        let (s, n, p) = m.taken.as_ref().map_or((-1, -1, 0.0), |t| (match &t.from { anim2::run::From::State(s) => *s as i32, _ => -1 }, t.node as i32, t.progress));
        unsafe { out(active, m.active as i32); out(source, s); out(taken, n); out(progress, p) };
        Some(1)
    }).unwrap_or(0)
}
pub unsafe fn CnmGrph2Cntrllr_GetSelectorState(c: usize, i: i32, option: usize) -> i32 { node(c, i, |g, i| { let o = g.choice(i)?; unsafe { out(option, o as i32) }; Some(1) }).unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_GetTransitionProgressPercentage(c: usize, i: i32, progress: usize) -> i32 { node(c, i, |g, i| { let p = g.progress(i)?; unsafe { out(progress, p) }; Some(1) }).unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_GetParameterizedBlendDebugInfo(c: usize, i: i32, a: usize, b: usize, weight: usize) -> i32 { node(c, i, |g, i| { let (of, w, _) = g.blending(i)?; unsafe { out(a, of.0 as i32); out(b, of.1 as i32); out(weight, w) }; Some(1) }).unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_GetBlend2DParameter(c: usize, i: i32, dest: usize) -> i32 { node(c, i, |g, i| { let (_, _, at) = g.blending(i)?; unsafe { out(dest, at) }; Some(1) }).unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_GetLayerWeight(c: usize, i: i32, layer: i32, dest: usize) -> i32 { node(c, i, |g, i| { let w = g.layer(i, usize::try_from(layer).ok()?)?; unsafe { out(dest, w) }; Some(1) }).unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_GetIKWeight(c: usize, i: i32, dest: usize) -> i32 { node(c, i, |g, i| { let w = g.weight(i)?; unsafe { out(dest, w) }; Some(1) }).unwrap_or(0) }
pub unsafe fn CnmGrph2Cntrllr_HasDebuggableGraphInstance(c: usize, i: i32, dest: usize) -> i32 { node(c, i, |g, i| { let has = g.within(i).is_some(); unsafe { out(dest, has as i32) }; Some(1) }).unwrap_or(0) }

// ---- a model's animation (ModelAnimationInstance): animation.rs. Managed's
// SceneModel holds one, tells it where the model is, and reads its pose in place

pub unsafe fn CMdlnmtnnstnc_Create() -> usize {
    let obj = crate::handles::object();
    animation::create(obj, 0, Xf::IDENTITY);
    obj
}
pub unsafe fn CMdlnmtnnstnc_Destroy(obj: usize) { animation::remove(obj) }
pub unsafe fn CMdlnmtnnstnc_SetModel(obj: usize, model: usize, at: usize) { animation::set_model(obj, model, unsafe { instance_at(at) }) }
pub unsafe fn CMdlnmtnnstnc_SetTransform(obj: usize, at: usize) {
    let at = unsafe { instance_at(at) };
    animation::with(obj, |p| p.at = at);
}
unsafe fn instance_at(at: usize) -> Xf {
    if at == 0 { Xf::IDENTITY } else { Xf::from_managed(&unsafe { core::ptr::read_unaligned(at as *const S_Transform) }) }
}
/// From its start: the bind pose, and managed told which graph it runs.
pub unsafe fn CMdlnmtnnstnc_InitAnimation(obj: usize) {
    animation::set_bind_pose(obj);
    animation::graph_changed(obj)
}
pub unsafe fn CMdlnmtnnstnc_SetAnimGraphChangedCallback(obj: usize, callback: usize) { animation::with(obj, |p| p.on_graph_changed = callback); }
pub unsafe fn CMdlnmtnnstnc_GetDeltaTime(obj: usize) -> f32 { animation::with(obj, |p| p.delta).unwrap_or(0.0) }
/// AnimationPose_t, at one address for as long as the instance is.
pub unsafe fn CMdlnmtnnstnc_GetPose(obj: usize) -> usize { animation::with(obj, |p| p.pose()).unwrap_or(0) }
/// AnimationBoneBox_t: the boxes a model's bounds are made from. Ours is one,
/// the whole model's as it was made, placed with the model (bone -1): right
/// for a model at rest, not one that reaches out of it.
pub unsafe fn CMdlnmtnnstnc_GetRenderBoneBoxes(model: usize, dest: usize, max: i32) -> i32 {
    let Some((mins, maxs)) = file(model).and_then(ModelFile::render_bounds) else { return 0 };
    if dest != 0 && max > 0 {
        unsafe { core::ptr::write_unaligned(dest as *mut (i32, [f32; 6]), (-1, [mins.x, mins.y, mins.z, maxs.x, maxs.y, maxs.z])) };
    }
    1
}
/// A bone by its name's token, into managed's transform: whether there is one.
unsafe fn named_bone(obj: usize, name: u32, dest: usize, which: impl FnOnce(&animation::Posed) -> &Vec<Xf>) -> i32 {
    let i = file(animation::model_of(obj)).and_then(|f| f.bones.iter().position(|b| crate::handles::murmur2(&b.name.to_string_lossy()) == name));
    let Some(x) = i.and_then(|i| animation::with(obj, |p| which(p).get(i).copied()).flatten()) else { return 0 };
    unsafe { out(dest, x.managed()) };
    1
}
pub unsafe fn CMdlnmtnnstnc_TryGetWorldSpaceRenderBoneTransform(obj: usize, name: S_Sandbox_StringToken, tx: usize) -> i32 { unsafe { named_bone(obj, name.f_Value, tx, |p| &p.world) } }
pub unsafe fn CMdlnmtnnstnc_TryGetLocalSpaceRenderBoneTransform(obj: usize, name: S_Sandbox_StringToken, tx: usize) -> i32 { unsafe { named_bone(obj, name.f_Value, tx, |p| &p.model_space) } }
pub unsafe fn CMdlnmtnnstnc_TryGetWorldSpaceAnimationTransform(obj: usize, name: S_Sandbox_StringToken, tx: usize) -> i32 { unsafe { named_bone(obj, name.f_Value, tx, |p| &p.world) } }

/// How many animation events the object passed: its sequences' since managed
/// last heard, its AnimGraph 2 graph's in its last update.
pub unsafe fn CMdlnmtnnstnc_PendingAnimationEvents(obj: usize) -> i32 { animation::with(obj, |p| (p.events.len() + p.graph2.as_ref().map_or(0, |g| g.events.len())) as i32).unwrap_or(0) }
/// Each event passed, to managed's callback: its kind, where in its clip
/// (cycle and seconds), and what it carries, a KeyValues3 of the model's.
pub unsafe fn CMdlnmtnnstnc_RunAnimationEvents(obj: usize, callback: usize) {
    let Some((model, events, graph)) = animation::with(obj, |p| (p.model, std::mem::take(&mut p.events), p.graph2.as_mut().map(|g| std::mem::take(&mut g.events)).unwrap_or_default())) else { return };
    if callback == 0 { return; }
    let callback: extern "C" fn(usize, f32, f32, usize) = unsafe { std::mem::transmute(callback) };
    if let Some(f) = models::file(model) {
        for (clip, e, time) in events {
            let Some(e) = f.anim.clips.get(clip).and_then(|c| c.events.get(e)) else { continue };
            callback(e.name.as_ptr() as usize, e.cycle, time, handed(Some(&e.data)));
        }
    }
    for p in graph {
        let e = p.at();
        let data = tree::make(e.data.clone());
        callback(e.name.as_ptr() as usize, e.start, e.start * p.clip.duration, data);
        tree::delete(data);
    }
}
/// Each tag of the graph's that came on, went off, or both since managed last heard.
pub unsafe fn CMdlnmtnnstnc_DispatchTagEvents(obj: usize, callback: usize) {
    let Some((tags, tags2)) = animation::with(obj, |p| (std::mem::take(&mut p.tag_events), p.graph2.as_mut().map(|g| std::mem::take(&mut g.tags)).unwrap_or_default())) else { return };
    if callback == 0 { return; }
    let callback: extern "C" fn(usize, i32) = unsafe { std::mem::transmute(callback) };
    for (name, status) in tags { callback(name, status); }
    for (name, status) in &tags2 { callback(name.as_ptr() as usize, *status); }
}

fn bone_of(obj: usize, name: usize) -> i32 {
    file(animation::model_of(obj)).map(|f| f.bone(&unsafe { read(name) })).unwrap_or(-1)
}
/// A bone's transform from one of the pose's arrays (zeroes for none: managed's "no such bone").
fn bone(obj: usize, i: i32, which: impl FnOnce(&animation::Posed) -> &Vec<Xf>) -> S_Transform {
    animation::with(obj, |p| at(which(p), i).map(Xf::managed)).flatten().unwrap_or(unsafe { core::mem::zeroed() })
}
/// `n` transforms from one of the pose's arrays into managed's buffer.
unsafe fn bones_into(obj: usize, n: i32, dest: usize, which: impl FnOnce(&animation::Posed) -> &Vec<Xf>) {
    if dest == 0 { return; }
    animation::with(obj, |p| {
        for (k, x) in which(p).iter().take(n.max(0) as usize).enumerate() {
            unsafe { core::ptr::write_unaligned((dest as *mut S_Transform).add(k), x.managed()) };
        }
    });
}

pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(obj: usize, i: i32) -> S_Transform { bone(obj, i, |p| &p.world) }
pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform_1(obj: usize, name: usize) -> S_Transform { bone(obj, bone_of(obj, name), |p| &p.world) }
pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform(obj: usize, i: i32) -> S_Transform { bone(obj, i, |p| &p.previous) }
pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform_1(obj: usize, name: usize) -> S_Transform { bone(obj, bone_of(obj, name), |p| &p.previous) }
pub unsafe fn CMdlnmtnnstnc_GetLocalSpaceRenderBoneTransform(obj: usize, i: i32) -> S_Transform { bone(obj, i, |p| &p.model_space) }
pub unsafe fn CMdlnmtnnstnc_GetLocalSpaceRenderBoneTransform_1(obj: usize, name: usize) -> S_Transform { bone(obj, bone_of(obj, name), |p| &p.model_space) }
pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceAnimationTransform(obj: usize, i: i32) -> S_Transform { bone(obj, i, |p| &p.world) }
pub unsafe fn CMdlnmtnnstnc_GetParentSpaceBone(obj: usize, i: i32) -> S_Transform { bone(obj, i, |p| &p.local) }
pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransforms(obj: usize, n: i32, dest: usize) { unsafe { bones_into(obj, n, dest, |p| &p.world) } }
pub unsafe fn CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransforms(obj: usize, n: i32, dest: usize) { unsafe { bones_into(obj, n, dest, |p| &p.previous) } }
pub unsafe fn CMdlnmtnnstnc_GetParentSpaceBones(obj: usize, n: i32, dest: usize) { unsafe { bones_into(obj, n, dest, |p| &p.local) } }
pub unsafe fn CMdlnmtnnstnc_SetWorldSpaceRenderBoneTransform(obj: usize, i: i32, tx: usize) {
    if tx == 0 { return; }
    let x = Xf::from_managed(&unsafe { core::ptr::read_unaligned(tx as *const S_Transform) });
    animation::with(obj, |p| if let Some(w) = usize::try_from(i).ok().and_then(|i| p.world.get_mut(i)) { *w = x; });
    animation::with(obj, animation::Posed::publish);
}
pub unsafe fn CMdlnmtnnstnc_SetParentSpaceBone(obj: usize, i: i32, tx: usize) {
    if tx == 0 { return; }
    let x = Xf::from_managed(&unsafe { core::ptr::read_unaligned(tx as *const S_Transform) });
    animation::with(obj, |p| if let Some(l) = usize::try_from(i).ok().and_then(|i| p.local.get_mut(i)) { *l = x; });
}
pub unsafe fn CMdlnmtnnstnc_GetClosestBoneIndex(obj: usize, point: usize) -> i32 {
    let at = unsafe { phys::read_vec(point) };
    animation::with(obj, |p| p.world.iter().enumerate().min_by(|a, b| (a.1.pos - at).length_squared().total_cmp(&(b.1.pos - at).length_squared())).map(|(i, _)| i as i32)).flatten().unwrap_or(-1)
}
pub unsafe fn CMdlnmtnnstnc_Update(obj: usize, delta: f32) { animation::update(obj, delta) }
pub unsafe fn CMdlnmtnnstnc_SetBindPose(obj: usize) { animation::set_bind_pose(obj) }
pub unsafe fn CMdlnmtnnstnc_CalculateWorldSpaceBones(obj: usize) { animation::calculate(obj) }
/// The pose as it stands, where managed reads it.
pub unsafe fn CMdlnmtnnstnc_FinishUpdate(obj: usize) { animation::with(obj, animation::Posed::publish); }
/// (`advance`, whether the merged-to one's own animation runs on: managed updates it itself.)
pub unsafe fn CMdlnmtnnstnc_MergeFrom(obj: usize, from: usize, _advance: i32) { animation::merge_from(obj, from) }
pub unsafe fn CMdlnmtnnstnc_GetAnimGraph(obj: usize) -> usize { animation::graph_of(obj) }
pub unsafe fn CMdlnmtnnstnc_SetAnimGraph(obj: usize, name: usize) { animation::set_graph(obj, crate::animgraph::load(&unsafe { read(name) })) }
pub unsafe fn CMdlnmtnnstnc_SetAnimGraph_1(obj: usize, graph: usize) {
    animation::set_graph(obj, if crate::animgraph::graph(graph).is_some() { graph } else { 0 })
}
pub unsafe fn CMdlnmtnnstnc_ResetGraphParameters(obj: usize) { animation::reset_parameters(obj) }
pub unsafe fn CMdlnmtnnstnc_GetAnimParameter(obj: usize, name: usize) -> usize { animation::parameter_named(obj, &unsafe { read(name) }) }
pub unsafe fn CMdlnmtnnstnc_GetAnimParameter_1(obj: usize, i: i32) -> usize { usize::try_from(i).map(|i| animation::parameter(obj, i)).unwrap_or(0) }

// sequences played straight (no animation graph runs here)

pub unsafe fn CMdlnmtnnstnc_SetSequence(obj: usize, name: usize) {
    let n = unsafe { read(name) };
    animation::with(obj, |p| p.play(&n));
}
pub unsafe fn CMdlnmtnnstnc_GetSequence(obj: usize) -> usize {
    interned(&animation::with(obj, |p| p.playing().map(|(s, _, _)| s.name.clone())).flatten().unwrap_or_default())
}
pub unsafe fn CMdlnmtnnstnc_GetSequenceDuration(obj: usize) -> f32 { animation::with(obj, |p| p.playing().map(|x| x.1)).flatten().unwrap_or(0.0) }
pub unsafe fn CMdlnmtnnstnc_GetSequenceCycle(obj: usize) -> f32 { animation::with(obj, |p| p.cycle).unwrap_or(0.0) }
pub unsafe fn CMdlnmtnnstnc_SetSequenceCycle(obj: usize, cycle: f32) { animation::with(obj, |p| p.cycle = cycle.clamp(0.0, 1.0)); }
pub unsafe fn CMdlnmtnnstnc_SetSequenceLooping(obj: usize, looping: i32) { animation::with(obj, |p| p.looping = Some(looping != 0)); }
pub unsafe fn CMdlnmtnnstnc_IsSequenceFinished(obj: usize) -> i32 { animation::with(obj, |p| p.finished()).unwrap_or(true) as i32 }
/// Sequences cut from one to the next here: blending is asked for, not done.
pub unsafe fn CMdlnmtnnstnc_SetSequenceBlending(_obj: usize, _blending: i32) {}
pub unsafe fn CMdlnmtnnstnc_GetPlaybackRate(obj: usize) -> f32 { animation::with(obj, |p| p.rate.unwrap_or(1.0)).unwrap_or(1.0) }
pub unsafe fn CMdlnmtnnstnc_SetPlaybackRate(obj: usize, rate: f32) { animation::with(obj, |p| p.rate = Some(rate)); }
/// A physics bone (a ragdoll's): the bone where physics has it, in the model's space.
pub unsafe fn CMdlnmtnnstnc_SetPhysicsBone(obj: usize, i: u16, tx: usize) {
    if tx == 0 { return; }
    let x = Xf::from_managed(&unsafe { core::ptr::read_unaligned(tx as *const S_Transform) });
    animation::with(obj, |p| { p.overrides.insert(i as usize, x); });
}
pub unsafe fn CMdlnmtnnstnc_ClearPhysicsBones(obj: usize) { animation::with(obj, |p| p.overrides.clear()); }
pub unsafe fn CMdlnmtnnstnc_HasPhysicsBones(obj: usize) -> i32 { animation::with(obj, |p| !p.overrides.is_empty()).unwrap_or(false) as i32 }
/// An attachment by its name's token, where the bones are now: in the
/// world, or in the model's space.
pub unsafe fn CMdlnmtnnstnc_SBox_GetAttachment(obj: usize, name: S_Sandbox_StringToken, world: i32, tx: usize) -> i32 {
    let Some(x) = attached(obj, name.f_Value, world != 0) else { return 0 };
    unsafe { out(tx, x.managed()) };
    1
}
fn attached(obj: usize, name: u32, world: bool) -> Option<Xf> {
    let f = file(animation::model_of(obj))?;
    let a = f.attachments().iter().find(|a| crate::handles::murmur2(&a.name.to_string_lossy()) == name)?;
    let (bone_name, offset, rot) = a.influences.first()?;
    let local = Xf::of(rapier3d::math::Pose::from_parts(*offset, *rot));
    let i = f.bone(&bone_name.to_string_lossy());
    animation::with(obj, |p| {
        let space = if world { &p.world } else { &p.model_space };
        match usize::try_from(i).ok().and_then(|i| space.get(i)) {
            Some(b) => b.to_world(&local),
            None if world => p.at.to_world(&local),
            None => local,
        }
    })
}
/// Several attachments (StringToken each) in the model's space: whether all were there.
pub unsafe fn CMdlnmtnnstnc_GetLocalAttachments(obj: usize, n: i32, names: usize, dest: usize) -> i32 {
    if names == 0 || dest == 0 { return 0; }
    let mut all = 1;
    for k in 0..n.max(0) as usize {
        let name = unsafe { core::ptr::read_unaligned((names as *const u32).add(k)) };
        let x = attached(obj, name, false).unwrap_or_else(|| { all = 0; Xf::IDENTITY });
        unsafe { core::ptr::write_unaligned((dest as *mut S_Transform).add(k), x.managed()) };
    }
    all
}

// a graph's parameters on an object (IAnimParameterInstance)

pub unsafe fn nmPrmtrnstnc_GetName(p: usize) -> usize { animation::with_parameter(p, |param, _| param.name.as_ptr() as usize).unwrap_or(c"".as_ptr() as usize) }
pub unsafe fn nmPrmtrnstnc_GetValue(p: usize) -> S_NativeEngine_AnimVariant {
    animation::with_parameter(p, |_, v| v.ffi()).unwrap_or(unsafe { core::mem::zeroed() })
}
pub unsafe fn nmPrmtrnstnc_GetParameterType(p: usize) -> i64 { animation::with_parameter(p, |param, _| param.kind as i64).unwrap_or(0) }
pub unsafe fn nmPrmtrnstnc_IsAutoReset(p: usize) -> i32 { animation::with_parameter(p, |param, _| param.auto_reset as i32).unwrap_or(0) }
pub unsafe fn nmPrmtrnstnc_SetValue(p: usize, v: usize) {
    if v == 0 { return; }
    let value = crate::animgraph::Variant::from_ffi(&unsafe { core::ptr::read_unaligned(v as *const S_NativeEngine_AnimVariant) });
    animation::with_parameter(p, |param, slot| if value.kind == param.kind { *slot = value });
}

// animation graphs (animgraph.rs): their parameters, and each one's kind,
// default, range and options (IAnimationGraph, its IAnimParameterList is
// itself, IAnimParameter)

use crate::animgraph;

pub unsafe fn Glue_Resources_GetAnimationGraph(name: usize, _guid: S_System_Guid) -> usize { animgraph::load(&unsafe { read(name) }) }
pub unsafe fn IAnimationGraph_IsError(g: usize) -> i32 { animgraph::graph(g).is_none() as i32 }
pub unsafe fn IAnimationGraph_IsStrongHandleLoaded(g: usize) -> i32 { animgraph::graph(g).is_some() as i32 }
pub unsafe fn IAnimationGraph_CopyStrongHandle(g: usize) -> usize { g }
pub unsafe fn IAnimationGraph_GetBindingPtr(g: usize) -> usize { g }
pub unsafe fn IAnimationGraph_GetResourceName(g: usize) -> usize { animgraph::graph(g).map(|g| g.name.as_ptr() as usize).unwrap_or(c"".as_ptr() as usize) }
pub unsafe fn IAnimationGraph_GetParameterList(g: usize) -> usize { if animgraph::graph(g).is_some() { g } else { 0 } }
pub unsafe fn nmPrmtrLst_Count(g: usize) -> i32 { animgraph::graph(g).map(|g| g.params.len() as i32).unwrap_or(0) }
pub unsafe fn nmPrmtrLst_GetParameter(g: usize, i: i32) -> usize {
    animgraph::graph(g).and_then(|g| g.params.get(usize::try_from(i).ok()?)).map(|p| p as *const _ as usize).unwrap_or(0)
}
pub unsafe fn nmPrmtrLst_GetParameter_1(g: usize, name: usize) -> usize {
    let name = unsafe { read(name) };
    animgraph::graph(g).and_then(|g| g.params.iter().find(|p| p.name.to_bytes().eq_ignore_ascii_case(name.as_bytes()))).map(|p| p as *const _ as usize).unwrap_or(0)
}
pub unsafe fn IAnimParameter_GetName(p: usize) -> usize { animgraph::param_at(p).map(|p| p.name.as_ptr() as usize).unwrap_or(c"".as_ptr() as usize) }
pub unsafe fn IAnimParameter_GetParameterType(p: usize) -> i64 { animgraph::param_at(p).map(|p| p.kind as i64).unwrap_or(0) }
pub unsafe fn IAnimParameter_GetDefaultValue(p: usize) -> S_NativeEngine_AnimVariant { animgraph::param_at(p).map(|p| p.default.ffi()).unwrap_or(unsafe { core::mem::zeroed() }) }
pub unsafe fn IAnimParameter_GetMinValue(p: usize) -> S_NativeEngine_AnimVariant { animgraph::param_at(p).map(|p| p.min.ffi()).unwrap_or(unsafe { core::mem::zeroed() }) }
pub unsafe fn IAnimParameter_GetMaxValue(p: usize) -> S_NativeEngine_AnimVariant { animgraph::param_at(p).map(|p| p.max.ffi()).unwrap_or(unsafe { core::mem::zeroed() }) }
pub unsafe fn IAnimParameter_GetNumOptionNames(p: usize) -> i32 { animgraph::param_at(p).map(|p| p.options.len() as i32).unwrap_or(0) }
pub unsafe fn IAnimParameter_GetOptionName(p: usize, i: i32) -> usize {
    animgraph::param_at(p).and_then(|p| p.options.get(usize::try_from(i).ok()?)).map(|o| o.as_ptr() as usize).unwrap_or(c"".as_ptr() as usize)
}

// sequences played straight (no animation graph runs here)


#[cfg(test)]
mod tests {
    //! The slots as managed calls them: a dedicated server logs on, listens,
    //! takes a player, checks their ticket, and they talk.

    /// A container as s&box compiles a GameResource: the header, a block
    /// list, and the JSON in DATA (ended with a NUL).
    fn container(blocks: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let list = 16;
        let mut data_at = list + 12 * blocks.len();
        let mut out = vec![0u8; data_at];
        out[4..6].copy_from_slice(&12u16.to_le_bytes());
        out[8..12].copy_from_slice(&8u32.to_le_bytes());
        out[12..16].copy_from_slice(&(blocks.len() as u32).to_le_bytes());
        for (i, (tag, body)) in blocks.iter().enumerate() {
            let at = list + 12 * i;
            out[at..at + 4].copy_from_slice(&tag[..]);
            out[at + 4..at + 8].copy_from_slice(&((data_at - (at + 4)) as u32).to_le_bytes());
            out[at + 8..at + 12].copy_from_slice(&(body.len() as u32).to_le_bytes());
            out.extend_from_slice(body);
            data_at += body.len();
        }
        let n = out.len() as u32;
        out[0..4].copy_from_slice(&n.to_le_bytes());
        out
    }

    #[test]
    fn a_compiled_resource_reads_as_its_json() {
        let read = |b: &[u8]| {
            let p = unsafe { EngineGlue_ReadCompiledResourceFileJson(crate::trace::data(b.as_ptr() as usize, b.len())) };
            (p != 0).then(|| unsafe { CStr::from_ptr(p as *const core::ffi::c_char) }.to_str().unwrap().to_string())
        };
        // ours: the JSON itself
        assert_eq!(read(b"  {\"Volume\":1}\n").as_deref(), Some("{\"Volume\":1}"));
        // s&box's: its DATA block, past the references and the edit info
        let c = container(&[(b"RERL", b"\x0c\0\0\0refs"), (b"REDI", &[0u8; 20]), (b"DATA", b"{\"Volume\":2}\0"), (b"BLOB", b"\x01\x02\x03")]);
        assert_eq!(read(&c).as_deref(), Some("{\"Volume\":2}"));
        assert_eq!(read(b"\x03VKV not json"), None);
        // and a block of it by name, where it lies
        let mut size = 0i32;
        let name = c"BLOB";
        let p = unsafe { EngineGlue_ReadCompiledResourceFileBlock(name.as_ptr() as usize, c.as_ptr() as usize, c.len() as i32, &mut size as *mut i32 as usize) };
        assert_eq!(unsafe { core::slice::from_raw_parts(p as *const u8, size as usize) }, b"\x01\x02\x03");
        let p = unsafe { EngineGlue_ReadCompiledResourceFileBlock(c"MDAT".as_ptr() as usize, c.as_ptr() as usize, c.len() as i32, &mut size as *mut i32 as usize) };
        assert_eq!((p, size), (0, 0), "no such block");
    }

    #[test]
    fn lz4_round_trips_blocks_and_frames() {
        unsafe {
            let data: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8 ^ (i / 1000) as u8).collect();
            let n = data.len() as i32;
            let mut c = vec![0u8; LZ4Glue_CompressBound(n) as usize];
            let k = LZ4Glue_Compress(data.as_ptr() as usize, c.as_mut_ptr() as usize, n, c.len() as i32);
            assert!(k > 0 && k < n);
            let mut d = vec![0u8; data.len()];
            assert_eq!(LZ4Glue_Decompress(c.as_ptr() as usize, d.as_mut_ptr() as usize, k, n), n);
            assert_eq!(d, data);
            // too small a destination fails, as LZ4's does
            assert_eq!(LZ4Glue_Compress(data.as_ptr() as usize, c.as_mut_ptr() as usize, n, 10), 0);
            assert!(LZ4Glue_Decompress(c.as_ptr() as usize, d.as_mut_ptr() as usize, k, 100) < 0);

            let mut f = vec![0u8; LZ4Glue_CompressFrameBound(n) as usize];
            let k = LZ4Glue_CompressFrame(data.as_ptr() as usize, f.as_mut_ptr() as usize, n, f.len() as i32, 1);
            assert!(k > 0);
            assert_eq!(LZ4Glue_GetFrameContentSize(f.as_ptr() as usize, k), n as i64);
            let mut d = vec![0u8; data.len()];
            assert_eq!(LZ4Glue_DecompressFrame(f.as_ptr() as usize, d.as_mut_ptr() as usize, k, n), n);
            assert_eq!(d, data);
            assert!(LZ4Glue_DecompressFrame(f.as_ptr() as usize, d.as_mut_ptr() as usize, k, n - 1) < 0);
            assert_eq!(LZ4Glue_GetFrameContentSize(data.as_ptr() as usize, 64), -1);
            // incompressible bytes still fit the bound
            let noise: Vec<u8> = (0..70_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
            let mut f = vec![0u8; LZ4Glue_CompressFrameBound(noise.len() as i32) as usize];
            assert!(LZ4Glue_CompressFrame(noise.as_ptr() as usize, f.as_mut_ptr() as usize, noise.len() as i32, f.len() as i32, 1) > 0);
        }
    }

    use super::*;
    use std::sync::Mutex;

    static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());
    fn seen(s: String) { SEEN.lock().unwrap().push(s) }
    pub(super) fn seen_lines() -> Vec<String> { SEEN.lock().unwrap().clone() }

    extern "C" fn should_accept(_s: Socket, _c: Conn) -> i32 { 1 }
    extern "C" fn on_socket_connection(s: Socket, c: Conn) {
        seen(format!("connected {} {}", s.f_Id, c.f_Id));
    }
    extern "C" fn on_socket_disconnection(s: Socket, c: Conn, _state: i32, r: i32, _t: *const core::ffi::c_char) { seen(format!("gone {} {} {r}", s.f_Id, c.f_Id)) }
    extern "C" fn on_disconnection(c: Conn, r: i32, _t: *const core::ffi::c_char) { seen(format!("ended {} {r}", c.f_Id)) }
    extern "C" fn on_servers_connected() { seen("servers connected".into()) }
    extern "C" fn on_validate(player: u64, response: i64, owner: u64, server: i32) { seen(format!("auth {player} {response} {owner} {server}")) }
    extern "C" fn on_rules(request: u64, json: *const core::ffi::c_char) { seen(format!("rules {request} {:?}", unsafe { read(json as usize) })) }

    // Sandbox.Services.ServerList, reading an entry as it does
    extern "C" fn list_responded(owner: u32, json: *const core::ffi::c_char) {
        let e: serde_json::Value = serde_json::from_str(&unsafe { read(json as usize) }).unwrap();
        seen(format!(
            "list {owner} server {} {} {} map={} game={} players={}/{} ping>0={} pw={} tags={}",
            e["SteamId"], e["IPAddressAndPort"].as_str().unwrap(), e["Name"], e["Map"].as_str().unwrap(), e["Game"].as_str().unwrap(), e["Players"], e["MaxPlayers"],
            e["Ping"].as_i64().unwrap() > 0, e["HasPassword"], e["Tags"]
        ))
    }
    extern "C" fn list_finished(owner: u32) { seen(format!("list {owner} finished")) }

    pub(super) fn managed() {
        use crate::slots::*;
        let mut m = vec![0usize; crate::slots::MANAGED];
        m[M_SndbxStmp_Callbacks_ShouldAcceptConnection] = should_accept as extern "C" fn(Socket, Conn) -> i32 as usize;
        m[M_SndbxStmp_Callbacks_SocketConnected] = on_socket_connection as extern "C" fn(Socket, Conn) as usize;
        m[M_SndbxStmp_Callbacks_SocketDisconnected] = on_socket_disconnection as extern "C" fn(Socket, Conn, i32, i32, *const core::ffi::c_char) as usize;
        m[M_SndbxStmp_Callbacks_Disconnected] = on_disconnection as extern "C" fn(Conn, i32, *const core::ffi::c_char) as usize;
        m[M_SndbxStmp_Callbacks_SteamServersConnected] = on_servers_connected as extern "C" fn() as usize;
        m[M_SndbxStmp_Callbacks_ValidateAuthTicket] = on_validate as extern "C" fn(u64, i64, u64, i32) as usize;
        m[M_SndbxStmp_Callbacks_ServerRulesReceived] = on_rules as extern "C" fn(u64, *const core::ffi::c_char) as usize;
        m[M_Sandbox_HandleIndex_RegisterHandle] = register_handle as extern "C" fn(usize, u32) -> i32 as usize;
        m[M_Sandbox_HandleIndex_FreeHandle] = free_handle as extern "C" fn(i32) as usize;
        m[M_SandboxPhysics_PhysicsEngine_OnActive] = on_active as extern "C" fn(i32, S_Transform, S_Vector3, S_Vector3, i32, i32) as usize;
        m[M_SndbxSrvcs_ServerList_OnServerResponded] = list_responded as extern "C" fn(u32, *const core::ffi::c_char) as usize;
        m[M_SndbxSrvcs_ServerList_OnFinished] = list_finished as extern "C" fn(u32) as usize;
        let _ = crate::MANAGED.set(m);
    }

    // managed's HandleIndex, and what PhysicsEngine.OnActive heard

    static HANDLES: Mutex<Vec<(usize, u32, i32)>> = Mutex::new(Vec::new());
    static FREED: Mutex<Vec<i32>> = Mutex::new(Vec::new());
    static ACTIVE: Mutex<Vec<(i32, f32, bool)>> = Mutex::new(Vec::new());
    static TOUCHES: Mutex<Vec<(i32, i32, i32)>> = Mutex::new(Vec::new());

    extern "C" fn register_handle(ptr: usize, ty: u32) -> i32 {
        let mut h = HANDLES.lock().unwrap();
        let n = h.len() as i32 + 2;
        h.push((ptr, ty, n));
        n
    }
    extern "C" fn free_handle(h: i32) { FREED.lock().unwrap().push(h) }
    extern "C" fn on_active(h: i32, t: S_Transform, _v: S_Vector3, _w: S_Vector3, asleep: i32, _out: i32) {
        ACTIVE.lock().unwrap().push((h, t.f_Position.f__vec.f_Z, asleep != 0));
    }
    extern "C" fn on_intersections(e: *const phys::Intersection, n: i32) {
        let e = unsafe { core::slice::from_raw_parts(e, n as usize) };
        TOUCHES.lock().unwrap().extend(e.iter().map(|e| (e.reason, e.left.shape_handle, e.right.shape_handle)));
    }
    static IGNORE: AtomicI32 = AtomicI32::new(0);
    extern "C" fn trace_filter(shape: i32) -> u8 { (shape != IGNORE.load(Ordering::Relaxed)) as u8 }

    fn ptr_of(h: i32) -> usize {
        HANDLES.lock().unwrap().iter().find(|x| x.2 == h).map(|x| x.0).unwrap()
    }

    #[test]
    fn a_ball_dropped_through_the_slots() {
        managed();
        unsafe {
            // Scene.PhysicsWorld: a world, its gravity, its rules
            let world = ptr_of(g_pPhysicsSystem_CreateWorldWithThreading(1));
            let g = phys::v3(rapier3d::math::Vector::new(0.0, 0.0, -850.0));
            IPhysicsWorld_SetGravity(world, &g as *const S_Vector3 as usize);
            assert_eq!(phys::vec(IPhysicsWorld_GetGravity(world)).z, -850.0);
            let rules = CString::new(r#"{"Defaults":{"solid":"Collide"},"Pairs":[]}"#).unwrap();
            IPhysicsWorld_SetCollisionRulesFromJson(world, rules.as_ptr() as usize);

            // a BoxCollider on a static object: the floor
            let floor = IPhysicsWorld_AddBody_1(world, &phys::BodySettings::default() as *const _ as usize);
            let at = phys::v3(rapier3d::math::Vector::ZERO);
            let turn = phys::rot(rapier3d::math::Rotation::IDENTITY);
            let half = phys::v3(rapier3d::math::Vector::new(256.0, 256.0, 8.0));
            let mut solid = phys::ShapeSettings { flags: 8 | 16 | 32, ..Default::default() };
            solid.tags[0] = crate::handles::murmur2("solid");
            let floor_shape = IPhysicsBody_AddBoxShape(ptr_of(floor), &at as *const _ as usize, &turn as *const _ as usize, &half as *const _ as usize, &solid as *const _ as usize);
            assert!(floor_shape > 0);
            assert_eq!(IPhysicsShape_GetType(ptr_of(floor_shape)), phys::SHAPE_HULL);

            // a Rigidbody with a SphereCollider, 100 above it
            let mut s = phys::BodySettings { body_type: phys::DYNAMIC as i32, ..Default::default() };
            s.position = phys::v3(rapier3d::math::Vector::new(0.0, 0.0, 100.0));
            let ball = IPhysicsWorld_AddBody_1(world, &s as *const _ as usize);
            let b = ptr_of(ball);
            assert_eq!(IPhysicsBody_GetType(b), phys::DYNAMIC);
            let ball_shape = IPhysicsBody_AddSphereShape(b, &at as *const _ as usize, 6.0, &solid as *const _ as usize);
            assert_eq!(IPhysicsBody_GetShapeCount(b), 1);
            assert_eq!(IPhysicsBody_GetShape(b, 0), ball_shape);
            assert!(IPhysicsBody_GetMass(b) > 0.0);
            IPhysicsBody_SetMass(b, 10.0);
            assert_eq!(IPhysicsBody_GetMass(b), 10.0);
            assert_eq!(phys::vec(IPhysicsBody_GetPosition(b)).z, 100.0);

            // ScenePhysicsSystem: steps, then the intersections
            for _ in 0..240 {
                IPhysicsWorld_StepSimulation(world, 1.0 / 60.0, 2);
                IPhysicsWorld_ProcessIntersections(world, on_intersections as extern "C" fn(*const phys::Intersection, i32) as usize);
            }
            let z = phys::vec(IPhysicsBody_GetTransform(b).f_Position).z;
            assert!((z - 14.0).abs() < 0.5, "at rest on the floor (8) by its radius (6): {z}");
            let heard: Vec<(i32, f32, bool)> = ACTIVE.lock().unwrap().iter().filter(|a| a.0 == ball).copied().collect();
            assert!(heard.len() > 20, "OnActive for the falling ball");
            assert!(heard.first().unwrap().1 < 100.0 && (heard.last().unwrap().1 - 14.0).abs() < 0.5);
            assert!(heard.iter().any(|a| a.2), "and that it fell asleep");
            assert!(!ACTIVE.lock().unwrap().iter().any(|a| a.0 == floor), "never the static floor");
            let touches = TOUCHES.lock().unwrap().clone();
            assert!(touches.iter().any(|&(r, a, c)| r == phys::TOUCH_BEGIN && [a, c].contains(&ball_shape) && [a, c].contains(&floor_shape)), "{touches:?}");

            // a trace down from above hits the ball, then (filtered past it) the floor
            let mut r = phys::TraceRequest {
                world,
                body: 0,
                start: phys::v3(rapier3d::math::Vector::new(0.0, 0.0, 200.0)),
                end: phys::v3(rapier3d::math::Vector::new(0.0, 0.0, -200.0)),
                tag_require: [0; 8],
                tag_any: [0; 8],
                tag_exclude: [0; 8],
                rule_exclude: 0,
                rule_any: 0,
                filter: 0,
                trigger_filter: 0,
                object_set_mask: 0,
                use_hit_position: 0,
                shape: phys::TraceShape { kind: 0, rotation: turn, mins: at, maxs: at, radius: [0.0; 2] },
            };
            let hit = PhysicsTrace_Trace(&r as *const _ as usize);
            assert_eq!((hit.f_PhysicsBodyHandle, hit.f_PhysicsShapeHandle), (ball, ball_shape));
            assert!((phys::vec(hit.f_HitPos).z - 20.0).abs() < 0.5);
            assert_eq!(hit.f_Tags[0], crate::handles::murmur2("solid"));
            IGNORE.store(ball_shape, Ordering::Relaxed);
            r.filter = trace_filter as extern "C" fn(i32) -> u8 as usize;
            let hit = PhysicsTrace_Trace(&r as *const _ as usize);
            assert_eq!(hit.f_PhysicsBodyHandle, floor);
            r.filter = 0;
            let all = CtlVctrPhyscsTrc_Result_Create(32, 32);
            PhysicsTrace_TraceAll(&r as *const _ as usize, all);
            assert_eq!(CtlVctrPhyscsTrc_Result_Count(all), 2);
            assert_eq!(CtlVctrPhyscsTrc_Result_Element(all, 1).f_PhysicsShapeHandle, floor_shape);

            // FindInPhysics: a sphere around the ball finds it (and the floor it rests on)
            let q = CQueryResult_Create();
            let centre = phys::v3(rapier3d::math::Vector::new(0.0, 0.0, 14.0));
            IPhysicsWorld_Query(world, q, &centre as *const _ as usize, 8.0, 7);
            let found: Vec<i32> = (0..CQueryResult_Count(q)).map(|i| CQueryResult_Element(q, i)).collect();
            assert!(found.contains(&ball_shape) && found.contains(&floor_shape), "{found:?}");
            CQueryResult_RemoveAll(q);
            IPhysicsWorld_Query(world, q, &centre as *const _ as usize, 8.0, 7 & !1);
            assert_eq!((0..CQueryResult_Count(q)).map(|i| CQueryResult_Element(q, i)).collect::<Vec<_>>(), vec![ball_shape]);

            // an impulse up wakes it and sends it flying
            let up = phys::v3(rapier3d::math::Vector::new(0.0, 0.0, 5000.0));
            IPhysicsBody_ApplyLinearImpulse(b, &up as *const _ as usize);
            assert_eq!(IPhysicsBody_IsSleeping(b), 0);
            IPhysicsWorld_StepSimulation(world, 1.0 / 60.0, 1);
            assert!(phys::vec(IPhysicsBody_GetLinearVelocity(b)).z > 400.0);

            // Rigidbody removed: the body and its shape go, and managed lets go of both
            IPhysicsWorld_RemoveBody(world, b);
            let freed = FREED.lock().unwrap().clone();
            assert!(freed.contains(&ball) && freed.contains(&ball_shape), "{freed:?}");
            assert_eq!(PhysicsTrace_Trace(&r as *const _ as usize).f_PhysicsBodyHandle, floor);
        }
    }

    /// The engine loop, until `done` sees what it waits for.
    fn frames(done: impl Fn(&[String]) -> bool) {
        let t = std::time::Instant::now();
        loop {
            unsafe { Steam_Runtime_RunCallbacks() };
            if done(&SEEN.lock().unwrap()) { return; }
            assert!(t.elapsed().as_secs() < 5, "timed out: {:?}", SEEN.lock().unwrap());
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    /// OutgoingSteamMessage.SendQueued: a message made, sent, its result.
    unsafe fn send(conn: Conn, text: &str) -> i64 {
        let m = unsafe { StmNtwrkng_Utils_AllocateMessage(conn, crate::trace::data(text.as_ptr() as usize, text.len()), 8) };
        let (batch, mut result) = ([m], [0i64]);
        unsafe { StmNtwrkng_Sockets_SendMessages(batch.as_ptr() as usize, 1, result.as_mut_ptr() as usize) };
        result[0]
    }

    /// IncomingSteamMessage.EnqueueBatch: one message's bytes, connection and sender, then released.
    unsafe fn taken(m: usize) -> (Vec<u8>, u32, u64) {
        let (mut size, mut conn, mut from) = (0i32, 0u32, 0u64);
        let p = unsafe { StmNtwrkng_Messages_GetMessageData(m, &mut size as *mut _ as usize, &mut conn as *mut _ as usize, &mut from as *mut _ as usize) };
        let b = unsafe { core::slice::from_raw_parts(p as *const u8, size as usize) }.to_vec();
        let batch = [m];
        unsafe { StmNtwrkng_Messages_ReleaseMessages(batch.as_ptr() as usize, 1) };
        (b, conn, from)
    }

    #[test]
    fn a_dedicated_server_takes_a_player() {
        managed();
        unsafe {
            // DedicatedServer.LogOnToSteamAsync
            assert_eq!(Steam_GameServer_IsAvailable(), 0);
            Steam_GameServer_Initialize(0, 0, c"1.0.0.0".as_ptr() as usize);
            assert_eq!((Steam_GameServer_IsAvailable(), Steam_GameServer_IsLoggedOn()), (1, 0));
            Steam_GameServer_LogOn(c"".as_ptr() as usize);
            assert_eq!(Steam_GameServer_IsLoggedOn(), 1);
            frames(|s| s.contains(&"servers connected".to_string()));

            // the IpListenSocket and its poll group
            let socket = StmNtwrkng_Sockets_CreateListenSocketIP(0);
            assert_ne!(socket.f_Id, 0);
            let hidden = StmNtwrkng_Sockets_CreateListenSocketP2PFakeIP();
            assert!(hidden.f_Id != 0 && !read(StmNtwrkng_Sockets_GetListenSocketAddress(hidden)).is_empty(), "one that hides its address listens all the same");
            StmNtwrkng_Sockets_CloseListenSocket(hidden);
            let port = read(StmNtwrkng_Sockets_GetListenSocketAddress(socket)).rsplit(':').next().unwrap().to_string();
            let addr = format!("127.0.0.1:{port}");
            let group = StmNtwrkng_Sockets_CreatePollGroup();

            // a player connects (IpConnection); the server takes them
            let a = CString::new(addr).unwrap();
            let player = StmNtwrkng_Sockets_ConnectByIPAddress(a.as_ptr() as usize);
            frames(|s| s.iter().any(|l| l.starts_with(&format!("connected {} ", socket.f_Id))));
            let line = SEEN.lock().unwrap().iter().find(|l| l.starts_with("connected")).unwrap().clone();
            let at_server = Conn { f_Id: line.rsplit(' ').next().unwrap().parse().unwrap() };
            StmNtwrkng_Sockets_SetConnectionPollGroup(at_server, group);
            while net().state(player.f_Id) != net::STATE_CONNECTED { std::thread::sleep(std::time::Duration::from_millis(2)) }

            // their ticket, as AuthenticatedConnection gets it and SocketConnection checks it
            let me = net().peer(at_server.f_Id);
            assert_eq!(me, crate::steam::identity());
            assert_eq!(read(StmNtwrkng_Sockets_GetRemoteAddress(at_server)), "127.0.0.1", "no port: what ConnectLimit counts by");
            let mut handle = 0u32;
            let ticket = Steam_Auth_GetTicket(0, &mut handle as *mut u32 as usize);
            assert!(ticket.f_byteLength > 0 && ticket.f_needsFree == 0 && handle != 0);
            assert_eq!(Steam_Auth_BeginSession(me, ticket.f_data, ticket.f_byteLength), crate::steam::BEGIN_AUTH_OK);
            frames(|s| s.contains(&format!("auth {me} 0 {me} 1")));

            // they talk
            assert_eq!(send(player, "hello"), 1);
            let mut out = [0usize; 8];
            let mut n = 0;
            while n == 0 { n = StmNtwrkng_Sockets_ReceiveMessagesOnPollGroup(group, out.as_mut_ptr() as usize, 8); }
            assert_eq!(n, 1);
            assert_eq!(taken(out[0]), (b"hello".to_vec(), at_server.f_Id, me));

            assert_eq!(send(at_server, "welcome"), 1);
            let mut n = 0;
            while n == 0 { n = StmNtwrkng_Sockets_ReceiveMessagesOnConnection(player, out.as_mut_ptr() as usize, 8); }
            assert_eq!(taken(out[0]).0, b"welcome");

            // the server kicks them: the player hears it
            let why = CString::new("kicked").unwrap();
            StmNtwrkng_Sockets_CloseConnection(at_server, 5000, why.as_ptr() as usize);
            frames(|s| s.contains(&format!("ended {} 5000", player.f_Id)));
            assert_eq!(net().state(player.f_Id), net::STATE_NONE);
            assert_eq!(send(at_server, "too late"), -3, "k_EResultNoConnection, negated");
            Steam_Auth_EndSession(me);
            StmNtwrkng_Sockets_DestroyPollGroup(group);
            StmNtwrkng_Sockets_CloseListenSocket(socket);
        }
    }
}

#[cfg(test)]
mod server_browser {
    //! A player finds a server as managed's server browser does
    //! (Sandbox.Services.ServerList, Networking.QueryServers), and joins it
    //! by the identity the list gave.
    use super::*;
    use super::tests::{managed, seen_lines};
    use std::io::{BufRead, BufReader, Write};

    /// `status.json` answered once, as elo.rs's responder does.
    fn status_once(body: &'static str) -> String {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let at = l.local_addr().unwrap();
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let mut line = String::new();
                let _ = BufReader::new(&c).read_line(&mut line);
                let _ = write!(&c, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len());
            }
        });
        format!("http://{at}/status.json")
    }

    fn client_frames(done: impl Fn(&[String]) -> bool) {
        let t = std::time::Instant::now();
        loop {
            unsafe { Steam_Runtime_RunCallbacks() };
            if done(&seen_lines()) { return; }
            assert!(t.elapsed().as_secs() < 10, "timed out: {:?}", seen_lines());
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn a_player_finds_a_server_and_joins_it_by_identity() {
        managed();
        unsafe {
            // a server, listening, and the row it wrote (elo.rs), beside another game's
            let socket = StmNtwrkng_Sockets_CreateListenSocketIP(0);
            let port = read(StmNtwrkng_Sockets_GetListenSocketAddress(socket)).rsplit(':').next().unwrap().to_string();
            let status = status_once(r#"{"players":3,"max_players":16,"tick":9}"#);
            let s = crate::elo::Server { name: "EU one".into(), map: "Sweeper".into(), max_players: 16, game: "Sweeper".into(), tags: "protocol:3,gameident:local.sweeper,hdn:0".into(), password: false };
            let row = crate::elo::shard_row(&s, &format!("127.0.0.1:{port}"), Some(&status), 0x0110_0001_0000_4242);
            let dir = std::env::temp_dir().join(format!("engine2-serverlist-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            let ours = dir.join("servers.json");
            std::fs::write(&ours, row).unwrap();
            let other = dir.join("other.json");
            std::fs::write(&other, r#"{"servers":[{"id":"x","name":"another game","addr":"127.0.0.1:1","identity":"99","tags":"protocol:3,gameident:someone.else,hdn:0"}]}"#).unwrap();
            std::env::set_var("ENGINE2_SERVER_LIST", format!("{},{}", ours.display(), other.display()));

            // Networking.QueryServers: protocol, the game, not hidden
            let list = StmMtchmkng_ServerList_Create(7);
            for (k, v) in [("gametagsand", "protocol:3"), ("gametagsand", "gameident:local.sweeper"), ("gametagsand", "hdn:0")] {
                let (k, v) = (CString::new(k).unwrap(), CString::new(v).unwrap());
                StmMtchmkng_ServerList_AddFilter(list, k.as_ptr() as usize, v.as_ptr() as usize);
            }
            StmMtchmkng_ServerList_StartQuery(list, 0);
            client_frames(|s| s.contains(&"list 7 finished".to_string()));
            let found: Vec<String> = seen_lines().into_iter().filter(|l| l.starts_with("list 7 server")).collect();
            assert_eq!(found, [format!(
                "list 7 server {} 127.0.0.1:{port} \"EU one\" map=Sweeper game=Sweeper players=3/16 ping>0=true pw=false tags=[\"protocol:3\",\"gameident:local.sweeper\",\"hdn:0\"]",
                0x0110_0001_0000_4242u64
            )]);
            StmMtchmkng_ServerList_Destroy(list);

            // a list destroyed before it's answered tells managed nothing more
            let gone = StmMtchmkng_ServerList_Create(8);
            StmMtchmkng_ServerList_StartQuery(gone, 0);
            StmMtchmkng_ServerList_Destroy(gone);
            std::thread::sleep(std::time::Duration::from_millis(300));
            client_frames(|_| true);
            assert!(!seen_lines().iter().any(|l| l.starts_with("list 8 server") || l == "list 8 finished"));

            // `connect <identity>`: straight to the address its row gave, no relay
            let player = StmNtwrkng_Sockets_ConnectP2P(0x0110_0001_0000_4242, 77);
            assert_ne!(player.f_Id, 0);
            let t = std::time::Instant::now();
            while !seen_lines().iter().any(|l| l.starts_with(&format!("connected {} ", socket.f_Id))) {
                Steam_Runtime_RunCallbacks();
                assert!(t.elapsed().as_secs() < 10, "the server never saw them: {:?}", seen_lines());
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            StmNtwrkng_Sockets_CloseListenSocket(socket);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }
}

#[cfg(test)]
mod scene_models {
    //! A model in the scene as managed drives it: placed, posed, merged,
    //! its bones and hitboxes read back.
    use super::*;
    use crate::assets::model::{Bone, HitBox, HitBoxSet, ModelFile, RenderMesh};
    use rapier3d::math::{Pose, Rotation, Vector};

    fn cs(s: &str) -> CString { CString::new(s).unwrap() }

    /// A root, and an arm 10 up it with a capsule hitbox along it.
    fn arm_model() -> usize {
        let bone = |name: &str, parent: i32, pos: Vector, model: Vector| Bone { name: cs(name), parent, pos, rot: Rotation::IDENTITY, flags: 0, model: Pose::from_translation(model) };
        let hit = HitBox {
            name: cs("arm"), surface: cs("flesh"), bone: cs("arm"), min: Vector::ZERO, max: Vector::new(0.0, 0.0, 8.0), radius: 2.0, shape: 2,
            bone_hash: 0, color: [0; 4], index: 0, translation_only: false, visible: false, tags: vec![cs("head")],
        };
        let mesh = RenderMesh { hitbox_sets: vec![HitBoxSet { name: cs("default"), source: cs(""), boxes: vec![hit] }], ..Default::default() };
        let file = ModelFile {
            bones: vec![bone("root", -1, Vector::ZERO, Vector::ZERO), bone("arm", 0, Vector::new(0.0, 0.0, 10.0), Vector::new(0.0, 0.0, 10.0))],
            meshes: vec![mesh],
            ..Default::default()
        };
        models::from_file(0, Some(file))
    }

    fn transform(pos: Vector, rot: Rotation) -> S_Transform { Xf { pos, rot, scale: Vector::ONE }.managed() }
    fn pos(t: S_Transform) -> Vector { phys::vec(t.f_Position) }
    fn near(a: Vector, b: Vector) -> bool { (a - b).length() < 1e-4 }

    #[test]
    fn a_scene_models_bones_follow_it_and_managed() {
        unsafe {
            let model = arm_model();
            let name = cs("ARM");
            assert_eq!(CModel_NumBones(model), 2);
            assert_eq!(CModel_FindBoneIndex(model, name.as_ptr() as usize), 1, "names are case blind");
            assert_eq!(CModel_boneParent(model, 1), 0);
            assert!(near(pos(CModel_GetBoneTransform(model, 1)), Vector::new(0.0, 0.0, 10.0)));

            // its hitbox, as ModelHitboxes reads it
            assert_eq!(CModel_GetHitboxSetCount(model, 0), 1);
            let set = CModel_GetHitboxSetByIndex(model, 0, 0);
            assert_eq!(read(Get__CHitBoxSet_m_name(set)), "default");
            assert_eq!(CHitBoxSet_numhitboxes(set), 1);
            let h = CHitBoxSet_pHitbox(set, 0);
            assert_eq!(read(Get__CHitBox_m_sBoneName(h)), "arm");
            assert_eq!(Get__CHitBox_m_nShapeType(h), 2);
            assert_eq!(Get__CHitBox_m_flShapeRadius(h), 2.0);
            assert_eq!(read(CHitBox_GetTag(h, 0)), "head");
            assert_eq!(read(CHitBox_GetTag(h, 1)), "");
            assert_eq!(CModel_GetBoneIndexForHitbox(model, h), 1);
            assert_eq!(CModel_GetHitboxSetByIndex(model, 1, 0), 0, "no second set");

            // placed at x 100, turned a quarter about z: the arm stands 10 over it
            let at = transform(Vector::new(100.0, 0.0, 0.0), Rotation::from_rotation_z(std::f32::consts::FRAC_PI_2));
            let obj = CMdlnmtnnstnc_Create();
            CMdlnmtnnstnc_SetModel(obj, model, &at as *const _ as usize);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(obj, 1)), Vector::new(100.0, 0.0, 10.0)));
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform_1(obj, name.as_ptr() as usize)), Vector::new(100.0, 0.0, 10.0)));
            assert_eq!(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(obj, 7)), Vector::ZERO, "no such bone: zeroes");

            // managed moves it, and bends the arm (a procedural bone): parent space, then world
            let moved = transform(Vector::new(0.0, 50.0, 0.0), Rotation::IDENTITY);
            CMdlnmtnnstnc_SetTransform(obj, &moved as *const _ as usize);
            CMdlnmtnnstnc_Update(obj, 0.016);
            let bent = transform(Vector::new(5.0, 0.0, 0.0), Rotation::IDENTITY);
            CMdlnmtnnstnc_SetParentSpaceBone(obj, 1, &bent as *const _ as usize);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(obj, 1)), Vector::new(5.0, 50.0, 0.0)));
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBonePreviousTransform(obj, 1)), Vector::new(100.0, 0.0, 10.0)), "where it was");
            let mut parent_space = [transform(Vector::ZERO, Rotation::IDENTITY); 2];
            CMdlnmtnnstnc_GetParentSpaceBones(obj, 2, parent_space.as_mut_ptr() as usize);
            assert!(near(pos(parent_space[1]), Vector::new(5.0, 0.0, 0.0)));
            // the next update starts again from the animation's pose (bind, for now)
            CMdlnmtnnstnc_Update(obj, 0.016);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(obj, 1)), Vector::new(0.0, 50.0, 10.0)));

            // a physics bone (a ragdoll's) wins, in the model's space
            let ragdoll = transform(Vector::new(0.0, 0.0, -3.0), Rotation::IDENTITY);
            CMdlnmtnnstnc_SetPhysicsBone(obj, 1, &ragdoll as *const _ as usize);
            assert_eq!(CMdlnmtnnstnc_HasPhysicsBones(obj), 1);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(obj, 1)), Vector::new(0.0, 50.0, -3.0)));
            CMdlnmtnnstnc_ClearPhysicsBones(obj);
            let point = phys::v3(rapier3d::math::Vector::new(0.0, 50.0, 9.0));
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            assert_eq!(CMdlnmtnnstnc_GetClosestBoneIndex(obj, &point as *const _ as usize), 1);

            // a second model merged onto the first takes its arm's pose
            let clothes = arm_model();
            let worn = CMdlnmtnnstnc_Create();
            CMdlnmtnnstnc_SetModel(worn, clothes, &moved as *const _ as usize);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(worn);
            CMdlnmtnnstnc_SetParentSpaceBone(obj, 1, &bent as *const _ as usize);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            CMdlnmtnnstnc_MergeFrom(worn, obj, 0);
            assert!(near(pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform(worn, 1)), Vector::new(5.0, 50.0, 0.0)));
        }
    }

    #[test]
    fn a_downloaded_models_sequence_plays() {
        // s&box's own download cache, if this machine has one
        let Ok(dir) = std::env::var("ENGINE2_SAMPLE_ASSETS") else { return };
        let dir = std::path::Path::new(&dir).join("models/first_person");
        let Some(file) = std::fs::read_dir(&dir).ok().and_then(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).find(|p| p.to_string_lossy().contains("v_first_person_arms_human."))) else { return };
        crate::fs::add_link("models/first_person/v_first_person_arms_human.vmdl_c", file.to_str().unwrap());
        unsafe {
            let name = cs("models/first_person/v_first_person_arms_human.vmdl");
            let model = Glue_Resources_GetModel(name.as_ptr() as usize, core::mem::zeroed());
            let at = transform(Vector::ZERO, Rotation::IDENTITY);
            let obj = CMdlnmtnnstnc_Create();
            CMdlnmtnnstnc_SetModel(obj, model, &at as *const _ as usize);
            CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
            let hand = cs("hand_R");
            let rest = pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform_1(obj, hand.as_ptr() as usize));

            let seq = cs("Punching_Right_Hit_01");
            CMdlnmtnnstnc_SetSequence(obj, seq.as_ptr() as usize);
            assert_eq!(read(CMdlnmtnnstnc_GetSequence(obj)), "Punching_Right_Hit_01");
            let duration = CMdlnmtnnstnc_GetSequenceDuration(obj);
            assert!(duration > 0.1);
            CMdlnmtnnstnc_SetSequenceLooping(obj, 0);
            // through the punch a tenth at a time: the hand goes somewhere, and it ends
            let mut farthest = 0f32;
            for _ in 0..12 {
                CMdlnmtnnstnc_Update(obj, duration / 10.0);
                CMdlnmtnnstnc_CalculateWorldSpaceBones(obj);
                farthest = farthest.max((pos(CMdlnmtnnstnc_GetWorldSpaceRenderBoneTransform_1(obj, hand.as_ptr() as usize)) - rest).length());
            }
            assert!(farthest > 1.0, "the hand moved {farthest}");
            assert_eq!(CMdlnmtnnstnc_GetSequenceCycle(obj), 1.0);
            assert_eq!(CMdlnmtnnstnc_IsSequenceFinished(obj), 1);
            // looping, it comes round again
            CMdlnmtnnstnc_SetSequenceLooping(obj, 1);
            CMdlnmtnnstnc_SetSequenceCycle(obj, 0.9);
            CMdlnmtnnstnc_Update(obj, duration / 5.0);
            assert!((CMdlnmtnnstnc_GetSequenceCycle(obj) - 0.1).abs() < 1e-3);
            assert_eq!(CMdlnmtnnstnc_IsSequenceFinished(obj), 0);
        }
    }
}

// ---- maps (world.rs): a world from a map's pak, its folder and its entities

use crate::world;

pub unsafe fn g_pWrldRndrrMgr_CreateWorld(map: usize, scene_world: usize, _async: i32, _ignore_existing: i32, _vis: i32, _precache: i32, _group: S_Sandbox_StringToken, _tx: usize) -> usize {
    world::create(&unsafe { read(map) }, scene_world).unwrap_or(0)
}
pub unsafe fn g_pWrldRndrrMgr_MountWorldVPK(name: usize, path: usize) -> i32 {
    crate::fs::mount(&unsafe { read(name) }, &unsafe { read(path) }).is_ok() as i32
}
pub unsafe fn g_pWrldRndrrMgr_UnmountWorldVPK(name: usize) -> i32 { crate::fs::unmount(&unsafe { read(name) }) as i32 }
pub unsafe fn IWorldReference_Release(w: usize) { world::release(w) }
/// Loaded as soon as it's made: there is nothing to stream in for a server.
pub unsafe fn IWorldReference_IsWorldLoaded(w: usize) -> i32 { world::with(w, |_| ()).is_some() as i32 }
pub unsafe fn IWorldReference_IsErrorWorld(w: usize) -> i32 { world::with(w, |_| ()).is_none() as i32 }
pub unsafe fn IWorldReference_GetSceneWorld(w: usize) -> i32 { world::with(w, |x| crate::handles::of(x.scene_world)).unwrap_or(0) }
pub unsafe fn IWorldReference_GetFolder(w: usize) -> usize { world::with(w, |x| x.folder.as_ptr() as usize).unwrap_or(c"".as_ptr() as usize) }
pub unsafe fn IWorldReference_GetEntityCount(w: usize, lump: usize) -> i32 { world::lump(w, &unsafe { read(lump) }).len() as i32 }
pub unsafe fn IWorldReference_GetEntityKeyValues(w: usize, lump: usize, i: i32) -> usize {
    world::lump(w, &unsafe { read(lump) }).get(i as usize).map(|e| *e as *const _ as usize).unwrap_or(0)
}
pub unsafe fn CEntityKeyValues_GetKeyCount(e: usize) -> i32 { world::entity(e).map(|e| e.keys.len() as i32).unwrap_or(0) }
pub unsafe fn CEntityKeyValues_GetKey(e: usize, i: i32) -> u32 { world::entity(e).and_then(|e| e.keys.get(i as usize).map(|k| k.0)).unwrap_or(0) }
pub unsafe fn CEntityKeyValues_GetValueString(e: usize, key: S_Sandbox_StringToken, default: usize) -> usize {
    unsafe { CEntityKeyValues_GetValueString_1(e, key.f_Value, default) }
}
/// A key's value as text, or the default managed gave (its own string, handed back).
pub unsafe fn CEntityKeyValues_GetValueString_1(e: usize, key: u32, default: usize) -> usize {
    match world::entity(e).and_then(|e| e.get(key)) {
        Some(v) => returned(v.to_string()),
        None => default,
    }
}

#[cfg(test)]
mod built_models {
    //! A model made at runtime as managed's ModelBuilder makes one (an
    //! editor mesh, a procedural prop): its render mesh, bones, attachment,
    //! body groups and hitboxes, read back as a game reads any model.
    use super::*;
    use std::ffi::CString;

    fn cs(s: &str) -> CString { CString::new(s).unwrap() }
    fn v(x: f32, y: f32, z: f32) -> S_Vector3 { phys::v3(rapier3d::math::Vector::new(x, y, z)) }
    fn text(p: usize) -> String { unsafe { read(p) } }

    #[test]
    fn a_built_model_has_what_it_was_given() {
        unsafe {
            // PolygonMesh's: four vertices and two triangles, which managed keeps (MeshBuffers)
            let material = crate::camera::material("materials/dev/reflectivity_30.vmat");
            let mesh = MeshGlue_CreateRenderMesh(material, crate::rendermesh::TRIANGLES, cs("quad").as_ptr() as usize);
            MeshGlue_SetMeshVertexRange(mesh, 0, 4);
            MeshGlue_SetMeshIndexRange(mesh, 0, 6);
            let (lo, hi) = (v(0.0, 0.0, 0.0), v(32.0, 32.0, 0.0));
            MeshGlue_SetMeshBounds(mesh, &lo as *const _ as usize, &hi as *const _ as usize);

            // ModelBuilder.Create: its meshes, a body group of two choices, bones, an attachment, a hitbox
            let b = CModelBuilder_Create();
            assert_eq!(CModelBuilder_AddMeshGroup(b, cs("door_@0").as_ptr() as usize), 0);
            assert_eq!(CModelBuilder_AddMeshGroup(b, cs("door_@1").as_ptr() as usize), 1);
            CModelBuilder_AddRunTimeMesh(b, mesh, 1, 255);
            CModelBuilder_SetDefaultMeshGroupMask(b, 1);
            let id = phys::rot(rapier3d::math::Rotation::IDENTITY);
            let (root, arm) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 10.0));
            // the child first: its parent is found by name, wherever it comes
            CModelBuilder_AddRunTimeBone(b, cs("arm").as_ptr() as usize, cs("root").as_ptr() as usize, &arm as *const _ as usize, &id as *const _ as usize, 0);
            CModelBuilder_AddRunTimeBone(b, cs("root").as_ptr() as usize, cs("").as_ptr() as usize, &root as *const _ as usize, &id as *const _ as usize, 0);
            let tip = v(0.0, 0.0, 5.0);
            CModelBuilder_AddRunTimeAttachment(b, cs("hand").as_ptr() as usize, cs("arm").as_ptr() as usize, &tip as *const _ as usize, &id as *const _ as usize, 1.0, 0);
            let h = CModelBuilder_AddHitBox(b, cs("default").as_ptr() as usize, cs("arm").as_ptr() as usize);
            CBuilderHitBox_SetBoneName(h, cs("arm").as_ptr() as usize);
            CBuilderHitBox_AddTag(h, cs("head").as_ptr() as usize);
            let (c0, c1) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 8.0));
            CBuilderHitBox_SetCapsule(h, &c0 as *const _ as usize, &c1 as *const _ as usize, 2.0);
            let model = CModelBuilder_CreateRuntimeModel(b, cs("").as_ptr() as usize, 0);

            // as a game reads it
            assert_eq!(CModel_GetNumMeshes(model), 1);
            let (mut nv, mut nt, mut nd, mut lod, mut tr) = (0i32, 0i32, 0i32, 0i32, 0i32);
            let (mut mn, mut mx) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0));
            CModel_GetMeshInfo(model, 0, &mut nv as *mut _ as usize, &mut nt as *mut _ as usize, &mut nd as *mut _ as usize, &mut lod as *mut _ as usize, &mut tr as *mut _ as usize, &mut mn as *mut _ as usize, &mut mx as *mut _ as usize);
            assert_eq!((nv, nt, nd, lod), (4, 2, 1, 255));
            assert_eq!(phys::vec(mx), rapier3d::math::Vector::new(32.0, 32.0, 0.0));
            assert_eq!(CModel_NumBones(model), 2);
            assert_eq!(text(CModel_boneName(model, 0)), "arm");
            assert_eq!(CModel_boneParent(model, 0), 1);
            assert_eq!(phys::vec(CModel_GetBoneTransform(model, 0).f_Position), rapier3d::math::Vector::new(0.0, 0.0, 10.0));
            assert_eq!(CModel_HasSkinnedMeshes(model), 1);
            assert_eq!(CModel_GetNumAttachments(model), 1);
            assert_eq!(text(CModel_GetAttachmentNameFromIndex(model, 0)), "hand");
            assert_eq!(CModel_GetNumBodyParts(model), 1);
            assert_eq!(text(CModel_GetBodyPartName(model, 0)), "door");
            assert_eq!(CModel_GetNumBodyPartMeshes(model, 0), 2);
            assert_eq!(CModel_GetDefaultMeshGroupMask(model), 1);
            assert_eq!(CModel_GetHitboxSetCount(model, 0), 1);
            let set = CModel_FindHitboxSetByName(model, cs("default").as_ptr() as usize, 0);
            assert_eq!(CHitBoxSet_numhitboxes(set), 1);
            let hb = CHitBoxSet_pHitbox(set, 0);
            assert_eq!(text(Get__CHitBox_m_name(hb)), "arm");
            assert_eq!(text(CHitBox_GetTag(hb, 0)), "head");
            assert_eq!(phys::vec(Get__CHitBox_m_vMaxBounds(hb)), rapier3d::math::Vector::new(0.0, 0.0, 8.0));

            // a builder given only collision makes a model as before: no file of its own
            let bare = CModelBuilder_Create();
            let m2 = CModelBuilder_CreateRuntimeModel(bare, cs("").as_ptr() as usize, 0);
            assert!(models::file(m2).is_none() && models::meshes_of(m2).is_none());
        }
    }
}
