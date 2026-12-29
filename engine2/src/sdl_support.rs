//! `sdl_support`: a small native library s&box's windowing loads beside SDL3,
//! for what SDL has no call for (SdlApi.Extensions, engine/Borealis.Sdl). It
//! isn't in sbox-public, so this library stands in for it under its name
//! (spike.sh links it), and managed must find every one of these to use any.
//! A game's window needs none of them: they're the editor's (borders,
//! taskbar, dragging files out) and a splash drawn without Vulkan. Those
//! that answer say they couldn't.
#![allow(non_snake_case)]
use core::ffi::{c_char, c_void};

type Window = *mut c_void;

#[no_mangle]
pub extern "C" fn SDL_SetClipboardBytes(_mime: *const c_char, _data: *const u8, _n: i32) -> u8 { 0 }
#[no_mangle]
pub extern "C" fn SDL_CreateStartupWindow(_title: *const c_char, _w: i32, _h: i32, _flags: u64) -> Window { core::ptr::null_mut() }
#[no_mangle]
pub extern "C" fn SDL_FillWindowColor(_w: Window, _r: u8, _g: u8, _b: u8, _a: u8) -> u8 { 0 }
#[no_mangle]
pub extern "C" fn SDL_PresentWindowPixels(_w: Window, _width: i32, _height: i32, _pixels: *const c_void, _pitch: i32) -> u8 { 0 }
#[no_mangle]
pub extern "C" fn SDL_ShowOpenFolderDialogAt(_callback: *const c_void, _user: *mut c_void, _w: Window, _path: *const c_char) {}
/// The kind of drive a path is on, for managed's system information: unknown.
#[no_mangle]
pub extern "C" fn SDL_GetPathDriveType(_path: *const c_char) -> *const c_char { c"".as_ptr() }
#[no_mangle]
pub extern "C" fn SDL_SetWindowExternalDropTarget(_w: Window, _callbacks: *const c_void) -> u8 { 0 }
#[no_mangle]
pub extern "C" fn SDL_BeginExternalDrag(_w: Window, _files: *const c_char, _text: *const c_char) -> i32 { 0 }
#[no_mangle]
pub extern "C" fn SDL_SetWindowMouseTransparent(_w: Window, _on: u8) {}
#[no_mangle]
pub extern "C" fn SDL_SetWindowCanMaximize(_w: Window, _on: u8) {}
#[no_mangle]
pub extern "C" fn SDL_SetWindowHasShadow(_w: Window, _on: u8) {}
#[no_mangle]
pub extern "C" fn SDL_SetWindowRoundedCorners(_w: Window, _on: u8) {}
#[no_mangle]
pub extern "C" fn SDL_SendWindowToBack(_w: Window) {}
#[no_mangle]
pub extern "C" fn SDL_RaiseWindowWithoutFocus(_w: Window) {}
#[no_mangle]
pub extern "C" fn SDL_SetWindowInTaskbar(_w: Window, _on: u8) {}
#[no_mangle]
pub extern "C" fn SDL_SetWindowCanClose(_w: Window, _on: u8) {}
#[no_mangle]
pub extern "C" fn SDL_SetWindowTaskbarOverlayIcon(_w: Window, _width: i32, _height: i32, _pixels: *const c_void, _text: *const c_char) {}
