//! Elite GUI client: full-screen wireframe flight loop, original-style consoles.
//! All game actions go through elite_app::commands::execute on one Game.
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
const CONSOLE_H: i32 = 230;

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
const WM_KEYDOWN: u32 = 0x0100;
const WM_TIMER: u32 = 0x0113;
const WM_SIZE: u32 = 0x0005;
const WM_GETMINMAXINFO: u32 = 0x0023;
const WM_CREATE: u32 = 0x0001;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WS_OVERLAPPEDWINDOW: u32 = 0x00CF0000;
const WS_VISIBLE: u32 = 0x10000000;
const CS_HREDRAW: u32 = 0x0002;
const CS_VREDRAW: u32 = 0x0001;
const PS_SOLID: i32 = 0;
const VK_LEFT: u32 = 0x25;
const VK_UP: u32 = 0x26;
const VK_RIGHT: u32 = 0x27;
const VK_DOWN: u32 = 0x28;
const VK_SPACE: u32 = 0x20;
const VK_ESCAPE: u32 = 0x1B;
const VK_F1: u32 = 0x70;
const VK_F5: u32 = 0x74;
const VK_F6: u32 = 0x75;
const VK_F9: u32 = 0x78;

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
    fn InvalidateRect(hwnd: Hwnd, rect: *const Rect, erase: i32) -> i32;
    fn GetAsyncKeyState(vkey: i32) -> i16;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Flight,
    Status,
    Chart,
    Market,
}

struct State {
    game: Game,
    flight: FlightState,
    stars: Vec<(i32, i32)>,
    last: String,
    trade_item: usize,
    jump_idx: usize,
    equip_idx: usize,
    screen: Screen,
    mouse: Option<(i32, i32)>,
    mouse_active: bool,
    prev_keys: [bool; 26], // edge detection for action keys
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        let mut rng = Rng::with_default_seed();
        let mut stars = Vec::new();
        for _ in 0..240 {
            let d = rng.dornd();
            stars.push((i32::from(d.a) * 8 % VIEW_W, i32::from(d.x) * 4 % VIEW_H));
        }
        let mut game = Game::new();
        game.set_station_approach(Some(elite_core::docking::StationApproach {
            position: [60, 30, 320],
            hostile: false,
        }));
        Mutex::new(State {
            game,
            flight: FlightState::new_front(),
            stars,
            last: "Arrows/W,S: fly  Space: fire  D: dock  F1: launch  F9: status  F5: chart  F6: market".to_string(),
            trade_item: 0,
            jump_idx: 0,
            equip_idx: 0,
            screen: Screen::Flight,
            mouse: None,
            mouse_active: false,
            prev_keys: [false; 26],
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

extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wp: Wparam, lp: Lparam) -> Lresult {
    match msg {
        WM_CREATE => unsafe {
            SetTimer(hwnd, 1, 20, 0);
            0
        },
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
        WM_KEYDOWN => {
            match wp as u32 {
                VK_F1 => do_command("launch"),
                VK_F5 => {
                    let mut s = state().lock().unwrap();
                    s.screen = if s.screen == Screen::Chart {
                        Screen::Flight
                    } else {
                        Screen::Chart
                    };
                }
                VK_F6 => {
                    let mut s = state().lock().unwrap();
                    s.screen = if s.screen == Screen::Market {
                        Screen::Flight
                    } else {
                        Screen::Market
                    };
                }
                VK_F9 => {
                    let mut s = state().lock().unwrap();
                    s.screen = if s.screen == Screen::Status {
                        Screen::Flight
                    } else {
                        Screen::Status
                    };
                }
                VK_ESCAPE => unsafe {
                    PostQuitMessage(0);
                },
                _ => {}
            }
            0
        }
        WM_TIMER => {
            let key = |v: u32| unsafe { (GetAsyncKeyState(v as i32) as u16) & 0x8000 != 0 };
            let mut s = state().lock().unwrap();
            // Edge-triggered actions.
            let actions: [(u32, fn()); 16] = [
                (VK_SPACE, || do_command("fire")),
                (0x4D, || do_command("missile")),
                (0x45, || do_command("ecm")),
                (0x54, || do_command("tick")),
                (0x44, || do_command("dock")),
                (0x52, || do_command("repair")),
                (0x42, || {
                    let i = state().lock().unwrap().trade_item;
                    do_command(&format!("buy {i} 1"));
                }),
                (0x56, || {
                    let i = state().lock().unwrap().trade_item;
                    do_command(&format!("sell {i}"));
                }),
                (0x48, || {
                    let t = {
                        let s = state().lock().unwrap();
                        let rs = s.game.reachable_systems();
                        rs.get(s.jump_idx.min(rs.len().saturating_sub(1)))
                            .map(|c| c.info.number)
                    };
                    if let Some(t) = t {
                        do_command(&format!("jump {t}"));
                    }
                }),
                (0x50, || do_command("save elite.sav")),
                (0x4F, || do_command("load elite.sav")),
                (0x55, || {
                    let b = state().lock().unwrap().equip_idx;
                    do_command(&format!("equip {b}"));
                }),
                (0x4A, || do_command("launch")),
                (0x4C, || do_command("launch")),
                (0x51, || {
                    let mut s = state().lock().unwrap();
                    s.screen = Screen::Flight;
                }),
                (0x4E, || {
                    let mut s = state().lock().unwrap();
                    s.screen = Screen::Chart;
                }),
            ];
            for (idx, (vk, act)) in actions.iter().enumerate() {
                if key(*vk) && !s.prev_keys[idx] {
                    act();
                }
                s.prev_keys[idx] = key(*vk);
            }
            // Cycle selectors with , . and G.
            if key(0xBC) && !s.prev_keys[16] {
                s.trade_item = (s.trade_item + 1) % 17;
            }
            s.prev_keys[16] = key(0xBC);
            if key(0xBE) && !s.prev_keys[17] {
                let n = s.game.reachable_systems().len();
                if n > 0 {
                    s.jump_idx = (s.jump_idx + 1) % n;
                }
            }
            s.prev_keys[17] = key(0xBE);
            if key(0x47) && !s.prev_keys[18] {
                s.equip_idx = (s.equip_idx + 1) % 6;
            }
            s.prev_keys[18] = key(0x47);
            if s.screen != Screen::Flight {
                drop(s);
                unsafe {
                    InvalidateRect(hwnd, std::ptr::null(), 0);
                }
                return 0;
            }
            // Continuous flight: keys or held mouse.
            let mut roll = i32::from(key(VK_RIGHT)) * 8 - i32::from(key(VK_LEFT)) * 8;
            let mut pitch = i32::from(key(VK_UP)) * 48 - i32::from(key(VK_DOWN)) * 48;
            let accel = i32::from(key(0x57)) - i32::from(key(0x53));
            if s.mouse_active {
                if let Some((mx, my)) = s.mouse {
                    let cx = VIEW_W / 2;
                    let cy = VIEW_H / 2 - 115;
                    if mx < VIEW_W && my < VIEW_H - CONSOLE_H {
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
            // Flying forward closes the station range; lateral drift follows the nose.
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
            let active =
                roll != 0 || pitch != 0 || accel != 0 || s.flight.speed > 0 || s.mouse_active;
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

fn draw_shape(
    hdc: Hdc,
    shape: &elite_core::ships::ShipBlueprint,
    centre: [i32; 3],
    sx: i32,
    sy: i32,
    ox: i32,
    oy: i32,
) {
    let pose = elite_core::ships::ShipPose {
        centre,
        orientation: elite_core::ships::IDENTITY,
    };
    let proj = elite_core::ships::project_shape(shape, &pose);
    if proj.cull.is_some() {
        return;
    }
    for (_, (x1, y1), (x2, y2)) in &proj.edges {
        unsafe {
            MoveToEx(hdc, ox + x1 * sx, oy + y1 * sy, std::ptr::null_mut());
            LineTo(hdc, ox + x2 * sx, oy + y2 * sy);
        }
    }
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
        let s = state().lock().unwrap();
        // Stars (parallax by ship position).
        let (px, py) = (s.flight.position[0] / 8, s.flight.position[1] / 8);
        for (x, y) in &s.stars {
            let sx = (x - px).rem_euclid(rc.right);
            let sy = (y - py).rem_euclid(rc.bottom - CONSOLE_H);
            MoveToEx(hdc, sx, sy, std::ptr::null_mut());
            LineTo(hdc, sx + 1, sy + 1);
        }
        // Planet horizon at the bottom of the view (altitude proxy).
        let horizon =
            rc.bottom - CONSOLE_H - 60 + (s.flight.orientation.nose[1] / 512).clamp(-40, 40);
        MoveToEx(hdc, 0, horizon, std::ptr::null_mut());
        LineTo(hdc, rc.right, horizon);
        // Station wireframe from the live approach state.
        if let Some(a) = s.game.station_approach() {
            draw_shape(
                hdc,
                &elite_core::station::coriolis(),
                [a.position[0] * 8, a.position[1] * 8, a.position[2] * 4],
                rc.right / 256,
                (rc.bottom - CONSOLE_H) / 192,
                (rc.right - 256 * (rc.right / 256)) / 2,
                ((rc.bottom - CONSOLE_H) - 192 * ((rc.bottom - CONSOLE_H) / 192)) / 2,
            );
        }
        // Enemy wireframe (Viper) when present.
        if let Some(e) = s.game.enemy() {
            let rel = [
                e.position[0] - s.flight.position[0],
                e.position[1] - s.flight.position[1],
                e.position[2] - s.flight.position[2],
            ];
            draw_shape(
                hdc,
                &elite_core::ships::viper(),
                [rel[0] / 4, rel[1] / 4, rel[2] / 4 + 512],
                rc.right / 256,
                (rc.bottom - CONSOLE_H) / 192,
                (rc.right - 256 * (rc.right / 256)) / 2,
                ((rc.bottom - CONSOLE_H) - 192 * ((rc.bottom - CONSOLE_H) / 192)) / 2,
            );
        }
        // Fixed centre crosshair + ladder.
        let cx = rc.right / 2;
        let cy = (rc.bottom - CONSOLE_H) / 2;
        MoveToEx(hdc, cx - 26, cy, std::ptr::null_mut());
        LineTo(hdc, cx - 9, cy);
        MoveToEx(hdc, cx + 9, cy, std::ptr::null_mut());
        LineTo(hdc, cx + 26, cy);
        MoveToEx(hdc, cx, cy - 26, std::ptr::null_mut());
        LineTo(hdc, cx, cy - 9);
        MoveToEx(hdc, cx, cy + 9, std::ptr::null_mut());
        LineTo(hdc, cx, cy + 26);
        for (i, off) in [-70, -35, 35, 70].iter().enumerate() {
            let w = 18 + i as i32 * 7;
            MoveToEx(hdc, cx - w, cy + off, std::ptr::null_mut());
            LineTo(hdc, cx + w, cy + off);
        }
        // Consoles.
        let top = rc.bottom - CONSOLE_H;
        FillRect(
            hdc,
            &Rect {
                left: 0,
                top,
                right: rc.right,
                bottom: rc.bottom,
            },
            black,
        );
        MoveToEx(hdc, 0, top, std::ptr::null_mut());
        LineTo(hdc, rc.right, top);
        SetTextColor(hdc, 0x00FF00);
        SetBkColor(hdc, 0x000000);
        let green = CreateSolidBrush(0x00FF00);
        let txt = |x: i32, y: i32, t: &str| {
            let w = wide(t);
            TextOutW(hdc, x, y, w.as_ptr(), (w.len() - 1) as i32);
        };
        let vbar = |x: i32, y: i32, label: &str, value: i32, max: i32| {
            txt(x, y, label);
            let bh = 70;
            MoveToEx(hdc, x + 8, y + 14, std::ptr::null_mut());
            LineTo(hdc, x + 22, y + 14);
            LineTo(hdc, x + 22, y + 14 + bh);
            LineTo(hdc, x + 8, y + 14 + bh);
            LineTo(hdc, x + 8, y + 14);
            if max > 0 && value > 0 {
                let fh = bh * value / max;
                FillRect(
                    hdc,
                    &Rect {
                        left: x + 9,
                        top: y + 14 + bh - fh,
                        right: x + 21,
                        bottom: y + 14 + bh,
                    },
                    green,
                );
            }
        };
        let c = s.game.combat();
        // LEFT: FU, CT, AL, FS, AS, LT, missile count, energy banks 1-4.
        vbar(12, top + 10, "FU", i32::from(s.game.commander().fuel), 70);
        vbar(72, top + 10, "CT", 20, 100);
        vbar(
            132,
            top + 10,
            "AL",
            900 - i32::from(s.flight.speed) * 10,
            1000,
        );
        vbar(192, top + 10, "FS", i32::from(c.shield), 255);
        vbar(252, top + 10, "AS", i32::from(c.shield), 255);
        vbar(312, top + 10, "LT", 0, 100);
        txt(
            12,
            top + 105,
            &format!("MISSILES {}", s.game.commander().missiles),
        );
        for i in 0..4i32 {
            let bank = (i32::from(c.energy) - 63 * (3 - i)).clamp(0, 63);
            vbar(12 + i * 60, top + 130, &format!("{i}"), bank, 63);
        }
        // CENTRE: 3D flight-grid scanner.
        let scx = rc.right / 2 - 100;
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
            txt(scx - 30, scy + 100, "S");
        }
        if let Some(e) = s.game.enemy() {
            let dx = scx + (e.position[0] - s.flight.position[0]) / 40;
            let dy = scy + (e.position[1] - s.flight.position[1]) / 40;
            MoveToEx(hdc, dx - 5, dy, std::ptr::null_mut());
            LineTo(hdc, dx + 5, dy);
            MoveToEx(hdc, dx, dy - 5, std::ptr::null_mut());
            LineTo(hdc, dx, dy + 5);
        }
        // RIGHT: SP, RL, DC, compass.
        let rx = rc.right - 420;
        vbar(rx, top + 10, "SP", i32::from(s.flight.speed), 32);
        vbar(
            rx + 60,
            top + 10,
            "RL",
            ((s.flight.orientation.side[0] / 256).abs()).clamp(0, 255),
            255,
        );
        vbar(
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
            let dx = comp_x + a.position[0] / 4;
            let dy = comp_y + a.position[1] / 4;
            MoveToEx(hdc, dx - 3, dy, std::ptr::null_mut());
            LineTo(hdc, dx + 3, dy);
            MoveToEx(hdc, dx, dy - 3, std::ptr::null_mut());
            LineTo(hdc, dx, dy + 3);
        }
        txt(
            rx,
            top + 105,
            &format!("ENERGY {} SHIELD {} HULL {}", c.energy, c.shield, c.hull),
        );
        txt(
            rx,
            top + 125,
            &format!(
                "pos {:?} nose {:?}",
                s.flight.position, s.flight.orientation.nose
            ),
        );
        txt(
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
        // Full-screen overlays for non-flight screens.
        if s.screen != Screen::Flight {
            FillRect(
                hdc,
                &Rect {
                    left: 0,
                    top: 0,
                    right: rc.right,
                    bottom: rc.bottom,
                },
                black,
            );
            let mut y = 40;
            match s.screen {
                Screen::Status => {
                    txt(40, y, &s.game.status_text());
                    y += 120;
                    txt(40, y, &s.game.instruments_text());
                }
                Screen::Chart => {
                    txt(40, y, &s.game.navigation_text());
                    txt(
                        40,
                        40 + 260,
                        &format!("selected jump idx {} ( . to cycle, H to jump )", s.jump_idx),
                    );
                }
                Screen::Market => {
                    txt(40, y, &s.game.market_text());
                    txt(
                        40,
                        40 + 260,
                        &format!(
                            "selected item {} ( , to cycle, B buy 1, V sell )",
                            s.trade_item
                        ),
                    );
                }
                Screen::Flight => {}
            }
            txt(40, rc.bottom - 40, &s.last);
        } else {
            txt(
                12,
                top + 195,
                &format!(
                    "trade {}  jump {}  equip {}  {}",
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
            txt(12, top + 215, &s.last);
        }
        DeleteObject(green);
        DeleteObject(pen);
        DeleteObject(black);
        EndPaint(hwnd, &ps);
    }
}

fn main() {
    unsafe {
        let class_name = wide("EliteClient");
        let title = wide("Elite - Cobra Mk III");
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
            eprintln!("RegisterClassW failed, last error {}", GetLastError());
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
