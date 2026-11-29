use std::collections::HashMap;
use std::sync::OnceLock;

const UNIT_PAIRS: [(&str, u64); 10] = [
    ("week", 604_800),
    ("w", 604_800),
    ("day", 86_400),
    ("d", 86_400),
    ("hour", 3_600),
    ("h", 3_600),
    ("min", 60),
    ("m", 60),
    ("sec", 1),
    ("s", 1),
];

static TABLE: OnceLock<UnitTable> = OnceLock::new();

/// Suffix index shared by every parser call in the process.
pub struct UnitTable {
    by_suffix: HashMap<&'static str, u64>,
}

impl UnitTable {
    fn build() -> Self {
        let mut by_suffix = HashMap::with_capacity(UNIT_PAIRS.len());
        for (suffix, multiplier) in UNIT_PAIRS {
            by_suffix.insert(suffix, multiplier);
        }
        UnitTable { by_suffix }
    }

    /// Seconds per unit, or `None` when the suffix is not known.
    pub fn lookup(&self, suffix: &str) -> Option<u64> {
        self.by_suffix.get(suffix).copied()
    }
}

/// Lazily built table; the first parse pays for the insert loop.
pub fn table() -> &'static UnitTable {
    TABLE.get_or_init(UnitTable::build)
}
