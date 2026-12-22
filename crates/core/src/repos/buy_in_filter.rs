use rusqlite::types::Value as SqlValue;

/// Keep legacy single-stake queries fast; a selected list is one bound JSON parameter.
/// IN treats duplicates as one stake and cannot multiply hands.
pub(crate) fn buy_in_clause(
    single: Option<f64>,
    multiple: Option<&[f64]>,
) -> Option<(&'static str, &'static str, SqlValue)> {
    if let Some(values) = multiple {
        let values: Vec<f64> = values.iter().copied().filter(|v| v.is_finite() && *v > 0.0).collect();
        return Some(("h.buy_in IN (SELECT value FROM json_each(@buyIns))", "@buyIns", SqlValue::Text(serde_json::json!(values).to_string())));
    }
    single.map(|value| ("h.buy_in = @buyIn", "@buyIn", SqlValue::Real(value)))
}
