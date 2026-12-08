//! Word-based ("1337 speak") commit hash prefixes.
//!
//! Words from a dictionary are rewritten into hex using letter-for-digit
//! substitutions, e.g. `coffees` -> `c0ffee5`, and several words can be glued
//! together to fill the requested prefix length.

use std::{
    collections::{hash_map::RandomState, HashMap, HashSet},
    fs,
    hash::{BuildHasher, Hasher},
    io::{self, Write},
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const DEFAULT_WORDLIST: &str = "/usr/share/dict/words";
pub const DEFAULT_LENGTH: usize = 7;
const MIN_WORD_LEN: usize = 2;

/// Every hex digit a letter may become. Letters that are already hex digits
/// keep themselves as an option.
fn leet(c: char) -> &'static [char] {
    match c {
        'a' => &['a', '4'],
        'b' => &['b', '8', '6'],
        'c' => &['c'],
        'd' => &['d'],
        'e' => &['e', '3'],
        'f' => &['f'],
        'g' => &['9', '6'],
        'i' | 'l' => &['1'],
        'o' => &['0'],
        'q' => &['9'],
        's' => &['5'],
        't' => &['7'],
        'z' => &['2'],
        _ => &[],
    }
}

pub struct Rng(u64);

impl Rng {
    pub fn new() -> Self {
        let mut h = RandomState::new().build_hasher();
        h.write_u128(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos()),
        );
        Rng(h.finish() | 1)
    }

    pub fn below(&mut self, n: usize) -> usize {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 11) as usize % n
    }
}

/// Dictionary words that can be written entirely in hex-leet, indexed by length.
pub struct Dictionary {
    by_len: HashMap<usize, Vec<String>>,
}

impl Dictionary {
    pub fn load(path: &Path, max_len: usize) -> io::Result<Self> {
        let text = fs::read_to_string(path)?;
        let mut seen = HashSet::new();
        let mut by_len: HashMap<usize, Vec<String>> = HashMap::new();
        for word in text.lines().map(str::to_ascii_lowercase) {
            let len = word.len();
            if (MIN_WORD_LEN..=max_len).contains(&len)
                && word.chars().all(|c| !leet(c).is_empty())
                && seen.insert(word.clone())
            {
                by_len.entry(len).or_default().push(word);
            }
        }
        Ok(Dictionary { by_len })
    }

    pub fn is_empty(&self) -> bool {
        self.by_len.is_empty()
    }

    pub fn word_count(&self) -> usize {
        self.by_len.values().map(Vec::len).sum()
    }

    /// Picks random words whose lengths sum to `len`, or `None` if the dice
    /// landed on a split that has no words.
    fn pick_words(&self, rng: &mut Rng, len: usize) -> Option<Vec<&str>> {
        let mut words = Vec::new();
        let mut remaining = len;
        while remaining > 0 {
            // Leave either nothing or at least a minimum-length word behind.
            let options: Vec<usize> = (MIN_WORD_LEN..=remaining)
                .filter(|k| remaining - k == 0 || remaining - k >= MIN_WORD_LEN)
                .filter(|k| self.by_len.contains_key(k))
                .collect();
            if options.is_empty() {
                return None;
            }
            // Favor fewer, longer words: a full-length word is weighted heavily.
            let k = if options.contains(&remaining) && rng.below(3) == 0 {
                remaining
            } else {
                options[rng.below(options.len())]
            };
            let list = &self.by_len[&k];
            words.push(list[rng.below(list.len())].as_str());
            remaining -= k;
        }
        Some(words)
    }

    /// Returns `(phrase, hex_prefix)`, e.g. `("dead beef", "deadbeef")`.
    pub fn random_prefix(&self, rng: &mut Rng, len: usize) -> Option<(String, String)> {
        let words = self.pick_words(rng, len)?;
        let hex = words
            .iter()
            .flat_map(|w| w.chars())
            .map(|c| {
                let options = leet(c);
                options[rng.below(options.len())]
            })
            .collect();
        Some((words.join(" "), hex))
    }
}

/// Append-only record of prefixes already handed out.
pub struct Ledger {
    path: std::path::PathBuf,
    entries: Vec<(String, String, String)>,
}

impl Ledger {
    pub fn load(path: std::path::PathBuf) -> Self {
        let entries = fs::read_to_string(&path)
            .unwrap_or_default()
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '\t');
                Some((
                    parts.next()?.to_string(),
                    parts.next()?.to_string(),
                    parts.next().unwrap_or_default().to_string(),
                ))
            })
            .collect();
        Ledger { path, entries }
    }

    pub fn contains(&self, prefix: &str) -> bool {
        self.entries.iter().any(|(p, _, _)| p == prefix)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn record(&mut self, prefix: &str, phrase: &str, hash: &str) -> io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{prefix}\t{phrase}\t{hash}")?;
        self.entries
            .push((prefix.into(), phrase.into(), hash.into()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dict(words: &[&str]) -> Dictionary {
        let mut by_len: HashMap<usize, Vec<String>> = HashMap::new();
        for w in words {
            by_len.entry(w.len()).or_default().push(w.to_string());
        }
        Dictionary { by_len }
    }

    #[test]
    fn prefixes_are_hex_and_right_length() {
        let d = dict(&["coffees", "dead", "beef", "good", "bad"]);
        let mut rng = Rng::new();
        for _ in 0..200 {
            let (phrase, hex) = d.random_prefix(&mut rng, 7).unwrap();
            assert_eq!(hex.len(), 7);
            assert!(hex.chars().all(|c| c.is_ascii_hexdigit()), "{phrase} {hex}");
        }
    }

    #[test]
    fn leet_substitutes() {
        let d = dict(&["toes"]);
        let (_, hex) = d.random_prefix(&mut Rng::new(), 4).unwrap();
        assert!(hex == "7035" || hex == "70e5");
    }
}
