# RELEASE_PLAN — путь проекта до релиза v1.0.0

Обновлено: 2026-12-13. Составлено после переноса проекта на новую машину.

## Текущее состояние

- Приняты задачи T01–T09-C (ядро, рынок, сохранение, вертикальный срез,
  имена/гиперпрыжок, геометрия/проекция, полёт, голос, станция, стыковка).
- `cargo test --workspace`: 168 тестов, 0 failed (сверено на новой машине
  2026-12-13 на обоих тулчейнах — GNU и MSVC, см. «Среда»).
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
| Аутентификация GitHub | SSH-ключ ed25519 `E:\Users\Darlock\.ssh\elite_github` (GCM в песочнице не работает) | public part — добавить в GitHub |
| Rust | rustup stable, rustc/cargo 1.99.1 | `E:\Users\Darlock\.rustup`, `E:\Users\Darlock\.cargo` |
| MSVC (основной тулчейн) | Visual Studio 2022 Community, VC tools 14.44 + Windows SDK 10.0.26100.0 | `E:\Program Files\Microsoft Visual Studio\2022\Community`, `E:\Program Files (x86)\Windows Kits\10` |
| GCC (запасной тулчейн) | winlibs GCC 16.2, цель `x86_64-pc-windows-gnu` | `E:\Users\Darlock\tools\mingw64` |
| Переменные | `RUSTUP_HOME`, `CARGO_HOME`, `GIT_CONFIG_GLOBAL=E:\Users\Darlock\.gitconfig`, `LIB`/`INCLUDE`/`PATH` (MSVC), `WindowsSdkDir`/`WindowsSDKVersion`/`UniversalCRTSdkDir` | user-scope, Windows |

Примечания:

- Цель сборки по умолчанию — `x86_64-pc-windows-msvc`. Полный SDK найден в
  `E:\Program Files (x86)\Windows Kits\10\Lib\10.0.26100.0` (версия
  10.0.28000.0 неполная — не использовать); `LIB`/`INCLUDE`/`PATH` заданы
  на эти пути (user-scope). `CARGO_BUILD_TARGET` снят. winlibs GCC оставлен
  запасным тулчейном (проверен, 168/168 зелёных).
- Устаревшие артефакты со старой машины в `target\debug` (сборка 05.12.2026,
  внутри зашиты пути `C:\Users\Darlock\...`) вызвали ложное падение теста
  `scene_flag_prints_the_front_report` — удалены, пересборка с нуля.
  При переносе проекта всегда делать `cargo clean`.
- Старые пути из HANDOVER (`C:\Users\Darlock\...`) заменены на
  `E:\Users\Darlock\...`; в скриптах приёмки пути захардкожены — проверять
  при прогоне.
- Скрипты приёмки писались под PowerShell 5.1; на новой машине доступен
  pwsh 7 — при прогоне учитывать разницу (`Get-Content -Encoding UTF8` и т.п.).

## Фазы до релиза

### Фаза 1 — Регрессия на новой машине (1 сессия)

- [x] `cargo test --workspace` — зелёный (2026-12-13; GNU и MSVC, 168/168).
- [x] `cargo fmt --check`, `cargo clippy --all-targets --all-features
      -- -D warnings` — exit 0 (GNU и MSVC).
- [x] Обновить `docs/STATUS.md` записью о новой среде.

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
- [ ] `cargo build --release` (цель `x86_64-pc-windows-msvc`); смоук-тест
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
| Устаревшие `target\`-артефакты со старой машины (зашитые пути) | `target\debug` удалён и пересобран; при переносе всегда `cargo clean` |
| Скрипты приёмки под PS 5.1 / старые пути | Прогон на pwsh 7 с правками путей; фиксировать в T10A |
| Голос (Vosk) вне репозитория | В релизе — опциональный модуль с инструкцией загрузки модели |
| Права: эталон без лицензии | Дистрибутив только из собственного кода; UNKNOWN зафиксирован |