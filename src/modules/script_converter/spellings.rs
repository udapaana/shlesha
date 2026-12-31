//! The longest spelling at the start of a text, looked up in one table step per byte.

const NONE: u32 = u32::MAX;

/// A trie of spellings, each with its index in the list it was made from
pub(crate) struct Spellings {
    /// Column of each byte in `next`. Bytes that occur in no spelling share column 0.
    columns: [u8; 256],
    width: usize,
    /// The node after each node (row) and byte (column), or `NONE`
    next: Vec<u32>,
    /// The spelling that ends at each node, or `NONE`
    ending: Vec<u32>,
}

impl Spellings {
    /// Of a spelling that is listed twice, the first counts. Empty ones are ignored.
    pub(crate) fn new<'a>(spellings: impl IntoIterator<Item = &'a str> + Clone) -> Self {
        let mut columns = [0; 256];
        let mut width = 1;
        for byte in spellings.clone().into_iter().flat_map(str::bytes) {
            // UTF-8 never uses 13 of the 256 byte values, so that the columns cannot run out
            if columns[byte as usize] == 0 {
                columns[byte as usize] = width as u8;
                width += 1;
            }
        }

        let mut next = vec![NONE; width];
        let mut ending = vec![NONE];
        for (index, spelling) in spellings.into_iter().enumerate() {
            let mut node = 0;
            for byte in spelling.bytes() {
                let step = node * width + columns[byte as usize] as usize;
                if next[step] == NONE {
                    next[step] = ending.len() as u32;
                    ending.push(NONE);
                    next.resize(next.len() + width, NONE);
                }
                node = next[step] as usize;
            }
            if node != 0 && ending[node] == NONE {
                ending[node] = index as u32;
            }
        }

        Self {
            columns,
            width,
            next,
            ending,
        }
    }

    /// The index and the length of the longest spelling that `text` starts with
    #[inline]
    pub(crate) fn longest_at_start(&self, text: &str) -> Option<(usize, usize)> {
        let mut node = 0;
        let mut longest = None;
        for (position, byte) in text.bytes().enumerate() {
            let next = self.next[node * self.width + self.columns[byte as usize] as usize];
            if next == NONE {
                break;
            }
            node = next as usize;
            if self.ending[node] != NONE {
                longest = Some((self.ending[node] as usize, position + 1));
            }
        }
        longest
    }
}

#[cfg(test)]
mod tests {
    use super::Spellings;

    #[test]
    fn finds_the_longest_spelling_at_the_start_only() {
        let spellings = Spellings::new(["k", "kh", "", "kṣa", "क", "क़", "k"]);
        assert_eq!(spellings.longest_at_start("kha"), Some((1, 2)));
        assert_eq!(spellings.longest_at_start("kṣi"), Some((0, 1)));
        assert_eq!(spellings.longest_at_start("kṣa"), Some((3, "kṣa".len())));
        assert_eq!(spellings.longest_at_start("क़"), Some((5, "क़".len())));
        assert_eq!(spellings.longest_at_start("ख"), None);
        assert_eq!(spellings.longest_at_start("ak"), None);
        assert_eq!(spellings.longest_at_start(""), None);
        assert_eq!(Spellings::new([]).longest_at_start("k"), None);
    }
}
