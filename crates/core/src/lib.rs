//! Everything about the game that is not a screen or a server:
//! the course content, the Rust lexer, and the judge.

pub mod content;
pub mod details;
pub mod errors;
pub mod goal;
pub mod judge;
pub mod lexer;
pub mod markup;
pub mod review;

/// A piece of text in both languages.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bi {
    pub en: String,
    pub th: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lang {
    En,
    Th,
}

impl Bi {
    pub fn get(&self, lang: Lang) -> &str {
        match lang {
            Lang::En => &self.en,
            Lang::Th => &self.th,
        }
    }
}
