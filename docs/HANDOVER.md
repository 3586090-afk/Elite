# HANDOVER — состояние проекта и как работать главному оркестратору

**Дата:** 29.11.2026, ~23:25 MSK. Составлено предыдущим лидом при передаче.
Репозиторий: `C:\Users\Darlock\Desktop\Elit NEW\elite-rust` (git, ветка `main`).
Эталон (read-only): `C:\Users\Darlock\Desktop\Elit NEW\elite-source-code-library-main`.

---

## 1. Где мы находимся

### Принятые задачи (ACCEPT, зелёные приёмки)

| Задача | Что | Приёмка | Коммит |
|---|---|---|---|
| T01–T07 | ядро, рынок, save, срез, имена/ghy, геометрия/проекция, полёт | соответствующие `T0X_VERIFY.ps1` | история в git |
| T08 | голос: Vosk → TCP 47890 → `elite_app --voice` | `T08_VERIFY.ps1` 15/15 exit 0 | `798c055` |
| T09-A | станция Coriolis: blueprint 16/28/14, `project_shape`, `--station` | `T09_VERIFY.ps1` 15/15 exit 0 | `a7081e6` |
| T09-B | ядро стыковки (`docking.rs`), `--dock`, `Game::try_dock` | **T09B ACCEPT** — `T09B_VERIFY.ps1` **12/12 exit 0**, лог `target\tmp\t09b_run2.txt` | `1d258c2` |
| T09-C | прогонщик сценариев через API игры, `--dock-test`, интеграционные тесты | **T09B_VERIFY** 12/12 exit 0 (шаг `dock-test` ACCEPT); `cargo test --workspace` — **168 тестов, 0 failed** | этот коммит |

`cargo test --workspace` на момент передачи: **168 passed, 0 failed**
(17 `docking_math`, 6 юнит-тестов модуля `docking`, 3 `dock_demo`, 7 `dock_integration`).
`cargo fmt --check`, `cargo check --all-targets`, `cargo clippy --all-targets --all-features -- -D warnings` — exit 0.

### Что именно сделано в T09-B/C (коммиты `1d258c2` + текущий)

- `crates/elite_core/src/docking.rs` — чистые проверки стыковки:
  `StationApproach { position:[i32;3], hostile:bool }`,
  `DockRefusal {OutOfRange,Hostile,NoseAngle,Heading,Cone,SlotAngle}`,
  `DockOutcome {Docked, MinorDamage{damage:u8,delta_after:u8}, Death}`,
  `DockReport {refusal:Option<DockRefusal>, outcome:Option<DockOutcome>}`,
  `check_docking(&StationApproach,&Orientation,delta:u8)->DockReport`,
  хелперы `signed_mag_hi/abs_hi/unit_vector_96`; константы 214/89/80/5/5/1.
  Гейт близости: по каждой оси `|Δ|<256` и `|Δ|&0x80==0`, провал — тихий `OutOfRange`/`None`.
  Пороги: nosev_z_hi (sign-magnitude) ≥214, XX15+2 (курс) ≥0, конус ≥89, |roofv_x_hi| ≥80;
  провал → `delta<5 ? MinorDamage{5,1} : Death`.
- `crates/elite_core/tests/docking_math.rs` — 17 тестов (границы 214/213, 89/88, 80/79, гейт 127/128/256, порядок проверок).
- `crates/elite_app/src/dock_demo.rs` + `main.rs --dock` — 11 сценариев + `STATUS: t09b-dock-ok` (12 строк).
- `crates/elite_app/tests/dock_demo.rs` — 3 теста.
- `crates/elite_app/src/game.rs` — `station_approach: Option<StationApproach>`,
  `station_approach()/set_station_approach()/try_dock(&Orientation,delta)->Result<DockOutcome,DockError>`,
  `DockError::NoStation` (Display/Error). `Docked` ставит существующий флаг `docked`; урон/смерть — нет.
  ВАЖНО: тихий `OutOfRange` (outcome None) сейчас тоже маппится в `Err(NoStation)` — решение лида, при необходимости добавить `NotInRange`.
- `docs/tasks/T09B_docking.md` (472 строки, REVISION 1, приведена к фактическому API)
  и `docs/tasks/T09B_VERIFY.ps1` (12 шагов; шаг `dock-test` проверяет вывод T09-C).
- **T09-C:** модуль `crates/elite_app/src/dock_test.rs` (только `std`, целые
  значения, три функции строк + `STATUS_LINE`), режим `main.rs --dock-test`
  (`aimed:`/`no-station:`/`hostile:`, 10 теговых строк + `STATUS: t09c-dock-ok` =
  11 строк) и тесты `crates/elite_app/tests/dock_integration.rs` (7 шт.). Слово
  `unsafe` в doc-комментариях новых файлов не используется — иначе `app-clean`
  приёмки T04 падает ложно.

### Что НЕ сделано (открытые задачи, по приоритету)

1. ~~**Добить приёмку T09-B.**~~ **ЗАКРЫТО:** чистый прогон `T09B_VERIFY.ps1` —
   **12/12 exit 0, `T09B ACCEPT`** (лог `target\tmp\t09b_run2.txt`). Причина прошлых
   падений: параллельный cargo и слово `unsafe` в doc-комментариях (ложное
   срабатывание `app-clean`). Запускать приёмку только без параллельных cargo.
2. ~~**T09-C остаток.**~~ **ЗАКРЫТО:** реализовано и проверено (см. выше, 7 тестов).
3. ~~**Доки.**~~ **ЗАКРЫТО:** `docs/STATUS.md`, `docs/ORCHESTRATION.md`, `README.md`
   и этот файл обновлены под T09-B/T09-C.
4. **После T09-C:** перевести команды на реальную стыковку (`commands::dock` → `Game::try_dock`), запрет jump/огня в `DOCKED`, вылет (`launch`), затем T10 (бой по `docs/ROADMAP.md`).

---

## 2. Инфраструктура агентов (ГЛАВНОЕ)

### Провайдеры (в `C:\Users\Darlock\.dsh\profiles\desktop\cordis.patch.yml`)

| Провайдер | Модель | Endpoint | Контекст | Характер | Как использовать |
|---|---|---|---|---|---|
| `strata` | `unsloth-ud-q4_k_xl` | `http://192.168.0.124:47832/v1` | ~250 000 | **медленный**, но большой контекст | только задачи с большим чтением и **коротким выводом** (обзор, ревью, ответы на 3–5 вопросов). Длинную генерацию (файлы >100 строк) не давать — деградирует в повторы «а а а» |
| `unsloth` | `unsloth/Qwen3-Coder-30B-A3B-Instruct-GGUF` | `http://192.168.0.100:8888/v1` | ~55 000 | **быстрый**, малый контекст | только микро-задачи: 1 файл ≤~120 строк, 1–2 чтения. На каждую следующую задачу — **новый агент (reload)** |

Ключи — в `C:\Users\Darlock\.dsh\.credentials.yaml` (`STRATA_API_KEY`, `UNSLOTH_API_KEY`), DSH подставляет их сам.

### Как спавнить

```
subagent(provider="unsloth", model="unsloth/Qwen3-Coder-30B-A3B-Instruct-GGUF", name="...", description="...", prompt="...")
subagent(provider="strata",  model="unsloth-ud-q4_k_xl", name="...", ...)
```
Или `send_message(agent="qwen-t08"|"coder-t08", ...)` для продолжения существующих.
Имена: `qwen-t08` = strata, `coder-t08` = unsloth; остальные — одноразовые микро-агенты.

### Контекст: как контролировать (важно!)

- **Тул для чтения контекста агента не exposed.** В Host есть сервисы `tokenMeter`
  (`contextPressure(session)`, `measure(session)`) и `compaction` (`compactNow(agent)`),
  но они **не вызываются** из агентских Tool'ов (только через внутренний Host/плагин).
- Практический контроль:
  1. **unsloth всегда reload:** после завершения микро-задачи следующий шаг делает
     **новый** `subagent`. Не переиспользовать один и тот же агент больше 1–2 задач.
  2. Признак исчерпания: сообщение `ran out of room`, обрыв ответа, повторяющиеся
     «а а а», «Я вижу…» без действий. Это сигнал немедленного reload.
  3. **strata:** держать 1 агент и давать ему новые короткие задачи через
     `send_message`; если он «завис» >10 минут без файла — писать пользователю
     и переключать задачу на unsloth-микроагентов.
- **Правило 10 минут:** если задача не двигается 10 минут — остановиться и сообщить
  пользователю (он сам просил), не ждать молча.

### Протокол контекста (обязательное требование заказчика)

Главная ошибка прошлого лида: агент доводился до `ran out of room`, и только потом
делался reload — это бесполезно, работа теряется. Правильно так:

1. **Давать указания ДО исчерпания контекста** и заранее нарезать задачу так, чтобы
   она укладывалась примерно в 60–70% контекста агента (unsloth 55k: 1 файл/≤120 строк;
   strata 250k: большое чтение + короткий вывод).
2. В **каждый** промпт агенту включать standing-инструкцию:
   - работай **чекпоинтами**: после каждого шага (создал файл / прошёл тест) сразу
     сохраняй файлы на диск и дописывай `docs/tasks/.progress-<agent>.md`:
     что сделано, что проверено (реальные команды и exit-коды), точные пути,
     что осталось и какой следующий шаг;
   - **при приближении к порогу контекста (~80–90%)** — «пережимать» контекст:
     прекратить чтение нового, свести состояние в progress-файл; если DSH сам
     запускает auto-compaction (`compaction.compactIfNeeded`) — это сигнал сделать
     чекпоинт немедленно;
   - **при ~99% контекста** — не обрываться: дописать progress-файл, убедиться, что
     все изменения сохранены на диске, написать `READY_FOR_RELOAD` и краткий отчёт;
   - **reload — только своей модели на своём провайдере** (strata→strata,
     unsloth→unsloth), движок не менять. Продолжатель получает progress-файл и
     продолжает с зафиксированного шага, а не начинает заново.
3. Оркестратор выдаёт следующую задачу **заранее** — не ждёт, когда агент умрёт.
   Признаки приближения: длинные чтения, много шагов, повторы, «Я вижу…» без действий,
   обрыв ответа. При сомнении — чекпоинт и плановый reload.
4. **Тул для чтения контекста не нужен.** Достаточно в КАЖДОМ промпте субагенту сразу
   писать требование: самому следить за своим контекстом и ставить лида в известность:
   - при **~80–90%** — короткое сообщение лиду «контекст ~N%, приближаюсь», сжать
     состояние в progress-файл и прекратить лишнее чтение;
   - при **~99%** — сохранить все файлы/изменения на диск, дописать progress-файл,
     отправить лиду `READY_FOR_RELOAD` с точным следующим шагом;
   - после этого reload делает **лид**: спавнит продолжателя на том же провайдере/модели
     (strata→strata, unsloth→unsloth) и передаёт ему progress-файл. Движок не меняется.
   Управление — за лидом; от агента нужны только своевременные уведомления и чекпоинты.
5. Progress-файлы `docs/tasks/.progress-*.md` — не коммитить (временные), но не удалять
   до передачи задачи следующему агенту. После успешного завершения задачи — удалить.

### Как распределять работу (проверено на T08/T09)

- **strata** — чтение эталона, ревью, сверки, короткие отчёты (3–5 строк), вопросы по коду.
- **unsloth** — один файл за агента: создать модуль, добавить тесты, точечный edit,
  демо-режим, acceptance-скрипт. Промпт ≤ ~40 строк, без «прочитай 5 больших файлов».
- Нельзя давать двум агентам одни и те же файлы одновременно; write-scope дробить.
- Нельзя запускать `cargo test`/`*_VERIFY.ps1` параллельно с другим cargo/агентом —
  были ложные падения регрессий. Приёмку запускать **лид** и **один раз**, без параллельных агентов.

### Модель работы лида

1. Спека/контракт (кто-то из агентов или лид текстом в промпте) → фикстура независимой
   Python-моделью (парсит asm, не Rust) → реализация микро-агентами → лид **сам**
   читает файлы и запускает `cargo fmt/check/clippy/test` → acceptance-скрипт (агент)
   → лид запускает приёмку → доки (агент) → git commit (лид).
2. **Ожидаемые значения — только из эталона/фикстуры**, не из кода под тестом.
3. **Никогда не верить отчёту агента** на слово: он врёт/путает (пример: агент
   утверждал, что `Vertex 12` не совпадает с asm — на деле совпадала; агент путал
   `vertex 12` и `13`).
4. Проверять **смысл**, а не только exit code: сверять строки вывода, сцены,
   первые/последние строки дампов.

### Известные дефекты моделей

- **Порча токенов:** в файлах появляются замены символов (`пусĸ` вместо `пуск`,
  `QL` вместо `четыре`, `if __name__ == warm:`). После каждой записи агентом —
  читать файл и/или прогонять `cargo`/dry-run; при порче — новый агент с точечным edit.
- **Обрезка/мусор в конце файла:** длинные PS-скрипты (>~180 строк) и большие файлы
  могут прийти с мусором (`Wait752399…`). Скрипты писать частями или короткими шагами.
- **strata-режим «а а а»:** длинная генерация срывается. Только короткие ответы.
- `coder-t08` после большого контекста начинает галлюцинировать (например, «нет
  доступа к asm»). Для проверок использовать свежий strata-агент или лида.

---

## 3. Среда и грабли

- PowerShell только **5.1**: `powershell -NoProfile -ExecutionPolicy Bypass -File ...`; `pwsh` НЕТ.
- `Start-Process -PassThru`: `.ExitCode` читается только после `$proc.EnableRaisingEvents=$true`;
  если процесс успел выйти — `.ExitCode = $null`, нужен fallback через `& $exe @args; $LASTEXITCODE`
  (так сделано в `T08/T09/T09B_VERIFY.ps1`).
- `%TEMP%` в песочнице DSH недоступен — временные файлы только `target\tmp`.
- Файлы — UTF-8; PS 5.1 читает BOM-less как ANSI (для кириллицы — `Get-Content -Encoding UTF8`).
  В acceptance-скриптах — **только ASCII**.
- `python` = 3.13; venv моста голоса: `_setup\voice\venv\Scripts\python.exe`; модель Vosk:
  `_setup\voice\models\vosk-model-small-ru-0.22`.
- git: `C:\Users\Darlock\Desktop\Elit NEW\_setup\mingit\cmd\git.exe` (в PATH также `D:\Git\cmd\git.exe`).
  Предупреждения `LF will be replaced by CRLF` — норма.
- cargo 1.99.1; проект — только std, без `f32/f64`, `unsafe`, внешних крейтов в `crates/`.

---

## 4. Карта репозитория (актуальное)

```
crates/elite_core/src/         universe, math, rng, market, commander, save, ships, flight,
                               station (Coriolis), docking (T09-B)
crates/elite_core/tests/       numeric/market/commander/names/ship/flight/station/docking fixtures
crates/elite_app/src/          game, commands, nav, render, report, demo, flight_demo,
                               voice (T08), dock_demo (T09-B)
crates/elite_app/tests/        start/market, nav, trading, save, scenes, demo, flight, voice, dock_demo
docs/tasks/                    T01…T08 спеки и *_VERIFY.ps1, T09_station.md, T09_VERIFY.ps1,
                               T09B_docking.md, T09B_VERIFY.ps1, T09B_docking_research.md,
                               T08_voice.md (REV 2), voice_bridge.py, T08_phrases.txt,
                               T09_gen_station.py, T06/T07 генераторы
docs/                          STATUS.md, ORCHESTRATION.md, ROADMAP.md, TESTING.md, …
```

### Команды проверки

```powershell
cd "C:\Users\Darlock\Desktop\Elit NEW\elite-rust"
cargo fmt --check
cargo check --all-targets
cargo test --workspace
cargo clippy --all-targets --all-features -- -D warnings
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T09B_VERIFY.ps1"
powershell -NoProfile -ExecutionPolicy Bypass -File "docs\tasks\T09_VERIFY.ps1"
```

---

## 5. Что сделать следующему (чек-лист)

1. **T09-B/C ПРИНЯТЫ:** прогон `T09B_VERIFY.ps1` — **12/12 exit 0, `T09B ACCEPT`**
   (лог `target\tmp\t09b_run2.txt`; регрессии T05–T09A все ACCEPT). Причина прошлых
   падений: параллельный cargo и ложное срабатывание `app-clean` на слово `unsafe`
   в doc-комментариях. Приёмку запускать только без параллельных агентов/cargo.
2. **Готово по T09-C:** модуль `crates/elite_app/src/dock_test.rs`, режим
   `elite_app --dock-test` (блоки aimed/no-station/hostile, 10 теговых строк +
   `STATUS: t09c-dock-ok`), тесты `crates/elite_app/tests/dock_integration.rs`
   (7 шт.), обновлённый `T09B_VERIFY.ps1`, записи в `docs/STATUS.md`.
3. Следующий этап: интеграция команд (`dock` через `Game::try_dock`, запрет jump и
   огня в `DOCKED`, добавление `launch`), затем T10 — бой/ИИ/оборудование по
   `docs/ROADMAP.md`.
4. Отдельная задача (см. §6): `Game::try_dock` сейчас возвращает `Err(NoStation)` на
   тихий отказ вне зоны; добавить `DockError::NotInRange`, чтобы `OutOfRange` не
   маскировался отсутствием станции.
5. Всегда: агенты не простаивают (минимум 2 с задачами), микро-задачи для unsloth,
   короткие чтения для strata, лид проверяет лично, коммиты после зелёной проверки;
   ответы пользователю — на русском.

---

## 6. Открытые вопросы/риски

- `strata` может «стоять» с длинной задачей — не давать ему писать большие файлы;
  его сильная сторона — большой контекст для чтения/сверки.
- Нет тула измерения контекста; признак исчерпания — `ran out of room` и деградация
  (повторы). Но ждать исчерпания НЕЛЬЗЯ: чекпоинты и reload своей модели на своём
  провайдере — заранее, по протоколу из §2.1 (80–90% — сжать, 99% — сохранить и reload).
- `T09B_VERIFY` может быть медленным (вложенные регрессии T05..T09 ~15–25 мин);
  запускать только без параллельных cargo/агентов.
- В `Game::try_dock` тихий `OutOfRange` сейчас = `Err(NoStation)`; при развитии
  добавить отдельный `DockError::NotInRange` (или вернуть `DockReport`).
- Acceptance-скрипты содержат защиту от `$null` ExitCode; не упрощать.