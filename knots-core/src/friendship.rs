//! Friendship bracelet patterns.
//!
//! Every knot is tied by two neighboring cords: one of them goes twice round
//! the other, and its color is the one you see. In one row the pairs are cords
//! 1-2, 3-4 and so on; in the next row 2-3, 4-5 and so on.
//!
//! Whichever cord shows, the two can come out in either order (the four usual
//! knots). So a picture can be tied when each knot's color is on one of the two
//! cords that arrive there, and the work is in steering the colors: this finds
//! the orders that miss the fewest knots.

/// Most colors in a pattern, and most rows before it repeats.
pub const MAX_PAINT: usize = 6;
pub const MAX_ROWS: usize = 48;

/// Ready-made pictures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Preset {
    Stripes,
    #[default]
    Chevron,
    Diamonds,
    ZigZag,
    Custom,
}

impl Preset {
    pub const ALL: [Preset; 5] = [
        Preset::Chevron,
        Preset::Stripes,
        Preset::ZigZag,
        Preset::Diamonds,
        Preset::Custom,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Preset::Stripes => "Diagonal stripes",
            Preset::Chevron => "Chevrons",
            Preset::Diamonds => "Diamonds",
            Preset::ZigZag => "Zigzag",
            Preset::Custom => "My own",
        }
    }
    pub(crate) fn key(self) -> &'static str {
        match self {
            Preset::Stripes => "stripes",
            Preset::Chevron => "chevron",
            Preset::Diamonds => "diamonds",
            Preset::ZigZag => "zigzag",
            Preset::Custom => "custom",
        }
    }
    /// The picture for `n` cords and `k` colors.
    pub fn grid(self, n: usize, k: usize) -> Vec<Vec<u8>> {
        let (n, k) = (n as i64, k.max(1) as i64);
        // Half the rows of a shape that goes out and back; even, so it meets itself.
        let half = ((n / 2).max(2 * k - 2) + 1) / 2 * 2;
        let rows = match self {
            Preset::Stripes | Preset::Chevron => 2 * k,
            Preset::Diamonds | Preset::ZigZag => 2 * half,
            Preset::Custom => 8,
        }
        .clamp(2, MAX_ROWS as i64);
        (0..rows)
            .map(|r| {
                (0..knots_in_row(n as usize, r as usize) as i64)
                    .map(|c| {
                        let s = 2 * c + r % 2;
                        let edge = s.min(n - 2 - s);
                        let wave = (r % (2 * half) - half).abs();
                        let v = match self {
                            Preset::Stripes => s - r,
                            Preset::Chevron => edge - r,
                            Preset::Diamonds => edge + wave,
                            Preset::ZigZag => s + wave,
                            Preset::Custom => 0,
                        };
                        v.div_euclid(2).rem_euclid(k) as u8
                    })
                    .collect()
            })
            .collect()
    }
}

/// How many knots there are in a row.
pub fn knots_in_row(n: usize, row: usize) -> usize {
    (n - row % 2) / 2
}

/// Which cord of a pair does the tying, and where it comes out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Knot {
    /// The left cord ties, and ends on the right.
    F,
    /// The right cord ties, and ends on the left.
    B,
    /// The left cord ties, and comes back to the left.
    FB,
    /// The right cord ties, and comes back to the right.
    BF,
}

impl Knot {
    pub fn short(self) -> &'static str {
        match self {
            Knot::F => "F",
            Knot::B => "B",
            Knot::FB => "FB",
            Knot::BF => "BF",
        }
    }
    /// Whether the left cord does the tying (so its color shows).
    pub fn left_ties(self) -> bool {
        matches!(self, Knot::F | Knot::FB)
    }
    /// Whether the two cords change places.
    pub fn swaps(self) -> bool {
        matches!(self, Knot::F | Knot::B)
    }
}

/// The knots worked out for a pattern.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chart {
    pub rows: Vec<Vec<Knot>>,
    /// The knots start again after this many rows.
    pub period: usize,
    /// Knots (row, place) whose color isn't on either cord there.
    pub wrong: Vec<(usize, usize)>,
}

/// The most cords a pattern can have.
pub const MAX_WIDE: usize = 24;
const MISS: u32 = 1000;
/// How many orders are kept at each step: a quick look, and a careful one.
const QUICK: usize = 300;
const CAREFUL: usize = 2500;

/// An order of colors, three bits to a cord.
type Order = u128;

fn pack(v: &[u8]) -> Order {
    v.iter()
        .enumerate()
        .fold(0, |s, (i, &c)| s | ((c.min(7) as Order) << (3 * i)))
}
fn at(s: Order, i: usize) -> u8 {
    (s >> (3 * i) & 7) as u8
}
fn unpack(s: Order, n: usize) -> Vec<u8> {
    (0..n).map(|i| at(s, i)).collect()
}

#[derive(Clone, Copy)]
struct Trail {
    now: Order,
    cost: u32,
    from: u32,
}

fn goal(grid: &[Vec<u8>], row: usize, k: usize) -> u8 {
    grid[row % grid.len()].get(k).copied().unwrap_or(0)
}

/// The cheapest ways through `rows` rows from the order `start`: for each
/// row, the orders reached and where each came from. `goes_on` when more rows
/// follow, which the last order must suit too.
fn search(grid: &[Vec<u8>], rows: usize, start: Order, n: usize, keep: usize, goes_on: bool) -> Vec<Vec<Trail>> {
    let miss = |now: Order, row: usize, k: usize| -> u32 {
        let a = row % 2 + 2 * k;
        let g = goal(grid, row, k);
        if at(now, a) == g || at(now, a + 1) == g {
            0
        } else {
            MISS
        }
    };
    let first = (0..knots_in_row(n, 0)).map(|k| miss(start, 0, k)).sum();
    let mut all = vec![vec![Trail {
        now: start,
        cost: first,
        from: 0,
    }]];
    for row in 0..rows {
        // Each pair in turn may change places; what that does to the next
        // row's knots is counted as soon as both its cords are known.
        let mut part: Vec<Trail> = all[row]
            .iter()
            .enumerate()
            .map(|(i, t)| Trail { from: i as u32, ..*t })
            .collect();
        let next = row + 1;
        let next_knots = if next < rows || goes_on {
            knots_in_row(n, next)
        } else {
            0
        };
        let mut settled = 0; // knots of the next row already counted
        let pairs = knots_in_row(n, row);
        for k in 0..=pairs {
            let a = row % 2 + 2 * k;
            if k < pairs {
                for i in 0..part.len() {
                    let t = part[i];
                    let x = at(t.now, a) ^ at(t.now, a + 1);
                    if x != 0 {
                        // Staying put takes one of the slower, turned-back knots.
                        part.push(Trail { cost: t.cost + 1, ..t });
                        let x = x as Order;
                        part[i].now ^= x << (3 * a) | x << (3 * a + 3);
                    }
                }
            }
            let known = if k < pairs { a + 2 } else { n };
            while settled < next_knots && next % 2 + 2 * settled + 1 < known {
                for t in &mut part {
                    t.cost += miss(t.now, next, settled);
                }
                settled += 1;
            }
            // Keep the best way to each order, and the best orders.
            part.sort_unstable_by_key(|t| (t.now, t.cost, t.from));
            part.dedup_by_key(|t| t.now);
            if part.len() > keep || k == pairs {
                part.sort_unstable_by_key(|t| (t.cost, t.now));
                part.truncate(keep);
            }
        }
        all.push(part);
    }
    all
}

/// The order of colors before each row (and after the last) on the way to `end`.
fn walk(all: &[Vec<Trail>], end: usize) -> Vec<Order> {
    let mut i = end;
    let mut out = Vec::new();
    for row in all.iter().rev() {
        out.push(row[i].now);
        i = row[i].from as usize;
    }
    out.reverse();
    out
}

/// Works out the knots for the picture, `times` over, from cords already in
/// the order `start` (each cord's color by number; 255 is not in the picture).
pub fn solve(grid: &[Vec<u8>], times: usize, start: &[u8]) -> Chart {
    type Asked = (Vec<Vec<u8>>, usize, Vec<u8>);
    thread_local! {
        // The last few answers: one change asks the same thing several times.
        static LAST: std::cell::RefCell<Vec<(Asked, Chart)>> = const { std::cell::RefCell::new(Vec::new()) };
    }
    let ask = (grid.to_vec(), times, start.to_vec());
    if let Some(c) = LAST.with(|l| l.borrow().iter().find(|x| x.0 == ask).map(|x| x.1.clone())) {
        return c;
    }
    let chart = work_out(grid, times, start);
    LAST.with(|l| {
        let mut l = l.borrow_mut();
        l.insert(0, (ask, chart.clone()));
        l.truncate(12);
    });
    chart
}

fn work_out(grid: &[Vec<u8>], times: usize, start: &[u8]) -> Chart {
    let one = grid.len();
    let total = one * times;
    if one == 0 || start.len() < 2 {
        return Chart::default();
    }
    let n = start.len();
    let first = pack(start);
    // The same knots over and over are easiest to follow, so they are used
    // when they come out just as well. A quick look finds most pictures.
    let mut found = None;
    'look: for keep in [QUICK, CAREFUL] {
        for reps in [1, 2] {
            if reps * one >= total {
                break;
            }
            let all = search(grid, reps * one, first, n, keep, true);
            let last = all.last().unwrap();
            if let Some(i) = last.iter().position(|t| t.now == first) {
                let same = last[i].cost / MISS == last[0].cost / MISS;
                if last[i].cost < MISS || (keep == CAREFUL && same) {
                    found = Some((walk(&all, i), reps * one));
                    break 'look;
                }
            }
        }
    }
    let (orders, period) = found.unwrap_or_else(|| {
        let mut all = search(grid, total, first, n, QUICK, false);
        if all.last().unwrap()[0].cost >= MISS && total <= 2 * MAX_ROWS {
            all = search(grid, total, first, n, CAREFUL, false);
        }
        (walk(&all, 0), total)
    });
    let mut chart = Chart {
        period,
        ..Chart::default()
    };
    for row in 0..total {
        let (now, then) = (orders[row % period], orders[row % period + 1]);
        let knots = (0..knots_in_row(n, row)).map(|k| {
            let a = row % 2 + 2 * k;
            let g = goal(grid, row, k);
            let (l, r) = (at(now, a), at(now, a + 1));
            if l != g && r != g {
                chart.wrong.push((row, k));
            }
            if l == r {
                // Either will do: lean the way that side of the bracelet does.
                return if 2 * a + 2 < n { Knot::F } else { Knot::B };
            }
            let swap = at(then, a) == r;
            match (l == g || r != g, swap) {
                (true, true) => Knot::F,
                (true, false) => Knot::FB,
                (false, true) => Knot::B,
                (false, false) => Knot::BF,
            }
        });
        let knots = knots.collect();
        chart.rows.push(knots);
    }
    chart
}

/// Picks how many cords of each color to use, and their order, to suit the
/// picture. `ok` can turn down orders (folded cords must match in pairs).
pub fn suit(grid: &[Vec<u8>], n: usize, colors: usize, ok: impl Fn(&[u8]) -> bool) -> Vec<u8> {
    let k = colors.clamp(1, MAX_PAINT);
    // A row needs a cord of its own for each knot of a color.
    let mut need = vec![0usize; k];
    let mut used = vec![0usize; k];
    for (r, row) in grid.iter().enumerate() {
        let mut here = vec![0; k];
        for &c in row.iter().take(knots_in_row(n, r)) {
            here[(c as usize).min(k - 1)] += 1;
        }
        for c in 0..k {
            need[c] = need[c].max(here[c]);
            used[c] += here[c];
        }
    }
    while need.iter().sum::<usize>() > n {
        let c = (0..k).max_by_key(|&c| need[c]).unwrap();
        need[c] -= 1;
    }
    // Share out the cords that are left over, a few different ways.
    let spare = n - need.iter().sum::<usize>();
    let shown: Vec<usize> = (0..k).filter(|&c| used[c] > 0).collect();
    let shown = if shown.is_empty() { vec![0] } else { shown };
    let mut shares: Vec<Vec<usize>> = Vec::new();
    let mut add = |v: Vec<usize>| {
        if !shares.contains(&v) {
            shares.push(v);
        }
    };
    let mut even = need.clone();
    let mut fair = need.clone();
    for _ in 0..spare {
        let c = *shown.iter().min_by_key(|&&c| even[c]).unwrap();
        even[c] += 1;
        // In step with how much each color shows.
        let c = *shown
            .iter()
            .min_by_key(|&&c| (fair[c] + 1) * 1000 / used[c].max(1))
            .unwrap();
        fair[c] += 1;
    }
    add(even.clone());
    add(fair);
    for &a in &shown {
        let mut v = need.clone();
        v[a] += spare;
        add(v);
        for &b in &shown {
            let mut v = even.clone();
            if a != b && v[a] > need[a] {
                v[a] -= 1;
                v[b] += 1;
                add(v);
            }
        }
    }
    shares.truncate(14);
    // Run the picture a few times over from any order: the best way through
    // settles into an order that suits it, found where a repeat begins.
    let one = grid.len().max(1);
    let warm = (2 * n).div_ceil(one).max(2);
    let times = warm + 3;
    let mut best: Option<(u32, Vec<u8>)> = None;
    let mut tried: Vec<Order> = Vec::new();
    for s in shares {
        // Take turns between the colors, mirrored, to start from.
        let mut left: Vec<u8> = Vec::new();
        let mut counts = s.clone();
        while left.len() < n {
            for c in 0..k {
                if counts[c] > 0 {
                    counts[c] -= 1;
                    left.push(c as u8);
                }
            }
        }
        let mut start = vec![0; n];
        for (i, c) in left.into_iter().enumerate() {
            start[if i % 2 == 0 { i / 2 } else { n - 1 - i / 2 }] = c;
        }
        let all = search(grid, one * times, pack(&start), n, QUICK, true);
        let tail = all.last().unwrap();
        for end in 0..tail.len().min(12) {
            let orders = walk(&all, end);
            for t in warm..times {
                let o = orders[t * one];
                if tried.contains(&o) || tried.len() >= 30 {
                    continue;
                }
                let v = unpack(o, n);
                if !ok(&v) {
                    continue;
                }
                tried.push(o);
                // Fewest misses, then a short repeat, then few turned-back knots.
                let c = search(grid, one, o, n, QUICK, true);
                let c = c.last().unwrap();
                let cost = c.iter().find(|t| t.now == o).map_or(c[0].cost + 500, |t| t.cost);
                if best.as_ref().is_none_or(|b| cost < b.0) {
                    best = Some((cost, v));
                }
            }
        }
    }
    best.map_or_else(|| (0..n).map(|i| shown[i % shown.len()] as u8).collect(), |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ties the chart with real cords and checks the colors that show.
    fn tied(chart: &Chart, start: &[u8]) -> Vec<Vec<u8>> {
        let mut now = start.to_vec();
        chart
            .rows
            .iter()
            .enumerate()
            .map(|(r, row)| {
                row.iter()
                    .enumerate()
                    .map(|(k, knot)| {
                        let a = r % 2 + 2 * k;
                        let c = if knot.left_ties() { now[a] } else { now[a + 1] };
                        if knot.swaps() {
                            now.swap(a, a + 1);
                        }
                        c
                    })
                    .collect()
            })
            .collect()
    }

    fn check(grid: &[Vec<u8>], n: usize, k: usize) -> (usize, Chart) {
        let start = suit(grid, n, k, |_| true);
        let c = solve(grid, 4, &start);
        for (r, row) in tied(&c, &start).iter().enumerate() {
            for (j, &got) in row.iter().enumerate() {
                assert_eq!(got != goal(grid, r, j), c.wrong.contains(&(r, j)), "row {r} knot {j}");
            }
        }
        (c.wrong.len(), c)
    }

    #[test]
    fn ready_made_patterns_can_be_tied() {
        for p in Preset::ALL {
            for n in [6, 8, 10, 12, 16] {
                for k in 2..=4 {
                    if 2 * k > n {
                        continue;
                    }
                    let t = std::time::Instant::now();
                    let (wrong, c) = check(&p.grid(n, k), n, k);
                    println!(
                        "{p:?} {n} cords {k} colors: {wrong} wrong, repeats after {} rows, {:?}",
                        c.period,
                        t.elapsed()
                    );
                    assert_eq!(wrong, 0, "{p:?} {n} {k}");
                }
            }
        }
    }

    /// A picture that can't be tied still gets an answer, quickly.
    #[test]
    fn impossible_pictures_are_not_slow() {
        for n in [8, 12, 16] {
            let grid: Vec<Vec<u8>> = (0..24)
                .map(|r| {
                    (0..knots_in_row(n, r))
                        .map(|k| ((r * 7 + k * k * 5 + r * k) % 4) as u8)
                        .collect()
                })
                .collect();
            let t = std::time::Instant::now();
            let start = suit(&grid, n, 4, |_| true);
            let suited = t.elapsed();
            let c = solve(&grid, 4, &start);
            println!(
                "noise {n}: {} of {} wrong, suit {suited:?}, all {:?}",
                c.wrong.len(),
                c.rows.iter().map(Vec::len).sum::<usize>(),
                t.elapsed()
            );
        }
    }

    /// Pictures made by tying at random can always be tied again.
    #[test]
    fn random_real_bracelets_are_solved() {
        let mut seed = 7u64;
        let mut rnd = |m: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % m
        };
        let (mut missed, mut knots) = (0, 0);
        for _ in 0..30 {
            let n = 6 + 2 * rnd(4) as usize;
            let start: Vec<u8> = (0..n).map(|_| rnd(3) as u8).collect();
            let all = [Knot::F, Knot::B, Knot::FB, Knot::BF];
            let rows = (0..12)
                .map(|r| (0..knots_in_row(n, r)).map(|_| all[rnd(4) as usize]).collect())
                .collect();
            let grid = tied(
                &Chart {
                    rows,
                    ..Chart::default()
                },
                &start,
            );
            let c = solve(&grid, 1, &start);
            missed += c.wrong.len();
            knots += c.rows.iter().map(Vec::len).sum::<usize>();
        }
        println!("random bracelets: {missed} of {knots} knots missed");
        assert_eq!(missed, 0);
    }
}
