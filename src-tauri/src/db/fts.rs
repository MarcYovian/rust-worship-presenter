const MAX_FTS_TOKENS: usize = 16;

/// Converts arbitrary user search input into a safe SQLite FTS5 prefix MATCH expression.
///
/// Splits on non-alphanumeric Unicode boundaries (matching `unicode61` tokenization) and
/// wraps every token in double quotes with a trailing prefix wildcard (`"token"*`).
/// This neutralizes all FTS5 syntax operators (`AND`, `OR`, `NOT`, `NEAR`, `:`, `-`, `*`,
/// `(`, `)`, `"`, `^`) so user queries can never trigger FTS5 syntax errors or injection.
pub fn build_fts5_prefix_query(raw: &str) -> Option<String> {
    let tokens: Vec<String> = raw
        .split(|c: char| !c.is_alphanumeric())
        .filter(|tok| !tok.is_empty())
        .take(MAX_FTS_TOKENS)
        .map(|tok| format!("\"{}\"*", tok))
        .collect();

    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitizes_fts5_operators_and_punctuation() {
        assert_eq!(
            build_fts5_prefix_query("Besar Setia-Mu"),
            Some("\"Besar\"* \"Setia\"* \"Mu\"*".to_string())
        );
        assert_eq!(
            build_fts5_prefix_query("\"kasih\" OR NOT title:foo (bar) * ^ -baz"),
            Some("\"kasih\"* \"OR\"* \"NOT\"* \"title\"* \"foo\"* \"bar\"* \"baz\"*".to_string())
        );
        assert_eq!(build_fts5_prefix_query("   --- *** \"\"\"   "), None);
        assert_eq!(build_fts5_prefix_query(""), None);
    }
}
