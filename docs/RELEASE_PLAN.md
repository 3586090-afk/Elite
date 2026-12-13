# RELEASE_PLAN — путь проекта до релиза v1.0.0

Обновлено: 2026-12-13. Составлено после переноса проекта на новую машину.

## Текущее состояние

- Приняты задачи T01–T09-C (ядро, рынок, сохранение, вертикальный срез,
  имена/гиперпрыжок, геометрия/проекция, полёт, голос, станция, стыковка).
- `cargo test --workspace`: 168 тестов, 0 failed (сверено на новой машине
  2026-12-13, GNU-тулчейн — см. «Среда»).
- Интерфейс: консольный (`elite_app` CLI, демо-режимы, `--play`), голос через
  мост Vosk (T08, вне репозитория: `_setup\voice`).
- Открытые хвосты из HANDOVER §5:
  1. `DockError::NotInRange` — тихий `OutOfRange` не должен маскироваться
     под `NoStation`.
  2. Интеграция команд: `dock` → `Game::try_dock`, запрет jump/огня в
     `DOCKED`, команда `launch` (вылет со станции).

## Среда (новая машина, 2026-12-13)

| Инструмент | Версия | Расположение |
|---|---|---|
| Git | MinGit 2.56.1 | `E:\Users\Darlock\Desktop\Elit NEW\_setup\mingit` |
| Аутентификация GitHub | Git Credential Manager (браузерный вход) | в составе MinGit |
| Rust | rustup stable, rustc/cargo 1.99.1 | `E:\Users\Darlock\.rustup`, `E:\Users\Darlock\.cargo` |
| Линкер/цель сборки | winlibs GCC 16.2, цель `x86_64-pc-windows-gnu` | `E:\Users\Darlock\tools\mingw64` |
| Переменные | `RUSTUP_HOME`, `CARGO_HOME`, `CARGO_BUILD_TARGET=x86_64-pc-windows-gnu`, `GIT_CONFIG_GLOBAL=E:\Users\Darlock\.gitconfig` | user-scope, Windows |

Примечания:

- На новой машине НЕТ MSVC (Visual Studio / Windows SDK). Проект собирается
  целью `x86_64-pc-windows-gnu` (чистый std, внешних крейтов нет — для
  кода разница нулевая). Если для релиза понадобится MSVC-сборка — установить
  «Build Tools for Visual Studio 2022» + Windows SDK и снять
  `CARGO_BUILD_TARGET`.
- Старые пути из HANDOVER (`C:\Users\Darlock\...`) заменены на
  `E:\Users\Darlock\...`; в скриптах приёмки пути захардкожены — проверять
  при прогоне.
- Скрипты приёмки писались под PowerShell 5.1; на новой машине доступен
  pwsh 7 — при прогоне учитывать разницу (`Get-Content -Encoding UTF8` и т.п.).

## Фазы до релиза

### Фаза 1 — Регрессия на новой машине (1 сессия)

- [x] `cargo test --workspace` — зелёный (2026-12-13).
- [ ] `cargo fmt --check`, `cargo check --all-targets`,
      `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.
- [ ] Обновить `docs/STATUS.md` записью о новой среде (GNU-цель, пути).

### Фаза 2 — Закрыть хвосты (задача T10A, малая)

- [ ] `DockError::NotInRange` в `elite_core`/`elite_app` (не маскировать
      `OutOfRange` как `NoStation`).
- [ ] `commands::dock` вызывает `Game::try_dock`; в `DOCKED` запрещены
      jump и огонь; добавить команду `launch`.
- [ ] Тесты на новое поведение + скрипт приёмки `T10A_VERIFY.ps1`
      (только ASCII, по образцу T09B_VERIFY).

### Фаза 3 — T10: бой, ИИ, оборудование (ROADMAP P4)

- [ ] Спека `T10_combat.md` только из фактов эталона (лазеры, ракеты,
      энергобомба, ECM, боевой DORND, bounty, rank по TALLY).
- [ ] Реализация: `elite_core::combat`, ИИ пиратов (правила входа в бой,
      бегство), оборудование и апгрейды корабля в станции.
- [ ] Приёмка `T10_VERIFY.ps1` с независимой фикстурой (Python-модель).

### Фаза 4 — Звук и полировка (ROADMAP P5)

- [ ] Звуки — только собственные заменители с явной пометкой
      (оригинальные ассеты не распространяются, RIGHTS_AND_ASSETS.md).
- [ ] UI: радар, компас, дальняя/ближняя карты, экран статуса.
- [ ] Обработка ошибок, лимиты сохранений, мелкая полировка CLI.

### Фаза 5 — Упаковка релиза v1.0.0

- [ ] `version = "1.0.0"` в workspace Cargo.toml.
- [ ] README: управление, сборка, запуск, Known issues, скриншоты демо-режимов.
- [ ] `cargo build --release --target x86_64-pc-windows-gnu`; смоук-тест
      `elite_app.exe --play` на чистой машине.
- [ ] Юридическая сверка: в дистрибутиве нет материалов эталона
      (RIGHTS_AND_ASSETS.md, статус UNKNOWN зафиксирован — не «всё разрешено»).
- [ ] GitHub Actions CI (fmt + clippy + test на push) — опционально, но
      желательно до тега.
- [ ] Тег `v1.0.0` + GitHub Release с бинарником и changelog.

## Критерии готовности релиза

1. `cargo test --workspace`, `fmt --check`, `clippy -D warnings` — зелёные.
2. Играбельный срез: старт на Lave → рынок (buy/sell) → прыжок с топливом →
   стыковка → бой → сохранение/загрузка.
3. Release-сборка запускается на чистой Windows 10+ (x64).
4. GitHub Release: бинарник, README-управление, changelog, tag `v1.0.0`.

## Риски

| Риск | Митигация |
|---|---|
| GNU-вместо-MSVC: бинарник тянет runtime mingw (ucrt) | На Win10+ ucrt встроен; при необходимости — MSVC-сборка позже |
| Скрипты приёмки под PS 5.1 / старые пути | Прогон на pwsh 7 с правками путей; фиксировать в T10A |
| Голос (Vosk) вне репозитория | В релизе — опциональный модуль с инструкцией загрузки модели |
| Права: эталон без лицензии | Дистрибутив только из собственного кода; UNKNOWN зафиксирован |