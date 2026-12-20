//! Разбор и исполнение консольных команд вертикального среза.
//!
//! Разбор и переходы вынесены из `main.rs`, чтобы их можно было проверять
//! тестами без stdin: [`parse`] разбирает строку, [`execute`] меняет [`Game`]
//! и возвращает готовый текст для печати.

use std::fmt;
use std::path::PathBuf;

use elite_core::docking::DockOutcome;
use elite_core::market::{transaction_total, TradeError, ITEMS, ITEM_COUNT};

use crate::game::{credits_text, system_label, Game};
use crate::nav::light_years_text;

/// Разобранная команда.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Экран статуса.
    Status,
    /// Приборная панель (T11).
    Instruments,
    /// Экран рынка.
    Market,
    /// Список достижимых систем.
    Nav,
    /// Покупка: номер товара и количество.
    Buy { item: usize, qty: u8 },
    /// Продажа всего запаса товара.
    Sell { item: usize },
    /// Прыжок в систему с указанным номером.
    Jump { system: u8 },
    /// Сохранение в файл своего формата.
    Save { path: PathBuf },
    /// Загрузка из файла своего формата.
    Load { path: PathBuf },
    /// ECM (заглушка T08).
    Ecm,
    /// Пуск ракеты (заглушка T08).
    Missile,
    /// Лазер (заглушка T08).
    Fire,
    /// Стыковка со станцией (T09-B/T10-A).
    Dock,
    /// Вылет со станции.
    Launch,
    /// Ремонт (T10-A).
    Repair,
    /// Купить оборудование по биту 0..5 (T10-B).
    Equip { bit: u8 },
    /// Один тик боя: ИИ и перезарядка (T10-B).
    Tick,
    /// Справка.
    Help,
    /// Выход.
    Quit,
}

/// Ошибка разбора строки команды.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandError {
    /// Строка пустая или состоит из пробелов.
    Empty,
    /// Неизвестное слово команды.
    Unknown(String),
    /// Не хватает аргумента.
    MissingArgument {
        command: &'static str,
        argument: &'static str,
    },
    /// Аргумент не число.
    BadNumber {
        argument: &'static str,
        value: String,
    },
    /// Номер товара вне 0..16.
    ItemOutOfRange(u16),
    /// Количество товара равно нулю.
    QuantityZero,
    /// Номер системы вне 0..255.
    SystemOutOfRange(u16),
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "пустая команда; help — список команд"),
            Self::Unknown(name) => write!(f, "неизвестная команда: {name}; help — список команд"),
            Self::MissingArgument { command, argument } => {
                write!(f, "у команды {command} нет аргумента «{argument}»")
            }
            Self::BadNumber { argument, value } => {
                write!(
                    f,
                    "аргумент «{argument}» должен быть числом, получено «{value}»"
                )
            }
            Self::ItemOutOfRange(item) => {
                write!(f, "номер товара {item} вне диапазона 0..{}", ITEM_COUNT - 1)
            }
            Self::QuantityZero => write!(f, "количество должно быть больше нуля"),
            Self::SystemOutOfRange(system) => {
                write!(f, "номер системы {system} вне диапазона 0..255")
            }
        }
    }
}

impl std::error::Error for CommandError {}

/// Результат исполнения команды.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandOutcome {
    /// Текст для печати.
    pub text: String,
    /// Нужно ли завершить цикл (команда `quit`).
    pub quit: bool,
}

impl CommandOutcome {
    fn print(text: String) -> Self {
        Self { text, quit: false }
    }

    fn quit(text: String) -> Self {
        Self { text, quit: true }
    }
}

/// Разобрать строку команды. Регистр команды не важен, аргументы — числа.
pub fn parse(line: &str) -> Result<Command, CommandError> {
    let mut words = line.split_whitespace();
    let Some(name) = words.next() else {
        return Err(CommandError::Empty);
    };

    match name.to_ascii_lowercase().as_str() {
        "status" | "st" | "s" => Ok(Command::Status),
        "instruments" | "inst" | "i" => Ok(Command::Instruments),
        "market" | "mk" | "m" => Ok(Command::Market),
        "nav" | "chart" | "list" | "n" => Ok(Command::Nav),
        "help" | "h" | "?" => Ok(Command::Help),
        "quit" | "exit" | "q" => Ok(Command::Quit),
        "buy" | "b" => {
            let item = parse_item(words.next())?;
            let qty = parse_quantity(words.next())?;
            Ok(Command::Buy { item, qty })
        }
        "sell" | "sellall" => {
            let item = parse_item(words.next())?;
            Ok(Command::Sell { item })
        }
        "jump" | "j" => {
            let system = parse_system(words.next())?;
            Ok(Command::Jump { system })
        }
        "save" => Ok(Command::Save {
            path: parse_path(words)?,
        }),
        "load" => Ok(Command::Load {
            path: parse_path(words)?,
        }),
        "ecm" => Ok(Command::Ecm),
        "missile" => Ok(Command::Missile),
        "fire" => Ok(Command::Fire),
        "dock" => Ok(Command::Dock),
        "launch" => Ok(Command::Launch),
        "repair" => Ok(Command::Repair),
        "tick" => Ok(Command::Tick),
        "equip" => Ok(Command::Equip {
            bit: parse_bit(words.next())?,
        }),
        other => Err(CommandError::Unknown(other.to_string())),
    }
}

fn parse_bit(value: Option<&str>) -> Result<u8, CommandError> {
    let value = value.ok_or(CommandError::MissingArgument {
        command: "equip",
        argument: "бит",
    })?;
    let number: u16 = value.parse().map_err(|_| CommandError::BadNumber {
        argument: "бит",
        value: value.to_string(),
    })?;
    if number > u16::from(u8::MAX) {
        return Err(CommandError::BadNumber {
            argument: "бит",
            value: value.to_string(),
        });
    }
    Ok(number as u8)
}

fn parse_item(value: Option<&str>) -> Result<usize, CommandError> {
    let value = value.ok_or(CommandError::MissingArgument {
        command: "buy/sell",
        argument: "товар",
    })?;
    let number: u16 = value.parse().map_err(|_| CommandError::BadNumber {
        argument: "товар",
        value: value.to_string(),
    })?;
    if usize::from(number) >= ITEM_COUNT {
        return Err(CommandError::ItemOutOfRange(number));
    }
    Ok(usize::from(number))
}

fn parse_quantity(value: Option<&str>) -> Result<u8, CommandError> {
    let value = value.ok_or(CommandError::MissingArgument {
        command: "buy",
        argument: "количество",
    })?;
    let quantity: u8 = value.parse().map_err(|_| CommandError::BadNumber {
        argument: "количество",
        value: value.to_string(),
    })?;
    if quantity == 0 {
        return Err(CommandError::QuantityZero);
    }
    Ok(quantity)
}

fn parse_system(value: Option<&str>) -> Result<u8, CommandError> {
    let value = value.ok_or(CommandError::MissingArgument {
        command: "jump",
        argument: "система",
    })?;
    let number: u16 = value.parse().map_err(|_| CommandError::BadNumber {
        argument: "система",
        value: value.to_string(),
    })?;
    if number > u16::from(u8::MAX) {
        return Err(CommandError::SystemOutOfRange(number));
    }
    Ok(number as u8)
}

/// Путь может содержать пробелы, поэтому склеиваем остаток строки.
fn parse_path<'a, I: Iterator<Item = &'a str>>(words: I) -> Result<PathBuf, CommandError> {
    let parts: Vec<&str> = words.collect();
    if parts.is_empty() {
        return Err(CommandError::MissingArgument {
            command: "save/load",
            argument: "файл",
        });
    }
    Ok(PathBuf::from(parts.join(" ")))
}

/// Выполнить команду над игрой и вернуть текст результата.
pub fn execute(game: &mut Game, command: &Command) -> CommandOutcome {
    match command {
        Command::Status => CommandOutcome::print(game.status_text()),
        Command::Instruments => CommandOutcome::print(game.instruments_text()),
        Command::Market => CommandOutcome::print(game.market_text()),
        Command::Nav => CommandOutcome::print(game.navigation_text()),
        Command::Help => CommandOutcome::print(help_text()),
        Command::Quit => CommandOutcome::quit(format!("До свидания, {}.", game.commander().name)),
        Command::Buy { item, qty } => buy(game, *item, *qty),
        Command::Sell { item } => sell(game, *item),
        Command::Jump { system } => jump(game, *system),
        Command::Save { path } => match game.save_to_path(path) {
            Ok(bytes) => CommandOutcome::print(format!(
                "Сохранено в {} ({} байт, система {}).",
                path.display(),
                bytes,
                game.current_system_number()
            )),
            Err(error) => CommandOutcome::print(format!("Ошибка сохранения: {error}")),
        },
        Command::Load { path } => match Game::load_from_path(path) {
            Ok(loaded) => {
                let system = loaded.current_system_number();
                *game = loaded;
                CommandOutcome::print(format!(
                    "Загружено из {} (система {}, наличные {} Cr).",
                    path.display(),
                    system,
                    credits_text(game.commander().cash_tenths)
                ))
            }
            Err(error) => CommandOutcome::print(format!("Ошибка загрузки: {error}")),
        },
        Command::Dock => {
            let orientation = *game.orientation();
            match game.try_dock(&orientation, game.dock_delta()) {
                Ok(DockOutcome::Docked) => CommandOutcome::print("DOCKED".to_string()),
                Ok(DockOutcome::MinorDamage {
                    damage,
                    delta_after,
                }) => CommandOutcome::print(format!(
                    "Стыковка неудачна: малый урон {damage}, DELTA -> {delta_after}."
                )),
                Ok(DockOutcome::Death) => {
                    CommandOutcome::print("Стыковка неудачна: корабль разрушен.".to_string())
                }
                Err(error) => CommandOutcome::print(format!("Стыковка невозможна: {error}.")),
            }
        }
        Command::Launch => {
            if game.launch() {
                CommandOutcome::print("Вылет со станции: свободный полёт.".to_string())
            } else {
                CommandOutcome::print("Не пристыкован: вылет невозможен.".to_string())
            }
        }
        Command::Fire if game.docked() => {
            CommandOutcome::print("DOCKED: огонь запрещён.".to_string())
        }
        Command::Fire => match game.fire() {
            Ok(report) => CommandOutcome::print(format!(
                "Выстрел: урон {}, энергия {}. Попадание: {:?}.",
                report.damage, report.energy_after, report.hit
            )),
            Err(elite_core::combat::FireError::NoLaser) => {
                CommandOutcome::print("Передний лазер не установлен.".to_string())
            }
            Err(elite_core::combat::FireError::NoEnergy { energy, needed }) => {
                CommandOutcome::print(format!("Недостаточно энергии: {energy} < {needed}."))
            }
            Err(elite_core::combat::FireError::Destroyed) => {
                CommandOutcome::print("Корабль разрушен.".to_string())
            }
        },
        Command::Missile => match game.launch_missile() {
            Ok(hit) => CommandOutcome::print(format!(
                "Ракета: ракеты {}, результат {:?}.",
                game.commander().missiles,
                hit
            )),
            Err(crate::game::MissileError::NoMissiles) => {
                CommandOutcome::print("Ракет не осталось.".to_string())
            }
        },
        Command::Ecm => match game.activate_ecm() {
            Ok(()) => CommandOutcome::print("ECM включён.".to_string()),
            Err(elite_core::combat::EcmError::NoEquipment) => {
                CommandOutcome::print("ECM не установлен.".to_string())
            }
            Err(elite_core::combat::EcmError::NoEnergy { energy, needed }) => {
                CommandOutcome::print(format!("Недостаточно энергии: {energy} < {needed}."))
            }
            Err(elite_core::combat::EcmError::Destroyed) => {
                CommandOutcome::print("Корабль разрушен.".to_string())
            }
        },
        Command::Equip { bit } => match game.buy_equipment(*bit) {
            Ok(()) => CommandOutcome::print(format!(
                "Оборудование {bit} установлено ({} Cr).",
                game.commander().cash_tenths
            )),
            Err(crate::game::EquipmentError::UnknownBit(b)) => {
                CommandOutcome::print(format!("Неизвестный бит оборудования {b}."))
            }
            Err(crate::game::EquipmentError::AlreadyInstalled) => {
                CommandOutcome::print("Оборудование уже установлено.".to_string())
            }
            Err(crate::game::EquipmentError::NoCash { needed, cash }) => {
                CommandOutcome::print(format!("Нужно {needed} десятых, в наличии {cash}."))
            }
        },
        Command::Tick => {
            let action = game.tick_combat();
            CommandOutcome::print(format!("Тик боя: действие ИИ {:?}.", action))
        }
        Command::Repair => {
            if game.repair() {
                CommandOutcome::print(
                    "Ремонт выполнен: энергия, щиты и корпус восстановлены.".to_string(),
                )
            } else {
                CommandOutcome::print("Ремонт возможен только в DOCKED.".to_string())
            }
        }
    }
}

/// Текст справки по командам.
#[must_use]
pub fn help_text() -> String {
    "\
Команды:
  status              состояние командира и текущей системы
  instruments         приборная панель: энергия, щиты, корпус, противник
  market              рынок: цена, наличие, запас в трюме
  nav                 системы, достижимые на остатке топлива
  buy <товар> <кол>   купить товар (номер из market)
  sell <товар>        продать весь запас товара
  jump <система>      прыжок в систему (номер из nav)
  save <файл>         сохранить в свой формат ELRS
  load <файл>         загрузить сохранение
  ecm                 ECM (заглушка T08)
  missile             пуск ракеты (заглушка T08)
  fire                лазер (заглушка T08)
  dock                стыковка через проверки ISDK (DOCKED)
  launch              вылет со станции
  repair              ремонт (заглушка T08)
  help                эта справка
  quit                выход"
        .to_string()
}

fn buy(game: &mut Game, item: usize, qty: u8) -> CommandOutcome {
    if item >= ITEM_COUNT {
        return CommandOutcome::print(format!(
            "Отказ: номер товара {item} вне диапазона 0..{}.",
            ITEM_COUNT - 1
        ));
    }

    let name = ITEMS[item].name;
    let unit = ITEMS[item].unit.label();
    let stock = game.market().availability(item);
    let price_byte = game.market().price_byte(item);
    let total = transaction_total(qty, price_byte);
    let capacity = game.commander().cargo.capacity();

    match game.buy(item, qty) {
        Ok(paid) => CommandOutcome::print(format!(
            "Куплено {qty} {unit} {name} за {} Cr. Наличие {stock} -> {}, трюм {}/{} т.",
            credits_text(u32::from(paid)),
            game.market().availability(item),
            game.commander().cargo.total_tonnes(),
            capacity,
        )),
        Err(TradeError::NoStock) => {
            CommandOutcome::print(format!("Отказ: на складе только {stock} {unit} {name}."))
        }
        Err(TradeError::NoSpace) => CommandOutcome::print(format!(
            "Отказ: нет места в трюме ({}/{} т).",
            game.commander().cargo.total_tonnes(),
            capacity
        )),
        Err(TradeError::NoCash) => CommandOutcome::print(format!(
            "Отказ: нужно {} Cr, в наличии {} Cr.",
            credits_text(u32::from(total)),
            credits_text(game.commander().cash_tenths)
        )),
        Err(TradeError::NoCargo) => {
            CommandOutcome::print("Отказ: этого товара нет в трюме.".to_string())
        }
        Err(TradeError::InvalidItem) => CommandOutcome::print(format!(
            "Отказ: номер товара {item} вне диапазона 0..{}.",
            ITEM_COUNT - 1
        )),
    }
}

fn sell(game: &mut Game, item: usize) -> CommandOutcome {
    if item >= ITEM_COUNT {
        return CommandOutcome::print(format!(
            "Отказ: номер товара {item} вне диапазона 0..{}.",
            ITEM_COUNT - 1
        ));
    }

    let name = ITEMS[item].name;
    let unit = ITEMS[item].unit.label();
    let amount = game.commander().cargo.amount(item);

    match game.sell(item) {
        // Кассетный TT210 не возвращает проданное в AVL.
        Ok(earned) => CommandOutcome::print(format!(
            "Продано {amount} {unit} {name} за {} Cr. Наличие на рынке не восстановлено (TT210).",
            credits_text(u32::from(earned))
        )),
        Err(TradeError::NoCargo) => {
            CommandOutcome::print("Отказ: этого товара нет в трюме.".to_string())
        }
        Err(TradeError::NoStock) | Err(TradeError::NoSpace) | Err(TradeError::NoCash) => {
            CommandOutcome::print("Отказ: продажа невозможна.".to_string())
        }
        Err(TradeError::InvalidItem) => CommandOutcome::print(format!(
            "Отказ: номер товара {item} вне диапазона 0..{}.",
            ITEM_COUNT - 1
        )),
    }
}

fn jump(game: &mut Game, system: u8) -> CommandOutcome {
    let from = game.current_system_number();
    match game.jump(system) {
        Ok(outcome) => CommandOutcome::print(format!(
            "Прыжок {} -> {}: {}, топливо {} -> {}. Рынок пересоздан: QQ26 = {}.",
            system_label(from),
            system_label(outcome.to),
            light_years_text(outcome.distance_units),
            light_years_text(u16::from(outcome.fuel_before)),
            light_years_text(u16::from(outcome.fuel_after)),
            outcome.market_qq26,
        )),
        Err(error) => CommandOutcome::print(format!("Прыжок невозможен: {error}.")),
    }
}
