use std::fs;
use std::path::PathBuf;

use game_core::protocol::{Nation, TankModelId};
use serde::{Deserialize, Serialize};

pub const CREDIT_REWARD_RICOCHET: u32 = 40;
pub const CREDIT_REWARD_KILL: u32 = 250;
pub const CREDIT_REWARD_VICTORY: u32 = 500;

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
