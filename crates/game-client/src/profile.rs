use std::fs;
use std::path::PathBuf;

use game_core::protocol::{Nation, TankModelId};
use serde::{Deserialize, Serialize};

pub const CREDIT_REWARD_RICOCHET: u32 = 40;
pub const CREDIT_REWARD_KILL: u32 = 250;
pub const CREDIT_REWARD_VICTORY: u32 = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAction {
    Forward,
    Backward,
    TurnLeft,
    TurnRight,
    Fire,
    UseItem,
    ToggleOverlay,
    Rematch,
    SpectatePrev,
    SpectateNext,
}

impl KeyAction {
    pub const ALL: [KeyAction; 10] = [
        KeyAction::Forward,
        KeyAction::Backward,
        KeyAction::TurnLeft,
        KeyAction::TurnRight,
        KeyAction::Fire,
        KeyAction::UseItem,
        KeyAction::ToggleOverlay,
        KeyAction::Rematch,
        KeyAction::SpectatePrev,
        KeyAction::SpectateNext,
    ];

    pub const fn label_tr(self) -> &'static str {
        match self {
            KeyAction::Forward => "İleri Git",
            KeyAction::Backward => "Geri Git",
            KeyAction::TurnLeft => "Gövde Sola",
            KeyAction::TurnRight => "Gövde Sağa",
            KeyAction::Fire => "Ateş Et (+Sol Tık)",
            KeyAction::UseItem => "Ekipman (Mayın/Nitro)",
            KeyAction::ToggleOverlay => "Zırh/Nişan Katmanı",
            KeyAction::Rematch => "Yeni Tur / Rövanş",
            KeyAction::SpectatePrev => "İzleyici: Önceki",
            KeyAction::SpectateNext => "İzleyici: Sonraki",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyBindings {
    pub forward: String,
    pub backward: String,
    pub turn_left: String,
    pub turn_right: String,
    pub fire: String,
    pub use_item: String,
    pub toggle_overlay: String,
    pub rematch: String,
    pub spectate_prev: String,
    pub spectate_next: String,
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            forward: "w".to_string(),
            backward: "s".to_string(),
            turn_left: "a".to_string(),
            turn_right: "d".to_string(),
            fire: "space".to_string(),
            use_item: "e".to_string(),
            toggle_overlay: "t".to_string(),
            rematch: "r".to_string(),
            spectate_prev: "q".to_string(),
            spectate_next: "e".to_string(),
        }
    }
}

impl KeyBindings {
    pub fn get(&self, action: KeyAction) -> &str {
        match action {
            KeyAction::Forward => &self.forward,
            KeyAction::Backward => &self.backward,
            KeyAction::TurnLeft => &self.turn_left,
            KeyAction::TurnRight => &self.turn_right,
            KeyAction::Fire => &self.fire,
            KeyAction::UseItem => &self.use_item,
            KeyAction::ToggleOverlay => &self.toggle_overlay,
            KeyAction::Rematch => &self.rematch,
            KeyAction::SpectatePrev => &self.spectate_prev,
            KeyAction::SpectateNext => &self.spectate_next,
        }
    }

    pub fn set(&mut self, action: KeyAction, key: String) {
        let normalized = key.trim().to_lowercase();
        if normalized.is_empty() {
            return;
        }
        match action {
            KeyAction::Forward => self.forward = normalized,
            KeyAction::Backward => self.backward = normalized,
            KeyAction::TurnLeft => self.turn_left = normalized,
            KeyAction::TurnRight => self.turn_right = normalized,
            KeyAction::Fire => self.fire = normalized,
            KeyAction::UseItem => self.use_item = normalized,
            KeyAction::ToggleOverlay => self.toggle_overlay = normalized,
            KeyAction::Rematch => self.rematch = normalized,
            KeyAction::SpectatePrev => self.spectate_prev = normalized,
            KeyAction::SpectateNext => self.spectate_next = normalized,
        }
    }

    pub fn display_key(raw: &str) -> String {
        match raw.to_lowercase().as_str() {
            "space" | " " => "BOŞLUK".to_string(),
            "up" => "↑".to_string(),
            "down" => "↓".to_string(),
            "left" => "←".to_string(),
            "right" => "→".to_string(),
            other => other.to_uppercase(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GameSettings {
    pub master_volume: f32,
    pub fire_volume: f32,
    pub impact_volume: f32,
    pub muted: bool,
    pub keys: KeyBindings,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            fire_volume: 1.0,
            impact_volume: 1.0,
            muted: false,
            keys: KeyBindings::default(),
        }
    }
}

impl GameSettings {
    pub fn fire_gain(&self, base: f32) -> f32 {
        if self.muted {
            0.0
        } else {
            (base * self.master_volume * self.fire_volume).clamp(0.0, 1.5)
        }
    }

    pub fn impact_gain(&self, base: f32) -> f32 {
        if self.muted {
            0.0
        } else {
            (base * self.master_volume * self.impact_volume).clamp(0.0, 1.5)
        }
    }
}

fn default_server_addr() -> String {
    "127.0.0.1:7777".to_string()
}

/// Persistent player progression saved locally in `save.json`.
/// Dev Mode is intentionally NOT persisted here so toggling it never overwrites
/// the player's real `credits` or `unlocked_tanks`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub credits: u32,
    pub unlocked_tanks: Vec<TankModelId>,
    pub selected_tank_id: TankModelId,
    #[serde(default = "default_server_addr")]
    pub last_server_addr: String,
    #[serde(default)]
    pub settings: GameSettings,
}

impl Default for PlayerProfile {
    fn default() -> Self {
        let starter_tanks = Nation::ALL
            .into_iter()
            .map(|n| n.tank_for_tier(1))
            .collect();
        Self {
            credits: 0,
            unlocked_tanks: starter_tanks,
            selected_tank_id: TankModelId::TrM48A5T2,
            last_server_addr: default_server_addr(),
            settings: GameSettings::default(),
        }
    }
}

impl PlayerProfile {
    pub fn save_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                return dir.join("save.json");
            }
        }
        PathBuf::from("save.json")
    }

    pub fn load_or_default() -> Self {
        let path = Self::save_path();
        let mut profile = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Self>(&raw).ok())
            .unwrap_or_default();

        // Always guarantee all Tier 1 tanks are present in unlocked_tanks
        for nation in Nation::ALL {
            let t1 = nation.tank_for_tier(1);
            if !profile.unlocked_tanks.contains(&t1) {
                profile.unlocked_tanks.push(t1);
            }
        }

        // Ensure selected_tank_id is actually unlocked
        if !profile.is_unlocked(profile.selected_tank_id, false) {
            profile.selected_tank_id = TankModelId::TrM48A5T2;
        }

        profile
    }

    pub fn save(&self) {
        let path = Self::save_path();
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn is_unlocked(&self, model: TankModelId, dev_mode: bool) -> bool {
        dev_mode || model.unlock_cost() == 0 || self.unlocked_tanks.contains(&model)
    }

    pub fn add_credits(&mut self, amount: u32) {
        if amount == 0 {
            return;
        }
        self.credits = self.credits.saturating_add(amount);
        self.save();
    }

    /// Attempts to purchase a locked tank with real credits.
    /// Returns `Ok(())` on success (and persists `save.json`), or `Err(shortfall)` if insufficient.
    pub fn try_purchase(&mut self, model: TankModelId) -> Result<(), u32> {
        if self.is_unlocked(model, false) {
            return Ok(());
        }
        let cost = model.unlock_cost();
        if self.credits < cost {
            return Err(cost - self.credits);
        }
        self.credits -= cost;
        self.unlocked_tanks.push(model);
        self.selected_tank_id = model;
        self.save();
        Ok(())
    }
}
