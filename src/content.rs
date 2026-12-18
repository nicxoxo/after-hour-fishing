//! Section text in English, Spanish and Catalan.
//!
//! TODO(owner content): every body string here is a placeholder. The real
//! texts are written by the owner as Markdown in `assets/content/<lang>/`
//! (see `README.md`, "Writing the content"). When the Markdown loader lands it
//! replaces the source of these strings, keeping the same [`SectionText`]
//! shape so the UI does not change.

use bevy::prelude::*;

use crate::sections::Section;

/// The language the UI and the section text are shown in.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Language {
    #[default]
    En,
    Es,
    Ca,
}

/// All languages, in switcher order.
pub const LANGUAGES: [Language; 3] = [Language::En, Language::Es, Language::Ca];

impl Language {
    /// Short tag, as used for `assets/content/<lang>/` and `<html lang>`.
    #[expect(
        dead_code,
        reason = "the Markdown content loader will key files by language code"
    )]
    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::Es => "es",
            Language::Ca => "ca",
        }
    }

    /// Label on the language switcher.
    pub fn label(self) -> &'static str {
        match self {
            Language::En => "EN",
            Language::Es => "ES",
            Language::Ca => "CA",
        }
    }

    /// The next language in switcher order, wrapping around.
    pub fn next(self) -> Self {
        match self {
            Language::En => Language::Es,
            Language::Es => Language::Ca,
            Language::Ca => Language::En,
        }
    }
}

/// One section's title and body in one language.
pub struct SectionText {
    pub title: &'static str,
    pub body: &'static str,
}

/// Text of a section in a language.
pub fn section_text(section: Section, language: Language) -> SectionText {
    let (title, body) = match (section, language) {
        // TODO(owner content): English texts, `assets/content/en/`.
        (Section::About, Language::En) => (
            "Who am I?",
            "TODO(owner content): English introduction, from assets/content/en/about.md.",
        ),
        (Section::Cv, Language::En) => (
            "Curriculum Vitae",
            "TODO(owner content): English CV, from assets/content/en/cv.md.",
        ),
        (Section::Projects, Language::En) => (
            "Projects",
            "TODO(owner content): English project list, from assets/content/en/projects.md.",
        ),
        (Section::Contact, Language::En) => (
            "Contact",
            "TODO(owner content): English contact links, from assets/content/en/contact.md.",
        ),
        // TODO(owner content): Spanish texts, `assets/content/es/`.
        (Section::About, Language::Es) => (
            "¿Quién soy?",
            "TODO(owner content): texto de presentación en español, desde assets/content/es/about.md.",
        ),
        (Section::Cv, Language::Es) => (
            "Currículum",
            "TODO(owner content): currículum en español, desde assets/content/es/cv.md.",
        ),
        (Section::Projects, Language::Es) => (
            "Proyectos",
            "TODO(owner content): proyectos en español, desde assets/content/es/projects.md.",
        ),
        (Section::Contact, Language::Es) => (
            "Contacto",
            "TODO(owner content): contacto en español, desde assets/content/es/contact.md.",
        ),
        // TODO(owner content): Catalan texts, `assets/content/ca/`.
        (Section::About, Language::Ca) => (
            "Qui soc?",
            "TODO(owner content): text de presentació en català, des de assets/content/ca/about.md.",
        ),
        (Section::Cv, Language::Ca) => (
            "Currículum",
            "TODO(owner content): currículum en català, des de assets/content/ca/cv.md.",
        ),
        (Section::Projects, Language::Ca) => (
            "Projectes",
            "TODO(owner content): projectes en català, des de assets/content/ca/projects.md.",
        ),
        (Section::Contact, Language::Ca) => (
            "Contacte",
            "TODO(owner content): contacte en català, des de assets/content/ca/contact.md.",
        ),
    };
    SectionText { title, body }
}
