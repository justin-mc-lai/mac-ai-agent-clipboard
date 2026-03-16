use std::sync::OnceLock;

use serde::Deserialize;

const IMPORTED_CATALOG_JSON: &str = include_str!("../gen/prompt-catalog.latest.json");

#[derive(Debug, Clone)]
pub struct ImportedCategorySeed {
    pub id: String,
    pub slug: String,
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct ImportedPromptSeed {
    pub id: String,
    pub title: String,
    pub body: String,
    pub category_id: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone)]
struct ImportedSkillCatalog {
    categories: Vec<ImportedCategorySeed>,
    prompts: Vec<ImportedPromptSeed>,
}

#[derive(Debug, Deserialize)]
struct RawCatalog {
    categories: Vec<RawCategory>,
    prompts: Vec<RawPrompt>,
}

#[derive(Debug, Deserialize)]
struct RawCategory {
    id: String,
    slug: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct RawPrompt {
    id: String,
    title: String,
    category_id: String,
    command_template: String,
    tags: Vec<String>,
}

static IMPORTED_SKILL_CATALOG: OnceLock<ImportedSkillCatalog> = OnceLock::new();

fn catalog() -> &'static ImportedSkillCatalog {
    IMPORTED_SKILL_CATALOG.get_or_init(|| {
        let raw: RawCatalog = serde_json::from_str(IMPORTED_CATALOG_JSON)
            .expect("prompt catalog latest json should be valid");
        ImportedSkillCatalog {
            categories: raw
                .categories
                .into_iter()
                .map(|category| ImportedCategorySeed {
                    id: category.id,
                    slug: category.slug,
                    name: category.name,
                })
                .collect(),
            prompts: raw
                .prompts
                .into_iter()
                .map(|prompt| ImportedPromptSeed {
                    id: prompt.id,
                    title: prompt.title,
                    body: prompt.command_template,
                    category_id: prompt.category_id,
                    tags: prompt.tags,
                })
                .collect(),
        }
    })
}

pub fn imported_skill_categories() -> &'static [ImportedCategorySeed] {
    &catalog().categories
}

pub fn imported_skill_prompts() -> &'static [ImportedPromptSeed] {
    &catalog().prompts
}

#[cfg(test)]
mod tests {
    use super::{imported_skill_categories, imported_skill_prompts};

    #[test]
    fn imported_catalog_should_only_expose_command_templates() {
        let categories = imported_skill_categories();
        let prompts = imported_skill_prompts();
        assert_eq!(categories.len(), 4);
        assert!(!prompts.is_empty());
        assert!(prompts
            .iter()
            .all(|prompt| prompt.tags.iter().any(|tag| tag == "command-template")));
        assert!(prompts.iter().all(|prompt| {
            prompt
                .body
                .lines()
                .filter(|line| !line.trim().is_empty())
                .all(|line| {
                    let trimmed = line.trim();
                    trimmed.starts_with("beacon ")
                        || trimmed.starts_with("omx ")
                        || trimmed.starts_with("omc ")
                        || trimmed.starts_with('$')
                        || trimmed.starts_with('/')
                        || trimmed.starts_with("autopilot:")
                        || trimmed.starts_with("ralph:")
                        || trimmed.starts_with("TEAM_NAME=")
                        || trimmed.starts_with("ROLO_DEV=")
                        || trimmed.starts_with("$ROLO_DEV")
                        || trimmed.starts_with("\"$ROLO_DEV\"")
                        || trimmed.starts_with('[')
                        || trimmed.starts_with("./rolo-dev/scripts/rolo_dev.sh")
                })
        }));
    }
}
