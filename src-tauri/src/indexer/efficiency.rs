use std::collections::HashSet;

use crate::models::{TokenUsage, ToolUse};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EfficiencyScore {
    pub session_id: String,
    pub overall_score: f64,
    pub cost_efficiency: f64,
    pub tool_effectiveness: f64,
    pub iteration_quality: f64,
    pub time_utilization: f64,
}

pub fn calculate_efficiency(
    session_id: &str,
    message_count: i32,
    user_message_count: i32,
    duration_ms: Option<i64>,
    token_usages: &[TokenUsage],
    tool_uses: &[ToolUse],
) -> EfficiencyScore {
    let ce = cost_efficiency_score(token_usages, message_count);
    let te = tool_effectiveness_score(tool_uses);
    let iq = iteration_quality_score(tool_uses, user_message_count, message_count);
    let tu = time_utilization_score(message_count, duration_ms, token_usages);

    let overall = 0.30 * ce + 0.25 * te + 0.25 * iq + 0.20 * tu;

    EfficiencyScore {
        session_id: session_id.to_string(),
        overall_score: clamp(overall, 0.0, 100.0),
        cost_efficiency: clamp(ce, 0.0, 100.0),
        tool_effectiveness: clamp(te, 0.0, 100.0),
        iteration_quality: clamp(iq, 0.0, 100.0),
        time_utilization: clamp(tu, 0.0, 100.0),
    }
}

fn clamp(val: f64, min: f64, max: f64) -> f64 {
    val.max(min).min(max)
}

fn normalize(val: f64, min: f64, max: f64) -> f64 {
    clamp((val - min) / (max - min), 0.0, 1.0)
}

fn cost_efficiency_score(token_usages: &[TokenUsage], message_count: i32) -> f64 {
    if token_usages.is_empty() {
        return 50.0;
    }

    let total_input: i64 = token_usages.iter().map(|u| u.input_tokens).sum();
    let total_output: i64 = token_usages.iter().map(|u| u.output_tokens).sum();
    let total_cache_creation: i64 = token_usages.iter().map(|u| u.cache_creation_tokens).sum();
    let total_cache_read: i64 = token_usages.iter().map(|u| u.cache_read_tokens).sum();
    let total_cost: f64 = token_usages.iter().map(|u| u.cost_usd).sum();

    let total_tokens = total_input + total_output + total_cache_creation + total_cache_read;

    let cache_hit_rate = total_cache_read as f64
        / (total_input + total_cache_read + total_cache_creation + 1) as f64;

    let output_ratio = total_output as f64 / (total_tokens + 1) as f64;

    let cost_per_message = total_cost / (message_count + 1) as f64;

    40.0 * cache_hit_rate
        + 30.0 * (1.0 - normalize(cost_per_message, 0.0, 0.5))
        + 30.0 * output_ratio
}

fn tool_effectiveness_score(tool_uses: &[ToolUse]) -> f64 {
    if tool_uses.is_empty() {
        return 50.0;
    }

    let total_tools = tool_uses.len();
    let successful_tools = tool_uses.iter().filter(|t| t.success == Some(true)).count();

    let unique_tools: HashSet<&str> = tool_uses.iter().map(|t| t.tool_name.as_str()).collect();

    let success_rate = successful_tools as f64 / (total_tools + 1) as f64;
    let tool_diversity = unique_tools.len() as f64 / std::cmp::min(10, total_tools + 1) as f64;

    60.0 * success_rate + 40.0 * tool_diversity.min(1.0)
}

fn iteration_quality_score(
    tool_uses: &[ToolUse],
    user_message_count: i32,
    total_messages: i32,
) -> f64 {
    if tool_uses.is_empty() && total_messages == 0 {
        return 50.0;
    }

    let total_tools = tool_uses.len();
    let consecutive_failures = count_consecutive_same_tool_failures(tool_uses);

    let retry_rate = consecutive_failures as f64 / (total_tools + 1) as f64;
    let conversation_depth = user_message_count as f64 / (total_messages + 1) as f64;

    50.0 * (1.0 - retry_rate) + 50.0 * (conversation_depth * 3.0).min(1.0)
}

fn count_consecutive_same_tool_failures(tool_uses: &[ToolUse]) -> usize {
    let mut count = 0;
    let mut i = 1;
    while i < tool_uses.len() {
        if tool_uses[i].tool_name == tool_uses[i - 1].tool_name
            && tool_uses[i].success != Some(true)
            && tool_uses[i - 1].success != Some(true)
        {
            count += 1;
        }
        i += 1;
    }
    count
}

fn time_utilization_score(
    message_count: i32,
    duration_ms: Option<i64>,
    token_usages: &[TokenUsage],
) -> f64 {
    let duration = match duration_ms {
        Some(d) if d > 0 => d,
        _ => return 50.0,
    };

    let message_time_span = if token_usages.len() >= 2 {
        let min_ts = token_usages.iter().map(|u| u.timestamp).min().unwrap_or(0);
        let max_ts = token_usages.iter().map(|u| u.timestamp).max().unwrap_or(0);
        (max_ts - min_ts).max(0)
    } else {
        0
    };

    let active_ratio = clamp(message_time_span as f64 / (duration + 1) as f64, 0.0, 1.0);
    let duration_minutes = duration as f64 / 60_000.0;
    let throughput = message_count as f64 / (duration_minutes + 1.0);

    50.0 * active_ratio + 50.0 * (throughput / 10.0).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_token_usage(
        session_id: &str,
        input: i64,
        output: i64,
        cache_create: i64,
        cache_read: i64,
        cost: f64,
        timestamp: i64,
    ) -> TokenUsage {
        TokenUsage {
            id: 0,
            session_id: session_id.to_string(),
            message_index: 0,
            model: "claude-sonnet-4".to_string(),
            input_tokens: input,
            output_tokens: output,
            cache_creation_tokens: cache_create,
            cache_read_tokens: cache_read,
            cost_usd: cost,
            timestamp,
        }
    }

    fn make_tool_use(
        session_id: &str,
        tool_name: &str,
        success: Option<bool>,
        timestamp: i64,
    ) -> ToolUse {
        ToolUse {
            id: 0,
            session_id: session_id.to_string(),
            tool_name: tool_name.to_string(),
            timestamp,
            duration_ms: Some(100),
            input_preview: None,
            success,
        }
    }

    #[test]
    fn test_empty_session_defaults() {
        let score = calculate_efficiency("empty", 0, 0, None, &[], &[]);
        assert!(score.overall_score >= 0.0 && score.overall_score <= 100.0);
        assert_eq!(score.cost_efficiency, 50.0);
        assert_eq!(score.tool_effectiveness, 50.0);
        assert_eq!(score.iteration_quality, 50.0);
        assert_eq!(score.time_utilization, 50.0);
    }

    #[test]
    fn test_high_cache_hit_cost_efficiency() {
        let usages = vec![
            make_token_usage("s1", 100, 500, 50, 5000, 0.01, 1000),
            make_token_usage("s1", 100, 500, 50, 5000, 0.01, 2000),
        ];
        let score = calculate_efficiency("s1", 10, 5, Some(60000), &usages, &[]);
        assert!(
            score.cost_efficiency > 60.0,
            "High cache hit should produce high cost_efficiency, got {}",
            score.cost_efficiency
        );
    }

    #[test]
    fn test_all_tools_succeed_effectiveness() {
        let tools = vec![
            make_tool_use("s1", "Read", Some(true), 1000),
            make_tool_use("s1", "Write", Some(true), 2000),
            make_tool_use("s1", "Grep", Some(true), 3000),
            make_tool_use("s1", "Bash", Some(true), 4000),
            make_tool_use("s1", "Edit", Some(true), 5000),
        ];
        let score = calculate_efficiency("s1", 10, 5, Some(60000), &[], &tools);
        assert!(
            score.tool_effectiveness > 70.0,
            "All tools succeeding with diversity should give high effectiveness, got {}",
            score.tool_effectiveness
        );
    }

    #[test]
    fn test_no_retries_iteration_quality() {
        let tools = vec![
            make_tool_use("s1", "Read", Some(true), 1000),
            make_tool_use("s1", "Write", Some(true), 2000),
            make_tool_use("s1", "Grep", Some(true), 3000),
        ];
        let score = calculate_efficiency("s1", 20, 10, Some(60000), &[], &tools);
        assert!(
            score.iteration_quality > 70.0,
            "No retries + good conversation depth should give high iteration_quality, got {}",
            score.iteration_quality
        );
    }

    #[test]
    fn test_many_retries_low_iteration_quality() {
        let tools = vec![
            make_tool_use("s1", "Bash", Some(false), 1000),
            make_tool_use("s1", "Bash", Some(false), 2000),
            make_tool_use("s1", "Bash", Some(false), 3000),
            make_tool_use("s1", "Bash", Some(false), 4000),
            make_tool_use("s1", "Bash", Some(false), 5000),
        ];
        let score = calculate_efficiency("s1", 6, 1, Some(60000), &[], &tools);
        assert!(
            score.iteration_quality < 50.0,
            "Many consecutive failures should give low iteration_quality, got {}",
            score.iteration_quality
        );
    }

    #[test]
    fn test_active_session_time_utilization() {
        let usages = vec![
            make_token_usage("s1", 100, 100, 0, 0, 0.01, 1000),
            make_token_usage("s1", 100, 100, 0, 0, 0.01, 50000),
        ];
        let score = calculate_efficiency("s1", 20, 10, Some(60000), &usages, &[]);
        assert!(
            score.time_utilization > 40.0,
            "Active session should have reasonable time_utilization, got {}",
            score.time_utilization
        );
    }

    #[test]
    fn test_zero_duration_time_utilization() {
        let score = calculate_efficiency("s1", 10, 5, Some(0), &[], &[]);
        assert_eq!(score.time_utilization, 50.0);
    }

    #[test]
    fn test_none_duration_time_utilization() {
        let score = calculate_efficiency("s1", 10, 5, None, &[], &[]);
        assert_eq!(score.time_utilization, 50.0);
    }

    #[test]
    fn test_scores_clamped_0_100() {
        let usages = vec![make_token_usage("s1", 0, 0, 0, 0, 100.0, 1000)];
        let tools = vec![
            make_tool_use("s1", "Bash", Some(false), 1000),
            make_tool_use("s1", "Bash", Some(false), 2000),
        ];
        let score = calculate_efficiency("s1", 1, 0, Some(1), &usages, &tools);
        assert!(score.overall_score >= 0.0 && score.overall_score <= 100.0);
        assert!(score.cost_efficiency >= 0.0 && score.cost_efficiency <= 100.0);
        assert!(score.tool_effectiveness >= 0.0 && score.tool_effectiveness <= 100.0);
        assert!(score.iteration_quality >= 0.0 && score.iteration_quality <= 100.0);
        assert!(score.time_utilization >= 0.0 && score.time_utilization <= 100.0);
    }

    #[test]
    fn test_overall_weighted_formula() {
        let score = calculate_efficiency("s1", 0, 0, None, &[], &[]);
        let expected = 0.30 * 50.0 + 0.25 * 50.0 + 0.25 * 50.0 + 0.20 * 50.0;
        assert!(
            (score.overall_score - expected).abs() < 0.01,
            "Overall should be weighted sum: expected {}, got {}",
            expected,
            score.overall_score
        );
    }

    #[test]
    fn test_single_tool_use_no_panic() {
        let tools = vec![make_tool_use("s1", "Read", Some(true), 1000)];
        let score = calculate_efficiency("s1", 5, 2, Some(30000), &[], &tools);
        assert!(score.tool_effectiveness > 0.0);
    }

    #[test]
    fn test_consecutive_failure_counting() {
        let tools = vec![
            make_tool_use("s1", "Bash", Some(false), 1000),
            make_tool_use("s1", "Bash", Some(false), 2000),
            make_tool_use("s1", "Read", Some(true), 3000),
            make_tool_use("s1", "Bash", Some(false), 4000),
            make_tool_use("s1", "Bash", Some(false), 5000),
        ];
        let count = count_consecutive_same_tool_failures(&tools);
        assert_eq!(count, 2);
    }

    #[test]
    fn test_normalize_function() {
        assert_eq!(normalize(0.25, 0.0, 0.5), 0.5);
        assert_eq!(normalize(0.0, 0.0, 0.5), 0.0);
        assert_eq!(normalize(0.5, 0.0, 0.5), 1.0);
        assert_eq!(normalize(1.0, 0.0, 0.5), 1.0); // clamped
        assert_eq!(normalize(-1.0, 0.0, 0.5), 0.0); // clamped
    }

    #[test]
    fn test_mixed_success_failure_tools() {
        let tools = vec![
            make_tool_use("s1", "Read", Some(true), 1000),
            make_tool_use("s1", "Bash", Some(false), 2000),
            make_tool_use("s1", "Write", Some(true), 3000),
            make_tool_use("s1", "Grep", None, 4000),
        ];
        let score = calculate_efficiency("s1", 10, 5, Some(60000), &[], &tools);
        assert!(score.tool_effectiveness > 0.0 && score.tool_effectiveness < 100.0);
    }
}
