//! Голосовой канал T08: TCP-сервер команд и нормализация ASCII-фраз.

use std::io::{BufRead, BufReader};
use std::net::{SocketAddr, TcpListener};
use std::thread::{self, JoinHandle};

/// Порт голосового моста (127.0.0.1).
pub const VOICE_PORT: u16 = 47890;

/// TCP-сервер голосовых команд.
pub struct VoiceServer {
    listener: TcpListener,
}

impl VoiceServer {
    pub fn bind() -> std::io::Result<Self> {
        Self::bind_on(VOICE_PORT)
    }

    pub fn bind_on(port: u16) -> std::io::Result<Self> {
        let listener = TcpListener::bind(("127.0.0.1", port))?;
        Ok(Self { listener })
    }

    pub fn local_addr(&self) -> std::io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    /// Бесконечный цикл приёма: на каждое подключение читает строки и зовёт handler.
    pub fn serve<F: FnMut(String) + Send + 'static>(self, mut handler: F) -> ! {
        loop {
            match self.listener.accept() {
                Ok((stream, _)) => {
                    let reader = BufReader::new(stream);
                    for line in reader.lines() {
                        match line {
                            Ok(line) => handler(line),
                            Err(_) => break,
                        }
                    }
                }
                // Временная ошибка accept: ждём и пробуем снова, паниковать не нужно.
                Err(_) => thread::sleep(std::time::Duration::from_millis(10)),
            }
        }
    }
}

/// Поднять сервер на VOICE_PORT в фоновом потоке; None, если порт занят.
pub fn spawn_server<F>(handler: F) -> Option<JoinHandle<()>>
where
    F: FnMut(String) + Send + 'static,
{
    spawn_server_on(VOICE_PORT, handler)
}

/// То же на заданном порту (для тестов).
pub fn spawn_server_on<F>(port: u16, handler: F) -> Option<JoinHandle<()>>
where
    F: FnMut(String) + Send + 'static,
{
    let server = VoiceServer::bind_on(port).ok()?;
    Some(thread::spawn(move || server.serve(handler)))
}

/// ASCII-фразы/алиасы -> каноническая команда (кириллица -> None, T08-3).
pub fn normalize_phrase(line: &str) -> Option<&'static str> {
    // Приводим вход к виду для сравнения: без крайних пробелов, в нижнем
    // регистре (только ASCII, кириллица остаётся как есть) и с одиночными
    // пробелами между словами.
    let mut normalized = String::new();
    for ch in line.trim().chars() {
        if ch == ' ' || ch == '\t' || ch == '\r' || ch == '\n' {
            if !normalized.ends_with(' ') {
                normalized.push(' ');
            }
        } else {
            normalized.push(ch.to_ascii_lowercase());
        }
    }

    // Кириллица и прочие не-ASCII символы в таблицу не попадают, поэтому
    // фраза на русском честно даёт None.
    match normalized.trim() {
        "ecm"
        | "ecm system"
        | "anti-missile"
        | "anti missile"
        | "anti-missile system"
        | "anti missile system" => Some("ecm"),
        "missile" | "launch missile" | "fire missile" | "missile launch" => Some("missile"),
        "fire" | "open fire" | "laser" | "fire laser" => Some("fire"),
        "dock" | "docking" => Some("dock"),
        "launch" | "take off" | "undock" => Some("launch"),
        "hyperspace" | "jump" | "hyperjump" => Some("jump"),
        "repair" | "repair ship" => Some("repair"),
        "tick" => Some("tick"),
        "market" => Some("market"),
        "status" => Some("status"),
        "nav" | "chart" => Some("nav"),
        "help" => Some("help"),
        "quit" | "exit" => Some("quit"),
        "save" => Some("save"),
        "load" => Some("load"),
        _ => None,
    }
}
