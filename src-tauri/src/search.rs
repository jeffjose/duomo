use crate::apps::AppEntry;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher};

const MAX_RESULTS: usize = 7;

pub fn fuzzy_search(query: &str, apps: &[AppEntry]) -> Vec<AppEntry> {
    if query.is_empty() {
        return apps.iter().take(MAX_RESULTS).cloned().collect();
    }

    let mut matcher = Matcher::new(Config::DEFAULT);
    let pattern = Pattern::parse(query, CaseMatching::Smart, Normalization::Smart);

    let names: Vec<&str> = apps.iter().map(|a| a.name.as_str()).collect();
    let scored = pattern.match_list(names, &mut matcher);

    scored
        .into_iter()
        .take(MAX_RESULTS)
        .filter_map(|(matched_name, _score)| {
            apps.iter().find(|a| a.name.as_str() == matched_name).cloned()
        })
        .collect()
}
