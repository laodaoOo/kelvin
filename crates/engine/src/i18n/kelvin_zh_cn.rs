use std::collections::HashMap;
use std::sync::LazyLock;

const DATA: &str = include_str!("kelvin_zh_cn.tsv");

static ENTRIES: LazyLock<HashMap<&'static str, &'static str>> = LazyLock::new(|| {
    DATA.lines()
        .filter_map(|line| line.split_once('\t'))
        .filter(|(from, to)| !from.is_empty() && !to.is_empty())
        .collect()
});

pub fn lookup(message: &str) -> Option<&'static str> {
    ENTRIES.get(message).copied()
}
