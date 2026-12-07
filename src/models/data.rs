use std::{fs::File, io::BufReader};

use serde::{Deserialize, Serialize};

macro_rules! embed_data {
    ($dir:literal, $lang:expr) => {
        match $lang {
            Language::English => include_str!(concat!("../../data/", $dir, "/en.json")),
            Language::Indonesia => include_str!(concat!("../../data/", $dir, "/id.json")),
        }
    };
}

pub trait VariantDir {
    fn json_str(&self, language: Language) -> &'static str;

}

#[derive(Clone, Copy, PartialEq, strum::EnumCount)]
pub enum DhikrSelection {
    Preset(DhikrVariant),
    Custom
}

#[derive(Clone, Copy, PartialEq, strum::EnumCount, strum::EnumIter, strum::Display)]
pub enum DhikrVariant {
    DhikrAfterSalah,
    EveningDhikr,
    MorningDhikr,
}

impl VariantDir for DhikrVariant {
    fn json_str(&self, language: Language) -> &'static str {
        match self {
            DhikrVariant::DhikrAfterSalah => embed_data!("dhikr-after-salah", language),
            DhikrVariant::EveningDhikr => embed_data!("evening-dhikr", language),
            DhikrVariant::MorningDhikr => embed_data!("morning-dhikr", language),
        }
    }
}

impl DhikrVariant {
    pub const fn stringify(&self) -> &'static str {
        match self {
            DhikrVariant::DhikrAfterSalah => "Dhikr After Salah",
            DhikrVariant::EveningDhikr => "Evening Dhikr",
            DhikrVariant::MorningDhikr => "Morning Dhikr",
        }
    }
}

#[derive(Clone, Copy, PartialEq, strum::EnumCount, strum::EnumIter, strum::Display)]
pub enum DuaVariant {
    DailyDua,
    SelectedDua
}

impl VariantDir for DuaVariant {
    fn json_str(&self, language: Language) -> &'static str {
        match self {
            DuaVariant::DailyDua => embed_data!("daily-dua", language),
            DuaVariant::SelectedDua => embed_data!("selected-dua", language),
        }
    }
}

impl DuaVariant {
    fn stringify(&self) -> &'static str {
        match self {
            DuaVariant::DailyDua => "Daily Dua",
            DuaVariant::SelectedDua => "Selected Dua"
        }
    }
}

#[derive(Clone, Copy, PartialEq, strum::EnumCount, strum::EnumIter, strum::Display)]
pub enum Language {
    English,
    Indonesia,
}

impl Language {
    pub const fn stringify(&self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Indonesia => "Bahasa Indonesia",
        }
    }
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct DuaDhikr {
    pub title: String,
    pub arabic: String,
    pub latin: String,
    pub translation: String,
    pub notes: Option<String>,
    pub total: i32,
    pub benefits: Option<String>,
    pub source: Option<String>
}

pub fn fetch_data<V: VariantDir>(variant: V, language: Language) -> Result<Vec<DuaDhikr>, String> {
    serde_json::from_str(variant.json_str(language))
        .map_err(|err| format!("Failed serialized data: {err}"))
}