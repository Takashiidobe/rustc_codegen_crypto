pub const BLOCK: usize = 100;
pub const THRESHOLD: f64 = 4.5;

pub struct Estimate {
    pub a: f64,
    pub b: f64,
    pub t: Option<f64>,
}

impl Estimate {
    pub fn signal(&self) -> bool {
        self.t.is_some_and(|t| t.abs() >= THRESHOLD)
    }
}

pub fn estimate(pairs: &[(u64, u64)]) -> Estimate {
    let mut a = 0.;
    let mut b = 0.;
    let mut mean = 0.;
    let mut m2 = 0.;
    let blocks = pairs.chunks_exact(BLOCK);
    let n = blocks.len() as f64;
    assert!(n >= 2. && blocks.remainder().is_empty());
    for (i, block) in blocks.enumerate() {
        // discard one whole pair symmetrically to limit interrupt noise
        let omit = block
            .iter()
            .enumerate()
            .max_by_key(|(_, (x, y))| x.max(y))
            .unwrap()
            .0;
        let mut left = 0.;
        let mut right = 0.;
        for (j, &(x, y)) in block.iter().enumerate() {
            if j != omit {
                left += x as f64;
                right += y as f64;
            }
        }
        a += left;
        b += right;
        let diff = left - right;
        let delta = diff - mean;
        mean += delta / (i + 1) as f64;
        m2 += delta * (diff - mean);
    }
    let count = n * (BLOCK - 1) as f64;
    Estimate {
        a: a / count,
        b: b / count,
        t: (m2 > 0.).then(|| mean / (m2 / (n * (n - 1.))).sqrt()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_block_statistic() {
        let mut pairs = vec![(12, 10); BLOCK * 2];
        pairs[BLOCK..].fill((14, 10));
        pairs[0] = (12, 99999);
        pairs[BLOCK] = (99999, 10);
        let result = estimate(&pairs);
        assert_eq!((result.a, result.b, result.t), (13., 10., Some(3.)));
        pairs.fill((10, 10));
        assert_eq!(estimate(&pairs).t, None);
    }
}
