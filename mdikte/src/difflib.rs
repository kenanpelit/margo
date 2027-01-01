//! Aligning two sequences the way Python's `difflib.SequenceMatcher` does
//! (without its junk heuristics), which Dikte's rules for a misheard word are
//! tuned on.

use std::collections::HashMap;
use std::hash::Hash;

/// A run of `size` equal items at `a` and `b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Block {
    a: usize,
    b: usize,
    size: usize,
}

/// A run of `a` that stands for another run in `b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Replaced {
    pub a: (usize, usize),
    pub b: (usize, usize),
}

fn longest<T: Eq + Hash>(
    a: &[T],
    places: &HashMap<&T, Vec<usize>>,
    (alo, ahi): (usize, usize),
    (blo, bhi): (usize, usize),
) -> Block {
    let mut best = Block {
        a: alo,
        b: blo,
        size: 0,
    };
    // How long the run ending at each place of `b` is, for the previous item.
    let mut runs: HashMap<usize, usize> = HashMap::new();
    for (i, item) in a.iter().enumerate().take(ahi).skip(alo) {
        let mut next = HashMap::new();
        for &j in places.get(item).map_or(&[][..], Vec::as_slice) {
            if j < blo {
                continue;
            }
            if j >= bhi {
                break;
            }
            let size = 1 + j
                .checked_sub(1)
                .and_then(|before| runs.get(&before))
                .copied()
                .unwrap_or(0);
            next.insert(j, size);
            if size > best.size {
                best = Block {
                    a: i + 1 - size,
                    b: j + 1 - size,
                    size,
                };
            }
        }
        runs = next;
    }
    best
}

/// Every run the two share, in order, ending with an empty one at both ends.
fn blocks<T: Eq + Hash>(a: &[T], b: &[T]) -> Vec<Block> {
    let mut places: HashMap<&T, Vec<usize>> = HashMap::new();
    for (j, item) in b.iter().enumerate() {
        places.entry(item).or_default().push(j);
    }
    let mut found = Vec::new();
    let mut open = vec![((0, a.len()), (0, b.len()))];
    while let Some((ra, rb)) = open.pop() {
        let block = longest(a, &places, ra, rb);
        if block.size == 0 {
            continue;
        }
        found.push(block);
        if ra.0 < block.a && rb.0 < block.b {
            open.push(((ra.0, block.a), (rb.0, block.b)));
        }
        let (enda, endb) = (block.a + block.size, block.b + block.size);
        if enda < ra.1 && endb < rb.1 {
            open.push(((enda, ra.1), (endb, rb.1)));
        }
    }
    found.sort_unstable();
    found.push(Block {
        a: a.len(),
        b: b.len(),
        size: 0,
    });
    found
}

/// The runs of `a` that were swapped for something else, in order. What was
/// only added or only dropped is not among them.
pub fn replaced<T: Eq + Hash>(a: &[T], b: &[T]) -> Vec<Replaced> {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    for block in blocks(a, b) {
        if i < block.a && j < block.b {
            out.push(Replaced {
                a: (i, block.a),
                b: (j, block.b),
            });
        }
        (i, j) = (block.a + block.size, block.b + block.size);
    }
    out
}

/// How alike two texts are, from 0 to 1.
pub fn ratio(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let length = a.len() + b.len();
    if length == 0 {
        return 1.0;
    }
    let shared: usize = blocks(&a, &b).iter().map(|block| block.size).sum();
    2.0 * shared as f64 / length as f64
}
