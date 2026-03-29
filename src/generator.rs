use crate::model::{GeneratorConfig, Nation};

pub struct Generator {
    all_nations: Vec<Nation>,
    config: GeneratorConfig,
}

impl Generator {
    pub fn new(nations: Vec<Nation>, config: GeneratorConfig) -> Self {
        Self {
            all_nations: nations,
            config,
        }
    }

    /// Returns the filtered pool of nations (era filter + bans applied).
    fn build_pool(&self) -> Vec<Nation> {
        self.all_nations
            .iter()
            .filter(|n| self.config.eras.contains(&n.era))
            .filter(|n| {
                !self
                    .config
                    .bans
                    .iter()
                    .any(|b| b.eq_ignore_ascii_case(&n.name))
            })
            .cloned()
            .collect()
    }

    /// Validates the configuration. Returns Ok(pool) or Err(message).
    pub fn validate(&self) -> Result<Vec<Nation>, String> {
        if self.config.players.is_empty() {
            return Err("No players specified.".into());
        }

        let pool = self.build_pool();
        let num_players = self.config.players.len();

        if pool.is_empty() {
            return Err("No nations in the pool after filtering by era and bans.".into());
        }

        if pool.len() % num_players != 0 {
            return Err(format!(
                "Cannot distribute {} nations evenly among {} players. \
                 Ban {} more nation(s) or adjust player count.",
                pool.len(),
                num_players,
                pool.len() % num_players,
            ));
        }

        let per_player = pool.len() / num_players;

        // Check constraint satisfiability
        if let Some(max_aq) = self.config.max_aquatic {
            let total_aquatic = pool.iter().filter(|n| n.aquatic).count();
            let total_non_aquatic = pool.len() - total_aquatic;
            let min_non_aquatic_needed = num_players * (per_player - max_aq as usize);
            if total_non_aquatic < min_non_aquatic_needed {
                return Err(format!(
                    "Not enough non-aquatic nations to satisfy max_aquatic={}. \
                     Need at least {} non-aquatic but only {} available.",
                    max_aq, min_non_aquatic_needed, total_non_aquatic,
                ));
            }
        }

        if let Some(max_ug) = self.config.max_underground {
            let total_underground = pool.iter().filter(|n| n.underground).count();
            let total_non_underground = pool.len() - total_underground;
            let min_non_underground_needed = num_players * (per_player - max_ug as usize);
            if total_non_underground < min_non_underground_needed {
                return Err(format!(
                    "Not enough non-underground nations to satisfy max_underground={}. \
                     Need at least {} non-underground but only {} available.",
                    max_ug, min_non_underground_needed, total_non_underground,
                ));
            }
        }

        if let Some(max_sp) = self.config.max_special {
            let total_special = pool.iter().filter(|n| n.is_special()).count();
            let total_normal = pool.len() - total_special;
            let min_normal_needed = num_players * (per_player - max_sp as usize);
            if total_normal < min_normal_needed {
                return Err(format!(
                    "Not enough non-special nations to satisfy max_special={}. \
                     Need at least {} non-special but only {} available.",
                    max_sp, min_normal_needed, total_normal,
                ));
            }
        }

        Ok(pool)
    }
}
