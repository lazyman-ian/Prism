/// Pricing per 1M tokens (Anthropic official, as of 2026-02)
struct ModelPricing {
    input: f64,
    output: f64,
    cache_create: f64,
    cache_read: f64,
}

fn normalize_model_name(model: &str) -> &str {
    let lower = model.to_ascii_lowercase();
    if lower.contains("opus") {
        "opus"
    } else if lower.contains("haiku") {
        "haiku"
    } else {
        "sonnet"
    }
}

fn model_pricing(model: &str) -> ModelPricing {
    match normalize_model_name(model) {
        "opus" => ModelPricing {
            input: 15.0,
            output: 75.0,
            cache_create: 18.75,
            cache_read: 1.50,
        },
        "haiku" => ModelPricing {
            input: 0.80,
            output: 4.0,
            cache_create: 1.0,
            cache_read: 0.08,
        },
        _ => ModelPricing {
            input: 3.0,
            output: 15.0,
            cache_create: 3.75,
            cache_read: 0.30,
        },
    }
}

pub fn calculate_cost(
    model: &str,
    input_tokens: i64,
    output_tokens: i64,
    cache_creation_tokens: i64,
    cache_read_tokens: i64,
) -> f64 {
    let pricing = model_pricing(model);
    let per_m = 1_000_000.0;

    (input_tokens as f64 / per_m) * pricing.input
        + (output_tokens as f64 / per_m) * pricing.output
        + (cache_creation_tokens as f64 / per_m) * pricing.cache_create
        + (cache_read_tokens as f64 / per_m) * pricing.cache_read
}

pub fn calculate_cache_savings(model: &str, cache_read_tokens: i64) -> f64 {
    let pricing = model_pricing(model);
    let per_m = 1_000_000.0;
    let full_cost = (cache_read_tokens as f64 / per_m) * pricing.input;
    let cached_cost = (cache_read_tokens as f64 / per_m) * pricing.cache_read;
    full_cost - cached_cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_model_name() {
        assert_eq!(normalize_model_name("claude-sonnet-4-5-20250929"), "sonnet");
        assert_eq!(normalize_model_name("claude-opus-4-6"), "opus");
        assert_eq!(normalize_model_name("claude-haiku-3-5"), "haiku");
        assert_eq!(normalize_model_name("unknown-model"), "sonnet");
        assert_eq!(normalize_model_name(""), "sonnet");
    }

    #[test]
    fn test_calculate_cost_sonnet() {
        let cost = calculate_cost("claude-sonnet-4-5-20250929", 1_000_000, 1_000_000, 0, 0);
        let expected = 3.0 + 15.0; // $3/M input + $15/M output
        assert!((cost - expected).abs() < 0.001);
    }

    #[test]
    fn test_calculate_cost_opus() {
        let cost = calculate_cost("claude-opus-4-6", 1_000_000, 1_000_000, 0, 0);
        let expected = 15.0 + 75.0;
        assert!((cost - expected).abs() < 0.001);
    }

    #[test]
    fn test_calculate_cost_haiku() {
        let cost = calculate_cost("claude-haiku-3-5", 1_000_000, 1_000_000, 0, 0);
        let expected = 0.80 + 4.0;
        assert!((cost - expected).abs() < 0.001);
    }

    #[test]
    fn test_calculate_cost_with_cache() {
        let cost = calculate_cost("claude-sonnet-4-5-20250929", 100, 50, 500_000, 200_000);
        let expected = (100.0 / 1e6) * 3.0
            + (50.0 / 1e6) * 15.0
            + (500_000.0 / 1e6) * 3.75
            + (200_000.0 / 1e6) * 0.30;
        assert!((cost - expected).abs() < 0.0001);
    }

    #[test]
    fn test_calculate_cost_zero_tokens() {
        let cost = calculate_cost("claude-sonnet-4-5-20250929", 0, 0, 0, 0);
        assert!((cost - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_calculate_cache_savings_sonnet() {
        let savings = calculate_cache_savings("claude-sonnet-4-5-20250929", 1_000_000);
        // Full: $3/M, Cached: $0.30/M => savings = $2.70
        let expected = 3.0 - 0.30;
        assert!((savings - expected).abs() < 0.001);
    }

    #[test]
    fn test_calculate_cache_savings_opus() {
        let savings = calculate_cache_savings("claude-opus-4-6", 1_000_000);
        let expected = 15.0 - 1.50;
        assert!((savings - expected).abs() < 0.001);
    }

    #[test]
    fn test_calculate_cache_savings_zero() {
        let savings = calculate_cache_savings("claude-sonnet-4-5-20250929", 0);
        assert!((savings - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn test_unknown_model_defaults_to_sonnet() {
        let cost = calculate_cost("some-future-model-v99", 1_000_000, 0, 0, 0);
        assert!((cost - 3.0).abs() < 0.001);
    }
}
