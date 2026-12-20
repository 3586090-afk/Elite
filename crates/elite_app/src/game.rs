//! Состояние вертикального среза: командир, система, рынок, прыжок, файлы.
//!
//! Переносы референса:
//! * `QQ0`/`QQ1` — координаты текущей системы (`Commander::system_x/y`);
//! * `QQ14` — топливо в десятых светового года (`Commander::fuel`);
//! * `QQ8` — расстояние до выбранной системы в единицах [`crate::nav`];
//! * `QQ3`/`QQ28` — экономика системы (`SystemData::economy`);
//! * `CASH` — `Commander::cash_tenths`, `QQ20` — `Commander::cargo`, `AVL`/`QQ26` — `Market`.
//!
//! Гиперпрыжок: `hyp.asm:263-266` отказывает, если выбрана текущая система
//! (`QQ8 = 0`), `hyp.asm:424-433` отказывает, если топлива меньше расстояния
//! (`LDA QQ14` / `CMP QQ8` / `BCC TT147`), а `hyp.asm:404-409` кассетной версии
//! отказывает только при переполнении старшего байта (`LDA QQ8+1` / `BNE TT147`,
//! то есть `QQ8 >= 256`). Практический предел 7.0 св. лет (`QQ8 = 70`) выходит
//! из максимального топлива 70 и из фильтра карты `tt23.asm:535-548`; в игре он
//! проверкой топлива. [`JumpError::OutOfRange`] — явный страж этого предела.
//!
//! Дальше по эталону: `tt18.asm:52-70` вычитает расстояние из `QQ14`,
//! `jmp.asm:22-30` переносит координаты в `QQ0`/`QQ1`, `hyp1.asm:111-118`
//! переносит экономику/правительство/tech новой системы, `gvl.asm:34-39`
//! пересоздаёт наличие рынка одним `DORND`, а `solar.asm:92-97` (вызывается из
//! `tt18.asm:310-318`) уменьшает юридический статус вдвое (`LSR FIST`).

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use elite_core::combat::{
    ai_action, AiAction, CombatState, EcmError, Enemy, FireError, HitOutcome, MISSILE_DAMAGE,
};
use elite_core::commander::{Commander, EQUIPMENT_PRICE_TENTHS, EQUIP_ECM, LASER_FRONT};
use elite_core::docking::{check_docking, DockOutcome, StationApproach};
use elite_core::flight::Orientation;
use elite_core::market::{Market, TradeError, Wallet, ITEMS};
use elite_core::rng::Rng;
use elite_core::save::{SaveError, SaveGame};
use elite_core::universe::{Seeds, SystemData};

use crate::nav::{distance_units, light_years_text, MAX_RANGE_UNITS};

/// Число систем в галактике Elite.
pub const SYSTEM_COUNT: usize = 256;

/// Игровой номер Lave в галактике 0 (`TT81` + четыре твиста на систему).
pub const LAVE_SYSTEM: u8 = 7;

/// Одна система галактики: номер, координаты и данные `TT24`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SystemInfo {
    /// Игровой номер системы, 0..=255.
    pub number: u8,
    /// Галактическая координата X (`s1_hi`).
    pub x: u8,
    /// Галактическая координата Y (`s0_hi`).
    pub y: u8,
    /// Экономика, правительство, tech level, население, производительность.
    pub data: SystemData,
}

impl SystemInfo {
    /// Tech level в том виде, как он показывается на экранах: `tech_level + 1`.
    #[must_use]
    pub fn tech_level_display(&self) -> u8 {
        self.data.tech_level + 1
    }
}

/// Полная таблица 256 систем галактики 0.
#[must_use]
pub fn galaxy() -> Vec<SystemInfo> {
    (0..=u8::MAX)
        .map(|number| {
            let seeds = Seeds::system_seeds(number);
            SystemInfo {
                number,
                x: seeds.galactic_x(),
                y: seeds.galactic_y(),
                data: seeds.system_data(),
            }
        })
        .collect()
}

/// Ошибка сборки состояния по координатам.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameError {
    /// В галактике 0 нет системы с такими координатами (битое сохранение).
    UnknownSystem { x: u8, y: u8 },
}

impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownSystem { x, y } => {
                write!(f, "в галактике 0 нет системы с координатами ({x}, {y})")
            }
        }
    }
}

impl std::error::Error for GameError {}

/// Система, достижимая из текущей на остатке топлива.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReachableSystem {
    /// Сама система.
    pub info: SystemInfo,
    /// Расстояние от текущей системы в единицах `QQ8`.
    pub distance_units: u16,
}

/// Результат успешного прыжка.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JumpOutcome {
    /// Система, из которой прыгнули.
    pub from: u8,
    /// Система, в которую прыгнули.
    pub to: u8,
    /// Израсходованное расстояние (`QQ8`).
    pub distance_units: u16,
    /// Топливо до прыжка (`QQ14`).
    pub fuel_before: u8,
    /// Топливо после прыжка.
    pub fuel_after: u8,
    /// `QQ26` нового рынка: один `DORND` на визит (`gvl.asm:34-39`).
    pub market_qq26: u8,
    /// Юридический статус после прибытия (`solar.asm:92-97`, `LSR FIST`).
    pub legal_status_after: u8,
}

/// Отказ прыжка по правилам `hyp.asm:263-448`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JumpError {
    /// Выбрана текущая система: `QQ8 = 0`, прыжок отменяется.
    SameSystem,
    /// Расстояние больше практического предела 7.0 св. лет — `RANGE?`
    /// (`tt23.asm:535-548`; в `hyp.asm` этот предел следует из `QQ14 <= 70`).
    OutOfRange { distance: u16, fuel: u8 },
    /// Топлива меньше расстояния — `RANGE?`.
    NotEnoughFuel { distance: u16, fuel: u8 },
    /// Гиперпрыжок запрещён в `DOCKED` (`hyp.asm:67-74`).
    Docked,
}

impl fmt::Display for JumpError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SameSystem => write!(f, "выбранная система совпадает с текущей"),
            Self::OutOfRange { distance, fuel } => write!(
                f,
                "RANGE? расстояние {} больше максимального {}, топливо {}",
                light_years_text(*distance),
                light_years_text(MAX_RANGE_UNITS),
                light_years_text(u16::from(*fuel))
            ),
            Self::NotEnoughFuel { distance, fuel } => write!(
                f,
                "RANGE? нужно {}, в баке {}",
                light_years_text(*distance),
                light_years_text(u16::from(*fuel))
            ),
            Self::Docked => write!(f, "DOCKED: гиперпрыжок запрещён, сначала вылет (launch)"),
        }
    }
}

impl std::error::Error for JumpError {}

/// Отказ стыковки до проверок `ISDK` (`T09-B`): станции нет в состоянии игры.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockError {
    /// В [`Game`] нет данных о станции (`station_approach` не задан).
    NoStation,
    /// Станция есть, но гейт близости `MA65` не пройден: тихий отказ без урона.
    NotInRange,
    /// Уже пристыкован: повторная стыковка не имеет смысла.
    AlreadyDocked,
}

impl fmt::Display for DockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoStation => write!(f, "нет станции для стыковки"),
            Self::NotInRange => write!(f, "станция вне зоны стыковки"),
            Self::AlreadyDocked => write!(f, "уже пристыкован"),
        }
    }
}

impl std::error::Error for DockError {}

/// Ошибка сохранения или загрузки файла своего формата.
#[derive(Debug)]
pub enum SaveFileError {
    /// Файл не соответствует формату T03 (`ELRS` v1).
    Save(SaveError),
    /// Ошибка файловой системы.
    Io(io::Error),
    /// Сохранение валидно, но координаты не совпадают ни с одной системой.
    Game(GameError),
}

impl fmt::Display for SaveFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(error) => write!(f, "ошибка формата сохранения: {error:?}"),
            Self::Io(error) => write!(f, "ошибка файла: {error}"),
            Self::Game(error) => write!(f, "сохранение не соответствует галактике: {error}"),
        }
    }
}

impl std::error::Error for SaveFileError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Game(error) => Some(error),
            Self::Save(_) => None,
        }
    }
}

/// Результат выстрела: урон, энергия после и исход попадания (если цель есть).
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct FireReport {
    pub damage: u8,
    pub energy_after: u8,
    pub hit: Option<HitOutcome>,
}

/// Отказ пуска ракеты.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum MissileError {
    NoMissiles,
}

/// Отказ покупки оборудования.
#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum EquipmentError {
    UnknownBit(u8),
    AlreadyInstalled,
    NoCash { needed: u32, cash: u32 },
}

/// Игра вертикального среза: один командир, одна текущая система и её рынок.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    commander: Commander,
    current_system: u8,
    market: Market,
    rng: Rng,
    docked: bool,
    combat: CombatState,
    enemy: Option<Enemy>,
    station_approach: Option<StationApproach>,
    orientation: Orientation,
    dock_delta: u8,
    systems: Vec<SystemInfo>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Game {
    /// Новая игра: `Commander::jameson()` в Lave и рынок с `QQ26 = 0`.
    ///
    /// `QQ26 = 0` — значение из шаблона `NA%` (`variable/na_per_cent-na2_per_cent.asm:357`);
    /// так оригинал начинает новую игру. Наличие при этом считается формулой
    /// `GVL`, а не берётся из статической таблицы `AVL` шаблона — см.
    /// `docs/tasks/T04_vertical_slice.md`, раздел DEVIATION.
    #[must_use]
    pub fn new() -> Self {
        Self::from_commander(Commander::jameson()).expect("Lave (20, 173) есть в галактике 0")
    }

    /// Собрать игру из состояния командира (используется загрузкой файла).
    pub fn from_commander(commander: Commander) -> Result<Self, GameError> {
        let systems = galaxy();
        let current_system = find_system_number(&systems, commander.system_x, commander.system_y)
            .ok_or(GameError::UnknownSystem {
            x: commander.system_x,
            y: commander.system_y,
        })?;
        let economy = systems[usize::from(current_system)].data.economy;

        // Рынок нового визита считается по QQ26 = 0; RNG не тронут, поэтому
        // первый прыжок возьмёт ровно один DORND из DEFAULT_SEED.
        let market = Market::from_qq26(economy, 0);

        Ok(Self {
            commander,
            current_system,
            market,
            rng: Rng::with_default_seed(),
            docked: false,
            combat: CombatState::new_full(),
            enemy: None,
            // Консольный старт: станция перед кораблём, поза проходит ISDK.
            // Полёт (T07) ещё не подключён к командам, поэтому `dock` через
            // `try_dock` на старте стыкуется, а тесты могут заменить подход.
            station_approach: Some(StationApproach {
                position: [0, 0, 100],
                hostile: false,
            }),
            orientation: Orientation {
                nose: [0, 0, -24576],
                roof: [24576, 0, 0],
                side: [-24576, 0, 0],
            },
            dock_delta: 8,
            systems,
        })
    }

    /// Командир со всеми полями `NA%`.
    #[must_use]
    pub fn commander(&self) -> &Commander {
        &self.commander
    }

    /// Командир для изменения (экраны оборудования и тесты переходов).
    pub fn commander_mut(&mut self) -> &mut Commander {
        &mut self.commander
    }

    /// Рынок текущей системы (`AVL` и `QQ26`).
    #[must_use]
    pub fn market(&self) -> &Market {
        &self.market
    }

    /// Стыковка со станцией T08: пока только флаг (станции ещё нет).
    pub fn dock(&mut self) {
        self.docked = true;
    }

    /// Пристыкован ли командир.
    #[must_use]
    pub fn docked(&self) -> bool {
        self.docked
    }

    /// Данные станции для проверок `ISDK`, если станция в зоне видимости.
    #[must_use]
    pub fn station_approach(&self) -> Option<&StationApproach> {
        self.station_approach.as_ref()
    }

    /// Задать данные станции для проверок `ISDK` (или сбросить их).
    pub fn set_station_approach(&mut self, approach: Option<StationApproach>) {
        self.station_approach = approach;
    }

    /// Состояние боя своего корабля (энергия, щиты, корпус, ECM).
    #[must_use]
    pub fn combat(&self) -> &CombatState {
        &self.combat
    }

    /// Текущий противник, если задан.
    #[must_use]
    pub fn enemy(&self) -> Option<&Enemy> {
        self.enemy.as_ref()
    }

    /// Задать/убрать противника (сцены боя, тесты).
    pub fn set_enemy(&mut self, enemy: Option<Enemy>) {
        self.enemy = enemy;
    }

    /// Выстрел передним лазером по противнику (если есть). Оба интерфейса
    /// (stdin и голос) попадают сюда только через `commands::execute`.
    pub fn fire(&mut self) -> Result<FireReport, FireError> {
        let power = self.commander.lasers[LASER_FRONT];
        let shot = self.combat.fire(power)?;
        let hit = match self.enemy.as_mut() {
            Some(enemy) => Some(enemy.combat.apply_hit(shot.damage)),
            None => None,
        };
        Ok(FireReport {
            damage: shot.damage,
            energy_after: shot.energy_after,
            hit,
        })
    }

    /// Ракета по противнику: списывает одну ракету, урон `MISSILE_DAMAGE`.
    pub fn launch_missile(&mut self) -> Result<HitOutcome, MissileError> {
        if self.commander.missiles == 0 {
            return Err(MissileError::NoMissiles);
        }
        self.commander.missiles -= 1;
        match self.enemy.as_mut() {
            Some(enemy) => Ok(enemy.combat.missile_hit(MISSILE_DAMAGE)),
            None => Ok(HitOutcome::ShieldAbsorbed { shield_after: 0 }),
        }
    }

    /// ECM: требует оборудование (бит `EQUIP_ECM`) и энергию.
    pub fn activate_ecm(&mut self) -> Result<(), EcmError> {
        if self.commander.equipment & (1 << EQUIP_ECM) == 0 {
            return Err(EcmError::NoEquipment);
        }
        self.combat.activate_ecm()
    }

    /// Детерминированный спавн врага: позиция зависит от одного `DORND`
    /// (та же последовательность, что и рынок — предсказуемо в тестах).
    pub fn spawn_enemy(&mut self) -> Enemy {
        let roll = self.rng.dornd().a;
        let enemy = Enemy::hostile_ahead([
            i32::from(roll % 41) - 20,
            i32::from(roll % 31) - 15,
            1500 + i32::from(roll % 201),
        ]);
        self.enemy = Some(enemy);
        enemy
    }

    /// Один тик боя: ИИ решает, враг двигается/стреляет, энергия и щиты
    /// обоих кораблей перезаряжаются. Возвращает действие ИИ.
    pub fn tick_combat(&mut self) -> AiAction {
        let Some(enemy) = self.enemy.as_mut() else {
            return AiAction::Hold;
        };
        let action = ai_action(enemy, [0, 0, 0]);
        match action {
            AiAction::Fire { damage } => {
                enemy.combat.energy = enemy.combat.energy.saturating_sub(damage);
                self.combat.apply_hit(damage);
            }
            AiAction::Pursue => {
                let nose = enemy.orientation.nose;
                let speed = enemy.speed as i32;
                for (axis, &component) in nose.iter().enumerate() {
                    let h = component / 256;
                    enemy.position[axis] += h.signum() * (h.abs() * speed * 4 / 256);
                }
            }
            AiAction::TurnToward => {
                enemy.orientation.pitch_roll(0, 1);
                enemy.orientation.normalise();
            }
            _ => {}
        }
        if let Some(enemy) = self.enemy.as_mut() {
            enemy.combat.tick();
        }
        self.combat.tick();
        action
    }

    /// Купить оборудование по биту 0..5: цена из `EQUIPMENT_PRICE_TENTHS`,
    /// при нехватке денег или уже установленном устройстве — отказ.
    pub fn buy_equipment(&mut self, bit: u8) -> Result<(), EquipmentError> {
        if bit > 5 {
            return Err(EquipmentError::UnknownBit(bit));
        }
        if self.commander.equipment & (1 << bit) != 0 {
            return Err(EquipmentError::AlreadyInstalled);
        }
        let price = EQUIPMENT_PRICE_TENTHS[bit as usize];
        if self.commander.cash_tenths < price {
            return Err(EquipmentError::NoCash {
                needed: price,
                cash: self.commander.cash_tenths,
            });
        }
        self.commander.cash_tenths -= price;
        self.commander.equipment |= 1 << bit;
        Ok(())
    }

    /// Ремонт только в `DOCKED`: восстанавливает энергию, щиты и корпус.
    pub fn repair(&mut self) -> bool {
        if !self.docked {
            return false;
        }
        self.combat.repair();
        true
    }

    /// Текущая ориентация корабля (для команд `dock`).
    #[must_use]
    pub fn orientation(&self) -> &Orientation {
        &self.orientation
    }
    /// Задать ориентацию корабля.
    pub fn set_orientation(&mut self, orientation: Orientation) {
        self.orientation = orientation;
    }
    /// `DELTA` для команды `dock` (скорость при подходе).
    #[must_use]
    pub fn dock_delta(&self) -> u8 {
        self.dock_delta
    }
    /// Задать `DELTA` для команды `dock`.
    pub fn set_dock_delta(&mut self, delta: u8) {
        self.dock_delta = delta;
    }
    /// Вылет со станции: сбрасывает флаг `DOCKED`. Возвращает `true`, если был пристыкован.
    pub fn launch(&mut self) -> bool {
        if self.docked {
            self.docked = false;
            true
        } else {
            false
        }
    }
    /// Попытка стыковки: проверки `ISDK` и исход `MA62`.
    /// Тихий отказ гейта близости (`MA65`, `outcome == None`) даёт
    /// [`DockError::NotInRange`], а не `NoStation`.
    pub fn try_dock(
        &mut self,
        orientation: &Orientation,
        delta: u8,
    ) -> Result<DockOutcome, DockError> {
        if self.docked {
            return Err(DockError::AlreadyDocked);
        }
        let station = self.station_approach.as_ref().ok_or(DockError::NoStation)?;
        let report = check_docking(station, orientation, delta);
        match report.outcome {
            Some(DockOutcome::Docked) => {
                self.dock();
                Ok(DockOutcome::Docked)
            }
            Some(outcome) => Ok(outcome),
            None => Err(DockError::NotInRange),
        }
    }

    /// Номер текущей системы.
    #[must_use]
    pub fn current_system_number(&self) -> u8 {
        self.current_system
    }

    /// Данные текущей системы.
    #[must_use]
    pub fn current_system(&self) -> &SystemInfo {
        &self.systems[usize::from(self.current_system)]
    }

    /// Все 256 систем галактики.
    #[must_use]
    pub fn systems(&self) -> &[SystemInfo] {
        &self.systems
    }

    /// Расстояние до системы `target` в единицах `QQ8`.
    #[must_use]
    pub fn distance_to(&self, target: u8) -> u16 {
        let origin = self.current_system();
        let info = self.systems[usize::from(target)];
        distance_units(origin.x, origin.y, info.x, info.y)
    }

    /// Системы, до которых хватает текущего топлива, по возрастанию расстояния.
    #[must_use]
    pub fn reachable_systems(&self) -> Vec<ReachableSystem> {
        let origin = self.current_system();
        let fuel = u16::from(self.commander.fuel);

        let mut reachable: Vec<ReachableSystem> = self
            .systems
            .iter()
            .filter(|info| info.number != self.current_system)
            .map(|&info| ReachableSystem {
                info,
                distance_units: distance_units(origin.x, origin.y, info.x, info.y),
            })
            .filter(|candidate| candidate.distance_units <= fuel)
            .collect();

        reachable.sort_by_key(|candidate| (candidate.distance_units, candidate.info.number));
        reachable
    }

    /// Купить `qty` единиц товара `item` (порядок проверок `TT219`).
    ///
    /// Кошелёк — временный [`Wallet`] над `CASH`; при отказе `CASH` не меняется.
    pub fn buy(&mut self, item: usize, qty: u8) -> Result<u16, TradeError> {
        let mut wallet = Wallet::new(self.commander.cash_tenths);
        let result = self
            .market
            .buy(&mut self.commander.cargo, &mut wallet, item, qty);
        self.commander.cash_tenths = wallet.cash();
        result
    }

    /// Продать весь запас товара `item` (кассетный `TT210`, `AVL` не растёт).
    pub fn sell(&mut self, item: usize) -> Result<u16, TradeError> {
        let mut wallet = Wallet::new(self.commander.cash_tenths);
        let result = self
            .market
            .sell_all(&mut self.commander.cargo, &mut wallet, item);
        self.commander.cash_tenths = wallet.cash();
        result
    }

    /// Прыжок в систему `target` по правилам `hyp.asm` + `tt18.asm`.
    ///
    /// Проверки идут в порядке эталона: та же система, переполнение
    /// расстояния, топливо. При успехе топливо уменьшается на расстояние,
    /// координаты командира становятся координатами цели, рынок пересоздаётся
    /// одним `DORND`, а юридический статус уменьшается вдвое (`SOLAR`).
    pub fn jump(&mut self, target: u8) -> Result<JumpOutcome, JumpError> {
        if self.docked {
            return Err(JumpError::Docked);
        }
        let (from, origin_x, origin_y) = {
            let origin = self.current_system();
            (origin.number, origin.x, origin.y)
        };
        let info = self.systems[usize::from(target)];
        let distance = distance_units(origin_x, origin_y, info.x, info.y);
        let fuel = self.commander.fuel;

        if distance == 0 {
            return Err(JumpError::SameSystem);
        }
        if distance > MAX_RANGE_UNITS {
            return Err(JumpError::OutOfRange { distance, fuel });
        }
        if distance > u16::from(fuel) {
            return Err(JumpError::NotEnoughFuel { distance, fuel });
        }

        let fuel_after = fuel - distance as u8;
        self.commander.fuel = fuel_after;
        self.commander.system_x = info.x;
        self.commander.system_y = info.y;
        self.current_system = target;
        self.market = Market::generate(&mut self.rng, info.data.economy);
        self.spawn_enemy();

        // SOLAR (`tt18.asm:310-318` -> `solar.asm:92-97`): прибытие в новую
        // систему уменьшает юридический статус вдвое, `LSR FIST`.
        self.commander.legal_status >>= 1;

        self.docked = false;

        Ok(JumpOutcome {
            from,
            to: target,
            distance_units: distance,
            fuel_before: fuel,
            fuel_after,
            market_qq26: self.market.qq26(),
            legal_status_after: self.commander.legal_status,
        })
    }

    /// Атомарно сохранить состояние командира в свой формат T03.
    ///
    /// Пишем во временный файл `<path>.tmp` и переименовываем его поверх цели;
    /// при ошибке переименования временный файл удаляется.
    pub fn save_to_path(&self, path: &Path) -> Result<usize, SaveFileError> {
        let save = SaveGame::new(self.commander.clone()).map_err(SaveFileError::Save)?;
        let bytes = save.to_bytes();
        let temp = temp_path(path);

        fs::write(&temp, &bytes).map_err(SaveFileError::Io)?;
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(SaveFileError::Io(error));
        }
        Ok(bytes.len())
    }

    /// Загрузить игру из файла своего формата.
    ///
    /// Формат T03 хранит только командира: номер системы восстанавливается по
    /// координатам, а `QQ26`/`AVL`/`RNG` не сохраняются и рынок считается
    /// заново с `QQ26 = 0` (см. DEVIATION в спеке T04).
    pub fn load_from_path(path: &Path) -> Result<Self, SaveFileError> {
        let bytes = fs::read(path).map_err(SaveFileError::Io)?;
        let save = SaveGame::from_bytes(&bytes).map_err(SaveFileError::Save)?;
        Self::from_commander(save.commander).map_err(SaveFileError::Game)
    }

    /// Текст экрана статуса: система, координаты, экономика, деньги, топливо, трюм.
    #[must_use]
    pub fn status_text(&self) -> String {
        let commander = &self.commander;
        let system = self.current_system();
        let data = system.data;
        let population_whole = data.population / 10;
        let population_tenth = data.population % 10;

        let mut text = format!(
            "Командир {} (галактика {})\n\
             Текущая система: {} в ({}, {})\n\
             \x20 экономика {}, правительство {}, tech level {}, население {}.{} млрд\n\
             \x20 наличные {} Cr, топливо {}, трюм {}/{} т\n\
             \x20 юридический статус {}, уничтожено кораблей {}",
            commander.name,
            commander.galaxy,
            system_label(system.number),
            system.x,
            system.y,
            data.economy,
            data.government,
            system.tech_level_display(),
            population_whole,
            population_tenth,
            credits_text(commander.cash_tenths),
            light_years_text(u16::from(commander.fuel)),
            commander.cargo.total_tonnes(),
            commander.cargo.capacity(),
            commander.legal_status,
            commander.kills,
        );
        if self.docked {
            text.push_str("\n  DOCKED");
        }
        text
    }

    /// Приборная панель (T11): энергия, щиты, корпус, ракеты, топливо,
    /// противник (дальность/вектор) и флаг DOCKED. Целые значения только.
    #[must_use]
    pub fn instruments_text(&self) -> String {
        let c = self.combat;
        let mut text = format!(
            "Приборы: энергия {}, щиты {}, корпус {}",
            c.energy, c.shield, c.hull,
        );
        text.push_str(&format!(
            "\n  ракеты {}, топливо {}, ECM {} тиков, {}",
            self.commander.missiles,
            light_years_text(u16::from(self.commander.fuel)),
            c.ecm_ticks,
            if self.docked {
                "DOCKED"
            } else {
                "в свободном полёте"
            }
        ));
        match self.enemy {
            Some(enemy) => {
                let range: i64 = enemy
                    .position
                    .iter()
                    .map(|v| i64::from(*v) * i64::from(*v))
                    .sum();
                text.push_str(&format!(
                    "\n  противник: позиция {:?}, дальность^2 {}, щиты {}, корпус {}",
                    enemy.position, range, enemy.combat.shield, enemy.combat.hull
                ));
            }
            None => text.push_str("\n  противник: нет"),
        }
        text
    }

    /// Текст рынка: номер, товар, единица, цена в Cr, наличие, запас в трюме.
    #[must_use]
    pub fn market_text(&self) -> String {
        let mut text = format!(
            "Рынок {}, QQ26 = {}, экономика {}\n  #  товар          ед.  цена      наличие  трюм",
            system_label(self.current_system_number()),
            self.market.qq26(),
            self.market.economy(),
        );

        for (index, item) in ITEMS.iter().enumerate() {
            let price = self.market.unit_price_tenths(index);
            text.push_str(&format!(
                "\n  {index:>2}  {name:<14} {unit:<4} {whole:>4}.{tenth} Cr {stock:>7} {hold:>5}",
                name = item.name,
                unit = item.unit.label(),
                whole = price / 10,
                tenth = price % 10,
                stock = self.market.availability(index),
                hold = self.commander.cargo.amount(index),
            ));
        }
        text
    }

    /// Текст списка достижимых систем с расстоянием и данными `TT24`.
    #[must_use]
    pub fn navigation_text(&self) -> String {
        let reachable = self.reachable_systems();
        let mut text = format!(
            "Достижимые системы из {} (топливо {}):",
            system_label(self.current_system_number()),
            light_years_text(u16::from(self.commander.fuel)),
        );

        if reachable.is_empty() {
            text.push_str("\n  нет: топлива не хватает ни на одну систему");
            return text;
        }

        for candidate in &reachable {
            let info = candidate.info;
            text.push_str(&format!(
                "\n  system {number}  ({x:>3}, {y:>3})  {distance:>9}  экономика {economy}, правительство {government}, tech {tech}",
                number = info.number,
                x = info.x,
                y = info.y,
                distance = light_years_text(candidate.distance_units),
                economy = info.data.economy,
                government = info.data.government,
                tech = info.tech_level_display(),
            ));
        }
        text
    }
}

/// Метка системы: для Lave добавляется имя, остальным — только номер.
///
/// Имена всех систем — задача T05 (`cpl`/`qq16`); здесь нет выдуманных имён.
#[must_use]
pub fn system_label(number: u8) -> String {
    if number == LAVE_SYSTEM {
        format!("Lave (system {number})")
    } else {
        format!("system {number}")
    }
}

/// Десятые кредита в строку вида `100.0`.
#[must_use]
pub fn credits_text(tenths: u32) -> String {
    format!("{}.{}", tenths / 10, tenths % 10)
}

fn find_system_number(systems: &[SystemInfo], x: u8, y: u8) -> Option<u8> {
    systems
        .iter()
        .find(|info| info.x == x && info.y == y)
        .map(|info| info.number)
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".tmp");
    PathBuf::from(name)
}
