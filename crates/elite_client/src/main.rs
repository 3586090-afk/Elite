//! Elite GUI client: Win32 window, viewport min 1920x1024, max 2560x1440 (2K).
//! GDI wireframe + HUD overlay + control panel. All game actions go through
//! elite_app::commands::execute on one Game (same as --play / --voice).
//! Only this crate uses FFI.

use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

use elite_app::{execute, parse, Game};
use elite_core::flight::FlightState;
use elite_core::rng::Rng;

type Hwnd = *mut c_void;
type Hdc = *mut c_void;
type Hinst = *mut c_void;
type Hbrush = *mut c_void;
type Hpen = *mut c_void;
type Lparam = isize;
type Wparam = usize;
type Lresult = isize;

pub const VIEW_W: i32 = 1920;
pub const VIEW_H: i32 = 1024;
pub const MAX_W: i32 = 2560;
pub const MAX_H: i32 = 1440;
const PANEL_W: i32 = 340;

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    wparam: Wparam,
    lparam: Lparam,
    time: u32,
    x: i32,
    y: i32,
}
#[repr(C)]
struct WndClass {
    style: u32,
    lpfn: extern "system" fn(Hwnd, u32, Wparam, Lparam) -> Lresult,
    cbcls: i32,
    cbwnd: i32,
    hinst: Hinst,
    hicon: *mut c_void,
    hcursor: *mut c_void,
    hbrbg: Hbrush,
    menuname: *const u16,
    classname: *const u16,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}
#[repr(C)]
struct MinMaxInfo {
    reserved: i32,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    max_x: i32,
    max_y: i32,
    max_w: i32,
    max_h: i32,
    frame_w: i32,
    frame_h: i32,
}

const WM_DESTROY: u32 = 0x0002;
const WM_PAINT: u32 = 0x000F;
const WM_COMMAND: u32 = 0x0111;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_TIMER: u32 = 0x0113;
const WM_SIZE: u32 = 0x0005;
const WM_GETMINMAXINFO: u32 = 0x0023;
const WM_CREATE: u32 = 0x0001;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const WS_VISIBLE: u32 = 0x10000000;
const WS_CHILD: u32 = 0x40000000;
const WS_BORDER: u32 = 0x00800000;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;
const PS_SOLID: i32 = 0;
const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_DOWN: u32 = 0x28;
const VK_SPACE: u32 = 0x20;
const VK_ESCAPE: u32 = 0x1B;

#[link(name = "user32")]
#[link(name = "gdi32")]
extern "system" {
    fn RegisterClassW(w: *const WndClass) -> u16;
    fn CreateWindowExW(
        style: u32,
        class: *const u16,
        title: *const u16,
        style2: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: Hwnd,
        menu: *mut c_void,
        inst: Hinst,
        param: *mut c_void,
    ) -> Hwnd;
    fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, first: u32, last: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> Lresult;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult;
    fn PostQuitMessage(code: i32);
    fn BeginPaint(hwnd: Hwnd, ps: *mut PaintStruct) -> Hdc;
    fn EndPaint(hwnd: Hwnd, ps: *const PaintStruct) -> i32;
    fn CreatePen(style: i32, width: i32, color: u32) -> Hpen;
    fn CreateSolidBrush(color: u32) -> Hbrush;
    fn DeleteObject(obj: *mut c_void) -> i32;
    fn SelectObject(hdc: Hdc, obj: *mut c_void) -> *mut c_void;
    fn MoveToEx(hdc: Hdc, x: i32, y: i32, pt: *mut c_void) -> i32;
    fn LineTo(hdc: Hdc, x: i32, y: i32) -> i32;
    fn FillRect(hdc: Hdc, rect: *const Rect, brush: Hbrush) -> i32;
    fn SetTextColor(hdc: Hdc, color: u32) -> u32;
    fn SetBkColor(hdc: Hdc, color: u32) -> u32;
    fn TextOutW(hdc: Hdc, x: i32, y: i32, text: *const u16, len: i32) -> i32;
    fn GetClientRect(hwnd: Hwnd, rect: *mut Rect) -> i32;
    fn SetTimer(hwnd: Hwnd, id: usize, ms: u32, cb: usize) -> usize;
    fn KillTimer(hwnd: Hwnd, id: usize) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Hinst;
    fn LoadCursorW(inst: Hinst, name: *const u16) -> *mut c_void;
    fn AdjustWindowRect(rect: *mut Rect, style: u32, menu: i32) -> i32;
    fn GetLastError() -> u32;
    fn GetDlgItem(parent: Hwnd, id: i32) -> Hwnd;
    fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn GetAsyncKeyState(vkey: i32) -> i16;
    fn SetFocus(hwnd: Hwnd) -> Hwnd;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    Ru,
    En,
}

struct State {
    game: Game,
    flight: FlightState,
    scene: usize,
    stars: Vec<(i32, i32)>,
    last: String,
    lang: Lang,
    trade_item: usize,
    jump_idx: usize,
    equip_idx: usize,
    mouse: Option<(i32, i32)>,
    mouse_active: bool,
}
fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        let mut rng = Rng::with_default_seed();
        let mut stars = Vec::new();
        for _ in 0..200 {
            let d = rng.dornd();
            stars.push((i32::from(d.a) * 8 % VIEW_W, i32::from(d.x) * 4 % VIEW_H));
        }
        let lang = match std::fs::read_to_string("client_lang.txt")
            .ok()
            .as_deref()
            .map(str::trim)
        {
            Some("en") => Lang::En,
            _ => Lang::Ru,
        };
        let mut game = Game::new();
        game.set_station_approach(Some(elite_core::docking::StationApproach {
            position: [60, 30, 320],
            hostile: false,
        }));
        Mutex::new(State {
            game,
            flight: FlightState::new_front(),
            scene: 0,
            stars,
            lang,
            trade_item: 0,
            jump_idx: 0,
            equip_idx: 0,
            mouse: None,
            mouse_active: false,
            last: if lang == Lang::Ru {
                "Клиент готов. Кнопки или стрелки/Space.".to_string()
            } else {
                "Client ready. Use buttons or arrows/Space.".to_string()
            },
        })
    })
}

fn sync_flight(s: &mut State) {
    s.game.set_orientation(s.flight.orientation);
    s.game.set_dock_delta(s.flight.speed);
}

fn do_command(cmd: &str) {
    let mut s = state().lock().unwrap();
    match parse(cmd) {
        Ok(c) => {
            let o = execute(&mut s.game, &c);
            s.last = o.text;
        }
        Err(e) => s.last = e.to_string(),
    }
}

fn button_labels(lang: Lang) -> [(&'static str, u32, &'static str); 23] {
    match lang {
        Lang::Ru => [
            ("Статус", 100, "status"),
            ("Приборы", 101, "instruments"),
            ("Рынок", 102, "market"),
            ("Навигация", 103, "nav"),
            ("Стыковка", 104, "dock"),
            ("Вылет", 105, "launch"),
            ("Огонь", 106, "fire"),
            ("Ракета", 107, "missile"),
            ("ECM", 108, "ecm"),
            ("Тик", 109, "tick"),
            ("Ремонт", 110, "repair"),
            ("Товар >", 111, "trade-next"),
            ("Купить 1", 112, "buy"),
            ("Продать", 113, "sell"),
            ("Система >", 114, "jump-next-sel"),
            ("Прыжок", 115, "jump-sel"),
            ("Оборуд. >", 116, "equip-next"),
            ("Купить оборуд.", 117, "equip-sel"),
            ("Сохранить", 118, "save elite.sav"),
            ("Загрузить", 119, "load elite.sav"),
            ("Звук: лазер", 120, "sound"),
            ("Сцена", 121, "scene"),
            ("Язык: RU/EN", 122, "lang"),
        ],
        Lang::En => [
            ("Status", 100, "status"),
            ("Instruments", 101, "instruments"),
            ("Market", 102, "market"),
            ("Nav", 103, "nav"),
            ("Dock", 104, "dock"),
            ("Launch", 105, "launch"),
            ("Fire", 106, "fire"),
            ("Missile", 107, "missile"),
            ("ECM", 108, "ecm"),
            ("Tick", 109, "tick"),
            ("Repair", 110, "repair"),
            ("Item >", 111, "trade-next"),
            ("Buy 1", 112, "buy"),
            ("Sell", 113, "sell"),
            ("System >", 114, "jump-next-sel"),
            ("Jump", 115, "jump-sel"),
            ("Equip >", 116, "equip-next"),
            ("Buy equip.", 117, "equip-sel"),
            ("Save", 118, "save elite.sav"),
            ("Load", 119, "load elite.sav"),
            ("Sound laser", 120, "sound"),
            ("Scene", 121, "scene"),
            ("Language: EN/RU", 122, "lang"),
        ],
    }
}

fn create_flight_buttons(hwnd: Hwnd, inst: Hinst) {
    let class = wide("BUTTON");
    let labels: [(&str, u32); 12] = [
        ("Pitch+", 200),
        ("Pitch-", 201),
        ("Roll L", 202),
        ("Roll R", 203),
        ("Thr+", 204),
        ("Thr-", 205),
        ("Stop", 206),
        ("Align", 207),
        ("Stn Near", 208),
        ("Stn Far", 209),
        ("Stn Center", 210),
        ("Stn Align", 211),
    ];
    let mut y = 8;
    for (label, id) in labels {
        let title = wide(label);
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_BORDER,
                VIEW_W - PANEL_W + 180,
                y,
                150,
                32,
                hwnd,
                id as *mut c_void,
                inst,
                std::ptr::null_mut(),
            );
        }
        y += 38;
    }
}

fn create_buttons(hwnd: Hwnd, inst: Hinst) {
    let class = wide("BUTTON");
    let mut y = 8;
    for (label, id, _) in button_labels(state().lock().unwrap().lang) {
        let title = wide(label);
        unsafe {
            CreateWindowExW(
                0,
                class.as_ptr(),
                title.as_ptr(),
                WS_CHILD | WS_VISIBLE | WS_BORDER,
                VIEW_W - PANEL_W + 10,
                y,
                PANEL_W - 20,
                32,
                hwnd,
                id as *mut c_void,
                inst,
                std::ptr::null_mut(),
            );
        }
        y += 38;
    }
}

extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult {
    match msg {
        WM_CREATE => {
            let inst = unsafe { GetModuleHandleW(std::ptr::null()) };
            create_buttons(hwnd, inst);
            create_flight_buttons(hwnd, inst);
            unsafe {
                SetTimer(hwnd, 1, 50, 0);
            }
            0
        }
        WM_GETMINMAXINFO => {
            unsafe {
                let m = &mut *(lp as *mut MinMaxInfo);
                m.w = VIEW_W;
                m.h = VIEW_H;
                m.max_w = MAX_W;
                m.max_h = MAX_H;
            }
            0
        }
        WM_SIZE => 0,
        WM_COMMAND => {
            let id = (wp & 0xFFFF) as u32;
            if (200..=211).contains(&id) {
                let mut s = state().lock().unwrap();
                match id {
                    200 => s.flight.tick(0, 48, 0), // one beta step
                    201 => s.flight.tick(0, -48, 0),
                    202 => s.flight.tick(-8, 0, 0),
                    203 => s.flight.tick(8, 0, 0),
                    204 => s.flight.tick(0, 0, 1),
                    205 => s.flight.tick(0, 0, -1),
                    206 => {
                        s.flight.speed = 0;
                    }
                    207 => {
                        s.flight = FlightState::new_front();
                    }
                    208 | 209 => {
                        if let Some(a) = s.game.station_approach().copied() {
                            let z = if id == 208 {
                                (a.position[2] - 20).max(20)
                            } else {
                                (a.position[2] + 20).min(400)
                            };
                            s.game.set_station_approach(Some(
                                elite_core::docking::StationApproach {
                                    position: [a.position[0], a.position[1], z],
                                    hostile: a.hostile,
                                },
                            ));
                            s.last = format!("station range {}", z);
                        }
                    }
                    210 => {
                        if let Some(a) = s.game.station_approach().copied() {
                            s.game.set_station_approach(Some(
                                elite_core::docking::StationApproach {
                                    position: [0, 0, a.position[2]],
                                    hostile: a.hostile,
                                },
                            ));
                            s.last = "station centered".to_string();
                        }
                    }
                    211 => {
                        s.flight = FlightState::new_front();
                        s.flight.speed = 0;
                        s.last = "aligned to station".to_string();
                    }
                    _ => {}
                }
                sync_flight(&mut s);
                drop(s);
                unsafe {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                return 0;
            }
            if id == 122 {
                let mut s = state().lock().unwrap();
                s.lang = if s.lang == Lang::Ru {
                    Lang::En
                } else {
                    Lang::Ru
                };
                let _ = std::fs::write(
                    "client_lang.txt",
                    if s.lang == Lang::En { "en" } else { "ru" },
                );
                let lang = s.lang;
                drop(s);
                for (label, bid, _) in button_labels(lang) {
                    let h = unsafe { GetDlgItem(hwnd, bid as i32) };
                    if !h.is_null() {
                        let w = wide(label);
                        unsafe {
                            SetWindowTextW(h, w.as_ptr());
                        }
                    }
                }
            } else if let Some((_, _, cmd)) = button_labels(state().lock().unwrap().lang)
                .iter()
                .find(|b| b.1 == id)
            {
                if *cmd == "trade-next" {
                    let mut s = state().lock().unwrap();
                    s.trade_item = (s.trade_item + 1) % 17;
                    s.last = format!("trade item {}", s.trade_item);
                } else if *cmd == "buy" {
                    let item = state().lock().unwrap().trade_item;
                    do_command(&format!("buy {item} 1"));
                } else if *cmd == "sell" {
                    let item = state().lock().unwrap().trade_item;
                    do_command(&format!("sell {item}"));
                } else if *cmd == "jump-next-sel" {
                    let mut s = state().lock().unwrap();
                    let n = s.game.reachable_systems().len();
                    if n > 0 {
                        s.jump_idx = (s.jump_idx + 1) % n;
                        s.last = format!("jump target idx {} / {}", s.jump_idx, n);
                    } else {
                        s.last = "No reachable systems.".to_string();
                    }
                } else if *cmd == "jump-sel" {
                    let target = {
                        let s = state().lock().unwrap();
                        let rs = s.game.reachable_systems();
                        rs.get(s.jump_idx.min(rs.len().saturating_sub(1)))
                            .map(|c| c.info.number)
                    };
                    if let Some(t) = target {
                        do_command(&format!("jump {t}"));
                    } else {
                        state().lock().unwrap().last = "No reachable systems.".to_string();
                    }
                } else if *cmd == "equip-next" {
                    let mut s = state().lock().unwrap();
                    s.equip_idx = (s.equip_idx + 1) % 6;
                    s.last = format!("equip bit {}", s.equip_idx);
                } else if *cmd == "equip-sel" {
                    let bit = state().lock().unwrap().equip_idx;
                    do_command(&format!("equip {bit}"));
                } else if *cmd == "sound" {
                    let _ = std::fs::write(
                        "laser.wav",
                        elite_app::sound::wav_bytes(elite_app::sound::SoundEvent::Laser),
                    );
                    state().lock().unwrap().last = "sound: wrote laser.wav".to_string();
                } else if *cmd == "scene" {
                    let mut s = state().lock().unwrap();
                    s.scene = (s.scene + 1) % elite_core::ships::SCENE_NAMES.len();
                    s.last = format!("scene {}", elite_core::ships::SCENE_NAMES[s.scene]);
                } else {
                    do_command(cmd);
                }
            }
            unsafe {
                SetFocus(hwnd);
                InvalidateRect(hwnd, std::ptr::null(), 0);
            }
            0
        }
        WM_KEYDOWN => {
            match wp as u32 {
                VK_SPACE => do_command("fire"),
                0x44 => do_command("dock"),
                0x4C => do_command("launch"),
                0x54 => do_command("tick"),
                VK_ESCAPE => unsafe {
                    PostQuitMessage(0);
                },
                _ => {}
            }
            0
        }
        WM_MOUSEMOVE => {
            let mut s = state().lock().unwrap();
            s.mouse = Some(((lp & 0xFFFF) as i32, (lp >> 16) as i32));
            0
        }
        WM_LBUTTONDOWN => {
            let mut s = state().lock().unwrap();
            s.mouse = Some(((lp & 0xFFFF) as i32, (lp >> 16) as i32));
            s.mouse_active = true;
            0
        }
        WM_LBUTTONUP => {
            state().lock().unwrap().mouse_active = false;
            0
        }
        WM_TIMER => {
            let key = |v: u32| unsafe { (GetAsyncKeyState(v as i32) as u16) & 0x8000 != 0 };
            let mut s = state().lock().unwrap();
            let mut roll = i32::from(key(VK_RIGHT)) * 8 - i32::from(key(VK_LEFT)) * 8;
            let mut pitch = i32::from(key(VK_UP)) * 48 - i32::from(key(VK_DOWN)) * 48;
            let accel = i32::from(key(0x57)) - i32::from(key(0x53));
            if s.mouse_active {
                if let Some((mx, my)) = s.mouse {
                    let cx = VIEW_W / 2;
                    let cy = VIEW_H / 2 - 115;
                    if mx < VIEW_W - PANEL_W && my < VIEW_H - 230 {
                        if mx > cx + 30 {
                            roll = 8;
                        } else if mx < cx - 30 {
                            roll = -8;
                        }
                        if my > cy + 30 {
                            pitch = -48;
                        } else if my < cy - 30 {
                            pitch = 48;
                        }
                    }
                }
            }
            if roll != 0 || pitch != 0 || accel != 0 {
                s.flight.tick(roll, pitch, accel);
                sync_flight(&mut s);
            } else if s.flight.speed > 0 && !s.game.docked() {
                s.flight.advance();
            }
            if s.flight.speed > 0 && !s.game.docked() {
                if let Some(a) = s.game.station_approach().copied() {
                    let nose = s.flight.orientation.nose;
                    if nose[2] < -20000 {
                        let z = (a.position[2] - i32::from(s.flight.speed)).clamp(20, 400);
                        let x = (a.position[0] + nose[0] / 4096).clamp(-120, 120);
                        let y = (a.position[1] + nose[1] / 4096).clamp(-120, 120);
                        s.game
                            .set_station_approach(Some(elite_core::docking::StationApproach {
                                position: [x, y, z],
                                hostile: a.hostile,
                            }));
                    }
                }
            }
            let active = roll != 0 || pitch != 0 || accel != 0 || s.flight.speed > 0;
            drop(s);
            if active {
                unsafe {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
            }
            0
        }
        WM_PAINT => {
            paint(hwnd);
            0
        }
        WM_DESTROY => {
            unsafe {
                KillTimer(hwnd, 1);
                PostQuitMessage(0);
            }
            0
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wp, lp) },
    }
}

#[repr(C)]
struct PaintStruct {
    hdc: Hdc,
    erase: i32,
    rcpaint: Rect,
    restore: i32,
    update: i32,
    reserved: [usize; 6],
}

fn paint(hwnd: Hwnd) {
    unsafe {
        let mut ps = PaintStruct {
            hdc: std::ptr::null_mut(),
            erase: 0,
            rcpaint: Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            },
            restore: 0,
            update: 0,
            reserved: [0; 6],
        };
        let hdc = BeginPaint(hwnd, &mut ps);
        let mut rc = Rect {
            left: 0,
            top: 0,
            right: VIEW_W,
            bottom: VIEW_H,
        };
        GetClientRect(hwnd, &mut rc);
        let black = CreateSolidBrush(0x000000);
        FillRect(hdc, &rc, black);
        let pen = CreatePen(PS_SOLID, 1, 0x00FF00);
        SelectObject(hdc, pen);
        {
            let s = state().lock().unwrap();
            for (x, y) in &s.stars {
                MoveToEx(
                    hdc,
                    x * rc.right / VIEW_W,
                    y * rc.bottom / VIEW_H,
                    std::ptr::null_mut(),
                );
                LineTo(hdc, x * rc.right / VIEW_W + 1, y * rc.bottom / VIEW_H + 1);
            }
        }
        // Station wireframe projected from the live approach state.
        let stn_pos = state()
            .lock()
            .unwrap()
            .game
            .station_approach()
            .map(|a| a.position);
        if let Some([sx, sy, sz]) = stn_pos {
            let pose = elite_core::ships::ShipPose {
                centre: [sx * 8, sy * 8, sz * 4],
                orientation: elite_core::ships::IDENTITY,
            };
            let proj = elite_core::ships::project_shape(&elite_core::station::coriolis(), &pose);
            let sx_s = rc.right / 256;
            let sy_s = rc.bottom / 192;
            let ox = (rc.right - 256 * sx_s) / 2;
            let oy = (rc.bottom - 192 * sy_s) / 2;
            for (_, (x1, y1), (x2, y2)) in &proj.edges {
                MoveToEx(hdc, ox + x1 * sx_s, oy + y1 * sy_s, std::ptr::null_mut());
                LineTo(hdc, ox + x2 * sx_s, oy + y2 * sy_s);
            }
        }
        // --- Crosshair (sights) + pitch/roll ladder, original Elite style ---
        let (mx, my) = state()
            .lock()
            .unwrap()
            .mouse
            .unwrap_or((rc.right / 2, rc.bottom / 2 - 115));
        let cx = if mx < rc.right - PANEL_W && my < rc.bottom - 230 {
            mx
        } else {
            rc.right / 2
        };
        let cy = if mx < rc.right - PANEL_W && my < rc.bottom - 230 {
            my
        } else {
            rc.bottom / 2 - 115
        };
        MoveToEx(hdc, cx - 24, cy, std::ptr::null_mut());
        LineTo(hdc, cx - 8, cy);
        MoveToEx(hdc, cx + 8, cy, std::ptr::null_mut());
        LineTo(hdc, cx + 24, cy);
        MoveToEx(hdc, cx, cy - 24, std::ptr::null_mut());
        LineTo(hdc, cx, cy - 8);
        MoveToEx(hdc, cx, cy + 8, std::ptr::null_mut());
        LineTo(hdc, cx, cy + 24);
        for (i, off) in [-60, -30, 30, 60].iter().enumerate() {
            let w = 16 + i as i32 * 6;
            MoveToEx(hdc, cx - w, cy + off, std::ptr::null_mut());
            LineTo(hdc, cx + w, cy + off);
        }
        // --- Consoles: left (flight/combat), centre 3D scanner, right (SP/RL/DC + compass) ---
        let top = rc.bottom - 230;
        let panel = Rect {
            left: 0,
            top,
            right: rc.right - PANEL_W,
            bottom: rc.bottom,
        };
        FillRect(hdc, &panel, black);
        MoveToEx(hdc, 0, top, std::ptr::null_mut());
        LineTo(hdc, panel.right, top);
        SetTextColor(hdc, 0x00FF00);
        SetBkColor(hdc, 0x000000);
        let s = state().lock().unwrap();
        let green = CreateSolidBrush(0x00FF00);
        let txt = |hdc: Hdc, x: i32, y: i32, t: &str| {
            let w = wide(t);
            TextOutW(hdc, x, y, w.as_ptr(), (w.len() - 1) as i32);
        };
        let vbar = |hdc: Hdc, x: i32, y: i32, label: &str, value: i32, max: i32| {
            txt(hdc, x, y, label);
            let bh = 70;
            MoveToEx(hdc, x + 8, y + 14, std::ptr::null_mut());
            LineTo(hdc, x + 8 + 14, y + 14);
            LineTo(hdc, x + 8 + 14, y + 14 + bh);
            LineTo(hdc, x + 8, y + 14 + bh);
            LineTo(hdc, x + 8, y + 14);
            if max > 0 && value > 0 {
                let fh = bh * value / max;
                let fill = Rect {
                    left: x + 9,
                    top: y + 14 + bh - fh,
                    right: x + 21,
                    bottom: y + 14 + bh,
                };
                FillRect(hdc, &fill, green);
            }
        };
        let c = s.game.combat();
        // LEFT: FU, CT, AL, shields FS/AS, missiles, LT, energy banks 1-4
        let lx = 12;
        vbar(
            hdc,
            lx,
            top + 10,
            "FU",
            i32::from(s.game.commander().fuel),
            70,
        );
        vbar(hdc, lx + 60, top + 10, "CT", 20, 100);
        vbar(
            hdc,
            lx + 120,
            top + 10,
            "AL",
            900 - i32::from(s.flight.speed) * 10,
            1000,
        );
        vbar(hdc, lx + 180, top + 10, "FS", i32::from(c.shield), 255);
        vbar(hdc, lx + 240, top + 10, "AS", i32::from(c.shield), 255);
        vbar(hdc, lx + 300, top + 10, "LT", 0, 100);
        txt(
            hdc,
            lx,
            top + 105,
            &format!("MISSILES {}", s.game.commander().missiles),
        );
        for i in 0..4i32 {
            let bank = (i32::from(c.energy) - 63 * (3 - i)).clamp(0, 63);
            vbar(hdc, lx + i * 60, top + 130, &format!("{i}"), bank, 63);
        }
        // CENTRE: 3D flight-grid scanner (top-down: station dot, enemy dot)
        let scx = panel.right / 2 - 100;
        let scy = top + 20;
        MoveToEx(hdc, scx - 90, scy + 90, std::ptr::null_mut());
        LineTo(hdc, scx + 90, scy + 90);
        LineTo(hdc, scx + 90, scy - 90);
        LineTo(hdc, scx - 90, scy - 90);
        LineTo(hdc, scx - 90, scy + 90);
        MoveToEx(hdc, scx - 45, scy + 45, std::ptr::null_mut());
        LineTo(hdc, scx + 45, scy + 45);
        LineTo(hdc, scx + 45, scy - 45);
        LineTo(hdc, scx - 45, scy - 45);
        LineTo(hdc, scx - 45, scy + 45);
        MoveToEx(hdc, scx, scy - 90, std::ptr::null_mut());
        LineTo(hdc, scx, scy + 90);
        MoveToEx(hdc, scx - 90, scy, std::ptr::null_mut());
        LineTo(hdc, scx + 90, scy);
        if let Some(a) = s.game.station_approach() {
            let dx = scx + a.position[0] / 2;
            let dy = scy + a.position[1] / 2;
            MoveToEx(hdc, dx - 4, dy, std::ptr::null_mut());
            LineTo(hdc, dx + 4, dy);
            MoveToEx(hdc, dx, dy - 4, std::ptr::null_mut());
            LineTo(hdc, dx, dy + 4);
            txt(hdc, scx - 30, scy + 100, "S");
        }
        if let Some(e) = s.game.enemy() {
            let dx = scx + e.position[0] / 40;
            let dy = scy + e.position[1] / 40;
            MoveToEx(hdc, dx - 5, dy, std::ptr::null_mut());
            LineTo(hdc, dx + 5, dy);
            MoveToEx(hdc, dx, dy - 5, std::ptr::null_mut());
            LineTo(hdc, dx, dy + 5);
        }
        // RIGHT: SP, RL, DC + compass
        let rx = panel.right - 340;
        vbar(hdc, rx, top + 10, "SP", i32::from(s.flight.speed), 32);
        vbar(
            hdc,
            rx + 60,
            top + 10,
            "RL",
            ((s.flight.orientation.side[0] / 256).abs()).clamp(0, 255),
            255,
        );
        vbar(
            hdc,
            rx + 120,
            top + 10,
            "DC",
            ((s.flight.orientation.nose[1] / 256).abs()).clamp(0, 255),
            255,
        );
        let comp_x = rx + 210;
        let comp_y = top + 55;
        for r in [30, 15].iter() {
            MoveToEx(hdc, comp_x - r, comp_y, std::ptr::null_mut());
            LineTo(hdc, comp_x + r, comp_y);
            MoveToEx(hdc, comp_x, comp_y - r, std::ptr::null_mut());
            LineTo(hdc, comp_x, comp_y + r);
        }
        if let Some(a) = s.game.station_approach() {
            let dot_x = comp_x + a.position[0] / 4;
            let dot_y = comp_y + a.position[1] / 4;
            MoveToEx(hdc, dot_x - 3, dot_y, std::ptr::null_mut());
            LineTo(hdc, dot_x + 3, dot_y);
            MoveToEx(hdc, dot_x, dot_y - 3, std::ptr::null_mut());
            LineTo(hdc, dot_x, dot_y + 3);
        }
        txt(
            hdc,
            rx,
            top + 105,
            &format!("ENERGY {} SHIELD {} HULL {}", c.energy, c.shield, c.hull),
        );
        txt(
            hdc,
            rx,
            top + 125,
            &format!(
                "pos {:?} nose {:?}",
                s.flight.position, s.flight.orientation.nose
            ),
        );
        txt(
            hdc,
            rx,
            top + 145,
            &format!(
                "system {} cash {}Cr cargo {}/{}t",
                s.game.current_system_number(),
                s.game.commander().cash_tenths / 10,
                s.game.commander().cargo.total_tonnes(),
                s.game.commander().cargo.capacity()
            ),
        );
        txt(hdc, 12, top + 215, &s.last);
        txt(
            hdc,
            12,
            top + 195,
            &format!(
                "trade item {}  jump idx {}  equip bit {}  {}",
                s.trade_item,
                s.jump_idx,
                s.equip_idx,
                if s.game.docked() {
                    "DOCKED"
                } else {
                    "FREE FLIGHT"
                }
            ),
        );
        DeleteObject(green);
        DeleteObject(pen);
        DeleteObject(black);
        EndPaint(hwnd, &ps);
    }
}

fn main() {
    unsafe {
        let class_name = wide("EliteClient");
        let title = wide("Elite - GUI client 1920x1024 (max 2560x1440)");
        let mut rc = Rect {
            left: 0,
            top: 0,
            right: VIEW_W,
            bottom: VIEW_H,
        };
        AdjustWindowRect(&mut rc, WS_OVERLAPPEDWINDOW, 0);
        let w = WndClass {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfn: wnd_proc,
            cbcls: 0,
            cbwnd: 0,
            hinst: GetModuleHandleW(std::ptr::null()),
            hicon: std::ptr::null_mut(),
            hcursor: LoadCursorW(std::ptr::null_mut(), 32512 as *const u16),
            hbrbg: CreateSolidBrush(0x000000),
            menuname: std::ptr::null(),
            classname: class_name.as_ptr(),
        };
        if RegisterClassW(&w) == 0 {
            eprintln!(
                "RegisterClassW failed, last error {}, hinst={:?}",
                GetLastError(),
                w.hinst
            );
            std::process::exit(1);
        }
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            0,
            0,
            rc.right - rc.left,
            rc.bottom - rc.top,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            w.hinst,
            std::ptr::null_mut(),
        );
        if hwnd.is_null() {
            eprintln!("CreateWindowExW failed, last error {}", GetLastError());
            std::process::exit(1);
        }
        let mut msg = Msg {
            hwnd: std::ptr::null_mut(),
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            x: 0,
            y: 0,
        };
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
