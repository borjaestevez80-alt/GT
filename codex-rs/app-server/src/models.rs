use codex_app_server_protocol::Model;
use codex_protocol::config_types::ReasoningEffort;

const MODEL_ORDER: &[&str] = &["gpt-5-codex", "gpt-5"];
const DEFAULT_MODEL_SLUG: &str = "gpt-5";
pub const DEFAULT_REASONING_EFFORT: ReasoningEffort = ReasoningEffort::Medium;

pub fn codex_models() -> Vec<Model> {
    MODEL_ORDER.iter().map(|slug| build_model(slug)).collect()
}

fn build_model(slug: &str) -> Model {
    let (display_name, version, description) = model_metadata(slug);
    Model {
        id: slug.to_string(),
        display_name: display_name.to_string(),
        version: version.to_string(),
        description: description.to_string(),
        supported_reasoning_efforts: model_supported_efforts(slug).to_vec(),
        default_reasoning_effort: DEFAULT_REASONING_EFFORT,
        is_default: slug == DEFAULT_MODEL_SLUG,
    }
}

fn model_metadata(slug: &str) -> (&'static str, &'static str, &'static str) {
    match slug {
        "gpt-5-codex" => (
            "GPT-5 Codex",
            "latest",
            "Specialized GPT-5 variant optimized for coding workflows with tool-aware reasoning.",
        ),
        "gpt-5" => (
            "GPT-5",
            "latest",
            "Recommended general-purpose GPT-5 model with the full range of reasoning efforts.",
        ),
        _ => ("", "", ""),
    }
}

fn model_supported_efforts(slug: &str) -> &'static [ReasoningEffort] {
    match slug {
        "gpt-5-codex" => &[
            ReasoningEffort::Low,
            ReasoningEffort::Medium,
            ReasoningEffort::High,
        ],
        "gpt-5" => &[
            ReasoningEffort::Minimal,
            ReasoningEffort::Low,
            ReasoningEffort::Medium,
            ReasoningEffort::High,
        ],
        _ => &[],
    }
}
