use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::i18n::Locale;

#[derive(Debug, Clone, Deserialize)]
pub struct HelpSnippet {
    pub title: String,
    pub code: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HelpDoc {
    pub id: String,
    pub category: String,
    pub title_en: String,
    pub title_tr: String,
    pub summary_en: String,
    pub summary_tr: String,
    pub markdown: String,
    #[serde(default)]
    pub snippets: Vec<HelpSnippet>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct HelpIndex {
    pub version: u32,
    pub source: String,
    pub total_documents: usize,
    pub total_categories: usize,
    pub categories: BTreeMap<String, usize>,
    pub total_snippets: usize,
    pub documents: Vec<HelpDoc>,
}

impl HelpDoc {
    pub fn title(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.title_en,
            Locale::Tr => &self.title_tr,
        }
    }

    pub fn summary(&self, locale: Locale) -> &str {
        match locale {
            Locale::En => &self.summary_en,
            Locale::Tr => &self.summary_tr,
        }
    }
}

static HELP_INDEX: OnceLock<HelpIndex> = OnceLock::new();

pub fn help_index() -> &'static HelpIndex {
    HELP_INDEX.get_or_init(|| {
        let raw = include_str!("../data/help_index.json");
        serde_json::from_str(raw).expect("embedded help_index.json must be valid")
    })
}

pub fn search_docs(query: &str, category: Option<&str>, locale: Locale) -> Vec<&'static HelpDoc> {
    let idx = help_index();
    let q = query.trim().to_lowercase();
    let cat_filter = category.map(|c| c.trim()).filter(|c| !c.is_empty() && *c != "all");

    let mut scored: Vec<(u8, &'static HelpDoc)> = idx
        .documents
        .iter()
        .filter(|doc| cat_filter.is_none_or(|c| doc.category.eq_ignore_ascii_case(c)))
        .filter_map(|doc| {
            if q.is_empty() {
                return Some((0, doc));
            }
            let title = doc.title(locale).to_lowercase();
            let summary = doc.summary(locale).to_lowercase();
            let id_lower = doc.id.to_lowercase();
            if title == q || id_lower == q {
                Some((4, doc))
            } else if title.contains(&q) || id_lower.contains(&q) {
                Some((3, doc))
            } else if summary.contains(&q) {
                Some((2, doc))
            } else if doc.markdown.to_lowercase().contains(&q) {
                Some((1, doc))
            } else {
                None
            }
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    scored.into_iter().map(|(_, doc)| doc).collect()
}

pub fn find_doc_for_token(token: &str) -> Option<&'static HelpDoc> {
    let clean = token.trim().trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_');
    if clean.is_empty() {
        return None;
    }
    let upper = clean.to_ascii_uppercase();
    let idx = help_index();

    // Direct match on instruction/interrupt reference docs first
    if upper == "INT" || upper.starts_with("INT") {
        if let Some(doc) = idx.documents.iter().find(|d| d.id == "8086_bios_and_dos_interrupts") {
            return Some(doc);
        }
    }

    // Prefer reference category docs whose markdown or title mentions the opcode/token
    let lower = clean.to_ascii_lowercase();
    if let Some(doc) = idx.documents.iter().find(|d| {
        d.category == "reference"
            && (d.title_en.to_ascii_lowercase().contains(&lower)
                || d.markdown.to_ascii_uppercase().contains(&format!("\n{upper} "))
                || d.markdown.to_ascii_uppercase().contains(&format!("`{upper}`"))
                || d.markdown.to_ascii_uppercase().contains(&upper))
    }) {
        return Some(doc);
    }

    // Fallback to any doc matching the token
    search_docs(clean, None, Locale::En).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_embedded_help_index() {
        let idx = help_index();
        assert_eq!(idx.total_documents, 35);
        assert_eq!(idx.documents.len(), 35);
        assert_eq!(idx.total_categories, 5);
    }

    #[test]
    fn search_docs_filters_by_query_and_category() {
        let hits = search_docs("MOV", None, Locale::En);
        assert!(!hits.is_empty());

        let ref_hits = search_docs("INT", Some("reference"), Locale::Tr);
        assert!(!ref_hits.is_empty());
        assert!(ref_hits.iter().all(|d| d.category == "reference"));
    }

    #[test]
    fn find_doc_for_token_resolves_mov_and_int() {
        assert!(find_doc_for_token("MOV").is_some());
        assert!(find_doc_for_token("INT").is_some());
        assert!(find_doc_for_token("").is_none());
    }
}
