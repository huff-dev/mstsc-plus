// Remote Desktop Connection - UI clone (Windows / Win32, no functionality).
//
// The window is a real Win32 dialog (class #32770, DS_MODALFRAME) exactly like
// the original, so the frame, caption and widgets are rendered natively. The
// title banner and the little "Show Options" glyph are assets extracted from
// the local Windows installation (see extract-assets.ps1).

#![windows_subsystem = "windows"]
#![allow(static_mut_refs)]

use std::ffi::c_void;
use std::mem::zeroed;
use std::collections::HashMap;
use std::ptr::{null, null_mut};

type BOOL = i32;
type UINT = u32;
type DWORD = u32;
type WPARAM = usize;
type LPARAM = isize;
type LRESULT = isize;
type HWND = *mut c_void;
type HINSTANCE = *mut c_void;
type HMODULE = *mut c_void;
type HANDLE = *mut c_void;
type HMENU = *mut c_void;
type HBRUSH = *mut c_void;
type HFONT = *mut c_void;
type HBITMAP = *mut c_void;
type HICON = *mut c_void;
type HDC = *mut c_void;
type HGDIOBJ = *mut c_void;
type HKEY = isize;
type LPCWSTR = *const u16;
type DLGPROC = Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM) -> isize>;
type SUBCLASSPROC =
    Option<unsafe extern "system" fn(HWND, UINT, WPARAM, LPARAM, usize, usize) -> LRESULT>;

#[repr(C)]
struct CopyDataStruct {
    dw_data: usize,
    cb_data: u32,
    lp_data: *mut c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct SIZE {
    cx: i32,
    cy: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct RECT {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct POINT {
    x: i32,
    y: i32,
}

#[repr(C)]
struct MSG {
    hwnd: HWND,
    message: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    time: DWORD,
    pt: POINT,
}

#[repr(C)]
struct COMBOBOXEXITEMW {
    mask: u32,
    i_item: isize,
    psz_text: *mut u16,
    cch_text_max: i32,
    i_image: i32,
    i_selected_image: i32,
    i_overlay: i32,
    i_indent: i32,
    l_param: LPARAM,
}

#[repr(C)]
struct COMBOBOXINFO {
    cb_size: u32,
    rc_item: RECT,
    rc_button: RECT,
    state_button: i32,
    hwnd_combo: HWND,
    hwnd_item: HWND,
    hwnd_list: HWND,
}

#[repr(C)]
struct LVCOLUMNW {
    mask: u32,
    fmt: i32,
    cx: i32,
    psz_text: *mut u16,
    cch_text_max: i32,
    i_sub_item: i32,
    i_image: i32,
    i_order: i32,
    cx_min: i32,
    cx_default: i32,
    cx_ideal: i32,
}

#[repr(C)]
struct TRACKMOUSEEVENT {
    cb_size: u32,
    dw_flags: u32,
    hwnd_track: HWND,
    dw_hover_time: u32,
}

#[repr(C)]
struct PAINTSTRUCT {
    hdc: HDC,
    f_erase: BOOL,
    rc_paint: RECT,
    f_restore: BOOL,
    f_inc_update: BOOL,
    rgb_reserved: [u8; 32],
}

#[repr(C)]
struct INITCOMMONCONTROLSEX {
    dw_size: DWORD,
    dw_icc: DWORD,
}

#[repr(C)]
struct ACTCTXW {
    cb_size: u32,
    dw_flags: u32,
    lp_source: LPCWSTR,
    w_processor_architecture: u16,
    w_lang_id: u16,
    lp_assembly_directory: LPCWSTR,
    lp_resource_name: LPCWSTR,
    lp_application_name: LPCWSTR,
    h_module: HINSTANCE,
}

#[link(name = "user32")]
extern "system" {
    fn CreateDialogIndirectParamW(
        h_instance: HINSTANCE,
        template: *const c_void,
        h_wnd_parent: HWND,
        dlg_proc: DLGPROC,
        init_param: LPARAM,
    ) -> HWND;
    fn DestroyWindow(h_wnd: HWND) -> BOOL;
    fn ShowWindow(h_wnd: HWND, n_cmd_show: i32) -> BOOL;
    fn UpdateWindow(h_wnd: HWND) -> BOOL;
    fn GetMessageW(lp_msg: *mut MSG, h_wnd: HWND, min: UINT, max: UINT) -> BOOL;
    fn TranslateMessage(lp_msg: *const MSG) -> BOOL;
    fn DispatchMessageW(lp_msg: *const MSG) -> LRESULT;
    fn IsDialogMessageW(h_dlg: HWND, lp_msg: *mut MSG) -> BOOL;
    fn PostQuitMessage(exit_code: i32);
    fn SendMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
    fn FindWindowW(class: LPCWSTR, title: LPCWSTR) -> HWND;
    fn CreateMutexW(attrs: *mut c_void, owner: BOOL, name: LPCWSTR) -> HANDLE;
    fn GetLastError() -> u32;
    fn MessageBoxW(hwnd: HWND, text: LPCWSTR, caption: LPCWSTR, flags: u32) -> i32;
    fn BeginPaint(h_wnd: HWND, ps: *mut PAINTSTRUCT) -> HDC;
    fn EndPaint(h_wnd: HWND, ps: *const PAINTSTRUCT) -> BOOL;
    fn FillRect(hdc: HDC, rect: *const RECT, brush: HBRUSH) -> i32;
    fn GetSysColorBrush(index: i32) -> HBRUSH;
    fn LoadImageW(hinst: HINSTANCE, name: LPCWSTR, typ: UINT, cx: i32, cy: i32, load: UINT) -> HANDLE;
    fn SetFocus(h_wnd: HWND) -> HWND;
    fn GetFocus() -> HWND;
    fn SetCapture(h_wnd: HWND) -> HWND;
    fn MapWindowPoints(from: HWND, to: HWND, points: *mut POINT, count: u32) -> i32;
    fn CreateSolidBrush(color: u32) -> HBRUSH;
    fn DeleteObject(obj: HGDIOBJ) -> BOOL;
    fn ReleaseCapture() -> BOOL;
    fn GetClientRect(h_wnd: HWND, rect: *mut RECT) -> BOOL;
    fn GetDC(h_wnd: HWND) -> HDC;
    fn ReleaseDC(h_wnd: HWND, hdc: HDC) -> i32;
    fn GetTextExtentPoint32W(hdc: HDC, text: LPCWSTR, len: i32, size: *mut SIZE) -> BOOL;
    fn GetWindow(h_wnd: HWND, cmd: UINT) -> HWND;
    fn GetWindowRect(h_wnd: HWND, rect: *mut RECT) -> BOOL;
    fn SetWindowPos(h_wnd: HWND, after: HWND, x: i32, y: i32, cx: i32, cy: i32, flags: UINT) -> BOOL;
    fn GetSystemMetrics(index: i32) -> i32;
    fn InvalidateRect(h_wnd: HWND, rect: *const RECT, erase: BOOL) -> BOOL;
    fn TrackMouseEvent(tme: *mut TRACKMOUSEEVENT) -> BOOL;
    fn BringWindowToTop(h_wnd: HWND) -> BOOL;
    fn PostMessageW(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> BOOL;
    fn EnableWindow(h_wnd: HWND, enable: BOOL) -> BOOL;
    fn SetActiveWindow(h_wnd: HWND) -> HWND;
    fn SetForegroundWindow(h_wnd: HWND) -> BOOL;
    fn SetTimer(h_wnd: HWND, id: usize, elapse: u32, func: *mut c_void) -> usize;
    fn GetCursorPos(point: *mut c_void) -> BOOL;
    fn CreatePopupMenu() -> HMENU;
    fn AppendMenuW(menu: HMENU, flags: u32, id: usize, text: LPCWSTR) -> BOOL;
    fn TrackPopupMenu(menu: HMENU, flags: u32, x: i32, y: i32, reserved: i32, wnd: HWND, rect: *mut RECT) -> i32;
    fn DestroyMenu(menu: HMENU) -> BOOL;
    fn GetParent(h_wnd: HWND) -> HWND;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        escapement: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike_out: u32,
        charset: u32,
        out_precision: u32,
        clip_precision: u32,
        quality: u32,
        pitch_and_family: u32,
        face: LPCWSTR,
    ) -> HFONT;
    fn CreateCompatibleDC(hdc: HDC) -> HDC;
    fn SelectObject(hdc: HDC, obj: HGDIOBJ) -> HGDIOBJ;
    fn BitBlt(hdc_dst: HDC, x: i32, y: i32, w: i32, h: i32, hdc_src: HDC, x1: i32, y1: i32, rop: u32) -> BOOL;
    fn DeleteDC(hdc: HDC) -> BOOL;
    fn SetBkMode(hdc: HDC, mode: i32) -> i32;
    fn SetTextColor(hdc: HDC, color: u32) -> u32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetModuleHandleW(name: LPCWSTR) -> HINSTANCE;
    fn CreateActCtxW(ctx: *const ACTCTXW) -> HANDLE;
    fn ActivateActCtx(ctx: HANDLE, cookie: *mut usize) -> BOOL;
    fn FindResourceW(module: HINSTANCE, name: *const u16, kind: *const u16) -> *mut c_void;
    fn LoadResource(module: HINSTANCE, res: *mut c_void) -> *mut c_void;
    fn SizeofResource(module: HINSTANCE, res: *mut c_void) -> u32;
    fn LockResource(data: *mut c_void) -> *mut c_void;
}

#[link(name = "comctl32")]
extern "system" {
    fn InitCommonControlsEx(icc: *const INITCOMMONCONTROLSEX) -> BOOL;
    fn ImageList_Create(cx: i32, cy: i32, flags: u32, initial: i32, grow: i32) -> HANDLE;
    fn ImageList_ReplaceIcon(himl: HANDLE, i: i32, hicon: HICON) -> i32;
    fn DestroyIcon(hicon: HICON) -> BOOL;
    fn SetWindowSubclass(h_wnd: HWND, proc_: SUBCLASSPROC, id: usize, data: usize) -> BOOL;
    fn DefSubclassProc(h_wnd: HWND, msg: UINT, w_param: WPARAM, l_param: LPARAM) -> LRESULT;
}

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(h_wnd: HWND, attr: DWORD, value: *const c_void, size: DWORD) -> i32;
}

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: HKEY,
        sub_key: LPCWSTR,
        value: LPCWSTR,
        flags: DWORD,
        typ: *mut DWORD,
        data: *mut c_void,
        data_size: *mut DWORD,
    ) -> i32;
}

// ---- constants --------------------------------------------------------------

const WS_POPUP: u32 = 0x8000_0000;
const WS_CHILD: u32 = 0x4000_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_BORDER: u32 = 0x0080_0000;
const WS_TABSTOP: u32 = 0x0001_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_CLIPSIBLINGS: u32 = 0x0400_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_VSCROLL: u32 = 0x0020_0000;

const DS_MODALFRAME: u32 = 0x0080;
const DS_SETFONT: u32 = 0x0040;
const DS_3DLOOK: u32 = 0x0004;

const WS_EX_DLGMODALFRAME: u32 = 0x0000_0001;
const WS_EX_WINDOWEDGE: u32 = 0x0000_0100;
const WS_EX_CLIENTEDGE: u32 = 0x0000_0200;

const SS_LEFT: u32 = 0x0000_0000;
const SS_CENTER: u32 = 0x0000_0001;
const SS_BITMAP: u32 = 0x0000_000E;
const SS_CENTERIMAGE: u32 = 0x0000_0200;
const BS_GROUPBOX: u32 = 0x0000_0007;
const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
const BM_SETCHECK: u32 = 0x00F1;
const STM_SETIMAGE: u32 = 0x0172;
const ES_AUTOHSCROLL: u32 = 0x0080;
const CBS_DROPDOWNLIST: u32 = 0x0003;
const CB_ADDSTRING_MSG: u32 = 0x0143;
const CB_SETCURSEL: u32 = 0x014E;
const TCS_HOTTRACK: u32 = 0x0040;
const TCM_GETCURSEL: u32 = 0x130B;
const TCM_SETCURSEL: u32 = 0x130C;
const TCM_INSERTITEM: u32 = 0x133E;
const TCIF_TEXT: u32 = 0x0001;
const TBS_AUTOTICKS: u32 = 0x0001;
const TBM_SETRANGE: u32 = 0x0406;
const TBM_SETPOS: u32 = 0x0405;
const TBM_SETTICFREQ: u32 = 0x0414;
const WM_NOTIFY: u32 = 0x004E;
const WM_HSCROLL: u32 = 0x0114;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_MOUSELEAVE: u32 = 0x02A3;
const TME_LEAVE: u32 = 0x0002;
const WM_LBUTTONUP: u32 = 0x0202;
const TCN_SELCHANGE: i32 = -551;
const SW_HIDE: i32 = 0;
const CBS_DROPDOWN: u32 = 0x0002;
const CBS_AUTOHSCROLL: u32 = 0x0040;

const WM_SETFONT: u32 = 0x0030;
const WM_SETICON: u32 = 0x0080;
const WM_PAINT: u32 = 0x000F;
const WM_CLOSE: u32 = 0x0010;
const WM_ERASEBKGND: u32 = 0x0014;
const WM_COMMAND: u32 = 0x0111;
const WM_CTLCOLORSTATIC: u32 = 0x0138;
const WM_CTLCOLORBTN: u32 = 0x0135;
const WM_ACTIVATE: u32 = 0x0006;
const WM_NCHITTEST: u32 = 0x0084;
const WM_DESTROY: u32 = 0x0002;
const WM_INITDIALOG: u32 = 0x0110;

const COLOR_3DFACE: i32 = 15;
const COLOR_WINDOW: i32 = 5;
const TRANSPARENT: i32 = 1;
const SRCCOPY: u32 = 0x00CC_0020;


const IMAGE_BITMAP: u32 = 0;
const IMAGE_ICON: u32 = 1;
const LR_LOADFROMFILE: u32 = 0x0010;

const ICC_STANDARD_CLASSES: u32 = 0x4000;
const ICC_LISTVIEW_CLASSES: u32 = 0x0001;
const LVS_REPORT: u32 = 0x0001;
const LVS_SINGLESEL: u32 = 0x0004;
const LVS_SHOWSELALWAYS: u32 = 0x0008;
const LVM_GETITEMTEXTW: u32 = 0x1073;
const LVM_SETEXTENDEDLISTVIEWSTYLE: u32 = 0x1036;
const LVM_SETIMAGELIST: u32 = 0x1003;
const LVIF_IMAGE: u32 = 0x0002;
const LVSIL_SMALL: usize = 1;
const LVM_SETCOLUMNWIDTH: u32 = 0x101E;
const LVM_GETCOLUMNWIDTH: u32 = 0x101D;
const LVM_DELETEITEM: u32 = 0x1008;
const WM_TIMER: u32 = 0x0113;
const SW_RESTORE: i32 = 9;
const WM_COPYDATA: u32 = 0x004A;
const LVM_HITTEST: u32 = 0x1012;
const LVM_GETITEMRECT: u32 = 0x100E;
const LVM_GETITEMCOUNT: u32 = 0x1004;
const WS_DISABLED: u32 = 0x0800_0000;
const WM_DRAWITEM: u32 = 0x002B;
const LVN_BEGINDRAG: i32 = -109;
const ERROR_ALREADY_EXISTS: u32 = 183;
const LVM_INSERTCOLUMNW: u32 = 0x1061;
const LVS_EX_FULLROWSELECT: u32 = 0x0020;
const LVS_EX_DOUBLEBUFFER: u32 = 0x10000;
const ICC_BAR_CLASSES: u32 = 0x0004;

const HKEY_CURRENT_USER: HKEY = 0x8000_0001u64 as isize;
const RRF_RT_REG_DWORD: u32 = 0x0010;

const CB_GETCURSEL: u32 = 0x0147;
const CB_GETCOUNT: u32 = 0x0146;
const CB_GETCOMBOBOXINFO: u32 = 0x0164;
const CBN_DROPDOWN: u32 = 7;
const CB_SETMINVISIBLE: u32 = 0x1701;
const CBEM_INSERTITEM: u32 = 0x040B;
const CBEIF_TEXT: u32 = 0x0001;
const CBN_SELCHANGE: u32 = 1;
const CBN_EDITCHANGE: u32 = 5;

// Same control ids the original dialog uses.
const IDC_COMPUTER: i32 = 13050;
const IDC_USER_NAME: i32 = 13064;

const SW_SHOW: i32 = 5;
const SWP_NOSIZE: u32 = 0x0001;
const SWP_NOMOVE: u32 = 0x0002;
const SWP_NOZORDER: u32 = 0x0004;
const SWP_NOACTIVATE: u32 = 0x0010;

// Client area of the original dialog at 100% scaling.
const CLIENT_W: i32 = 405;
const CLIENT_H: i32 = 221;

// ---- assets / globals -------------------------------------------------------

static mut FONT: HFONT = null_mut();
static mut HEADER_BMP: HBITMAP = null_mut();
static mut TOGGLE_SHOW: HBITMAP = null_mut();
static mut TOGGLE_SHOW_HOVER: HBITMAP = null_mut();
static mut TOGGLE_HIDE: HBITMAP = null_mut();
static mut TOGGLE_HIDE_HOVER: HBITMAP = null_mut();
static mut COMBO: HWND = null_mut();
static mut COMBO_EDIT: HWND = null_mut();
static mut USER_NAME: HWND = null_mut();
static mut USER_COMBO_EX: HWND = null_mut();
static mut LINK: HWND = null_mut();
static mut SYNCING: bool = false;
static mut LAST_EDIT_LEN: usize = 0;
static mut LAST_HOST: String = String::new();
static mut ACT_CTX: HANDLE = null_mut();
static mut ACT_COOKIE: usize = 0;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

static ASSETS_DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

/// Assets embedded in the executable (see app.rc), extracted to a cache folder
/// on first run so the app can be distributed as a single file.
const EMBEDDED_ASSETS: [(u16, &str); 13] = [
    (101, "header.bmp"),
    (102, "toggle_show.bmp"),
    (103, "toggle_show_hover.bmp"),
    (104, "toggle_hide.bmp"),
    (105, "toggle_hide_hover.bmp"),
    (106, "app.manifest"),
    (107, "icons\\devices.bmp"),
    (108, "icons\\disp_cfg.bmp"),
    (109, "icons\\disp_colors.bmp"),
    (110, "icons\\perf.bmp"),
    (111, "icons\\gen_logon_face.bmp"),
    (112, "icons\\user.ico"),
    (113, "app.ico"),
];

unsafe fn ensure_assets() -> std::path::PathBuf {
    let mut dir = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    dir.push_str("\\mstsc+\\assets");
    let root = std::path::PathBuf::from(&dir);
    let _ = std::fs::create_dir_all(&root);
    let module = GetModuleHandleW(null());
    for (id, rel) in EMBEDDED_ASSETS {
        let target = root.join(rel);
        if target.exists() {
            continue;
        }
        let name = id as usize as *const u16;
        let res = FindResourceW(module, name, 10usize as *const u16 /* RT_RCDATA */);
        if res == null_mut() {
            continue;
        }
        let data = LoadResource(module, res);
        let size = SizeofResource(module, res);
        let ptr = LockResource(data);
        if data == null_mut() || ptr == null_mut() || size == 0 {
            continue;
        }
        if let Some(parent) = target.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let bytes = std::slice::from_raw_parts(ptr as *const u8, size as usize);
        let _ = std::fs::write(&target, bytes);
    }
    root
}

fn asset(name: &str) -> Vec<u16> {
    // Prefer assets shipped next to the executable, then the source tree
    // (development), then the unpacked copy of the embedded resources.
    let mut dir = std::env::current_exe().unwrap_or_default();
    dir.pop();
    let side = dir.join("assets").join(name);
    if side.exists() {
        return wide(&side.to_string_lossy());
    }
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(name);
    if source.exists() {
        return wide(&source.to_string_lossy());
    }
    if let Some(root) = ASSETS_DIR.get() {
        let path = root.join(name);
        if path.exists() {
            return wide(&path.to_string_lossy());
        }
    }
    wide(&side.to_string_lossy())
}


unsafe fn load_bitmap(name: &str) -> HBITMAP {
    let path = asset(name);
    LoadImageW(null_mut(), path.as_ptr(), IMAGE_BITMAP, 0, 0, LR_LOADFROMFILE)
        as HBITMAP
}

unsafe fn system_uses_dark_mode() -> bool {
    let sub = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
    let value = wide("AppsUseLightTheme");
    let mut light: u32 = 1;
    let mut size: u32 = 4;
    let ok = RegGetValueW(
        HKEY_CURRENT_USER,
        sub.as_ptr(),
        value.as_ptr(),
        RRF_RT_REG_DWORD,
        null_mut(),
        &mut light as *mut u32 as *mut c_void,
        &mut size,
    );
    ok == 0 && light == 0
}


unsafe fn set_window_text(hwnd: HWND, text: &str) {
    if hwnd == null_mut() {
        return;
    }
    let w = wide(text);
    SendMessageW(hwnd, 0x000C /* WM_SETTEXT */, 0, w.as_ptr() as LPARAM);
}

unsafe fn window_text(hwnd: HWND) -> String {
    let mut buf = vec![0u16; 512];
    SendMessageW(hwnd, 0x000D /* WM_GETTEXT */, buf.len() as WPARAM, buf.as_mut_ptr() as LPARAM);
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len])
}

unsafe fn db_connection_for(host: &str) -> Option<Connection> {
    let host = host.trim();
    if host.is_empty() {
        return None;
    }
    CONNECTIONS
        .lock()
        .unwrap()
        .iter()
        .find(|c| c.host.eq_ignore_ascii_case(host))
        .cloned()
}

unsafe fn connection_has_users(host: &str) -> bool {
    db_connection_for(host)
        .map(|c| {
            c.users
                .iter()
                .any(|u| !u.eq_ignore_ascii_case("None specified") && !u.trim().is_empty())
        })
        .unwrap_or(false)
}
unsafe fn saved_hosts() -> Vec<String> {
    CONNECTIONS
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.host.clone())
        .collect()
}

unsafe fn user_combo_reset() {
    if USER_COMBO_EX == null_mut() {
        return;
    }
    // CBEM_GETITEMCOUNT does not exist (0x040A is CBEM_HASEDITCHANGED), so
    SendMessageW(USER_COMBO_EX, 0x014B /* CB_RESETCONTENT */, 0, 0);
}

unsafe fn saved_entries() -> Vec<(String, String)> {
    CONNECTIONS
        .lock()
        .unwrap()
        .iter()
        .map(|c| (c.name.clone(), c.host.clone()))
        .collect()
}

/// Accepts either a saved connection name or its address; returns the address.
unsafe fn resolve_host(input: &str) -> String {
    let typed = input.trim();
    if typed.is_empty() {
        return String::new();
    }
    let conns = CONNECTIONS.lock().unwrap();
    if let Some(c) = conns.iter().find(|c| c.name.eq_ignore_ascii_case(typed)) {
        return c.host.clone();
    }
    if let Some(c) = conns.iter().find(|c| c.host.eq_ignore_ascii_case(typed)) {
        return c.host.clone();
    }
    typed.to_string()
}

unsafe fn combo_host() -> String {
    if COMBO == null_mut() {
        return String::new();
    }
    if COMBO_EDIT != null_mut() {
        let typed = window_text(COMBO_EDIT);
        if !typed.trim().is_empty() {
            return resolve_host(&typed);
        }
    }
    let selected = SendMessageW(COMBO, CB_GETCURSEL, 0, 0);
    if selected >= 0 {
        let hosts = saved_hosts();
        if let Some(host) = hosts.get(selected as usize) {
            return host.clone();
        }
    }
    String::new()
}

/// The ComboBoxEx wrapper gives its inner list a zero-height popup; size it to
/// the item count right before it opens (the original dialog's list is usable).
unsafe fn fix_combo_dropdown(control: HWND) {
    let mut combo = control;
    // If we were given a ComboBoxEx32, use its inner combo box.
    let child = GetWindow(control, 5 /* GW_CHILD */);
    if child != null_mut() {
        combo = child;
    }
    let count = SendMessageW(combo, CB_GETCOUNT, 0, 0);
    if count <= 0 {
        return;
    }
    let mut info: COMBOBOXINFO = zeroed();
    info.cb_size = std::mem::size_of::<COMBOBOXINFO>() as u32;
    SendMessageW(
        combo,
        CB_GETCOMBOBOXINFO,
        0,
        &mut info as *mut COMBOBOXINFO as LPARAM,
    );
    if info.hwnd_list == null_mut() {
        return;
    }
    let mut rc: RECT = zeroed();
    GetWindowRect(combo, &mut rc);
    let width = rc.right - rc.left;
    let item_h = (info.rc_item.bottom - info.rc_item.top).max(16);
    let height = item_h * count as i32 + 2;
    SetWindowPos(
        info.hwnd_list,
        null_mut(),
        0,
        0,
        width,
        height,
        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
}

unsafe fn combo_add_host(combo_ex: HWND, host: &str) {
    let mut buf = wide(host);
    let mut item: COMBOBOXEXITEMW = zeroed();
    item.mask = CBEIF_TEXT;
    item.i_item = -1; // append
    item.psz_text = buf.as_mut_ptr();
    item.cch_text_max = buf.len() as i32;
    SendMessageW(
        combo_ex,
        CBEM_INSERTITEM,
        0,
        &mut item as *mut COMBOBOXEXITEMW as LPARAM,
    );
}

/// Inline auto-complete against the saved connections, like the real address box:
/// typing a prefix completes it and leaves the added part selected.
unsafe fn autocomplete_from_edit() {
    if SYNCING || COMBO_EDIT == null_mut() {
        return;
    }
    let typed = window_text(COMBO_EDIT);
    let len = typed.chars().count();
    if typed.trim().is_empty() || len <= LAST_EDIT_LEN {
        LAST_EDIT_LEN = len;
        sync_user_name();
        return;
    }
    LAST_EDIT_LEN = len;

    let prefix = typed.to_lowercase();
    let mut match_host: Option<String> = None;
    for host in saved_hosts() {
        if host.to_lowercase().starts_with(&prefix) {
            match_host = Some(host);
            break;
        }
    }

    if let Some(host) = match_host {
        if host != typed {
            SYNCING = true;
            let text = wide(&host);
            SendMessageW(COMBO_EDIT, 0x000C /* WM_SETTEXT */, 0, text.as_ptr() as LPARAM);
            SendMessageW(COMBO_EDIT, 0x00B1 /* EM_SETSEL */, len as WPARAM, -1);
            SYNCING = false;
        }
    }
    sync_user_name();
}

/// Mirror what the original does when the address changes: look the host up in
/// the saved connections and show its user name (or "None specified").
/// When an entry is picked from the drop-down, show it in the address box and
/// pull the saved user name for that host.
unsafe fn apply_combo_selection() {
    if SYNCING {
        return; // setting the edit text re-enters us via CBN_EDITCHANGE
    }
    SYNCING = true;
    let selected = SendMessageW(COMBO, CB_GETCURSEL, 0, 0);
    if selected >= 0 {
        let hosts = saved_hosts();
        if let Some(host) = hosts.get(selected as usize) {
            if COMBO_EDIT != null_mut() {
                let text = wide(host);
                SendMessageW(COMBO_EDIT, 0x000C /* WM_SETTEXT */, 0, text.as_ptr() as LPARAM);
                SendMessageW(COMBO_EDIT, 0x00B1 /* EM_SETSEL */, 0, -1);
            }
        }
    }
    SYNCING = false;
    sync_user_name();
}

unsafe fn sync_user_name() {
    if USER_NAME == null_mut() {
        return;
    }
    let host = combo_host();
    let was_syncing = SYNCING;
    SYNCING = true;
    if host != LAST_HOST {
        LAST_HOST = host.clone();
        user_combo_reset();
        let mut chosen = "None specified".to_string();
        let mut added: Vec<String> = Vec::new();
        if let Some(conn) = db_connection_for(&host) {
            for u in &conn.users {
                if u.eq_ignore_ascii_case("None specified") {
                    continue;
                }
                if added.iter().any(|a| a.eq_ignore_ascii_case(u)) {
                    continue;
                }
                added.push(u.clone());
                let mut ubuf = wide(u);
                SendMessageW(USER_COMBO_EX, 0x0143 /* CB_ADDSTRING */, 0, ubuf.as_mut_ptr() as LPARAM);
            }
            if !conn.selected.trim().is_empty() {
                chosen = conn.selected.clone();
            }
        }
        set_window_text(USER_NAME, &chosen);
    }
    // Same status line logic as the original.
    let status = if host.is_empty() {
        "The computer name field is blank. Enter a full remote computer name."
    } else {
        "You will be asked for credentials when you connect."
    };
    set_window_text(LINK, status);
    SYNCING = was_syncing;
    update_connect_enabled();
    update_quick_add();
}

/// In-memory DLGTEMPLATE (classic format) for the main window.
fn dialog_template() -> Vec<u16> {
    let mut t: Vec<u16> = Vec::with_capacity(128);
    let style = WS_POPUP
        | WS_CAPTION
        | WS_SYSMENU
        | WS_MINIMIZEBOX
        | WS_CLIPSIBLINGS
        | WS_THICKFRAME
        | DS_MODALFRAME
        | DS_SETFONT
        | DS_3DLOOK;
    let ex_style = WS_EX_DLGMODALFRAME | WS_EX_WINDOWEDGE;

    t.push((style & 0xFFFF) as u16);
    t.push((style >> 16) as u16);
    t.push((ex_style & 0xFFFF) as u16);
    t.push((ex_style >> 16) as u16);
    t.push(0); // no controls in the template
    t.push(0); // x
    t.push(0); // y
    t.push(270); // cx in dialog units
    t.push(136); // cy in dialog units
    t.push(0); // no menu
    t.push(0); // default dialog class
    for c in "mstsc+".encode_utf16() {
        t.push(c);
    }
    t.push(0);
    t.push(8); // font size in points, same as the original dialog
    for c in "MS Shell Dlg".encode_utf16() {
        t.push(c);
    }
    t.push(0);
    if t.len() % 2 != 0 {
        t.push(0);
    }
    t
}

// ---- dialog procedure -------------------------------------------------------

/// Keeps the resizable frame metrics of the original while blocking resize:
/// the hit-test border is reported as HTBORDER, just like DS_MODALFRAME does.
unsafe extern "system" fn hit_test_subclass(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if msg == WM_NCHITTEST {
        let hit = DefSubclassProc(hwnd, msg, wparam, lparam);
        if (10..=17).contains(&hit) {
            return 18; // HTBORDER
        }
        return hit;
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn dlgproc(hwnd: HWND, msg: UINT, wparam: WPARAM, _lparam: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => 1,

        WM_ERASEBKGND => 1,

        WM_CTLCOLORSTATIC => {
            let hdc = wparam as HDC;
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, 0);
            GetSysColorBrush(COLOR_3DFACE) as isize
        }

        WM_ACTIVATE => {
            // Like the original: the address box gets focus, text selected.
            if (wparam & 0xFFFF) != 0 && !EXPANDED && COMBO_EDIT != null_mut() {
                SendMessageW(COMBO_EDIT, 0x00B1 /* EM_SETSEL */, 0, -1);
                SetFocus(COMBO_EDIT);
            }
            1
        }

        WM_TIMER => {
            if wparam == 7 {
                conn_apply_status();
            }
            0
        }


        WM_DROPFILES => {
            handle_dropped_files(wparam as HANDLE);
            0
        }

        WM_COPYDATA => {
            let cds = &*(_lparam as *const CopyDataStruct);
            if cds.dw_data == 1 && cds.lp_data != null_mut() {
                let units = std::slice::from_raw_parts(
                    cds.lp_data as *const u16,
                    cds.cb_data as usize / 2,
                );
                let len = units.iter().position(|&c| c == 0).unwrap_or(units.len());
                let path = String::from_utf16_lossy(&units[..len]);
                let host_opt = rdp_file_host(&path);
                let had_users = host_opt
                    .as_ref()
                    .map(|h| connection_has_users(h))
                    .unwrap_or(false);
                if let Some(host) = host_opt {
                    QUICK_ADD_HOST = host.clone();
                    show_opened_host(&host, had_users);
                    update_quick_add();
                }
            }
            1
        }
        WM_COMMAND => {
            let id = (wparam & 0xFFFF) as i32;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            if id == 1 {
                if EXPANDED {
                    let mut pt: SPt = zeroed();
                    GetCursorPos(&mut pt as *mut SPt as *mut c_void);
                    let mut cr: RECT = zeroed();
                    GetWindowRect(CONNECT_BTN, &mut cr);
                    if connect_button_has_arrow(CONNECT_BTN, pt.x - cr.left) {
                        show_connect_menu(hwnd);
                    } else {
                        connect_selected();
                    }
                } else {
                    connect_home();
                }
            } else if id == 2 {
                DestroyWindow(hwnd);
                PostQuitMessage(0);
            } else if id == 3 {
                conn_add();
            } else if id == IDC_COMPUTER && code == CBN_SELCHANGE {
                LAST_EDIT_LEN = 0;
                apply_combo_selection();
            } else if id == IDC_COMPUTER && code == CBN_EDITCHANGE {
                autocomplete_from_edit();
            } else if code == CBN_DROPDOWN {
                fix_combo_dropdown(_lparam as HWND);
            } else if code == CBN_DROPDOWN {
                fix_combo_dropdown(_lparam as HWND);
            }
            1
        }

        WM_MOUSEMOVE => {
            let x = (_lparam & 0xFFFF) as i16 as i32;
            let y = ((_lparam >> 16) & 0xFFFF) as i16 as i32;
            let bar_y = if EXPANDED { 431 } else { 190 };
            let (hx0, hx1, hy0, hy1) = if EXPANDED {
                (11, 103, 431, 452)
            } else {
                (11, 108, 190, 211)
            };
            let inside = x >= hx0 && x < hx1 && y >= hy0 && y < hy1;
            if inside != HOVER {
                HOVER = inside;
                let r = RECT { left: 9, top: bar_y - 3, right: 111, bottom: bar_y + 25 };
                InvalidateRect(hwnd, &r, 0);
            }
            if !TRACKING {
                let mut tme = TRACKMOUSEEVENT {
                    cb_size: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dw_flags: TME_LEAVE,
                    hwnd_track: hwnd,
                    dw_hover_time: 0,
                };
                TrackMouseEvent(&mut tme);
                TRACKING = true;
            }
            0
        }

        WM_MOUSELEAVE => {
            TRACKING = false;
            if HOVER {
                HOVER = false;
                let bar_y = if EXPANDED { 431 } else { 190 };
                let r = RECT { left: 9, top: bar_y - 3, right: 111, bottom: bar_y + 25 };
                InvalidateRect(hwnd, &r, 0);
            }
            0
        }

        WM_NOTIFY => {
            let nm = &*(_lparam as *const NMHDR);
            if nm.hwnd_from == TAB && nm.code == TCN_SELCHANGE {
                let selected = SendMessageW(TAB, TCM_GETCURSEL, 0, 0);
                for i in 0..6 {
                    if PAGES[i] != null_mut() {
                        if selected == i as isize {
                            ShowWindow(PAGES[i], SW_SHOW);
                            BringWindowToTop(PAGES[i]);
                        } else {
                            ShowWindow(PAGES[i], SW_HIDE);
                        }
                    }
                }
            }
            0
        }

        WM_LBUTTONUP => {
            // Mouse messages carry the client coordinates in lParam (wParam is
            // the MK_* key state).
            let x = (_lparam & 0xFFFF) as i16 as i32;
            let y = ((_lparam >> 16) & 0xFFFF) as i16 as i32;
            let bar_y = if EXPANDED { 431 } else { 190 };
            if x >= 6 && x <= 141 && y >= bar_y && y < bar_y + 23 {
                set_options_visible(hwnd, !EXPANDED);
                return 1;
            }
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            1
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            1
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut client: RECT = zeroed();
            GetClientRect(hwnd, &mut client);
            FillRect(hdc, &client, GetSysColorBrush(COLOR_3DFACE));

            let mem = CreateCompatibleDC(hdc);

            // Banner (already contains the 3D separator line under it).
            let old = SelectObject(mem, HEADER_BMP as HGDIOBJ);
            BitBlt(hdc, 0, 0, 405, 72, mem, 0, 0, SRCCOPY);

            // Options toggle: the same pixels as the original, captured in all
            // four states (collapsed/expanded x normal/hover).
            let patch = if EXPANDED {
                if HOVER { TOGGLE_HIDE_HOVER } else { TOGGLE_HIDE }
            } else if HOVER {
                TOGGLE_SHOW_HOVER
            } else {
                TOGGLE_SHOW
            };
            if patch != null_mut() {
                SelectObject(mem, patch as HGDIOBJ);
                let patch_x = if EXPANDED { 5 } else { 0 };
                BitBlt(hdc, patch_x, if EXPANDED { 425 } else { 184 }, 128, 31, mem, 0, 0, SRCCOPY);
            }

            SelectObject(mem, old);
            DeleteDC(mem);
            EndPaint(hwnd, &ps);
            1
        }

        _ => 0,
    }
}

unsafe fn child_ex(
    class: &str,
    text: &str,
    style: u32,
    ex_style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    id: isize,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    CreateWindowExW_raw(
        ex_style,
        cls.as_ptr(),
        txt.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as HMENU,
        GetModuleHandleW(null()),
        null_mut(),
    )
}

unsafe fn child(
    class: &str,
    text: &str,
    style: u32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    parent: HWND,
    id: isize,
) -> HWND {
    let cls = wide(class);
    let txt = wide(text);
    CreateWindowExW_raw(
        0,
        cls.as_ptr(),
        txt.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        x,
        y,
        w,
        h,
        parent,
        id as HMENU,
        GetModuleHandleW(null()),
        null_mut(),
    )
}

#[link(name = "user32")]
extern "system" {
    #[link_name = "CreateWindowExW"]
    fn CreateWindowExW_raw(
        ex_style: u32,
        class: LPCWSTR,
        name: LPCWSTR,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: HWND,
        menu: HMENU,
        instance: HINSTANCE,
        param: *mut c_void,
    ) -> HWND;
}


// ---- options page (UI only) -------------------------------------------------

#[repr(C)]
struct NMHDR {
    hwnd_from: HWND,
    id_from: usize,
    code: i32,
}

#[repr(C)]
struct TCITEMW {
    mask: u32,
    state: u32,
    state_mask: u32,
    psz_text: *mut u16,
    cch_text_max: i32,
    i_image: i32,
    l_param: LPARAM,
}

static mut TAB: HWND = null_mut();
static mut PAGES: [HWND; 6] = [null_mut(); 6];
static mut COLLAPSED: [HWND; 6] = [null_mut(); 6];
static mut CONNECT_BTN: HWND = null_mut();
static mut HELP_BTN: HWND = null_mut();
static mut EXPANDED: bool = false;
static mut HOVER: bool = false;
static mut TRACKING: bool = false;

const COLLAPSED_COUNT: usize = 6;
const PAGE_X: i32 = 10;
const PAGE_Y: i32 = 103;
const PAGE_W: i32 = 384;
const PAGE_H: i32 = 315;

unsafe fn db_save_order() {
    let ids: Vec<i64> = CONNECTIONS.lock().unwrap().iter().map(|c| c.id).collect();
    if let Some(api) = &SQLITE {
        for (i, id) in ids.iter().enumerate() {
            let stmt = db_prepare("UPDATE connections SET sort_order = ?1 WHERE id = ?2");
            (api.bind_int64)(stmt, 1, i as i64);
            (api.bind_int64)(stmt, 2, *id);
            db_run(stmt);
        }
    }
}

unsafe fn list_hit_row(hwnd: HWND, x: i32, y: i32) -> i32 {
    let mut hi: LVHITTESTINFO = zeroed();
    hi.pt = POINT { x, y };
    SendMessageW(hwnd, LVM_HITTEST, 0, &mut hi as *mut LVHITTESTINFO as LPARAM) as i32
}

unsafe fn hide_drop_line() {
    if DROP_LINE != null_mut() {
        ShowWindow(DROP_LINE, SW_HIDE);
    }
}

unsafe fn show_drop_line(hwnd: HWND, row: i32, y: i32) {
    if DROP_LINE == null_mut() {
        return;
    }
    let count = SendMessageW(hwnd, LVM_GETITEMCOUNT, 0, 0) as i32;
    if count <= 0 {
        hide_drop_line();
        return;
    }
    let mut rc: RECT = zeroed();
    let target = if row >= 0 && row < count { row } else { count - 1 };
    if SendMessageW(
        hwnd,
        LVM_GETITEMRECT,
        target as WPARAM,
        &mut rc as *mut RECT as LPARAM,
    ) == 0
    {
        hide_drop_line();
        return;
    }
    let line_y = if row >= 0 && row < count { rc.top } else { rc.bottom };
    let mut lrc: RECT = zeroed();
    GetClientRect(hwnd, &mut lrc);
    let page = GetParent(hwnd);
    let mut pt = POINT { x: 0, y: line_y - 1 };
    MapWindowPoints(hwnd, page, &mut pt, 1);
    SetWindowPos(
        DROP_LINE,
        null_mut(),
        pt.x,
        pt.y,
        lrc.right,
        3,
        SWP_NOZORDER | SWP_NOACTIVATE,
    );
    InvalidateRect(DROP_LINE, null(), 1);
    ShowWindow(DROP_LINE, SW_SHOW);
    let _ = y;
}

unsafe fn conn_move_row(src_row: i32, dst_row: i32) {
    let src = match CONN_VISIBLE.get(src_row as usize) {
        Some(v) => *v,
        None => return,
    };
    let dst = if dst_row < 0 {
        usize::MAX
    } else {
        match CONN_VISIBLE.get(dst_row as usize) {
            Some(v) => *v,
            None => return,
        }
    };
    if dst != usize::MAX && dst == src {
        return;
    }
    {
        let mut items = CONNECTIONS.lock().unwrap();
        let value = items.remove(src);
        let insert_at = if dst == usize::MAX {
            items.len()
        } else if dst > src {
            dst - 1
        } else {
            dst
        };
        let pos = insert_at.min(items.len());
        items.insert(pos, value);
    }
    db_save_order();
    conn_refresh(None);
}

unsafe extern "system" fn conn_list_subclass(
    hwnd: HWND,
    msg: UINT,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    if CONN_DRAGGING {
        let x = (lparam & 0xFFFF) as i16 as i32;
        let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
        if msg == WM_MOUSEMOVE {
            show_drop_line(hwnd, list_hit_row(hwnd, x, y), y);
            return 0;
        }
        if msg == WM_LBUTTONUP {
            let row = list_hit_row(hwnd, x, y);
            hide_drop_line();
            ReleaseCapture();
            CONN_DRAGGING = false;
            conn_move_row(CONN_DRAG_SRC, row);
            return 0;
        }
    }
    DefSubclassProc(hwnd, msg, wparam, lparam)
}

unsafe extern "system" fn page_dlgproc(hwnd: HWND, msg: UINT, wparam: WPARAM, _lparam: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => 1,
        WM_COMMAND => {
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            let id = (wparam & 0xFFFF) as i32;
            let child = _lparam as HWND;
            if code == 0 /* BN_CLICKED */ {
                match id {
                    13052 => do_save(),
                    13053 => do_save_as(),
                    13051 => do_open(),
                    14001 => conn_add(),
                    14002 => conn_edit(),
                    14003 => conn_remove(),
                    14005 => conn_save_as(),
                    _ => {}
                }
            } else if false {            } else if code == CBN_DROPDOWN {
                fix_combo_dropdown(child);
            } else if code == 0x0300 /* EN_CHANGE */ {
                if child == CONN_SEARCH {
                    CONN_FILTER = window_text(child).trim().to_lowercase();
                    conn_refresh(None);
                } else {
                    PostMessageW(GetParent(hwnd), 0x8001 /* WM_APP+1 */, 0, 0);
                }
            }
            1
        }
        WM_DRAWITEM => {
            let dis = &*(_lparam as *const DrawItemStruct);
            if dis.ctl_id == 9001 {
                let brush = CreateSolidBrush(0x0000_0000);
                FillRect(dis.hdc, &dis.rc_item, brush);
                DeleteObject(brush as HGDIOBJ);
            }
            1
        }

        WM_HSCROLL => {
            if (_lparam as HWND) == TRACK_SIZE {
                update_size_label();
            }
            0
        }
        WM_NOTIFY => {
            let nm = &*(_lparam as *const NMHDR);
            if nm.hwnd_from == CONN_LIST && nm.code == LVN_ITEMCHANGED {
                conn_update_buttons();
            } else if nm.hwnd_from == CONN_LIST && nm.code == -3 /* NM_DBLCLK */ {
                conn_edit();
            } else if nm.hwnd_from == CONN_LIST && nm.code == LVN_BEGINDRAG {
                let lv = &*(_lparam as *const NMLISTVIEW);
                CONN_DRAG_SRC = lv.i_item;
                CONN_DRAGGING = true;
                SetCapture(CONN_LIST);
            }
            0
        }
        WM_ERASEBKGND => {
            let hdc = wparam as HDC;
            let mut rc: RECT = zeroed();
            GetClientRect(hwnd, &mut rc);
            FillRect(hdc, &rc, GetSysColorBrush(COLOR_WINDOW));
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = wparam as HDC;
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, 0);
            GetSysColorBrush(COLOR_WINDOW) as isize
        }
        _ => 0,
    }
}

fn page_template(title: &str) -> Vec<u16> {
    let mut t: Vec<u16> = Vec::with_capacity(64);
    let style = WS_CHILD | WS_CLIPSIBLINGS | DS_SETFONT | DS_3DLOOK;
    t.push((style & 0xFFFF) as u16);
    t.push((style >> 16) as u16);
    t.push(0); // ex style
    t.push(0); // ex style
    t.push(0); // no controls
    t.push(0); // x
    t.push(0); // y
    t.push(300); // cx
    t.push(260); // cy
    t.push(0); // menu
    t.push(0); // class
    for c in title.encode_utf16() {
        t.push(c);
    }
    t.push(0);
    t.push(8);
    for c in "MS Shell Dlg".encode_utf16() {
        t.push(c);
    }
    t.push(0);
    if t.len() % 2 != 0 {
        t.push(0);
    }
    t
}

unsafe fn opt_ctl(page: HWND, class: &str, text: &str, style: u32, x: i32, y: i32, w: i32, h: i32) -> HWND {
    let c = child(class, text, style, x, y, w, h, page, 0);
    SendMessageW(c, WM_SETFONT, FONT as WPARAM, 1);
    c
}

unsafe fn opt_label(page: HWND, text: &str, x: i32, y: i32, w: i32, h: i32) -> HWND {
    opt_ctl(page, "STATIC", text, SS_LEFT, x, y, w, h)
}

unsafe fn opt_group(page: HWND, text: &str, x: i32, y: i32, w: i32, h: i32) -> HWND {
    opt_ctl(page, "BUTTON", text, BS_GROUPBOX, x, y, w, h)
}

unsafe fn opt_icon(page: HWND, bmp: &str, x: i32, y: i32) {
    let c = child("STATIC", "", SS_BITMAP | SS_CENTERIMAGE, x, y, 32, 32, page, 0);
    let b = load_bitmap(bmp);
    if b != null_mut() {
        SendMessageW(c, STM_SETIMAGE, 0, b as LPARAM);
    }
}

unsafe fn opt_check(page: HWND, text: &str, x: i32, y: i32, w: i32, h: i32, checked: bool) -> HWND {
    let c = opt_ctl(page, "BUTTON", text, WS_TABSTOP | BS_AUTOCHECKBOX, x, y, w, h);
    SendMessageW(c, BM_SETCHECK, if checked { 1 } else { 0 }, 0);
    c
}

unsafe fn opt_button_id(page: HWND, text: &str, x: i32, y: i32, w: i32, h: i32, id: isize) -> HWND {
    let c = child("BUTTON", text, WS_TABSTOP, x, y, w, h, page, id);
    SendMessageW(c, WM_SETFONT, FONT as WPARAM, 1);
    c
}

unsafe fn opt_combo(page: HWND, x: i32, y: i32, w: i32, h: i32, items: &[&str], cur: i32) -> HWND {
    let c = opt_ctl(page, "COMBOBOX", "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST, x, y, w, h);
    for item in items {
        let txt = wide(item);
        SendMessageW(c, CB_ADDSTRING_MSG, 0, txt.as_ptr() as LPARAM);
    }
    SendMessageW(c, CB_SETCURSEL, cur as WPARAM, 0);
    SendMessageW(c, 0x1701 /* CB_SETMINVISIBLE */, 8, 0);
    c
}

unsafe fn build_options(hwnd: HWND, hinst: HINSTANCE) {
    let tab = child("SysTabControl32", "", WS_TABSTOP | TCS_HOTTRACK, 6, 81, 392, 341, hwnd, 5015);
    SendMessageW(tab, WM_SETFONT, FONT as WPARAM, 1);
    TAB = tab;
    let names = ["Connections", "Display", "Local Resources", "Experience", "About"];
    for (i, name) in names.iter().enumerate() {
        let mut text = wide(name);
        let mut item: TCITEMW = zeroed();
        item.mask = TCIF_TEXT;
        item.psz_text = text.as_mut_ptr();
        item.cch_text_max = text.len() as i32;
        SendMessageW(tab, TCM_INSERTITEM, i as WPARAM, &mut item as *mut TCITEMW as LPARAM);
    }
    SendMessageW(tab, TCM_SETCURSEL, 0, 0);

    for (i, name) in names.iter().enumerate() {
        let tpl = page_template(name);
        let page = CreateDialogIndirectParamW(
            hinst,
            tpl.as_ptr() as *const c_void,
            hwnd,
            Some(page_dlgproc),
            0,
        );
        SetWindowPos(page, null_mut(), PAGE_X, PAGE_Y, PAGE_W, PAGE_H, SWP_NOZORDER | SWP_NOACTIVATE);
        PAGES[i] = page;
    }

    // --- Display -------------------------------------------------------------
    let g = PAGES[1];
    opt_group(g, "Display configuration", 3, 7, 375, 138);
    opt_icon(g, "icons\\disp_cfg.bmp", 20, 26);
    opt_label(
        g,
        "Choose the &size of your remote desktop. Drag the slider all the way to the right to use the full screen.",
        65, 26, 291, 26,
    );
    let track = opt_ctl(g, "msctls_trackbar32", "", WS_TABSTOP | TBS_AUTOTICKS, 102, 59, 126, 31);
    TRACK_SIZE = track;
    SendMessageW(track, TBM_SETRANGE, 1, ((12u32) << 16) as LPARAM);
    SendMessageW(track, TBM_SETTICFREQ, 1, 0);
    SendMessageW(track, TBM_SETPOS, 1, 12);
    opt_label(g, "Small", 66, 62, 33, 20);
    opt_label(g, "Large", 234, 62, 63, 20);
    LBL_FULLSCREEN = opt_ctl(g, "STATIC", "Full Screen", SS_CENTER, 71, 93, 188, 16);
    opt_group(g, "Colors", 3, 151, 375, 78);
    opt_icon(g, "icons\\disp_colors.bmp", 20, 171);
    opt_label(g, "Choose the &color depth of the remote session.", 65, 169, 300, 16);
    COMBO_BPP = opt_combo(
        g, 65, 189, 170, 21,
        &[
            "High Color (15 bit)",
            "High Color (16 bit)",
            "True Color (24 bit)",
            "Highest Quality (32 bit)",
        ],
        3,
    );
    CHK_CONNBAR = opt_check(g, "Display the connection &bar when I use the full screen", 3, 237, 300, 16, true);

    // --- Local Resources -----------------------------------------------------
    let g = PAGES[2];
    opt_group(g, "Local devices and resources", 3, 7, 375, 80);
    opt_icon(g, "icons\\devices.bmp", 21, 24);
    opt_label(
        g,
        "Choose the devices and resources that you want to use in your remote session.",
        71, 24, 285, 39,
    );
    CHK_CLIPBOARD = opt_check(g, "C&lipboard", 71, 62, 125, 13, true);
    let cc_group = opt_group(g, "", 3, 95, 375, 97);
    let mut cc_size: SIZE = zeroed();
    {
        let hdc = GetDC(g);
        if hdc != null_mut() {
            let old = SelectObject(hdc, FONT as HGDIOBJ);
            let title = wide("Connection client");
            GetTextExtentPoint32W(hdc, title.as_ptr(), title.len() as i32 - 1, &mut cc_size);
            SelectObject(hdc, old);
            ReleaseDC(g, hdc);
        }
    }
    let cc_caption = opt_label(g, "Connection client", 10, 89, cc_size.cx + 4, 13);
    let client_icon = LoadImageW(
        null_mut(),
        asset("app.ico").as_ptr(),
        IMAGE_ICON,
        32,
        32,
        LR_LOADFROMFILE,
    );
    let client_pic = opt_ctl(g, "STATIC", "", 0x0003 /* SS_ICON */, 21, 112, 32, 32);
    if client_icon != null_mut() {
        SendMessageW(client_pic, 0x0170 /* STM_SETICON */, client_icon as WPARAM, 0);
    }
    let cc_label = opt_label(g, "RDP &client:", 71, 116, 90, 13);
    COMBO_CLIENT = opt_combo(
        g, 71, 134, 250, 200,
        &["Windows built-in (mstsc)", "FreeRDP"],
        0,
    );
    let cc_hint = opt_label(
        g,
        "Choose which client is used to open the remote session.",
        71, 158, 285, 13,
    );
    // Not implemented yet: show the whole section greyed out.
    for h in [cc_group, cc_caption, client_pic, cc_label, COMBO_CLIENT, cc_hint] {
        if h != null_mut() {
            EnableWindow(h, 0);
        }
    }


    // --- Experience ----------------------------------------------------------
    let g = PAGES[3];
    opt_group(g, "Performance", 3, 7, 375, 228);
    opt_icon(g, "icons\\perf.bmp", 20, 26);
    opt_label(g, "Choose your connection speed to optimize &performance.", 65, 26, 302, 18);
    COMBO_SPEED = opt_combo(
        g, 65, 46, 270, 21,
        &[
            "Modem (56 kbps)",
            "Low-speed broadband (256 kbps - 2 Mbps)",
            "Satellite (2 Mbps - 16 Mbps with high latency)",
            "High-speed broadband (2 Mbps - 10 Mbps)",
            "WAN (10 Mbps or higher with high latency)",
            "LAN (10 Mbps or higher)",
            "Detect connection quality automatically",
        ],
        6,
    );
    opt_label(g, "Connection quality-dependent features:", 65, 76, 302, 16);
    let features = [
        ("Desktop background", 99),
        ("Font smoothing", 120),
        ("Desktop composition", 141),
        ("Show window contents while dragging", 163),
        ("Menu and window animation", 184),
        ("Visual styles", 205),
    ];
    for (name, y) in features {
        opt_label(g, name, 81, y, 285, 16);
    }
    CHK_PERSIST = opt_check(g, "Persistent bitm&ap caching", 3, 247, 254, 20, true);
    CHK_RECONNECT = opt_check(g, "R&econnect if the connection is dropped", 3, 268, 254, 20, true);


    // --- About ---------------------------------------------------------------
    // --- About ---------------------------------------------------------------
    let g = PAGES[4];
    opt_group(g, "About mstsc+", 3, 7, 375, 292);
    let about_icon = LoadImageW(
        null_mut(),
        asset("app.ico").as_ptr(),
        IMAGE_ICON,
        32,
        32,
        LR_LOADFROMFILE,
    );
    let pic = opt_ctl(g, "STATIC", "", 0x0003 /* SS_ICON */, 16, 24, 32, 32);
    if about_icon != null_mut() {
        SendMessageW(pic, 0x0170 /* STM_SETICON */, about_icon as WPARAM, 0);
    }
    opt_label(
        g,
        "A recreation of the Windows Remote Desktop Connection client (mstsc) in Rust, with some quality-of-life additions.",
        58, 22, 310, 34,
    );
    let info = [
        ("Saved connections with per-connection user names, stored locally and encrypted.", 34),
        ("Live Online/Offline status for every saved address.", 18),
        ("Drag and drop .rdp files onto the connections table to import them.", 26),
    ];
    let mut info_y = 64;
    for (line, h) in info {
        opt_label(g, line, 16, info_y, 352, h);
        info_y += h + 4;
    }
    opt_label(g, "Version 1.0.0", 16, info_y + 10, 352, 13);


    for i in 0..6 {
        if PAGES[i] != null_mut() {
            ShowWindow(PAGES[i], SW_HIDE);
        }
    }
    // --- Connections ---------------------------------------------------------
    let g = PAGES[0];
    opt_group(g, "Saved connections", 3, 7, 375, 285);
    opt_label(g, "Add, edit or remove saved connections.", 13, 22, 230, 16);
    let search = opt_ctl(
        g,
        "EDIT",
        "",
        WS_TABSTOP | ES_AUTOHSCROLL | WS_BORDER,
        250, 19, 118, 19,
    );
    SendMessageW(search, WM_SETFONT, FONT as WPARAM, 1);
    let search_cue = wide("Search");
    SendMessageW(search, 0x1501 /* EM_SETCUEBANNER */, 1, search_cue.as_ptr() as LPARAM);
    CONN_SEARCH = search;
    let list = child(
        "SysListView32",
        "",
        WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | WS_BORDER,
        13, 40, 355, 198, g, 0,
    );
    SendMessageW(list, WM_SETFONT, FONT as WPARAM, 1);
    SendMessageW(
        list,
        LVM_SETEXTENDEDLISTVIEWSTYLE,
        0,
        (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER) as LPARAM,
    );
    let columns = [("Status", 60), ("Name", 120), ("Computer", 167)];
    for (i, (name, width)) in columns.iter().enumerate() {
        let mut text = wide(name);
        let mut col: LVCOLUMNW = zeroed();
        col.mask = 0x1 | 0x2 | 0x4; // TEXT | WIDTH | SUBITEM
        col.psz_text = text.as_mut_ptr();
        col.cch_text_max = text.len() as i32;
        col.cx = *width;
        col.i_sub_item = i as i32;
        SendMessageW(
            list,
            LVM_INSERTCOLUMNW,
            i as WPARAM,
            &mut col as *mut LVCOLUMNW as LPARAM,
        );
    }
    CONN_LIST = list;
    SetWindowSubclass(list, Some(conn_list_subclass), 5, 0);
    DROP_LINE = child("STATIC", "", 0x0000_0004 /* SS_BLACKRECT */ | WS_DISABLED, 0, 0, 10, 3, g, 0);
    ShowWindow(DROP_LINE, SW_HIDE);
    DragAcceptFiles(list, 1);
    opt_button_id(g, "&Add...", 13, 246, 75, 23, 14001);
    BTN_EDIT = opt_button_id(g, "&Edit...", 94, 246, 75, 23, 14002);
    BTN_REMOVE = opt_button_id(g, "&Remove", 175, 246, 75, 23, 14003);
    BTN_SAVEAS = opt_button_id(g, "Save &As...", 293, 246, 75, 23, 14005);
    conn_refresh(None);

    update_size_label();

    // The dialog starts collapsed, so the tab strip must stay hidden too
    // (otherwise it covers the collapsed controls and eats their clicks).
    if TAB != null_mut() {
        ShowWindow(TAB, SW_HIDE);
    }
}

unsafe fn set_options_visible(hwnd: HWND, show: bool) {
    if EXPANDED == show {
        return;
    }
    EXPANDED = show;
    let y = if show { 431 } else { 190 };
    if CONNECT_BTN != null_mut() {
        SetWindowPos(CONNECT_BTN, null_mut(), 242, y, 75, 23, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    if HELP_BTN != null_mut() {
        SetWindowPos(HELP_BTN, null_mut(), 323, y, 75, 23, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    for i in 0..COLLAPSED_COUNT {
        let h = COLLAPSED[i];
        if h != null_mut() {
            ShowWindow(h, if show { SW_HIDE } else { SW_SHOW });
        }
    }
    if !show {
        update_quick_add();
    }
    if TAB != null_mut() {
        ShowWindow(TAB, if show { SW_SHOW } else { SW_HIDE });
    }
    let selected = if show && TAB != null_mut() {
        SendMessageW(TAB, TCM_GETCURSEL, 0, 0)
    } else {
        -1
    };
    for i in 0..6 {
        let p = PAGES[i];
        if p != null_mut() {
            if show && selected == i as isize {
                ShowWindow(p, SW_SHOW);
                BringWindowToTop(p);
            } else {
                ShowWindow(p, SW_HIDE);
            }
        }
    }
    SetWindowPos(
        hwnd,
        null_mut(),
        0,
        0,
        421,
        if show { 501 } else { 260 },
        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
    );
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    InvalidateRect(hwnd, &rc, 1);
    if CONNECT_BTN != null_mut() {
        let caption = if show { "Connect  \u{25BC}" } else { "Connect" };
        set_window_text(CONNECT_BTN, caption);
    }
    update_connect_enabled();
}

// ---- .rdp save / open -------------------------------------------------------

#[repr(C)]
struct OPENFILENAMEW {
    l_struct_size: u32,
    hwnd_owner: HWND,
    h_instance: HINSTANCE,
    lpstr_filter: LPCWSTR,
    lpstr_custom_filter: LPCWSTR,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: LPCWSTR,
    n_max_file_title: u32,
    lpstr_initial_dir: LPCWSTR,
    lpstr_title: LPCWSTR,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: LPCWSTR,
    lp_cust_data: *mut c_void,
    pv_reserved: *mut c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(ofn: *mut OPENFILENAMEW) -> BOOL;
    fn GetSaveFileNameW(ofn: *mut OPENFILENAMEW) -> BOOL;
}

const OFN_OVERWRITEPROMPT: u32 = 0x0000_0002;
const OFN_HIDEREADONLY: u32 = 0x0000_0004;
const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;

const BM_GETCHECK: u32 = 0x00F0;
const TBM_GETPOS: u32 = 0x0400;

static CURRENT_RDP: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

static mut TRACK_SIZE: HWND = null_mut();
static mut COMBO_BPP: HWND = null_mut();
static mut CHK_CONNBAR: HWND = null_mut();
static mut CHK_CLIPBOARD: HWND = null_mut();
static mut COMBO_CLIENT: HWND = null_mut();
static mut COMBO_SPEED: HWND = null_mut();
static mut CHK_PERSIST: HWND = null_mut();
static mut CHK_RECONNECT: HWND = null_mut();
static mut LBL_FULLSCREEN: HWND = null_mut();

const SIZES: [(i32, i32); 12] = [
    (640, 480),
    (800, 600),
    (1024, 768),
    (1152, 864),
    (1280, 720),
    (1280, 800),
    (1280, 1024),
    (1440, 900),
    (1600, 900),
    (1600, 1200),
    (1680, 1050),
    (1920, 1080),
];

struct Settings {
    address: String,
    username: String,
    fullscreen: bool,
    width: i32,
    height: i32,
    bpp: i32,
    connbar: bool,
    clipboard: bool,
    speed: i32,
    persist: bool,
    reconnect: bool,
}

unsafe fn get_check(h: HWND) -> bool {
    h != null_mut() && SendMessageW(h, BM_GETCHECK, 0, 0) == 1
}

unsafe fn set_combo(h: HWND, index: i32) {
    if h != null_mut() && index >= 0 {
        SendMessageW(h, CB_SETCURSEL, index as WPARAM, 0);
    }
}

unsafe fn combo_sel(h: HWND) -> i32 {
    if h == null_mut() {
        return -1;
    }
    SendMessageW(h, CB_GETCURSEL, 0, 0) as i32
}

unsafe fn update_size_label() {
    if TRACK_SIZE == null_mut() || LBL_FULLSCREEN == null_mut() {
        return;
    }
    let pos = SendMessageW(TRACK_SIZE, TBM_GETPOS, 0, 0) as i32;
    let text = if pos >= 12 {
        "Full Screen".to_string()
    } else {
        let (w, h) = SIZES[pos.clamp(0, 11) as usize];
        format!("{} x {}", w, h)
    };
    set_window_text(LBL_FULLSCREEN, &text);
}

unsafe fn collect_settings() -> Settings {
    let address = combo_host();
    let mut username = window_text(USER_NAME).trim().to_string();
    if username == "None specified" {
        username.clear();
    }
    let pos = SendMessageW(TRACK_SIZE, TBM_GETPOS, 0, 0) as i32;
    let fullscreen = pos >= 12;
    let (width, height) = if fullscreen {
        (0, 0)
    } else {
        SIZES[pos.clamp(0, 11) as usize]
    };
    let bpp = match combo_sel(COMBO_BPP) {
        0 => 15,
        1 => 16,
        2 => 24,
        _ => 32,
    };
    Settings {
        address,
        username,
        fullscreen,
        width,
        height,
        bpp,
        connbar: get_check(CHK_CONNBAR),
        clipboard: get_check(CHK_CLIPBOARD),
        speed: combo_sel(COMBO_SPEED).max(0),
        persist: get_check(CHK_PERSIST),
        reconnect: get_check(CHK_RECONNECT),
    }
}

fn perf_flags(speed: i32) -> (u8, u8, u8, u8) {
    match speed {
        0..=2 => (1, 1, 1, 1),
        3..=4 => (1, 0, 0, 1),
        _ => (0, 0, 0, 0),
    }
}

fn write_rdp(path: &str, s: &Settings) -> std::io::Result<()> {
    let (wall, drag, anim, themes) = perf_flags(s.speed);
    let mut out = String::new();
    out.push_str("full address:s:");
    out.push_str(&s.address);
    out.push_str("\r\n");
    if !s.username.is_empty() {
        out.push_str(&format!("username:s:{}\r\n", s.username));
    }
    out.push_str(&format!(
        "screen mode id:i:{}\r\n",
        if s.fullscreen { 2 } else { 1 }
    ));
    if !s.fullscreen {
        out.push_str(&format!("desktopwidth:i:{}\r\n", s.width));
        out.push_str(&format!("desktopheight:i:{}\r\n", s.height));
    }
    out.push_str(&format!("session bpp:i:{}\r\n", s.bpp));
    out.push_str(&format!(
        "displayconnectionbar:i:{}\r\n",
        s.connbar as u8
    ));
    out.push_str(&format!("redirectclipboard:i:{}\r\n", s.clipboard as u8));
    out.push_str(&format!("disable wallpaper:i:{}\r\n", wall));
    out.push_str(&format!("disable full window drag:i:{}\r\n", drag));
    out.push_str(&format!("disable menu anims:i:{}\r\n", anim));
    out.push_str(&format!("disable themes:i:{}\r\n", themes));
    out.push_str(&format!(
        "bitmapcachepersistenable:i:{}\r\n",
        s.persist as u8
    ));
    out.push_str(&format!(
        "autoreconnection enabled:i:{}\r\n",
        s.reconnect as u8
    ));
    out.push_str("prompt for credentials:i:0\r\n");
    out.push_str("promptcredentialonce:i:1\r\n");
    std::fs::write(path, out)
}

fn parse_bool(value: &str) -> bool {
    value.trim() == "1"
}

unsafe fn apply_settings(s: &Settings) {
    SYNCING = true;
    set_window_text(COMBO_EDIT, &s.address);
    SYNCING = false;
    LAST_EDIT_LEN = s.address.chars().count();
    sync_user_name();
    if !s.username.is_empty() {
        set_window_text(USER_NAME, &s.username);
    }

    let pos = if s.fullscreen {
        12
    } else {
        SIZES
            .iter()
            .position(|&(w, h)| w == s.width && h == s.height)
            .unwrap_or(11) as i32
    };
    SendMessageW(TRACK_SIZE, TBM_SETPOS, 1, pos as LPARAM);
    let label = if s.fullscreen {
        "Full Screen".to_string()
    } else {
        format!("{} x {}", s.width, s.height)
    };
    set_window_text(LBL_FULLSCREEN, &label);
    set_combo(
        COMBO_BPP,
        match s.bpp {
            15 => 0,
            16 => 1,
            24 => 2,
            _ => 3,
        },
    );
    SendMessageW(CHK_CONNBAR, BM_SETCHECK, s.connbar as WPARAM, 0);
    SendMessageW(CHK_CLIPBOARD, BM_SETCHECK, s.clipboard as WPARAM, 0);
    set_combo(COMBO_SPEED, s.speed);
    SendMessageW(CHK_PERSIST, BM_SETCHECK, s.persist as WPARAM, 0);
    SendMessageW(CHK_RECONNECT, BM_SETCHECK, s.reconnect as WPARAM, 0);
}

unsafe fn choose_file(save: bool, suggested: Option<&str>) -> Option<String> {
    let mut buffer = vec![0u16; 1024];
    if save {
        let mut name = match suggested {
            Some(n) if !n.trim().is_empty() => n.trim().to_string(),
            _ => CURRENT_RDP
                .lock()
                .unwrap()
                .clone()
                .and_then(|p| {
                    std::path::Path::new(&p)
                        .file_name()
                        .map(|x| x.to_string_lossy().to_string())
                })
                .unwrap_or_else(|| "connection.rdp".to_string()),
        };
        if !name.to_lowercase().ends_with(".rdp") {
            name.push_str(".rdp");
        }
        for (i, c) in name.encode_utf16().enumerate() {
            if i + 1 < buffer.len() {
                buffer[i] = c;
            }
        }
    }

    let filter: Vec<u16> = wide("Remote Desktop Files (*.rdp)\0*.rdp\0All Files (*.*)\0*.*\0\0");
    let title = wide(if save { "Save As" } else { "Open" });
    let default_ext = wide("rdp");

    let mut ofn: OPENFILENAMEW = zeroed();
    ofn.l_struct_size = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwnd_owner = GetParent(GetParent(CONN_LIST));
    ofn.lpstr_filter = filter.as_ptr();
    ofn.lpstr_file = buffer.as_mut_ptr();
    ofn.n_max_file = buffer.len() as u32;
    ofn.lpstr_title = title.as_ptr();
    ofn.lpstr_def_ext = default_ext.as_ptr();
    ofn.flags = OFN_OVERWRITEPROMPT
        | OFN_HIDEREADONLY
        | OFN_PATHMUSTEXIST
        | OFN_NOCHANGEDIR
        | if save { 0 } else { OFN_FILEMUSTEXIST };

    let ok = if save {
        GetSaveFileNameW(&mut ofn)
    } else {
        GetOpenFileNameW(&mut ofn)
    };
    if ok == 0 {
        return None;
    }
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    Some(String::from_utf16_lossy(&buffer[..end]))
}

unsafe fn save_as_named(suggested: Option<&str>) {
    if let Some(path) = choose_file(true, suggested) {
        let mut path = path;
        if !path.to_lowercase().ends_with(".rdp") {
            path.push_str(".rdp");
        }
        let settings = collect_settings();
        if write_rdp(&path, &settings).is_ok() {
            *CURRENT_RDP.lock().unwrap() = Some(path);
        }
    }
}

unsafe fn do_save_as() {
    save_as_named(None);
}
unsafe fn do_save() {
    match CURRENT_RDP.lock().unwrap().clone() {
        Some(path) => {
            let settings = collect_settings();
            let _ = write_rdp(&path, &settings);
        }
        None => do_save_as(),
    }
}

unsafe fn do_open() {
    if let Some(path) = choose_file(false, None) {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let mut s = Settings {
                address: String::new(),
                username: String::new(),
                fullscreen: false,
                width: 1024,
                height: 768,
                bpp: 32,
                connbar: true,
                clipboard: true,
                speed: 6,
                persist: true,
                reconnect: true,
            };
            let mut flags = (0u8, 0u8, 0u8, 0u8);
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                    continue;
                }
                let mut parts = line.splitn(3, ':');
                let key = parts.next().unwrap_or("").trim().to_lowercase();
                let _typ = parts.next();
                let value = parts.next().unwrap_or("").trim();
                match key.as_str() {
                    "full address" => s.address = value.to_string(),
                    "username" => s.username = value.to_string(),
                    "screen mode id" => s.fullscreen = value == "2",
                    "desktopwidth" => s.width = value.parse().unwrap_or(s.width),
                    "desktopheight" => s.height = value.parse().unwrap_or(s.height),
                    "session bpp" => s.bpp = value.parse().unwrap_or(32),
                    "displayconnectionbar" => s.connbar = parse_bool(value),
                    "redirectclipboard" => s.clipboard = parse_bool(value),
                    "bitmapcachepersistenable" => s.persist = parse_bool(value),
                    "autoreconnection enabled" => s.reconnect = parse_bool(value),
                    "disable wallpaper" => flags.0 = value.parse().unwrap_or(0),
                    "disable full window drag" => flags.1 = value.parse().unwrap_or(0),
                    "disable menu anims" => flags.2 = value.parse().unwrap_or(0),
                    "disable themes" => flags.3 = value.parse().unwrap_or(0),
                    _ => {}
                }
            }
            s.speed = match flags {
                (1, 1, 1, 1) => 0,
                (1, 0, 0, 1) => 3,
                (0, 0, 0, 0) => 6,
                _ => 5,
            };
            apply_settings(&s);
            *CURRENT_RDP.lock().unwrap() = Some(path);
        }
    }
}


// ---- saved connections (SQLite + DPAPI) -------------------------------------

#[derive(Clone)]
struct Connection {
    id: i64,
    name: String,
    host: String,
    #[allow(dead_code)]
    users: Vec<String>,
    selected: String,
}

static CONNECTIONS: std::sync::Mutex<Vec<Connection>> = std::sync::Mutex::new(Vec::new());
static mut CONN_LIST: HWND = null_mut();
static mut CONN_SEARCH: HWND = null_mut();
static mut BTN_QUICK_ADD: HWND = null_mut();
static mut QUICK_ADD_HOST: String = String::new();
static mut CONN_VISIBLE: Vec<usize> = Vec::new();
static mut CONN_FILTER: String = String::new();
static mut CONN_DRAGGING: bool = false;
static mut CONN_DRAG_SRC: i32 = -1;
static mut DROP_LINE: HWND = null_mut();
static mut BTN_EDIT: HWND = null_mut();
static mut BTN_REMOVE: HWND = null_mut();
static mut BTN_SAVEAS: HWND = null_mut();
static mut ENTRY_EDITS: [HWND; 3] = [null_mut(); 3];
static mut ENTRY_COMBO_EX: HWND = null_mut();
static mut ENTRY_COMBO: HWND = null_mut();
static mut ENTRY_LIST: HWND = null_mut();
static mut ENTRY_USERS: Vec<String> = Vec::new();
static mut ENTRY_REMOVED: Vec<String> = Vec::new();
static mut ENTRY_ADD_BTN: HWND = null_mut();
static mut ENTRY_REMOVE_BTN: HWND = null_mut();
static mut ENTRY_IMAGELIST: HANDLE = null_mut();
static mut ENTRY_NAME: String = String::new();
static mut ENTRY_OPEN: bool = false;
static mut ENTRY_OK: bool = false;

const LVM_DELETEALLITEMS: u32 = 0x1009;
const LVM_GETNEXTITEM: u32 = 0x100C;
const LVM_INSERTITEMW: u32 = 0x104D;
const LVM_SETITEMW: u32 = 0x104C;
const LVM_SETITEMSTATE: u32 = 0x102B;
const LVIF_TEXT: u32 = 0x0001;
const LVNI_SELECTED: u32 = 0x0002;
const LVIS_SELECTED: u32 = 0x0002;
const LVIS_FOCUSED: u32 = 0x0001;
const LVN_ITEMCHANGED: i32 = -101;

#[repr(C)]
struct DrawItemStruct {
    ctl_type: u32,
    ctl_id: u32,
    item_id: u32,
    item_action: u32,
    item_state: u32,
    hwnd_item: HWND,
    hdc: HDC,
    rc_item: RECT,
    item_data: usize,
}

#[repr(C)]
struct LVHITTESTINFO {
    pt: POINT,
    flags: u32,
    i_item: i32,
    i_sub_item: i32,
    i_group: i32,
}

#[repr(C)]
struct NMLISTVIEW {
    hdr: NMHDR,
    i_item: i32,
    i_sub_item: i32,
    u_new_state: u32,
    u_old_state: u32,
    u_changed: u32,
    pt_action: POINT,
    l_param: LPARAM,
}
#[repr(C)]
struct LVITEMW {
    mask: u32,
    i_item: i32,
    i_sub_item: i32,
    state: u32,
    state_mask: u32,
    psz_text: *mut u16,
    cch_text_max: i32,
    i_image: i32,
    l_param: LPARAM,
    i_indent: i32,
    i_group_id: i32,
    c_columns: u32,
    pu_columns: *mut u32,
    i_group: i32,
}

// ---- sqlite via winsqlite3.dll ---------------------------------------------

#[repr(C)]
struct DataBlob {
    cb_data: u32,
    pb_data: *mut u8,
}

#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        data_in: *const DataBlob,
        description: LPCWSTR,
        entropy: *const DataBlob,
        reserved: *mut c_void,
        prompt: *mut c_void,
        flags: DWORD,
        data_out: *mut DataBlob,
    ) -> BOOL;
    fn CryptUnprotectData(
        data_in: *const DataBlob,
        description: *mut LPCWSTR,
        entropy: *const DataBlob,
        reserved: *mut c_void,
        prompt: *mut c_void,
        flags: DWORD,
        data_out: *mut DataBlob,
    ) -> BOOL;
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: LPCWSTR) -> HMODULE;
    fn GetProcAddress(module: HMODULE, name: *const i8) -> *mut c_void;
    fn LocalFree(ptr: *mut c_void) -> *mut c_void;
}

type SqlHandle = *mut c_void;

struct SqliteApi {
    open_v2: unsafe extern "C" fn(*const i8, *mut SqlHandle, i32, *const i8) -> i32,
    exec: unsafe extern "C" fn(SqlHandle, *const i8, *mut c_void, *mut c_void, *mut *mut i8) -> i32,
    prepare_v2: unsafe extern "C" fn(SqlHandle, *const i8, i32, *mut SqlHandle, *mut *const i8) -> i32,
    step: unsafe extern "C" fn(SqlHandle) -> i32,
    finalize: unsafe extern "C" fn(SqlHandle) -> i32,
    column_text: unsafe extern "C" fn(SqlHandle, i32) -> *const u8,
    column_blob: unsafe extern "C" fn(SqlHandle, i32) -> *const c_void,
    column_bytes: unsafe extern "C" fn(SqlHandle, i32) -> i32,
    column_int64: unsafe extern "C" fn(SqlHandle, i32) -> i64,
    bind_text: unsafe extern "C" fn(SqlHandle, i32, *const u8, i32, *const c_void) -> i32,
    bind_blob: unsafe extern "C" fn(SqlHandle, i32, *const c_void, i32, *const c_void) -> i32,
    bind_int64: unsafe extern "C" fn(SqlHandle, i32, i64) -> i32,
}

static mut SQLITE: Option<SqliteApi> = None;
static mut DB: SqlHandle = null_mut();

const SQLITE_OK: i32 = 0;
const SQLITE_ROW: i32 = 100;
const SQLITE_DONE: i32 = 101;
const SQLITE_TRANSIENT: *const c_void = -1isize as *const c_void;

unsafe fn sql_proc(module: HMODULE, name: &str) -> *mut c_void {
    let mut buf = Vec::with_capacity(name.len() + 1);
    for b in name.bytes() {
        buf.push(b);
    }
    buf.push(0);
    GetProcAddress(module, buf.as_ptr() as *const i8)
}

unsafe fn sql_init() -> bool {
    if SQLITE.is_some() {
        return DB != null_mut();
    }
    let module = LoadLibraryW(wide("winsqlite3.dll").as_ptr());
    if module == null_mut() {
        return false;
    }
    let api = SqliteApi {
        open_v2: std::mem::transmute(sql_proc(module, "sqlite3_open_v2")),
        exec: std::mem::transmute(sql_proc(module, "sqlite3_exec")),
        prepare_v2: std::mem::transmute(sql_proc(module, "sqlite3_prepare_v2")),
        step: std::mem::transmute(sql_proc(module, "sqlite3_step")),
        finalize: std::mem::transmute(sql_proc(module, "sqlite3_finalize")),
        column_text: std::mem::transmute(sql_proc(module, "sqlite3_column_text")),
        column_blob: std::mem::transmute(sql_proc(module, "sqlite3_column_blob")),
        column_bytes: std::mem::transmute(sql_proc(module, "sqlite3_column_bytes")),
        column_int64: std::mem::transmute(sql_proc(module, "sqlite3_column_int64")),
        bind_text: std::mem::transmute(sql_proc(module, "sqlite3_bind_text")),
        bind_blob: std::mem::transmute(sql_proc(module, "sqlite3_bind_blob")),
        bind_int64: std::mem::transmute(sql_proc(module, "sqlite3_bind_int64")),
    };

    let mut dir = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    dir.push_str("\\mstsc+");
    let _ = std::fs::create_dir_all(&dir);
    let db_path = format!("{}\\connections.db", dir);
    // One-time migration from the old application folder name.
    let mut old_dir = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    old_dir.push_str("\\RdpClone");
    let old_db = format!("{}\\connections.db", old_dir);
    if !std::path::Path::new(&db_path).exists() && std::path::Path::new(&old_db).exists() {
        let _ = std::fs::rename(&old_db, &db_path);
    }
    let path = std::ffi::CString::new(db_path).unwrap_or_default();
    let mut db: SqlHandle = null_mut();
    if (api.open_v2)(path.as_ptr() as *const i8, &mut db, 0x2 | 0x4, std::ptr::null()) != SQLITE_OK {
        return false;
    }
    SQLITE = Some(api);
    DB = db;
    db_exec("PRAGMA foreign_keys = ON");
    db_exec("ALTER TABLE connections ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0");
    db_exec(
        "CREATE TABLE IF NOT EXISTS connections(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            host TEXT NOT NULL UNIQUE COLLATE NOCASE,
            selected BLOB
        )",
    );
    db_exec(
        "CREATE TABLE IF NOT EXISTS conn_users(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            connection_id INTEGER NOT NULL REFERENCES connections(id) ON DELETE CASCADE,
            username BLOB NOT NULL
        )",
    );
    true
}

unsafe fn db_exec(sql: &str) -> bool {
    if let Some(api) = &SQLITE {
        let cs = std::ffi::CString::new(sql).unwrap_or_default();
        return (api.exec)(DB, cs.as_ptr() as *const i8, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) == SQLITE_OK;
    }
    false
}

unsafe fn db_prepare(sql: &str) -> SqlHandle {
    if let Some(api) = &SQLITE {
        let cs = std::ffi::CString::new(sql).unwrap_or_default();
        let mut stmt: SqlHandle = null_mut();
        if (api.prepare_v2)(DB, cs.as_ptr() as *const i8, -1, &mut stmt, std::ptr::null_mut()) == SQLITE_OK {
            return stmt;
        }
    }
    null_mut()
}

unsafe fn db_bind_text(stmt: SqlHandle, index: i32, text: &str) {
    if let Some(api) = &SQLITE {
        (api.bind_text)(stmt, index, text.as_ptr(), text.len() as i32, SQLITE_TRANSIENT);
    }
}

unsafe fn db_run(stmt: SqlHandle) -> bool {
    if stmt == null_mut() {
        return false;
    }
    let api = SQLITE.as_ref().unwrap();
    let rc = (api.step)(stmt);
    (api.finalize)(stmt);
    rc == SQLITE_DONE || rc == SQLITE_ROW
}

unsafe fn db_column_text(stmt: SqlHandle, i: i32) -> String {
    if let Some(api) = &SQLITE {
        let ptr = (api.column_text)(stmt, i);
        if ptr.is_null() {
            return String::new();
        }
        let n = (api.column_bytes)(stmt, i) as usize;
        return String::from_utf8_lossy(std::slice::from_raw_parts(ptr, n)).to_string();
    }
    String::new()
}

unsafe fn db_column_blob(stmt: SqlHandle, i: i32) -> Vec<u8> {
    if let Some(api) = &SQLITE {
        let ptr = (api.column_blob)(stmt, i);
        if ptr.is_null() {
            return Vec::new();
        }
        let n = (api.column_bytes)(stmt, i) as usize;
        return std::slice::from_raw_parts(ptr as *const u8, n).to_vec();
    }
    Vec::new()
}

unsafe fn db_last_id() -> i64 {
    let stmt = db_prepare("SELECT last_insert_rowid()");
    let mut id = 0;
    if let Some(api) = &SQLITE {
        if (api.step)(stmt) == SQLITE_ROW {
            id = (api.column_int64)(stmt, 0);
        }
        (api.finalize)(stmt);
    }
    id
}

unsafe fn dpapi_protect(plain: &[u8]) -> Vec<u8> {
    let mut input = DataBlob {
        cb_data: plain.len() as u32,
        pb_data: plain.as_ptr() as *mut u8,
    };
    let mut output: DataBlob = zeroed();
    if CryptProtectData(&mut input, null(), std::ptr::null(), null_mut(), null_mut(), 1, &mut output) == 0 {
        return Vec::new();
    }
    let data = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
    LocalFree(output.pb_data as *mut c_void);
    data
}

unsafe fn dpapi_unprotect(cipher: &[u8]) -> Option<String> {
    if cipher.is_empty() {
        return None;
    }
    let mut input = DataBlob {
        cb_data: cipher.len() as u32,
        pb_data: cipher.as_ptr() as *mut u8,
    };
    let mut output: DataBlob = zeroed();
    if CryptUnprotectData(&mut input, std::ptr::null_mut(), std::ptr::null(), null_mut(), null_mut(), 1, &mut output) == 0 {
        return None;
    }
    let bytes = std::slice::from_raw_parts(output.pb_data, output.cb_data as usize).to_vec();
    LocalFree(output.pb_data as *mut c_void);
    Some(String::from_utf8_lossy(&bytes).to_string())
}

unsafe fn db_find_host(host: &str) -> i64 {
    let stmt = db_prepare("SELECT id FROM connections WHERE host = ?1 COLLATE NOCASE");
    db_bind_text(stmt, 1, host);
    let mut id = 0;
    if let Some(api) = &SQLITE {
        if (api.step)(stmt) == SQLITE_ROW {
            id = (api.column_int64)(stmt, 0);
        }
        (api.finalize)(stmt);
    }
    id
}

unsafe fn db_users(id: i64) -> Vec<String> {
    let mut users = Vec::new();
    let stmt = db_prepare("SELECT username FROM conn_users WHERE connection_id = ?1 ORDER BY id");
    if let Some(api) = &SQLITE {
        (api.bind_int64)(stmt, 1, id);
        loop {
            let rc = (api.step)(stmt);
            if rc != SQLITE_ROW {
                break;
            }
            if let Some(name) = dpapi_unprotect(&db_column_blob(stmt, 0)) {
                users.push(name);
            }
        }
        (api.finalize)(stmt);
    }
    users
}

unsafe fn db_add_user(id: i64, user: &str) {
    if db_users(id).iter().any(|u| u.eq_ignore_ascii_case(user)) {
        return;
    }
    let stmt = db_prepare("INSERT INTO conn_users(connection_id, username) VALUES(?1, ?2)");
    let enc = dpapi_protect(user.as_bytes());
    if let Some(api) = &SQLITE {
        (api.bind_int64)(stmt, 1, id);
        (api.bind_blob)(stmt, 2, enc.as_ptr() as *const c_void, enc.len() as i32, SQLITE_TRANSIENT);
        db_run(stmt);
    }
}

unsafe fn db_remove_user(id: i64, user: &str) {
    let stmt = db_prepare("SELECT id, username FROM conn_users WHERE connection_id = ?1 ORDER BY id");
    let mut target: i64 = 0;
    if let Some(api) = &SQLITE {
        (api.bind_int64)(stmt, 1, id);
        while (api.step)(stmt) == SQLITE_ROW {
            let row_id = (api.column_int64)(stmt, 0);
            if let Some(name) = dpapi_unprotect(&db_column_blob(stmt, 1)) {
                if name.eq_ignore_ascii_case(user) {
                    target = row_id;
                }
            }
        }
        (api.finalize)(stmt);
    }
    if target != 0 {
        let del = db_prepare("DELETE FROM conn_users WHERE id = ?1");
        if let Some(api) = &SQLITE {
            (api.bind_int64)(del, 1, target);
            db_run(del);
        }
    }
}
unsafe fn db_select_user(id: i64, user: &str) {
    let stmt = db_prepare("UPDATE connections SET selected = ?1 WHERE id = ?2");
    if let Some(api) = &SQLITE {
        let enc = dpapi_protect(user.as_bytes());
        (api.bind_blob)(stmt, 1, enc.as_ptr() as *const c_void, enc.len() as i32, SQLITE_TRANSIENT);
        (api.bind_int64)(stmt, 2, id);
        db_run(stmt);
    }
}

unsafe fn db_load() -> Vec<Connection> {
    let mut rows = Vec::new();
    let stmt = db_prepare("SELECT id, name, host, selected FROM connections ORDER BY sort_order, name COLLATE NOCASE");
    if let Some(api) = &SQLITE {
        loop {
            let rc = (api.step)(stmt);
            if rc != SQLITE_ROW {
                break;
            }
            let id = (api.column_int64)(stmt, 0);
            let name = db_column_text(stmt, 1);
            let host = db_column_text(stmt, 2);
            let selected = dpapi_unprotect(&db_column_blob(stmt, 3)).unwrap_or_default();
            let users = db_users(id);
            let selected = if selected.is_empty() {
                users.first().cloned().unwrap_or_default()
            } else {
                selected
            };
            rows.push(Connection { id, name, host, users, selected });
        }
        (api.finalize)(stmt);
    }
    rows
}

unsafe fn db_upsert(name: &str, host: &str, user: &str) {
    let host = host.trim();
    if host.is_empty() {
        return;
    }
    let name = if name.trim().is_empty() { host } else { name.trim() };
    let user = if user.trim().is_empty() { "None specified" } else { user.trim() };
    let mut id = db_find_host(host);
    if id == 0 {
        let stmt = db_prepare("INSERT INTO connections(name, host, sort_order) VALUES(?1, ?2, (SELECT IFNULL(MAX(sort_order), 0) + 1 FROM connections))");
        db_bind_text(stmt, 1, name);
        db_bind_text(stmt, 2, host);
        db_run(stmt);
        id = db_last_id();
    }
    if id != 0 {
        db_add_user(id, user);
        db_select_user(id, user);
    }
}

unsafe fn db_update(id: i64, name: &str, host: &str, user: &str) {
    let host = host.trim();
    if host.is_empty() {
        return;
    }
    let user = if user.trim().is_empty() { "None specified" } else { user.trim() };
    let existing = db_find_host(host);
    if existing != 0 && existing != id {
        // Same IP already saved: merge the username into it and drop this row.
        db_add_user(existing, user);
        db_select_user(existing, user);
        db_delete(id);
        return;
    }
    let stmt = db_prepare("UPDATE connections SET name = ?1, host = ?2 WHERE id = ?3");
    db_bind_text(stmt, 1, name.trim());
    db_bind_text(stmt, 2, host);
    if let Some(api) = &SQLITE {
        (api.bind_int64)(stmt, 3, id);
        db_run(stmt);
    }
    db_add_user(id, user);
    db_select_user(id, user);
}

unsafe fn db_delete(id: i64) {
    let stmt = db_prepare("DELETE FROM conn_users WHERE connection_id = ?1");
    if let Some(api) = &SQLITE {
        (api.bind_int64)(stmt, 1, id);
        db_run(stmt);
    }
    let stmt = db_prepare("DELETE FROM connections WHERE id = ?1");
    if let Some(api) = &SQLITE {
        (api.bind_int64)(stmt, 1, id);
        db_run(stmt);
    }
}

unsafe fn conn_reload(select: Option<i64>) {
    let rows = db_load();
    let index = select.and_then(|id| rows.iter().position(|c| c.id == id));
    *CONNECTIONS.lock().unwrap() = rows;
    conn_refresh(index);
}
// ---- split "Connect" button -------------------------------------------------
#[repr(C)]
struct SPt {
    x: i32,
    y: i32,
}

#[link(name = "advapi32")]
extern "system" {
    fn RegDeleteKeyW(root: HKEY, sub_key: LPCWSTR) -> i32;
}

unsafe fn connect_button_has_arrow(hwnd: HWND, click_x: i32) -> bool {
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    click_x >= rc.right - 16
}

unsafe fn show_connect_menu(hwnd: HWND) {
    let menu = CreatePopupMenu();
    if menu == null_mut() {
        return;
    }
    let plain = wide("Connect");
    AppendMenuW(menu, 0, 9001, plain.as_ptr());
    let mut users: Vec<String> = Vec::new();
    let mut host = String::new();
    if let Some(index) = conn_selected() {
        if let Some(c) = CONNECTIONS.lock().unwrap().get(index) {
            host = c.host.clone();
            for u in &c.users {
                if !u.eq_ignore_ascii_case("None specified") && !u.trim().is_empty() {
                    users.push(u.clone());
                }
            }
        }
    }
    if !users.is_empty() {
        AppendMenuW(menu, 0x800 /* MF_SEPARATOR */, 0, null());
        for (i, u) in users.iter().enumerate() {
            let label = wide(&format!("Connect as {u}"));
            AppendMenuW(menu, 0, 9100 + i as usize, label.as_ptr());
        }
    }
    let mut pt: SPt = zeroed();
    GetCursorPos(&mut pt as *mut SPt as *mut c_void);
    let cmd = TrackPopupMenu(
        menu,
        0x0100 /* TPM_RETURNCMD */ | 0x0002 /* TPM_RIGHTBUTTON */,
        pt.x,
        pt.y,
        0,
        hwnd,
        null_mut(),
    );
    DestroyMenu(menu);
    if cmd == 9001 {
        connect_selected();
    } else if cmd >= 9100 {
        let idx = (cmd - 9100) as usize;
        if let Some(user) = users.get(idx) {
            if !host.is_empty() {
                launch_rdp(&host, user);
            }
        }
    }
}

// ---- .rdp drag & drop import ------------------------------------------------

const WM_DROPFILES: u32 = 0x0233;

#[link(name = "shell32")]
extern "system" {
    fn DragAcceptFiles(hwnd: HWND, accept: BOOL);
    fn DragQueryFileW(hdrop: HANDLE, index: u32, file: *mut u16, len: u32) -> u32;
    fn DragFinish(hdrop: HANDLE);
}

fn read_rdp_text(path: &str) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        Some(String::from_utf16_lossy(&units))
    } else if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        Some(String::from_utf8_lossy(&bytes[3..]).to_string())
    } else {
        Some(String::from_utf8_lossy(&bytes).to_string())
    }
}

unsafe fn update_quick_add() {
    if BTN_QUICK_ADD == null_mut() {
        return;
    }
    let host = combo_host();
    let show = !QUICK_ADD_HOST.trim().is_empty()
        && host.eq_ignore_ascii_case(QUICK_ADD_HOST.trim())
        && db_connection_for(&host).is_none();
    ShowWindow(BTN_QUICK_ADD, if show { SW_SHOW } else { SW_HIDE });
}
unsafe fn show_opened_host(host: &str, populate_user: bool) {
    if COMBO_EDIT == null_mut() || host.trim().is_empty() {
        return;
    }
    SYNCING = true;
    set_window_text(COMBO_EDIT, host);
    SYNCING = false;
    LAST_EDIT_LEN = host.chars().count();
    if populate_user {
        LAST_HOST.clear();
        sync_user_name();
    } else {
        let status = wide("You will be asked for credentials when you connect.");
        set_window_text(LINK, &String::from_utf16_lossy(&status[..status.len() - 1]));
    }
}

fn rdp_file_host(path: &str) -> Option<String> {
    let content = read_rdp_text(path)?;
    for line in content.lines() {
        let line = line.trim();
        if line.len() > 15 && line[..15].eq_ignore_ascii_case("full address:s:") {
            let host = line[15..].trim();
            if !host.is_empty() {
                return Some(host.to_string());
            }
        }
    }
    None
}
unsafe fn import_rdp_file(path: &str) -> bool {
    let content = match read_rdp_text(path) {
        Some(c) => c,
        None => return false,
    };
    let mut host = String::new();
    let mut user = String::new();
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
            continue;
        }
        let mut parts = line.splitn(3, ':');
        let key = parts.next().unwrap_or("").trim().to_lowercase();
        let _typ = parts.next();
        let value = parts.next().unwrap_or("").trim();
        match key.as_str() {
            "full address" => host = value.to_string(),
            "username" => user = value.to_string(),
            _ => {}
        }
    }
    let host = host.trim().to_string();
    if host.is_empty() {
        return false;
    }
    // Unique addresses only.
    if db_find_host(&host) != 0 {
        return false;
    }
    let name = std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    db_upsert(&name, &host, &user);
    true
}

unsafe fn handle_dropped_files(hdrop: HANDLE) {
    let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, null_mut(), 0);
    for i in 0..count {
        let mut buf = [0u16; 1024];
        let len = DragQueryFileW(hdrop, i, buf.as_mut_ptr(), buf.len() as u32);
        if len > 0 {
            let path = String::from_utf16_lossy(&buf[..len as usize]);
            if path.to_lowercase().ends_with(".rdp") {
                import_rdp_file(&path);
            }
        }
    }
    DragFinish(hdrop);
    conn_reload(None);
}

static STATUS: std::sync::OnceLock<std::sync::Mutex<HashMap<String, bool>>> =
    std::sync::OnceLock::new();

#[repr(C)]
struct WsaData {
    buf: [u8; 512],
}

#[repr(C)]
struct AddrInfoW {
    ai_flags: i32,
    ai_family: i32,
    ai_socktype: i32,
    ai_protocol: i32,
    ai_addrlen: usize,
    ai_canonname: *mut u16,
    ai_addr: *mut c_void,
    ai_next: *mut AddrInfoW,
}

#[repr(C)]
struct FdSet {
    fd_count: u32,
    fd_array: [usize; 64],
}

#[repr(C)]
struct TimeVal {
    tv_sec: i32,
    tv_usec: i32,
}

#[link(name = "ws2_32")]
extern "system" {
    fn WSAStartup(version: u16, data: *mut c_void) -> i32;
    fn WSACleanup() -> i32;
    fn WSAGetLastError() -> i32;
    fn socket(af: i32, kind: i32, proto: i32) -> usize;
    fn connect(s: usize, name: *const c_void, namelen: i32) -> i32;
    fn select(
        nfds: i32,
        readfds: *mut FdSet,
        writefds: *mut FdSet,
        exceptfds: *mut FdSet,
        timeout: *mut TimeVal,
    ) -> i32;
    fn getsockopt(s: usize, level: i32, optname: i32, optval: *mut u8, optlen: *mut i32) -> i32;
    fn ioctlsocket(s: usize, cmd: u32, argp: *mut u32) -> i32;
    fn closesocket(s: usize) -> i32;
    fn GetAddrInfoW(
        node: LPCWSTR,
        service: LPCWSTR,
        hints: *const AddrInfoW,
        res: *mut *mut AddrInfoW,
    ) -> i32;
    fn FreeAddrInfoW(res: *mut AddrInfoW);
}

/// True when a TCP connection to `host:port` can be established within the timeout.
unsafe fn tcp_probe(host: &str, port: u16, timeout_ms: u32) -> bool {
    let mut data: WsaData = zeroed();
    if WSAStartup(0x0202, &mut data as *mut WsaData as *mut c_void) != 0 {
        return false;
    }
    let mut hints: AddrInfoW = zeroed();
    hints.ai_family = 0; // AF_UNSPEC
    hints.ai_socktype = 1; // SOCK_STREAM
    let host_w = wide(host);
    let port_w = wide(&port.to_string());
    let mut res: *mut AddrInfoW = null_mut();
    let mut ok = false;
    if GetAddrInfoW(host_w.as_ptr(), port_w.as_ptr(), &hints, &mut res) == 0 {
        let mut p = res;
        while !p.is_null() && !ok {
            let s = socket((*p).ai_family, (*p).ai_socktype, (*p).ai_protocol);
            if s != usize::MAX {
                let mut nonblocking: u32 = 1;
                ioctlsocket(s, 0x8004_667E /* FIONBIO */, &mut nonblocking);
                if connect(s, (*p).ai_addr, (*p).ai_addrlen as i32) == 0 {
                    ok = true;
                } else if WSAGetLastError() == 10035 {
                    let mut set: FdSet = zeroed();
                    set.fd_count = 1;
                    set.fd_array[0] = s;
                    let mut tv = TimeVal {
                        tv_sec: (timeout_ms / 1000) as i32,
                        tv_usec: ((timeout_ms % 1000) * 1000) as i32,
                    };
                    if select(0, null_mut(), &mut set, null_mut(), &mut tv) > 0 {
                        let mut err: i32 = 1;
                        let mut len: i32 = 4;
                        getsockopt(
                            s,
                            0xFFFF,
                            0x1007, /* SO_ERROR */
                            &mut err as *mut i32 as *mut u8,
                            &mut len,
                        );
                        ok = err == 0;
                    }
                }
                closesocket(s);
            }
            p = (*p).ai_next;
        }
        FreeAddrInfoW(res);
    }
    WSACleanup();
    ok
}

fn status_worker() {
    loop {
        let hosts: Vec<String> = CONNECTIONS
            .lock()
            .unwrap()
            .iter()
            .map(|c| c.host.clone())
            .filter(|h| !h.trim().is_empty())
            .collect();
        let map = STATUS.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
        // Probe in parallel so one slow host does not delay the others.
        const PARALLEL: usize = 12;
        for chunk in hosts.chunks(PARALLEL) {
            let mut handles = Vec::with_capacity(chunk.len());
            for host in chunk {
                let host = host.clone();
                handles.push(std::thread::spawn(move || {
                    let ok = unsafe { tcp_probe(&host, 3389, 900) };
                    (host, ok)
                }));
            }
            for handle in handles {
                if let Ok((host, ok)) = handle.join() {
                    map.lock().unwrap().insert(host, ok);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
}

fn entry_template(title: &str) -> Vec<u16> {
    let mut t: Vec<u16> = Vec::with_capacity(64);
    let style = WS_POPUP | WS_CAPTION | WS_SYSMENU | DS_MODALFRAME | DS_SETFONT | DS_3DLOOK;
    t.push((style & 0xFFFF) as u16);
    t.push((style >> 16) as u16);
    t.push(0);
    t.push(0);
    t.push(0);
    t.push(0);
    t.push(0);
    t.push(200);
    t.push(100);
    t.push(0);
    t.push(0);
    for c in title.encode_utf16() {
        t.push(c);
    }
    t.push(0);
    t.push(8);
    for c in "MS Shell Dlg".encode_utf16() {
        t.push(c);
    }
    t.push(0);
    if t.len() % 2 != 0 {
        t.push(0);
    }
    t
}

unsafe fn entry_read_edits() -> (String, String, String) {
    (
        window_text(ENTRY_EDITS[0]).trim().to_string(),
        window_text(ENTRY_EDITS[1]).trim().to_string(),
        window_text(ENTRY_EDITS[2]).trim().to_string(),
    )
}

unsafe fn fit_entry_list_column() {
    if ENTRY_LIST == null_mut() {
        return;
    }
    let mut lrc: RECT = zeroed();
    GetClientRect(ENTRY_LIST, &mut lrc);
    let width = (lrc.right - 2).max(0);
    SendMessageW(ENTRY_LIST, LVM_SETCOLUMNWIDTH, 0, width as LPARAM);
}
unsafe fn entry_add_user() {
    let user = window_text(ENTRY_EDITS[2]).trim().to_string();
    if user.is_empty() || ENTRY_USERS.iter().any(|u| u.eq_ignore_ascii_case(&user)) {
        return;
    }
    ENTRY_USERS.push(user.clone());
    let mut buf = wide(&user);
    let mut item: LVITEMW = zeroed();
    item.mask = LVIF_TEXT | LVIF_IMAGE;
    item.i_item = (ENTRY_USERS.len() - 1) as i32;
    item.psz_text = buf.as_mut_ptr();
    item.cch_text_max = buf.len() as i32;
    item.i_image = 0;
    SendMessageW(
        ENTRY_LIST,
        LVM_INSERTITEMW,
        0,
        &mut item as *mut LVITEMW as LPARAM,
    );
    fit_entry_list_column();
    let host = window_text(ENTRY_EDITS[1]).trim().to_string();
    if !host.is_empty() {
        let cid = db_find_host(&host);
        if cid != 0 {
            db_add_user(cid, &user);
        }
    }
}

unsafe extern "system" fn entry_dlgproc(hwnd: HWND, msg: UINT, wparam: WPARAM, _lparam: LPARAM) -> isize {
    match msg {
        WM_INITDIALOG => {
            opt_group(hwnd, "Logon settings", 3, 7, 375, 232);
            opt_icon(hwnd, "icons\\gen_logon_face.bmp", 20, 26);
            opt_label(hwnd, "Enter a name and the remote computer.", 65, 24, 300, 16);
            opt_label(hwnd, "&Name*:", 65, 47, 68, 13);
            ENTRY_EDITS[0] =
                opt_ctl(hwnd, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL | WS_BORDER, 135, 44, 218, 21);
            SendMessageW(ENTRY_EDITS[0], 0x00D3, 1, 2);
            opt_label(hwnd, "&Computer*:", 65, 73, 68, 13);
            let combo_ex = child(
                "ComboBoxEx32",
                "",
                WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWN | CBS_AUTOHSCROLL,
                135, 70, 218, 22, hwnd, 0,
            );
            SendMessageW(combo_ex, WM_SETFONT, FONT as WPARAM, 1);
            let combo = GetWindow(combo_ex, 5);
            let combo_edit = GetWindow(combo, 5);
            ENTRY_COMBO_EX = combo_ex;
            ENTRY_COMBO = combo;
            for host in saved_hosts() {
                combo_add_host(combo_ex, &host);
            }
            let cue = wide("Example: computer.fabrikam.com");
            SendMessageW(combo_edit, 0x1501, 1, cue.as_ptr() as LPARAM);
            ENTRY_EDITS[1] = combo_edit;
            opt_label(hwnd, "User name:", 65, 99, 57, 13);
            ENTRY_EDITS[2] =
                opt_ctl(hwnd, "EDIT", "", WS_TABSTOP | ES_AUTOHSCROLL | WS_BORDER, 135, 96, 165, 21);
            SendMessageW(ENTRY_EDITS[2], 0x00D3, 1, 2);
            ENTRY_ADD_BTN = opt_button_id(hwnd, "Add", 304, 95, 49, 23, 3);
            let list = child_ex(
                "SysListView32",
                "",
                WS_TABSTOP | LVS_REPORT | LVS_SINGLESEL | LVS_SHOWSELALWAYS | 0x4000,
                WS_EX_CLIENTEDGE,
                135, 124, 218, 78, hwnd, 0,
            );
            SendMessageW(list, WM_SETFONT, FONT as WPARAM, 1);
            SendMessageW(list, LVM_SETEXTENDEDLISTVIEWSTYLE, 0, LVS_EX_FULLROWSELECT as LPARAM);
            let himl = ImageList_Create(16, 16, 0x20 /* ILC_COLOR32 */, 1, 4);
            if himl != null_mut() {
                let icon_path = asset("icons\\user.ico");
                let hicon = LoadImageW(
                    null_mut(),
                    icon_path.as_ptr(),
                    1 /* IMAGE_ICON */,
                    16,
                    16,
                    LR_LOADFROMFILE,
                );
                if !hicon.is_null() {
                    ImageList_ReplaceIcon(himl, -1, hicon as HICON);
                    DestroyIcon(hicon as HICON);
                }
                SendMessageW(list, LVM_SETIMAGELIST, LVSIL_SMALL, himl as LPARAM);
                ENTRY_IMAGELIST = himl;
            }
            let mut col_text = wide("User name");
            let mut col: LVCOLUMNW = zeroed();
            col.mask = 0x1 | 0x2 | 0x4;
            col.psz_text = col_text.as_mut_ptr();
            col.cch_text_max = col_text.len() as i32;
            col.cx = 200;
            col.i_sub_item = 0;
            SendMessageW(list, LVM_INSERTCOLUMNW, 0, &mut col as *mut LVCOLUMNW as LPARAM);
            let mut lrc: RECT = zeroed();
            GetClientRect(list, &mut lrc);
            SendMessageW(list, LVM_SETCOLUMNWIDTH, 0, (lrc.right - 2) as LPARAM);
            for (i, user) in ENTRY_USERS.iter().enumerate() {
                let mut buf = wide(user);
                let mut item: LVITEMW = zeroed();
                item.mask = LVIF_TEXT | LVIF_IMAGE;
                item.i_item = i as i32;
                item.psz_text = buf.as_mut_ptr();
                item.cch_text_max = buf.len() as i32;
                item.i_image = 0;
                SendMessageW(list, LVM_INSERTITEMW, 0, &mut item as *mut LVITEMW as LPARAM);
            }
            ENTRY_LIST = list;
            fit_entry_list_column();
            ENTRY_REMOVE_BTN = opt_button_id(hwnd, "Remove", 135, 206, 80, 23, 4);
            EnableWindow(ENTRY_REMOVE_BTN, 0);
            opt_button_id(hwnd, "Save", 232, 250, 70, 23, 1);
            opt_button_id(hwnd, "Cancel", 308, 250, 70, 23, 2);
            let parts: Vec<&str> = ENTRY_NAME.split('\u{1}').collect();
            set_window_text(ENTRY_EDITS[0], parts.first().copied().unwrap_or(""));
            set_window_text(ENTRY_EDITS[1], parts.get(1).copied().unwrap_or(""));
            set_window_text(ENTRY_EDITS[2], parts.get(2).copied().unwrap_or(""));
            let has_user = !window_text(ENTRY_EDITS[2]).trim().is_empty();
            if ENTRY_ADD_BTN != null_mut() {
                EnableWindow(ENTRY_ADD_BTN, has_user as BOOL);
            }
            SetFocus(ENTRY_EDITS[0]);
            SendMessageW(ENTRY_EDITS[0], 0x00B1, 0, -1);
            1
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = ((wparam >> 16) & 0xFFFF) as u32;
            let child = _lparam as HWND;
            if code == CBN_DROPDOWN {
                fix_combo_dropdown(child);
            } else if child == ENTRY_COMBO_EX && (code == CBN_SELCHANGE || code == CBN_EDITCHANGE) {
                if code == CBN_SELCHANGE {
                    let selected = SendMessageW(ENTRY_COMBO, CB_GETCURSEL, 0, 0);
                    if selected >= 0 {
                        let hosts = saved_hosts();
                        if let Some(host) = hosts.get(selected as usize) {
                            let host = host.clone();
                            set_window_text(ENTRY_EDITS[1], &host);
                        }
                    }
                }
                let host = window_text(ENTRY_EDITS[1]).trim().to_string();
                if !host.is_empty() {
                    if let Some(conn) = db_connection_for(&host) {
                        if !conn.selected.trim().is_empty() {
                            set_window_text(ENTRY_EDITS[2], &conn.selected);
                        }
                    }
                }
            } else if child == ENTRY_EDITS[2] && code == 0x300 {
                let has = !window_text(ENTRY_EDITS[2]).trim().is_empty();
                if ENTRY_ADD_BTN != null_mut() {
                    EnableWindow(ENTRY_ADD_BTN, has as BOOL);
                }
            } else if id == 1 {
                let enter_adds_user = GetFocus() == ENTRY_EDITS[2]
                    && !window_text(ENTRY_EDITS[2]).trim().is_empty();
                if enter_adds_user {
                    entry_add_user();
                } else {
                    let (n, h, u) = entry_read_edits();
                    if n.is_empty() || h.is_empty() {
                        let text = wide("Name and Computer are required.");
                        let caption = wide("mstsc+");
                        MessageBoxW(hwnd, text.as_ptr(), caption.as_ptr(), 0x0000_0030 /* MB_ICONWARNING */);
                        let focus = if n.is_empty() { ENTRY_EDITS[0] } else { ENTRY_EDITS[1] };
                        SetFocus(focus);
                    } else {
                        ENTRY_NAME = format!("{}\u{1}{}\u{1}{}", n, h, u);
                        ENTRY_OK = true;
                        DestroyWindow(hwnd);
                    }
                }
            } else if id == 3 {
                entry_add_user();
            } else if id == 4 {
                let sel = SendMessageW(
                    ENTRY_LIST,
                    LVM_GETNEXTITEM,
                    (-1isize) as WPARAM,
                    LVNI_SELECTED as LPARAM,
                );
                if sel >= 0 {
                    let mut buf = vec![0u16; 256];
                    let mut item: LVITEMW = zeroed();
                    item.i_sub_item = 0;
                    item.psz_text = buf.as_mut_ptr();
                    item.cch_text_max = buf.len() as i32;
                    SendMessageW(
                        ENTRY_LIST,
                        LVM_GETITEMTEXTW,
                        sel as WPARAM,
                        &mut item as *mut LVITEMW as LPARAM,
                    );
                    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                    let name = String::from_utf16_lossy(&buf[..len]);
                    fit_entry_list_column();
                    SendMessageW(ENTRY_LIST, LVM_DELETEITEM, sel as WPARAM, 0);
                    ENTRY_USERS.retain(|u| !u.eq_ignore_ascii_case(&name));
                    if !ENTRY_REMOVED.iter().any(|u| u.eq_ignore_ascii_case(&name)) {
                        ENTRY_REMOVED.push(name.clone());
                    }
                    let host = window_text(ENTRY_EDITS[1]).trim().to_string();
                    if !host.is_empty() {
                        let cid = db_find_host(&host);
                        if cid != 0 {
                            db_remove_user(cid, &name);
                        }
                    }
                    set_window_text(ENTRY_EDITS[2], "");
                }
            } else if id == 2 {
                DestroyWindow(hwnd);
            }
            1
        }
        WM_NOTIFY => {
            let nm = &*(_lparam as *const NMHDR);
            if nm.hwnd_from == ENTRY_LIST && nm.code == LVN_ITEMCHANGED {
                let sel = SendMessageW(ENTRY_LIST, LVM_GETNEXTITEM, (-1isize) as WPARAM, LVNI_SELECTED as LPARAM);
                if ENTRY_REMOVE_BTN != null_mut() {
                    EnableWindow(ENTRY_REMOVE_BTN, (sel >= 0) as BOOL);
                }
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            1
        }
        WM_DESTROY => {
            ENTRY_OPEN = false;
            1
        }
        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let hdc = wparam as HDC;
            SetBkMode(hdc, TRANSPARENT);
            SetTextColor(hdc, 0);
            GetSysColorBrush(COLOR_3DFACE) as isize
        }
        _ => 0,
    }
}

unsafe fn prompt_connection(
    parent: HWND,
    title: &str,
    prefill: &Connection,
    clear_user: bool,
) -> Option<(String, String, String)> {
    let initial_user = if clear_user { "" } else { prefill.selected.as_str() };
    ENTRY_NAME = format!("{}\u{1}{}\u{1}{}", prefill.name, prefill.host, initial_user);
    ENTRY_USERS = Vec::new();
    ENTRY_REMOVED = Vec::new();
    for user in prefill.users.iter() {
        let user = user.trim();
        if user.is_empty() || user.eq_ignore_ascii_case("None specified") {
            continue;
        }
        if !ENTRY_USERS.iter().any(|u| u.eq_ignore_ascii_case(user)) {
            ENTRY_USERS.push(user.to_string());
        }
    }
    ENTRY_OK = false;
    ENTRY_OPEN = true;
    let tpl = entry_template(title);
    let dlg = CreateDialogIndirectParamW(
        GetModuleHandleW(null()),
        tpl.as_ptr() as *const c_void,
        parent,
        Some(entry_dlgproc),
        0,
    );
    if dlg == null_mut() {
        ENTRY_OPEN = false;
        return None;
    }
    let mut outer: RECT = zeroed();
    let mut client: RECT = zeroed();
    GetWindowRect(dlg, &mut outer);
    GetClientRect(dlg, &mut client);
    let fw = (outer.right - outer.left) - client.right;
    let fh = (outer.bottom - outer.top) - client.bottom;
    SetWindowPos(dlg, null_mut(), 0, 0, 381 + fw, 283 + fh, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE);
    let mut pr: RECT = zeroed();
    GetWindowRect(parent, &mut pr);
    SetWindowPos(dlg, null_mut(), pr.left + 24, pr.top + 60, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    ShowWindow(dlg, SW_SHOW);
    EnableWindow(parent, 0);
    let mut msg: MSG = zeroed();
    while ENTRY_OPEN && GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if IsDialogMessageW(dlg, &mut msg) == 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    EnableWindow(parent, 1);
    SetActiveWindow(parent);
    SetForegroundWindow(parent);
    if !EXPANDED && COMBO_EDIT != null_mut() {
        SetFocus(COMBO_EDIT);
    }
    if ENTRY_OK {
        let parts: Vec<&str> = ENTRY_NAME.split('\u{1}').collect();
        Some((
            parts.first().copied().unwrap_or("").trim().to_string(),
            parts.get(1).copied().unwrap_or("").trim().to_string(),
            parts.get(2).copied().unwrap_or("").trim().to_string(),
        ))
    } else {
        None
    }
}

unsafe fn update_connect_enabled() {
    if CONNECT_BTN == null_mut() {
        return;
    }
    let enabled = if EXPANDED {
        conn_selected().is_some()
    } else {
        !combo_host().is_empty()
    };
    EnableWindow(CONNECT_BTN, enabled as BOOL);
    InvalidateRect(CONNECT_BTN, null(), 1);
}

unsafe fn conn_update_buttons() {
    let has = conn_selected().is_some();
    for h in [BTN_EDIT, BTN_REMOVE, BTN_SAVEAS] {
        if h != null_mut() {
            EnableWindow(h, has as BOOL);
        }
    }
    update_connect_enabled();
}

unsafe fn conn_selected() -> Option<usize> {
    let row = SendMessageW(CONN_LIST, LVM_GETNEXTITEM, (-1isize) as WPARAM, LVNI_SELECTED as LPARAM);
    if row < 0 {
        None
    } else {
        CONN_VISIBLE.get(row as usize).copied()
    }
}

unsafe fn conn_set_sub(row: i32, sub: i32, text: &str) {
    let mut buf = wide(text);
    let mut item: LVITEMW = zeroed();
    item.mask = LVIF_TEXT;
    item.i_item = row;
    item.i_sub_item = sub;
    item.psz_text = buf.as_mut_ptr();
    item.cch_text_max = buf.len() as i32;
    SendMessageW(CONN_LIST, LVM_SETITEMW, 0, &mut item as *mut LVITEMW as LPARAM);
}

unsafe fn conn_apply_status() {
    if CONN_LIST == null_mut() {
        return;
    }
    let hosts: Vec<String> = CONNECTIONS
        .lock()
        .unwrap()
        .iter()
        .map(|c| c.host.clone())
        .collect();
    let known = STATUS.get_or_init(|| std::sync::Mutex::new(HashMap::new()));
    let map = known.lock().unwrap().clone();
    for (row, ci) in CONN_VISIBLE.iter().enumerate() {
        if let Some(host) = hosts.get(*ci) {
            if let Some(online) = map.get(host) {
                conn_set_sub(row as i32, 0, if *online { "Online" } else { "Offline" });
            }
        }
    }
}

unsafe fn conn_insert_row(row: i32, c: &Connection) {
    let mut status = wide("");
    let mut item: LVITEMW = zeroed();
    item.mask = LVIF_TEXT;
    item.i_item = row;
    item.i_sub_item = 0;
    item.psz_text = status.as_mut_ptr();
    item.cch_text_max = status.len() as i32;
    SendMessageW(CONN_LIST, LVM_INSERTITEMW, 0, &mut item as *mut LVITEMW as LPARAM);
    conn_set_sub(row, 1, &c.name);
    conn_set_sub(row, 2, &c.host);
}

unsafe fn conn_refresh(select: Option<usize>) {
    if CONN_LIST == null_mut() {
        return;
    }
    SendMessageW(CONN_LIST, LVM_DELETEALLITEMS, 0, 0);
    let items: Vec<Connection> = CONNECTIONS.lock().unwrap().clone();
    CONN_VISIBLE.clear();
    for (i, c) in items.iter().enumerate() {
        let matches = CONN_FILTER.is_empty()
            || c.name.to_lowercase().contains(&CONN_FILTER)
            || c.host.to_lowercase().contains(&CONN_FILTER);
        if matches {
            conn_insert_row(CONN_VISIBLE.len() as i32, c);
            CONN_VISIBLE.push(i);
        }
    }
    if let Some(index) = select {
        if let Some(row) = CONN_VISIBLE.iter().position(|&i| i == index) {
            let mut item: LVITEMW = zeroed();
            item.state_mask = LVIS_SELECTED | LVIS_FOCUSED;
            item.state = LVIS_SELECTED | LVIS_FOCUSED;
            SendMessageW(CONN_LIST, LVM_SETITEMSTATE, row as WPARAM, &mut item as *mut LVITEMW as LPARAM);
        }
    }
    conn_update_buttons();
    let mut lrc: RECT = zeroed();
    GetClientRect(CONN_LIST, &mut lrc);
    let w0 = SendMessageW(CONN_LIST, LVM_GETCOLUMNWIDTH, 0, 0) as i32;
    let w1 = SendMessageW(CONN_LIST, LVM_GETCOLUMNWIDTH, 1, 0) as i32;
    let computer_w = (lrc.right - w0 - w1 - 2).max(80);
    SendMessageW(CONN_LIST, LVM_SETCOLUMNWIDTH, 2, computer_w as LPARAM);
    conn_apply_status();
}
unsafe fn conn_add() {
    let host = combo_host();
    let mut user = window_text(USER_NAME).trim().to_string();
    if user == "None specified" {
        user.clear();
    }
    let prefill = Connection {
        id: 0,
        name: String::new(),
        host,
        users: Vec::new(),
        selected: user,
    };
    let parent = GetParent(GetParent(CONN_LIST));
    if let Some((name, host, user)) = prompt_connection(parent, "Add Connection to Database", &prefill, false) {
        db_upsert(&name, &host, &user);
        let id = db_find_host(&host);
        for u in ENTRY_USERS.iter() {
            db_add_user(id, u);
        }
        QUICK_ADD_HOST.clear();
        update_quick_add();
        conn_reload(Some(id));
    }
}

unsafe fn conn_edit() {
    let index = match conn_selected() {
        Some(i) => i,
        None => return,
    };
    let current = match CONNECTIONS.lock().unwrap().get(index).cloned() {
        Some(c) => c,
        None => return,
    };
    let id = current.id;
    let parent = GetParent(GetParent(CONN_LIST));
    if let Some((name, host, user)) = prompt_connection(parent, "Edit Connection", &current, true) {
        let user = if user.trim().is_empty() {
            let prev = current.selected.clone();
            if ENTRY_REMOVED.iter().any(|r| r.eq_ignore_ascii_case(&prev)) {
                String::new()
            } else {
                prev
            }
        } else {
            user
        };
        db_update(id, &name, &host, &user);
        let new_id = db_find_host(&host);
        for u in ENTRY_USERS.iter() {
            db_add_user(new_id, u);
        }
        conn_reload(Some(new_id));
    }
}

unsafe fn conn_remove() {
    let index = match conn_selected() {
        Some(i) => i,
        None => return,
    };
    let id = match CONNECTIONS.lock().unwrap().get(index) {
        Some(c) => c.id,
        None => return,
    };
    db_delete(id);
    conn_reload(None);
}

unsafe fn conn_save_as() {
    if let Some(index) = conn_selected() {
        let name = match CONNECTIONS.lock().unwrap().get(index) {
            Some(c) => c.name.clone(),
            None => return,
        };
        let safe: String = name
            .chars()
            .map(|c| if "<>:\"/\\|?*".contains(c) { '_' } else { c })
            .collect();
        save_as_named(Some(&safe));
    }
}

// ---- connect (official mstsc) ----------------------------------------------

#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: HWND,
        op: LPCWSTR,
        file: LPCWSTR,
        params: LPCWSTR,
        dir: LPCWSTR,
        show: i32,
    ) -> HINSTANCE;
}

unsafe fn launch_rdp(address: &str, username: &str) -> bool {
    let address = address.trim();
    if address.is_empty() {
        return false;
    }
    let mut settings = collect_settings();
    settings.address = address.to_string();
    settings.username = username.trim().to_string();

    // mstsc prefills its prompt with HKCU\...\Servers\<host>\UsernameHint.
    // When no user was chosen, clear it so the user can type their own.
    if username.trim().is_empty() {
        let key = wide(&format!(
            "Software\\Microsoft\\Terminal Server Client\\Servers\\{address}"
        ));
        RegDeleteKeyW(HKEY_CURRENT_USER, key.as_ptr());
    }

    let dir = std::env::temp_dir().join("mstsc+");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("session.rdp");
    let path_str = path.to_string_lossy().to_string();
    if write_rdp(&path_str, &settings).is_err() {
        return false;
    }
    // Let the client ask for the password instead of failing silently.
    if let Ok(content) = std::fs::read_to_string(&path_str) {
        let content = content.replace(
            "prompt for credentials:i:0",
            "prompt for credentials:i:1",
        );
        let _ = std::fs::write(&path_str, content);
    }

    let op = wide("open");
    let file = wide("mstsc.exe");
    let params = wide(&format!("\"{}\"", path_str));
    let result = ShellExecuteW(
        null_mut(),
        op.as_ptr(),
        file.as_ptr(),
        params.as_ptr(),
        null(),
        1, // SW_SHOWNORMAL
    );
    (result as isize) > 32
}

unsafe fn connect_home() {
    let address = combo_host();
    let mut user = window_text(USER_NAME).trim().to_string();
    // Only send a user name that was actually picked from the drop-down;
    // otherwise let the client prompt with an empty field.
    let picked = USER_COMBO_EX != null_mut() && {
        SendMessageW(USER_COMBO_EX, CB_GETCURSEL, 0, 0) >= 0
    };
    if !picked || user == "None specified" {
        user.clear();
    }
    launch_rdp(&address, &user);
}

unsafe fn connect_selected() {
    let index = match conn_selected() {
        Some(i) => i,
        None => {
            connect_home();
            return;
        }
    };
    let host = {
        let cache = CONNECTIONS.lock().unwrap();
        match cache.get(index) {
            Some(c) => c.host.clone(),
            None => return,
        }
    };
    launch_rdp(&host, "");
}

fn main() {
    unsafe {
        // Single instance: a second launch (e.g. "Open with") forwards the .rdp
        // paths to the running window and exits.
        let rdp_args: Vec<String> = std::env::args()
            .skip(1)
            .filter(|a| a.to_lowercase().ends_with(".rdp"))
            .collect();
        let mutex_name = wide("Local\\mstsc_plus_instance");
        let instance_mutex = CreateMutexW(null_mut(), 0, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // Already running: forward any .rdp paths and bring the window up.
            let title = wide("mstsc+");
            let existing = FindWindowW(null_mut(), title.as_ptr());
            if existing != null_mut() {
                for path in &rdp_args {
                    let mut buf = wide(path);
                    let cds = CopyDataStruct {
                        dw_data: 1,
                        cb_data: (buf.len() * 2) as u32,
                        lp_data: buf.as_mut_ptr() as *mut c_void,
                    };
                    SendMessageW(
                        existing,
                        WM_COPYDATA,
                        0,
                        &cds as *const CopyDataStruct as LPARAM,
                    );
                }
                ShowWindow(existing, SW_RESTORE);
                SetForegroundWindow(existing);
            }
            return;
        }
        let _keep_mutex = instance_mutex;

        // Opt into comctl32 v6 (visual styles) without needing a resource compiler.
        ASSETS_DIR.set(ensure_assets()).ok();
        let manifest = asset("app.manifest");
        let act = ACTCTXW {
            cb_size: std::mem::size_of::<ACTCTXW>() as u32,
            dw_flags: 0,
            lp_source: manifest.as_ptr(),
            w_processor_architecture: 0,
            w_lang_id: 0,
            lp_assembly_directory: null(),
            lp_resource_name: null(),
            lp_application_name: null(),
            h_module: null_mut(),
        };
        ACT_CTX = CreateActCtxW(&act);
        if ACT_CTX != null_mut() {
            ActivateActCtx(ACT_CTX, &raw mut ACT_COOKIE);
        }

        let icc = INITCOMMONCONTROLSEX {
            dw_size: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dw_icc: ICC_STANDARD_CLASSES | ICC_BAR_CLASSES | ICC_LISTVIEW_CLASSES,
        };
        InitCommonControlsEx(&icc);

        let hinst = GetModuleHandleW(null());
        FONT = CreateFontW(
            -11,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            wide("MS Shell Dlg").as_ptr(),
        );
        HEADER_BMP = load_bitmap("header.bmp");
        TOGGLE_SHOW = load_bitmap("toggle_show.bmp");
        TOGGLE_SHOW_HOVER = load_bitmap("toggle_show_hover.bmp");
        TOGGLE_HIDE = load_bitmap("toggle_hide.bmp");
        TOGGLE_HIDE_HOVER = load_bitmap("toggle_hide_hover.bmp");

        let template = dialog_template();
        let hwnd = CreateDialogIndirectParamW(
            hinst,
            template.as_ptr() as *const c_void,
            null_mut(),
            Some(dlgproc),
            0,
        );

        SetWindowSubclass(hwnd, Some(hit_test_subclass), 1, 0);
        DragAcceptFiles(hwnd, 1);

        // Force the exact outer size of the original (client 405x221 + frame).
        let mut outer: RECT = zeroed();
        let mut client: RECT = zeroed();
        GetWindowRect(hwnd, &mut outer);
        GetClientRect(hwnd, &mut client);
        let frame_w = (outer.right - outer.left) - client.right;
        let frame_h = (outer.bottom - outer.top) - client.bottom;
        let win_w = CLIENT_W + frame_w;
        let win_h = CLIENT_H + frame_h;
        let screen_w = GetSystemMetrics(0);
        let screen_h = GetSystemMetrics(1);
        SetWindowPos(
            hwnd,
            null_mut(),
            (screen_w - win_w) / 2,
            (screen_h - win_h) / 2,
            win_w,
            win_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );

        if system_uses_dark_mode() {
            let dark: i32 = 1;
            DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const c_void, 4);
        }
        let icon = asset("app.ico");
        let large_icon = LoadImageW(null_mut(), icon.as_ptr(), IMAGE_ICON, 32, 32, LR_LOADFROMFILE);
        SendMessageW(hwnd, WM_SETICON, 1 /* ICON_BIG */, large_icon as LPARAM);
        let small_icon = LoadImageW(null_mut(), icon.as_ptr(), IMAGE_ICON, 16, 16, LR_LOADFROMFILE);
        SendMessageW(hwnd, WM_SETICON, 0 /* ICON_SMALL */, small_icon as LPARAM);

        // Hide mnemonic underlines, matching the default look of the original.
        SendMessageW(hwnd, 0x0129 /* WM_CHANGEUISTATE */, 0x0002_0001, 0);

        // Controls, at the exact positions of the original dialog (client coords).
        let computer_label = child("STATIC", "&Computer:", SS_LEFT, 11, 91, 66, 13, hwnd, 0);
        let combo_ex = child(
            "ComboBoxEx32",
            "",
            WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWN | CBS_AUTOHSCROLL,
            81,
            86,
            237,
            22,
            hwnd,
            IDC_COMPUTER as isize,
        );
        let combo = GetWindow(combo_ex, 5 /* GW_CHILD */);
        let combo_edit = GetWindow(combo, 5 /* GW_CHILD */);
        COMBO = combo;
        COMBO_EDIT = combo_edit;
        let user_label = child("STATIC", "User name:", SS_LEFT, 11, 120, 57, 13, hwnd, 0);
        let user_combo = child(
            "COMBOBOX",
            "",
            WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWN | CBS_AUTOHSCROLL,
            81,
            117,
            237,
            22,
            hwnd,
            IDC_USER_NAME as isize,
        );
        SendMessageW(user_combo, WM_SETFONT, FONT as WPARAM, 1);
        let mut uinfo: COMBOBOXINFO = zeroed();
        uinfo.cb_size = std::mem::size_of::<COMBOBOXINFO>() as u32;
        SendMessageW(
            user_combo,
            CB_GETCOMBOBOXINFO,
            0,
            &mut uinfo as *mut COMBOBOXINFO as LPARAM,
        );
        let user_edit = uinfo.hwnd_item;
        USER_NAME = user_edit;
        USER_COMBO_EX = user_combo;
        set_window_text(user_edit, "None specified");
        let user_cue = wide("User name");
        SendMessageW(user_edit, 0x1501 /* EM_SETCUEBANNER */, 1, user_cue.as_ptr() as LPARAM);
        let link = child(
            "STATIC",
            "The computer name field is blank. Enter a full remote computer name.",


            SS_LEFT,
            11,
            146,
            294,
            39,
            hwnd,
            0,
        );
        LINK = link;
        let connect = child(
            "BUTTON",
            "Connect",
            WS_TABSTOP | 0x0000 /* BS_PUSHBUTTON */,
            242,
            190,
            75,
            23,
            hwnd,
            1,
        );
        BTN_QUICK_ADD = child("BUTTON", "Add", WS_TABSTOP, 324, 86, 50, 22, hwnd, 3);
        SendMessageW(BTN_QUICK_ADD, WM_SETFONT, FONT as WPARAM, 1);
        ShowWindow(BTN_QUICK_ADD, SW_HIDE);
        let help = child("BUTTON", "&Close", WS_TABSTOP, 323, 190, 75, 23, hwnd, 2);
        CONNECT_BTN = connect;
        HELP_BTN = help;
        COLLAPSED = [computer_label, combo_ex, user_label, user_combo, link, BTN_QUICK_ADD];

        for h in [computer_label, combo_ex, combo, user_label, user_combo, link, connect, help] {
            SendMessageW(h, WM_SETFONT, FONT as WPARAM, 1);
        }

        sql_init();
        *CONNECTIONS.lock().unwrap() = db_load();

        // Paths passed on the command line ("Open with") only prefill the home
        // page; a new connection is added from the Add button.
        if !rdp_args.is_empty() {
            let mut opened_host = String::new();
            let mut opened_had_users = false;
            for path in &rdp_args {
                if let Some(host) = rdp_file_host(path) {
                    opened_had_users = connection_has_users(&host);
                    opened_host = host;
                }
            }
            QUICK_ADD_HOST = opened_host.clone();
            show_opened_host(&opened_host, opened_had_users);
            update_quick_add();
        }
        for (name, host) in saved_entries() {
            combo_add_host(combo_ex, &format!("{name} ({host})"));
        }
        build_options(hwnd, hinst);
        SetTimer(hwnd, 7, 2000, null_mut());
        std::thread::spawn(status_worker);
        SendMessageW(combo, CB_SETMINVISIBLE, 10, 0);

        update_connect_enabled();
        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);

        // Default (new connection) state: empty address box with its cue text.
        let cue = wide("Example: computer.fabrikam.com");
        SendMessageW(combo_edit, 0x1501 /* EM_SETCUEBANNER */, 1, cue.as_ptr() as LPARAM);
        SetFocus(combo_edit);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            if IsDialogMessageW(hwnd, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}
