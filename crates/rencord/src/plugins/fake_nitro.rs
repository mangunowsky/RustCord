//! Port of the streaming part of Vencord's FakeNitro: Go Live's Resolution
//! and Frame Rate choices (1080p, 1440p, Source, 60 FPS) open up without
//! Nitro or server boosts. The client does the work (it looks the plugin up
//! by [`FAKE_NITRO_ID`]); the plugin carries the switch and its setting.
//!
//! Discord's media server can still hold a stream from an account without
//! Nitro to a lower bitrate, so a high quality may reach viewers blurrier or
//! at a lower frame rate than picked. Fake emoji and stickers aren't ported yet.

use crate::{Plugin, PluginMeta, SettingDef};

pub const FAKE_NITRO_ID: &str = "FakeNitro";

pub struct FakeNitro;

impl Plugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: FAKE_NITRO_ID,
            name: FAKE_NITRO_ID,
            description: "Lets you pick Nitro stream qualities (1080p, 1440p, Source and 60 FPS) when you go live.",
            authors: &["RustCord"],
            vencord_equivalent: Some("FakeNitro"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enableStreamQualityBypass",
            "Stream in Nitro quality",
            "Unlocks every Resolution and Frame Rate in the Go Live window. Discord may still lower the quality viewers get.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;
    use std::collections::BTreeMap;

    #[test]
    fn stream_bypass_is_on_by_default_once_enabled() {
        let meta = FakeNitro.meta();
        assert_eq!(meta.id, FAKE_NITRO_ID);
        assert!(!meta.default_enabled);
        let settings = PluginSettings::new(FakeNitro.settings(), BTreeMap::new());
        assert!(settings.bool("enableStreamQualityBypass"));
    }
}
