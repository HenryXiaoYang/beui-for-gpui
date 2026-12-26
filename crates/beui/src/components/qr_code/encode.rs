//! QR code encoding at error correction level M, module for module what beUI's `uqr` package
//! makes. That is a port of Project Nayuki's QR Code generator, MIT licensed.

/// The dark modules of a code, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Modules {
    pub size: usize,
    dark: Vec<bool>,
}

impl Modules {
    pub fn dark(&self, x: usize, y: usize) -> bool {
        self.dark[y * self.size + x]
    }
}

const ALPHANUMERIC: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
/// Error correction codewords per block and number of blocks, for versions 1 to 40.
const ECC_PER_BLOCK: [usize; 40] = [
    10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28,
    28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28,
];
const BLOCKS: [usize; 40] = [
    1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25,
    26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49,
];

/// `None` when `text` is too long for the largest code.
pub(super) fn encode(text: &str) -> Option<Modules> {
    let segment = Segment::new(text);
    let version = (1..=40).find(|&version| {
        segment
            .bits_at(version)
            .is_some_and(|bits| bits <= data_codewords(version) * 8)
    })?;
    let codewords = segment.codewords(version);
    let mut code = Code::new(version);
    code.draw_codewords(&interleave(&codewords, version));
    // The first of the masks with the lowest penalty.
    let mask = (0..8).min_by_key(|&mask| {
        code.apply_mask(mask);
        code.draw_format(mask);
        let penalty = code.penalty();
        code.apply_mask(mask);
        penalty
    })?;
    code.apply_mask(mask);
    code.draw_format(mask);
    Some(Modules {
        size: code.size,
        dark: code.dark,
    })
}

/// The text's bits in the tightest of the three modes that has all its characters.
struct Segment {
    mode: usize,
    /// How long the character count is, for versions up to 9, 26 and 40.
    count_bits: [usize; 3],
    count: usize,
    bits: Vec<bool>,
}

impl Segment {
    fn new(text: &str) -> Self {
        let bytes = text.as_bytes();
        let mut bits = Vec::new();
        let index = |byte: u8| ALPHANUMERIC.iter().position(|&other| other == byte);
        let digits: Option<Vec<usize>> = bytes.iter().map(|&byte| index(byte)).collect();
        let (mode, count_bits) = match digits {
            Some(digits) if digits.iter().all(|&digit| digit < 10) => {
                for group in digits.chunks(3) {
                    let value = group.iter().fold(0, |value, digit| value * 10 + digit);
                    push(&mut bits, value, group.len() * 3 + 1);
                }
                (1, [10, 12, 14])
            }
            Some(digits) => {
                for pair in digits.chunks(2) {
                    match *pair {
                        [a, b] => push(&mut bits, a * 45 + b, 11),
                        [a] => push(&mut bits, a, 6),
                        _ => {}
                    }
                }
                (2, [9, 11, 13])
            }
            None => {
                for &byte in bytes {
                    push(&mut bits, byte.into(), 8);
                }
                (4, [8, 16, 16])
            }
        };
        Self {
            mode,
            count_bits,
            count: bytes.len(),
            bits,
        }
    }

    fn count_bits(&self, version: usize) -> usize {
        self.count_bits[(version + 7) / 17]
    }

    /// `None` when the count doesn't fit its field.
    fn bits_at(&self, version: usize) -> Option<usize> {
        let count_bits = self.count_bits(version);
        (self.count < 1 << count_bits).then_some(4 + count_bits + self.bits.len())
    }

    fn codewords(&self, version: usize) -> Vec<u8> {
        let capacity = data_codewords(version) * 8;
        let mut bits = Vec::with_capacity(capacity);
        push(&mut bits, self.mode, 4);
        push(&mut bits, self.count, self.count_bits(version));
        bits.extend(&self.bits);
        bits.resize((bits.len() + 4).min(capacity), false);
        bits.resize(bits.len().next_multiple_of(8), false);
        let mut codewords: Vec<u8> = bits
            .chunks(8)
            .map(|byte| byte.iter().fold(0, |byte, &bit| byte << 1 | u8::from(bit)))
            .collect();
        let padding = [0xec, 0x11].into_iter().cycle();
        let missing = capacity / 8 - codewords.len();
        codewords.extend(padding.take(missing));
        codewords
    }
}

fn push(bits: &mut Vec<bool>, value: usize, len: usize) {
    bits.extend((0..len).rev().map(|bit| value >> bit & 1 == 1));
}

fn raw_codewords(version: usize) -> usize {
    let mut modules = (16 * version + 128) * version + 64;
    if version >= 2 {
        let align = version / 7 + 2;
        modules -= (25 * align - 10) * align - 55;
        if version >= 7 {
            modules -= 36;
        }
    }
    modules / 8
}

fn data_codewords(version: usize) -> usize {
    raw_codewords(version) - ECC_PER_BLOCK[version - 1] * BLOCKS[version - 1]
}

/// Splits the data into blocks, adds error correction to each, and deals them out by turns.
fn interleave(data: &[u8], version: usize) -> Vec<u8> {
    let (blocks, ecc_len) = (BLOCKS[version - 1], ECC_PER_BLOCK[version - 1]);
    let raw = raw_codewords(version);
    let short = blocks - raw % blocks;
    let short_len = raw / blocks - ecc_len;
    let divisor = divisor(ecc_len);
    let mut rest = data;
    let blocks: Vec<(&[u8], Vec<u8>)> = (0..blocks)
        .map(|i| {
            let (block, after) = rest.split_at(short_len + usize::from(i >= short));
            rest = after;
            (block, remainder(block, &divisor))
        })
        .collect();
    let data = (0..=short_len).flat_map(|i| blocks.iter().filter_map(move |b| b.0.get(i)));
    let ecc = (0..ecc_len).flat_map(|i| blocks.iter().filter_map(move |b| b.1.get(i)));
    data.chain(ecc).copied().collect()
}

/// Reed-Solomon over GF(2^8 / 0x11D).
fn multiply(x: u8, y: u8) -> u8 {
    (0..8).rev().fold(0, |z: u8, bit| {
        let doubled = (z << 1) ^ ((z >> 7) * 0x1d);
        doubled ^ ((y >> bit & 1) * x)
    })
}

fn divisor(degree: usize) -> Vec<u8> {
    let mut result = vec![0; degree];
    result[degree - 1] = 1;
    let mut root = 1;
    for _ in 0..degree {
        for i in 0..degree {
            result[i] = multiply(result[i], root) ^ result.get(i + 1).copied().unwrap_or(0);
        }
        root = multiply(root, 2);
    }
    result
}

fn remainder(data: &[u8], divisor: &[u8]) -> Vec<u8> {
    let mut result = vec![0; divisor.len()];
    for byte in data {
        let factor = byte ^ result[0];
        result.rotate_left(1);
        result[divisor.len() - 1] = 0;
        for (value, coefficient) in result.iter_mut().zip(divisor) {
            *value ^= multiply(*coefficient, factor);
        }
    }
    result
}

/// A code being drawn. Function modules, such as the finder eyes, are never masked.
struct Code {
    version: usize,
    size: usize,
    dark: Vec<bool>,
    function: Vec<bool>,
}

impl Code {
    fn new(version: usize) -> Self {
        let size = version * 4 + 17;
        let mut code = Self {
            version,
            size,
            dark: vec![false; size * size],
            function: vec![false; size * size],
        };
        for i in 0..size {
            code.set(6, i, i % 2 == 0);
            code.set(i, 6, i % 2 == 0);
        }
        for (cx, cy) in [(3, 3), (size - 4, 3), (3, size - 4)] {
            for y in 0..size {
                for x in 0..size {
                    let ring = x.abs_diff(cx).max(y.abs_diff(cy));
                    if ring <= 4 {
                        code.set(x, y, ring != 2 && ring != 4);
                    }
                }
            }
        }
        let align = code.alignment();
        for (i, &cx) in align.iter().enumerate() {
            for (j, &cy) in align.iter().enumerate() {
                let last = align.len() - 1;
                if [(0, 0), (0, last), (last, 0)].contains(&(i, j)) {
                    continue;
                }
                for y in cy - 2..=cy + 2 {
                    for x in cx - 2..=cx + 2 {
                        code.set(x, y, x.abs_diff(cx).max(y.abs_diff(cy)) != 1);
                    }
                }
            }
        }
        // Reserves their places.
        code.draw_format(0);
        code.draw_version();
        code
    }

    /// Where the alignment patterns are, on both axes.
    fn alignment(&self) -> Vec<usize> {
        if self.version == 1 {
            return Vec::new();
        }
        let count = self.version / 7 + 2;
        let step = match self.version {
            32 => 26,
            version => (version * 4 + 4).div_ceil(count * 2 - 2) * 2,
        };
        let mut places: Vec<usize> = (0..count - 1).map(|i| self.size - 7 - i * step).collect();
        places.push(6);
        places.reverse();
        places
    }

    fn set(&mut self, x: usize, y: usize, dark: bool) {
        self.dark[y * self.size + x] = dark;
        self.function[y * self.size + x] = true;
    }

    fn draw_format(&mut self, mask: usize) {
        // Level M is 0 here.
        let rest = (0..10).fold(mask, |rest, _| (rest << 1) ^ ((rest >> 9) * 0x537));
        let bits = (mask << 10 | rest) ^ 0x5412;
        let bit = |i: usize| bits >> i & 1 == 1;
        for i in 0..6 {
            self.set(8, i, bit(i));
        }
        self.set(8, 7, bit(6));
        self.set(8, 8, bit(7));
        self.set(7, 8, bit(8));
        for i in 9..15 {
            self.set(14 - i, 8, bit(i));
        }
        for i in 0..8 {
            self.set(self.size - 1 - i, 8, bit(i));
        }
        for i in 8..15 {
            self.set(8, self.size - 15 + i, bit(i));
        }
        self.set(8, self.size - 8, true);
    }

    fn draw_version(&mut self) {
        if self.version < 7 {
            return;
        }
        let rest = (0..12).fold(self.version, |rest, _| {
            (rest << 1) ^ ((rest >> 11) * 0x1f25)
        });
        let bits = self.version << 12 | rest;
        for i in 0..18 {
            let dark = bits >> i & 1 == 1;
            let (a, b) = (self.size - 11 + i % 3, i / 3);
            self.set(a, b, dark);
            self.set(b, a, dark);
        }
    }

    /// Fills the free modules in a zigzag of two columns at a time, from the bottom right.
    fn draw_codewords(&mut self, data: &[u8]) {
        let mut bits = data
            .iter()
            .flat_map(|byte| (0..8).rev().map(move |bit| byte >> bit & 1 == 1));
        for right in (1..self.size).rev().step_by(2) {
            // Past the column of the timing pattern.
            let right = if right <= 6 { right - 1 } else { right };
            for down in 0..self.size {
                for x in [right, right - 1] {
                    let upward = (right + 1) & 2 == 0;
                    let y = if upward { self.size - 1 - down } else { down };
                    let at = y * self.size + x;
                    if !self.function[at]
                        && let Some(bit) = bits.next()
                    {
                        self.dark[at] = bit;
                    }
                }
            }
        }
    }

    /// Doing it twice undoes it.
    fn apply_mask(&mut self, mask: usize) {
        for y in 0..self.size {
            for x in 0..self.size {
                let invert = match mask {
                    0 => (x + y) % 2 == 0,
                    1 => y % 2 == 0,
                    2 => x % 3 == 0,
                    3 => (x + y) % 3 == 0,
                    4 => (x / 3 + y / 2) % 2 == 0,
                    5 => x * y % 2 + x * y % 3 == 0,
                    6 => (x * y % 2 + x * y % 3) % 2 == 0,
                    _ => ((x + y) % 2 + x * y % 3) % 2 == 0,
                };
                let at = y * self.size + x;
                self.dark[at] ^= invert && !self.function[at];
            }
        }
    }

    /// How hard the code is to scan: long runs, blocks, false finder patterns and imbalance.
    fn penalty(&self) -> usize {
        let size = self.size;
        let at = |x: usize, y: usize| self.dark[y * size + x];
        let lines: usize = (0..size)
            .map(|i| line_penalty(size, |k| at(k, i)) + line_penalty(size, |k| at(i, k)))
            .sum();
        let blocks = (0..size - 1)
            .flat_map(|y| (0..size - 1).map(move |x| (x, y)))
            .filter(|&(x, y)| {
                let dark = at(x, y);
                dark == at(x + 1, y) && dark == at(x, y + 1) && dark == at(x + 1, y + 1)
            })
            .count();
        let total = size * size;
        let dark = self.dark.iter().filter(|&&dark| dark).count();
        // Never exactly half, since the size is odd.
        let imbalance = (dark * 20).abs_diff(total * 10).div_ceil(total) - 1;
        lines + blocks * 3 + imbalance * 10
    }
}

fn line_penalty(size: usize, dark: impl Fn(usize) -> bool) -> usize {
    let mut penalty = 0;
    let (mut color, mut run) = (false, 0);
    // The last seven runs, newest first.
    let mut history = [0; 7];
    let add = |run: usize, history: &mut [usize; 7]| {
        // Beyond the edge everything is light.
        let run = if history[0] == 0 { run + size } else { run };
        history.rotate_right(1);
        history[0] = run;
    };
    for k in 0..size {
        if dark(k) == color {
            run += 1;
            if run == 5 {
                penalty += 3;
            } else if run > 5 {
                penalty += 1;
            }
        } else {
            add(run, &mut history);
            if !color {
                penalty += finders(&history) * 40;
            }
            color = dark(k);
            run = 1;
        }
    }
    if color {
        add(run, &mut history);
        run = 0;
    }
    add(run + size, &mut history);
    penalty + finders(&history) * 40
}

/// How many finder-like patterns, 1:1:3:1:1 with light beside them, just ended.
fn finders(history: &[usize; 7]) -> usize {
    let n = history[1];
    let core = n > 0 && history[2..6] == [n, n * 3, n, n];
    let ends = |a: usize, b: usize| usize::from(core && a >= n * 4 && b >= n);
    ends(history[0], history[6]) + ends(history[6], history[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hash(code: &Modules) -> u64 {
        fnv(code.dark.iter().map(|&dark| u8::from(dark)))
    }

    fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
        bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3)
        })
    }

    /// What `uqr`'s `encode(text, { ecc: "M", border: 0 })` gives for the preview's address.
    #[test]
    fn is_the_same_code_as_beuis() {
        let expected = "\
#######.#.##.###..#######
#.....#.###.####..#.....#
#.###.#.##..###...#.###.#
#.###.#..###..###.#.###.#
#.###.#.#.#..#.#..#.###.#
#.....#..#.####.#.#.....#
#######.#.#.#.#.#.#######
..........#.#.###........
#..######....###.#..#.###
#...##.##.###.##...#####.
..#.########..###.#..#..#
##..##.######.#...#..####
...####..#...####.##....#
#.#.#..##.#.#..###..#..#.
##..#.#.###...#####.#####
#.##.....#..###..###.##.#
#.#..###.#.##..######.##.
........####....#...#.##.
#######.##..###.#.#.#...#
#.....#.#.##.#.##...#...#
#.###.#.#.##.#.######...#
#.###.#.#.#.##...##....##
#.###.#...##.#..##..#####
#.....#....###...#.##.###
#######.######.##.#..#..#";
        let code = encode("https://beui.dev").expect("fits");
        let rows = (0..code.size).map(|y| {
            let row = (0..code.size).map(|x| if code.dark(x, y) { '#' } else { '.' });
            row.collect::<String>()
        });
        assert_eq!(rows.collect::<Vec<_>>().join("\n"), expected);
    }

    /// Hashes of `uqr`'s modules, for each way of packing text.
    #[test]
    fn packs_text_as_beui_does() {
        for (text, size, expected) in [
            (" ", 21, 0x44f4_a35e_c8a7_1e53),
            ("0123456789012345", 21, 0xbf88_624f_7599_cacb),
            ("HELLO WORLD $%*+-./:", 21, 0x0460_30d8_e815_6375),
            ("héllo wörld 你好 🎉", 25, 0x3ac2_2c50_3f5c_64df),
            ("7", 21, 0x03b7_6ddc_31eb_c601),
            ("AB", 21, 0x583a_9d85_91cf_98c9),
            ("%20\n", 21, 0x1e5c_df63_58c5_98f5),
        ] {
            let code = encode(text).expect("fits");
            assert_eq!((code.size, hash(&code)), (size, expected), "{text:?}");
        }
    }

    /// A hash over `uqr`'s codes for texts of these lengths, the shortest of every version.
    #[test]
    fn every_version_is_the_same_as_beuis() {
        let lengths = [
            1, 15, 27, 43, 63, 85, 107, 123, 153, 181, 214, 252, 288, 332, 363, 413, 451, 505, 561,
            625, 667, 712, 780, 858, 912, 998, 1060, 1126, 1191, 1265, 1371, 1453, 1539, 1629,
            1723, 1810, 1912, 1990, 2100, 2214,
        ];
        let mut hashes = Vec::new();
        for length in lengths {
            let text: String = (0..length)
                .map(|i| char::from(b'a' + ((i * i + length) % 26) as u8))
                .collect();
            hashes.extend(hash(&encode(&text).expect("fits")).to_le_bytes());
        }
        assert_eq!(fnv(hashes), 0xbe02_73e2_0811_9caa);
    }

    #[test]
    fn too_much_text_has_no_code() {
        for (letter, most) in [("1", 5596), ("A", 3391), ("a", 2331)] {
            assert!(encode(&letter.repeat(most)).is_some_and(|code| code.size == 177));
            assert!(encode(&letter.repeat(most + 1)).is_none());
        }
    }
}
