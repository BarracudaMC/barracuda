//! Mechanics: day/night cycle (0-24000), moon phases, weather, sleep.
//! net.minecraft.world.level.Level / net.minecraft.world.level.storage.LevelData

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Rain,
    Thunder,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoonPhase {
    New,
    WaxingCrescent,
    FirstQuarter,
    WaxingGibbous,
    Full,
    WaningGibbous,
    LastQuarter,
    WaningCrescent,
}

pub struct TimeWeatherMechanic {
    pub time: u32, // 0-24000
    pub weather: Weather,
    pub weather_duration: u32,
    pub is_thundering: bool,
    pub moon_phase: MoonPhase,
    pub players_sleeping: u32,
    pub players_online: u32,
}

impl TimeWeatherMechanic {
    pub fn new() -> Self {
        Self {
            time: 1000, // dawn
            weather: Weather::Clear,
            weather_duration: 0,
            is_thundering: false,
            moon_phase: MoonPhase::New,
            players_sleeping: 0,
            players_online: 1,
        }
    }

    pub fn tick(&mut self) {
        self.time = (self.time + 1) % 24000;
        if self.weather_duration > 0 {
            self.weather_duration -= 1;
            if self.weather_duration == 0 {
                self.weather = Weather::Clear;
                self.is_thundering = false;
            }
        }
    }

    pub fn is_day(&self) -> bool {
        self.time > 1000 && self.time < 18000
    }

    pub fn is_night(&self) -> bool {
        self.time > 13000 || self.time < 1000
    }

    pub fn can_skip_night(&self) -> bool {
        self.is_night() && !self.is_thundering && self.players_online > 0
    }

    pub fn set_weather(&mut self, weather: Weather, duration: u32) {
        self.weather = weather;
        self.weather_duration = duration;
        self.is_thundering = matches!(weather, Weather::Thunder);
    }

    pub fn moon_phase_for_time(&self) -> MoonPhase {
        let day = (self.time / 24000) % 8;
        match day {
            0 => MoonPhase::New,
            1 => MoonPhase::WaxingCrescent,
            2 => MoonPhase::FirstQuarter,
            3 => MoonPhase::WaxingGibbous,
            4 => MoonPhase::Full,
            5 => MoonPhase::WaningGibbous,
            6 => MoonPhase::LastQuarter,
            _ => MoonPhase::WaningCrescent,
        }
    }
}

impl Default for TimeWeatherMechanic {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn time_tick_wraps() {
        let mut t = TimeWeatherMechanic::new();
        t.time = 23999;
        t.tick();
        assert_eq!(t.time, 0);
    }

    #[test]
    fn day_night() {
        let mut t = TimeWeatherMechanic::new();
        t.time = 5000;
        assert!(t.is_day());
        t.time = 15000;
        assert!(t.is_night());
    }

    #[test]
    fn weather_change() {
        let mut t = TimeWeatherMechanic::new();
        t.set_weather(Weather::Rain, 100);
        assert_eq!(t.weather, Weather::Rain);
        for _ in 0..100 { t.tick(); }
        assert_eq!(t.weather, Weather::Clear);
    }
}
