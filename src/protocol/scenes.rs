use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Scene {
    Cozy,
    Daylight,
    CoolWhite,
    WarmWhite,
    NightLight,
    Relax,
}

impl Scene {
    pub fn scene_id(self) -> u8 {
        match self {
            Scene::Cozy => 6,
            Scene::Daylight => 10,
            Scene::CoolWhite => 11,
            Scene::WarmWhite => 12,
            Scene::NightLight => 14,
            Scene::Relax => 16,
        }
    }

    pub fn from_scene_id(id: u8) -> Option<Self> {
        match id {
            6 => Some(Scene::Cozy),
            10 => Some(Scene::Daylight),
            11 => Some(Scene::CoolWhite),
            12 => Some(Scene::WarmWhite),
            14 => Some(Scene::NightLight),
            16 => Some(Scene::Relax),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Scene::Cozy => "Cozy",
            Scene::Daylight => "Daylight",
            Scene::CoolWhite => "Cool White",
            Scene::WarmWhite => "Warm White",
            Scene::NightLight => "Night Light",
            Scene::Relax => "Relax",
        }
    }

    pub fn all() -> &'static [Scene] {
        &[
            Scene::Cozy,
            Scene::Relax,
            Scene::NightLight,
            Scene::CoolWhite,
            Scene::WarmWhite,
            Scene::Daylight,
        ]
    }
}

/// Convert UI brightness (1–100) to WiZ dimming value (10–100).
/// WiZ dimming is a percentage: 10 = dimmest, 100 = full brightness.
pub fn brightness_to_dimming(brightness: u8) -> u8 {
    let brightness = brightness.clamp(1, 100);
    let dimming = 10 + ((brightness as u16 - 1) * 90 / 99) as u8;
    dimming
}

/// Convert WiZ dimming value (10–100) to UI brightness (1–100)
pub fn dimming_to_brightness(dimming: u8) -> u8 {
    let dimming = dimming.clamp(10, 100);
    let brightness = 1 + ((dimming as u16 - 10) * 99 / 90) as u8;
    brightness
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scene_ids() {
        assert_eq!(Scene::Cozy.scene_id(), 6);
        assert_eq!(Scene::Daylight.scene_id(), 10);
        assert_eq!(Scene::CoolWhite.scene_id(), 11);
        assert_eq!(Scene::WarmWhite.scene_id(), 12);
        assert_eq!(Scene::NightLight.scene_id(), 14);
        assert_eq!(Scene::Relax.scene_id(), 16);
    }

    #[test]
    fn test_scene_roundtrip() {
        for scene in Scene::all() {
            assert_eq!(Scene::from_scene_id(scene.scene_id()), Some(*scene));
        }
    }

    #[test]
    fn test_brightness_to_dimming_boundaries() {
        assert_eq!(brightness_to_dimming(1), 10);
        assert_eq!(brightness_to_dimming(100), 100);
    }

    #[test]
    fn test_dimming_to_brightness_boundaries() {
        assert_eq!(dimming_to_brightness(10), 1);
        assert_eq!(dimming_to_brightness(100), 100);
    }

    #[test]
    fn test_brightness_roundtrip() {
        for b in 1..=100u8 {
            let d = brightness_to_dimming(b);
            let b2 = dimming_to_brightness(d);
            assert!((b as i16 - b2 as i16).abs() <= 1, "brightness {b} -> dimming {d} -> brightness {b2}");
        }
    }
}
