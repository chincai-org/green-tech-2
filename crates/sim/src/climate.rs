//! Global carbon / temperature / climate event state machine
//! (`DESIGN.md` §2.4 & §2.5).

use green_tech_protocol::{ClimateEvent, ClimateStateDto, TownMood};

use crate::config::*;
use crate::rng::Fnv1a;

/// Global climate state: carbon meter, lagging temperature, active event,
/// and the Climate Catastrophe emergency countdown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Climate {
    pub carbon: f32,
    pub temperature: f32,
    pub active_event: ClimateEvent,
    /// The event active before the last transition (the Loop-8 crossroads
    /// hook reads the named AcidRain→GaiaBloom / SmogHaze→Cool edges).
    pub prev_event: ClimateEvent,
    /// Net carbon rate over the last evaluation window (for telemetry).
    pub net_rate: f32,
    /// Seconds remaining on the Catastrophe emergency timer.
    pub catastrophe_timer: Option<f32>,
    /// Rolling counters feeding the per-second NetCarbonRate formula.
    tree_deaths_this_sec: u32,
    sequestration_sum: f32,
    polluter_emissions_sum: f32,
}

impl Climate {
    pub fn new() -> Self {
        Climate {
            carbon: CARBON_INITIAL,
            temperature: TEMP_INITIAL_C,
            active_event: ClimateEvent::for_temperature(TEMP_INITIAL_C),
            prev_event: ClimateEvent::for_temperature(TEMP_INITIAL_C),
            net_rate: 0.0,
            catastrophe_timer: None,
            tree_deaths_this_sec: 0,
            sequestration_sum: 0.0,
            polluter_emissions_sum: 0.0,
        }
    }

    /// `TempTarget = 14.0 + 16.0 * (Carbon / 1000.0)` (`DESIGN.md` §2.4).
    pub fn temp_target(&self) -> f32 {
        TEMP_OFFSET_C + TEMP_CARBON_SCALE_C * (self.carbon / 1000.0)
    }

    pub fn tree_died(&mut self) {
        self.tree_deaths_this_sec += 1;
    }

    /// Registers one entity's per-second carbon contribution. Positive values
    /// are emissions (polluters), negative are sequestration (trees).
    pub fn add_rate(&mut self, per_sec: f32) {
        if per_sec >= 0.0 {
            self.polluter_emissions_sum += per_sec;
        } else {
            self.sequestration_sum += -per_sec;
        }
    }

    /// Resolves the exact `DESIGN.md` §2.4 formula once per second:
    /// `NetCarbonRate = 1.5 + Σ PolluterEmissions + TreeDeaths × 2.0 − Σ TreeSequestration`
    /// `Carbon = clamp(Carbon + NetCarbonRate × dt, 0, 1000)`.
    pub fn integrate_second(&mut self) {
        let net = BASE_CARBON_EMISSION_PER_SEC
            + self.polluter_emissions_sum
            + self.tree_deaths_this_sec as f32 * TREE_DEATH_CARBON
            - self.sequestration_sum;
        self.net_rate = net;
        self.carbon = (self.carbon + net).clamp(CARBON_CLAMP.0, CARBON_CLAMP.1);

        // Reset the rolling window.
        self.tree_deaths_this_sec = 0;
        self.sequestration_sum = 0.0;
        self.polluter_emissions_sum = 0.0;
    }

    /// Smooth temperature lag toward the target (`Temp += (Tt − Temp) × 0.04 × dt`).
    pub fn update_temperature(&mut self, dt: f32) {
        let target = self.temp_target();
        self.temperature += (target - self.temperature) * TEMP_LAG_ALPHA * dt;
        self.temperature = self.temperature.clamp(TEMP_MIN_C, TEMP_MAX_C);
    }

    /// Resolves the active climate event + catastrophe timer transitions.
    /// Returns `Some(event)` when the event changed this tick (banner).
    pub fn update_event(&mut self) -> Option<ClimateEvent> {
        let new_event = ClimateEvent::for_temperature(self.temperature);
        let changed = new_event != self.active_event;
        self.prev_event = self.active_event;
        self.active_event = new_event;

        // Catastrophe emergency countdown (`DESIGN.md` §2.5).
        match (self.catastrophe_timer, new_event) {
            (None, ClimateEvent::ClimateCatastrophe) => {
                self.catastrophe_timer = Some(CATASTROPHE_TIMER_SECS);
            }
            (Some(_), _) if self.temperature < CATASTROPHE_ESCAPE_TEMP_C => {
                // Escaped: temperature dropped below the 28.0°C escape threshold.
                self.catastrophe_timer = None;
            }
            _ => {}
        }
        if changed {
            Some(new_event)
        } else {
            None
        }
    }

    /// Ticks the catastrophe countdown; returns `true` when the timer expires
    /// (Era Reset triggers).
    pub fn tick_catastrophe(&mut self, dt: f32) -> bool {
        match &mut self.catastrophe_timer {
            Some(timer) => {
                *timer -= dt;
                if *timer <= 0.0 {
                    self.catastrophe_timer = None;
                    true
                } else {
                    false
                }
            }
            None => false,
        }
    }

    /// Instant carbon relief (boss kills) with clamping.
    pub fn relieve_carbon(&mut self, amount: f32) {
        self.carbon = (self.carbon - amount).clamp(CARBON_CLAMP.0, CARBON_CLAMP.1);
    }

    pub fn is_gaia_bloom(&self) -> bool {
        self.active_event == ClimateEvent::GaiaBloom
    }
    pub fn is_smog(&self) -> bool {
        self.active_event == ClimateEvent::SmogHaze
    }
    pub fn is_acid_rain(&self) -> bool {
        self.active_event == ClimateEvent::AcidRain
    }
    pub fn is_mega_alert(&self) -> bool {
        self.active_event == ClimateEvent::MegaLumberjackBoss
    }
    pub fn is_catastrophe(&self) -> bool {
        self.active_event == ClimateEvent::ClimateCatastrophe
    }

    pub fn state_hash(&self, h: &mut Fnv1a) {
        h.write_f32(self.carbon);
        h.write_f32(self.temperature);
        h.write_u64(self.active_event as u64);
        h.write_u64(self.prev_event as u64);
        h.write_f32(self.net_rate);
        h.write_bool(self.catastrophe_timer.is_some());
        if let Some(t) = self.catastrophe_timer {
            h.write_f32(t);
        }
    }

    pub fn to_dto(&self) -> ClimateStateDto {
        ClimateStateDto {
            carbon: (self.carbon * 10.0).round() / 10.0,
            temperature: (self.temperature * 10.0).round() / 10.0,
            active_event: self.active_event,
            catastrophe_timer: self.catastrophe_timer.map(|t| (t * 10.0).round() / 10.0),
            net_carbon_rate: (self.net_rate * 100.0).round() / 100.0,
            // Loop 2 (`09` §1.3): `World::snapshot_for` overwrites this with
            // the live per-town moods from the TownDirector; the neutral
            // default covers direct `to_dto` calls (tests, non-snapshot
            // telemetry).
            town_moods: [TownMood::Bloom; 8],
            // Loop 4 (`09` Part II): `World::snapshot_for` overwrites this
            // with the live per-thread resonance from `QuestEcho`; the
            // neutral default covers direct `to_dto` calls.
            thread_resonance: [0; 6],
        }
    }
}

impl Default for Climate {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temp_target_matches_formula() {
        let c = Climate::new();
        assert_eq!(c.carbon, 500.0);
        // 14 + 16 * 0.5 = 22.
        assert!((c.temp_target() - 22.0).abs() < 1e-4);
    }

    #[test]
    fn carbon_clamps_to_bounds() {
        let mut c = Climate::new();
        c.carbon = 999.5;
        c.integrate_second();
        // The base rate alone pushes above 1000 -> clamped.
        assert_eq!(c.carbon, 1000.0);
        c.carbon = 0.5;
        c.tree_died();
        c.tree_died();
        c.integrate_second();
        // 0.5 + 10.0 + 4.0 = 14.5 (tree deaths ADD carbon: dead trees rot;
        // base emission is 10.0/s per the balance fix).
        assert!((c.carbon - 14.5).abs() < 1e-4);
    }

    #[test]
    fn event_thresholds() {
        assert_eq!(ClimateEvent::for_temperature(15.0), ClimateEvent::GaiaBloom);
        assert_eq!(ClimateEvent::for_temperature(16.5), ClimateEvent::GaiaBloom);
        assert_eq!(ClimateEvent::for_temperature(18.0), ClimateEvent::Cool);
        assert_eq!(ClimateEvent::for_temperature(22.0), ClimateEvent::SmogHaze);
        assert_eq!(ClimateEvent::for_temperature(24.0), ClimateEvent::AcidRain);
        assert_eq!(
            ClimateEvent::for_temperature(27.0),
            ClimateEvent::MegaLumberjackBoss
        );
        assert_eq!(
            ClimateEvent::for_temperature(29.0),
            ClimateEvent::ClimateCatastrophe
        );
    }

    #[test]
    fn catastrophe_timer_starts_and_escapes() {
        let mut c = Climate::new();
        c.temperature = 29.0;
        assert!(c.update_event().is_some());
        assert!(c.catastrophe_timer.is_some());
        // Escape below the threshold clears the timer.
        c.temperature = 27.0;
        c.update_event();
        assert!(c.catastrophe_timer.is_none());
    }
}
