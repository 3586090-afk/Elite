# T08 — Голосовое управление (микрофон + распознавание речи)

**REVISION 2** (29.11.2026). Этап: после T07. Приёмка: `docs/tasks/T08_VERIFY.ps1`.
Keyboard-управление остаётся прежним; голос **дублирует** те же команды.

## 0. Факты среды (проверено)

- Микрофон в системе есть: `Микрофон (2- USB Audio Device)`, Status OK.
- Windows-распознаватель **не установлен**: `SpeechRecognitionEngine.InstalledRecognizers()`
  пуст, язык/`Language.Speech` capability отсутствуют, процесс не админ.
  Поэтому Windows SAPI/`System.Speech` использовать нельзя.
- Python 3.13 + pip 26.3 доступны, интернет есть => STT-движок ставится локально
  в отдельное окружение `_setup\voice` (вне Rust-крейтов; правило «только std»
  к Rust-коду не нарушается).

## 1. Архитектура

```
микрофон -> voice_bridge (Python/Vosk, распознаёт фразы)
        -> TCP 127.0.0.1:47890 (строки команд)
        -> elite_app --voice (std::net::TcpListener + stdin как раньше)
        -> commands::parse(...) -> те же переходы Game
```

- `elite_app --voice` поднимает TCP-listener и читает строки команд из сокета
  параллельно со stdin (потоки + mpsc, только std). Keyboard-ввод не меняется.
- Мост `docs/tasks/voice_bridge.py` (новый): Vosk `ru` small model + грамматика
  фраз; на распознанную фразу шлёт соответствующую команду в TCP.
- Порог/ошибки не валят игру: неизвестная фраза игнорируется и печатается
  `voice: unknown phrase "<...>"`.
- Если Vosk/модель/микрофон недоступны, `--voice` деградирует до обычного
  stdin-режима (сообщение `voice: unavailable`), игра не падает.

## 2. Таблица команд (голос = клавиатура)

| Фраза (ru) | Фраза (en) | Команда | Действие |
|---|---|---|---|
| противоракетная система | ecm | `ecm` | ECM (заглушка до боя) |
| запуск ракеты / пуск ракеты | launch missile | `missile` | пуск ракеты (заглушка до боя) |
| открыть огонь | open fire / fire | `fire` | лазер (заглушка до боя) |
| посадка / стыковка | dock | `dock` | стыковка/посадка на станции |
| гиперпрыжок | hyperspace | `jump <n>` | гипер-прыжок к цели/системе |
| покупка | buy | `buy <item> <qty>` | покупка на станции |
| ремонт | repair | `repair` | ремонт (заглушка до повреждений) |
| рынок/статус/прыжок/сохранение | market/status/... | как раньше | обычные команды |

Числа (номер товара/системы/количество) произносятся цифрами: распознаватель
переводит «один/два/.../десять» и «one..ten» в числа в мосте.

## 3. API

`crates/elite_app/src/voice.rs`:

```rust
pub const VOICE_PORT: u16 = 47890;
pub struct VoiceServer { listener: std::net::TcpListener }
impl VoiceServer {
    pub fn bind() -> std::io::Result<Self>;
    pub fn serve<F: FnMut(String) + Send + 'static>(self, handler: F) -> !;
}
pub fn normalize_phrase(line: &str) -> Option<&'static str>; // таблица §2 -> команда
```

- `commands.rs`: новые варианты `Ecm`, `Missile`, `Fire`, `Dock`, `Repair`
  (парсинг по одному слову) и их выполнение в `execute`:
  `dock` — «DOCKED» (флаг в `Game`), `fire`/`missile`/`ecm`/`repair` пока
  отвечают текстом «not available in this build» (DEVIATION T08-1).
- `main.rs`: `--voice` включает stdin+TCP цикл; `--play`/`--demo`/`--scene`/
  `--flight`/`--help`/без аргументов — без изменений.

## 4. Мост и тесты

- `docs/tasks/voice_bridge.py` — Vosk + грамматика §2, TCP-клиент; флаг
  `--dry-run` (без микрофона, читает фразы из stdin) для проверки.
- `crates/elite_app/tests/voice.rs` (>=5 тестов, без микрофона):
  1) `normalize_phrase` — все ru/en фразы §2;
  2) неизвестная фраза -> None;
  3) TCP: поднять `VoiceServer` на тестовом порту, послать `dock`, получить
     `DOCKED` в ответ/состоянии;
  4) `--voice` деградирует, если порт занят/STT нет (не падает);
  5) keyboard-парсинг новых команд (`ecm`, `missile`, `fire`, `dock`,
     `repair`) не изменил старые команды.
- `T08_VERIFY.ps1`: файлы; нет float/unsafe/крейтов; fmt/check/clippy;
  `cargo test -p elite_app --test voice` (>=5); проверка `voice_bridge.py
  --dry-run` на фразах §2 печатает команды; регрессии T05/T06/T07.

## 5. DEVIATION

1. **T08-1.** Бой/ракеты/ECM/ремонт в игре ещё не реализованы: команды есть и
   проводятся через тот же `Game`, но действие — сообщение-заглушка.
2. **T08-2.** STT — оффлайн Vosk (ru small) в `_setup\voice`; точность зависит
   от модели, поэтому мост использует грамматику ограниченного набора фраз.
3. **T08-3.** Ключевые слова пишутся латиницей внутри Rust (`normalize_phrase`
   сравнивает ASCII), русские фразы — в мосте (Python, UTF-8).

## 6. Приёмка

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T08_VERIFY.ps1"
```

Итог: `T08 ACCEPT` и exit 0 только если все шаги 0.

## 7. REVISION 2: точный контракт реализации

Уточнение §1–§6 без изменений — фактический контракт приёмки T08.

**Архитектура.** Мост `voice_bridge.py` (Python/Vosk) -> TCP `127.0.0.1:47890` -> `elite_app --voice`.
В этом режиме stdin и TCP читаются параллельно (поток на источник + `std::sync::mpsc`).
При успешном bind EOF на stdin **не** завершает игру: выход только по `quit` (stdin или TCP),
сообщение ровно `voice: listening on 127.0.0.1:47890`. При занятом порте — `voice: unavailable`
и обычный stdin-цикл (там EOF завершает игру).

**API `crates/elite_app/src/voice.rs`.** `VOICE_PORT = 47890`; `VoiceServer::{bind, bind_on(port),
local_addr, serve(self, handler) -> !}`; `spawn_server(handler) -> Option<JoinHandle<()>>`;
`spawn_server_on(port, handler) -> Option<JoinHandle<()>>`; `normalize_phrase(&str) ->
Option<&'static str>` — только ASCII-фразы (ecm / ecm system / anti-missile[…]; missile /
launch missile / fire missile; fire / open fire / laser; dock / docking; hyperspace / jump /
hyperjump; repair; market / status / nav / chart / help / quit / exit / save / load). Кириллица ->
`None` (DEVIATION T08-3).

**`commands.rs`.** `Command::{Ecm, Missile, Fire, Dock, Repair}`; парсинг слов ecm / missile /
fire / dock / repair. `dock` вызывает `Game::dock()` и печатает ровно `DOCKED`; ecm / missile /
fire / repair — ровно `not available in this build` (DEVIATION T08-1).

**`game.rs`.** Флаг `docked`, методы `docked()` / `dock()`; `status_text` содержит `DOCKED`;
успешный jump сбрасывает флаг (DEVIATION T08-4: стыковка — только флаг, без станции).

**`main.rs`.** Режим `--voice`; неизвестная voice-строка -> `voice: unknown phrase "<строка>"`;
`--play/--demo/--scene/--flight/--help`/без аргументов не меняются.

**Мост `docs/tasks/voice_bridge.py`.** `--dry-run` читает фразы из stdin (UTF-8), печатает по
одной команде на строку, неизвестное -> `voice: unknown phrase "<исходная строка>"`; числа:
цифры 0..255 и слова ru ноль..десять, en zero..ten; live — Vosk ru small, модель по умолчанию
`_setup/voice/models/vosk-model-small-ru-0.22`, отправка команд по TCP, при недоступном TCP —
`voice: game not listening on <host>:<port>` и продолжение; T08-5: dry-run понимает ru+en,
live-распознавание — ru.

**Тесты `crates/elite_app/tests/voice.rs`** (>= 5): normalize_phrase; unknown; TCP dock ->
`DOCKED`; занятый порт; регрессия клавиатурных команд; флаг dock/jump.

**Приёмка.** `powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T08_VERIFY.ps1"`:
файлы, clean (нет float/unsafe/внешних deps), fmt/check/clippy/build, voice-тесты >= 5,
`voice_bridge.py --dry-run` — точное совпадение 21 строки, keyboard-smoke, voice-degrade
(занятый порт -> `voice: unavailable`), voice-smoke (TCP dock -> `DOCKED`), регрессии
T05/T06/T07; итог `T08 ACCEPT`, exit 0.
