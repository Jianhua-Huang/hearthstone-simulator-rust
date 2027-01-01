// MT19937 with the integer seeding and getrandbits rejection used by the reference.
#[derive(Clone, PartialEq, Debug)]
pub struct Random {
    s: [u32; 624],
    pub index: usize,
}
impl Random {
    pub fn new(seed: u32) -> Self {
        let mut s = [0u32; 624];
        s[0] = 19650218;
        let mix = |x: u32, k: u32| (x ^ (x >> 30)).wrapping_mul(k);
        for i in 1..624 {
            s[i] = mix(s[i - 1], 1812433253).wrapping_add(i as u32)
        }
        let mut i = 1;
        for n in 0..1247 {
            let (k, add) = if n < 624 {
                (1664525, seed)
            } else {
                (1566083941, 0u32.wrapping_sub(i as u32))
            };
            s[i] = (s[i] ^ mix(s[i - 1], k)).wrapping_add(add);
            i += 1;
            if i == 624 {
                s[0] = s[623];
                i = 1
            }
        }
        s[0] = 1 << 31;
        Self { s, index: 624 }
    }
    fn twist(&mut self) {
        // The second range reads words updated by the first. Keep the wrap
        // explicit so the compiler can vectorize both contiguous ranges.
        #[inline]
        fn mix(a: u32, b: u32) -> u32 {
            let y = (a & 0x80000000) | (b & 0x7fffffff);
            (y >> 1) ^ (0u32.wrapping_sub(y & 1) & 0x9908b0df)
        }
        for i in 0..227 {
            self.s[i] = self.s[i + 397] ^ mix(self.s[i], self.s[i + 1]);
        }
        for i in 227..623 {
            self.s[i] = self.s[i - 227] ^ mix(self.s[i], self.s[i + 1]);
        }
        self.s[623] = self.s[396] ^ mix(self.s[623], self.s[0]);
        self.index = 0;
    }
    fn word(&mut self) -> u32 {
        if self.index == self.s.len() {
            self.twist();
        }
        let x = self.s[self.index];
        self.index += 1;
        Self::temper(x)
    }
    #[inline]
    fn temper(mut x: u32) -> u32 {
        x ^= x >> 11;
        x ^= (x << 7) & 0x9d2c5680;
        x ^= (x << 15) & 0xefc60000;
        x ^ (x >> 18)
    }
    // Python random.choices draws a 53-bit fraction, unlike randrange.
    pub fn fraction(&mut self) -> f64 {
        let hi = (self.word() >> 5) as u64;
        let lo = (self.word() >> 6) as u64;
        ((hi << 26) | lo) as f64 / 9007199254740992.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        assert!(n > 0 && n <= u32::MAX as usize);
        loop {
            let x = (self.word() >> (n as u32).leading_zeros()) as usize;
            if x < n {
                return x;
            }
        }
    }
    // Keep the exact randrange stream, including rejected words. For small
    // batches below() is cheaper than setting up a histogram.
    pub(crate) fn count_targets(&mut self, hits: &mut [usize], count: usize) {
        if count < 32 {
            for _ in 0..count {
                hits[self.below(hits.len())] += 1;
            }
            return;
        }
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            // SAFETY: the runtime check above covers the only feature required.
            return unsafe { self.count_avx2(hits, count) };
        }
        self.histogram(hits, count);
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    unsafe fn count_avx2(&mut self, hits: &mut [usize], count: usize) {
        self.histogram(hits, count)
    }

    // Group target counts by bit width so the compiler can vectorize the
    // comparisons. Only the first hits.len() bins count as accepted rolls.
    #[inline(always)]
    fn histogram(&mut self, hits: &mut [usize], count: usize) {
        match hits.len() {
            1 => self.count_bins::<1>(hits, count),
            2..=3 => self.count_bins::<3>(hits, count),
            4..=7 => self.count_bins::<7>(hits, count),
            8..=14 => self.count_bins::<14>(hits, count),
            _ => unreachable!("expected one to fourteen targets"),
        }
    }

    #[inline(always)]
    fn count_bins<const N: usize>(&mut self, hits: &mut [usize], mut count: usize) {
        while count >= 32 {
            if self.index == self.s.len() {
                self.twist();
            }
            // Never look past the last required word, even if all are accepted.
            let take = count.min(self.s.len() - self.index);
            let mut bins = [0u32; N];
            for &word in &self.s[self.index..self.index + take] {
                let key = Self::temper(word) >> (N as u32).leading_zeros();
                for (k, n) in bins.iter_mut().enumerate() {
                    *n += u32::from(key == k as u32);
                }
            }
            self.index += take;
            for (hit, add) in hits.iter_mut().zip(bins) {
                *hit += add as usize;
                count -= add as usize;
            }
        }
        for _ in 0..count {
            hits[self.below(hits.len())] += 1;
        }
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1))
        }
    }
}
#[test]
fn round5_target_counts_preserve_rejections_and_next_draw() {
    for n in 1..=14 {
        let mut fast = Random::new(3101 + n as u32);
        let mut slow = fast.clone();
        for count in [0, 1, 31, 32, 33, 623, 624, 625, 12345, 100_003] {
            let mut a = vec![3; n];
            let mut b = a.clone();
            let mut portable = fast.clone();
            let mut c = a.clone();
            portable.histogram(&mut c, count);
            fast.count_targets(&mut a, count);
            assert_eq!(c, a);
            assert_eq!(portable, fast);
            for _ in 0..count {
                b[slow.below(n)] += 1;
            }
            assert_eq!(a, b);
            assert_eq!(fast, slow);
        }
    }
}
#[test]
fn second_twist() {
    let mut r = Random::new(1010);
    for _ in 0..624 {
        r.word();
    }
    assert_eq!([r.word(), r.word()], [3589687768, 3434955194]);
}
