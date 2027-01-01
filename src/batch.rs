//! Trusted host ABI. The caller owns the batch exclusively until release.
//! Each input is 4 i64s. Output rows contain a length followed by i64 values.
use crate::state::*;
use rayon::prelude::*;
use std::sync::Arc;
type Lineups = Vec<Arc<crate::standard::Lineup>>;
use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    ptr, slice,
    sync::atomic::{AtomicI64, Ordering},
};
static NEXT: AtomicI64 = AtomicI64::new(1);
const STRIDE: usize = 8192;
#[derive(Clone, Default)]
struct Lane {
    historical_pool: crate::HistoricalPool,
    rich: bool,
    history: Option<Box<crate::standard::training::History>>,
    game: Option<Match>,
    table: Vec<Action>,
    token: i64,
}
#[derive(Clone)]
enum Match {
    Small(Box<Game>),
    Standard(Box<crate::standard::Duel>),
}
macro_rules! dispatch {
    ($s:expr, $g:ident => $e:expr) => {
        match $s {
            Match::Small($g) => $e,
            Match::Standard($g) => $e,
        }
    };
}
impl Match {
    fn actor(&self) -> Seat {
        dispatch!(self,g=>g.actor())
    }
    fn legal(&self, i: Seat) -> Vec<Action> {
        dispatch!(self,g=>g.legal(i))
    }
    fn view(&self, i: Seat, training: bool, rich: bool, actions: &[Action]) -> Vec<i64> {
        match self {
            Self::Small(g) => g.view(i).into_iter().map(i64::from).collect(),
            Self::Standard(g) if rich => g.policy_v6(i, actions),
            Self::Standard(g) if training => g.training_view(i),
            Self::Standard(g) => g.view(i),
        }
    }
}
impl Lane {
    fn perspective(&self) -> Option<Seat> {
        match &self.game {
            Some(Match::Standard(g)) => g.turn_owner(),
            _ => None,
        }
    }
    // Validate the output size before publishing a new decision. Failed
    // steps leave the prior game, token and action table intact.
    fn commit(
        &mut self,
        mut game: Match,
        training: bool,
        reset: bool,
        out: &mut [i64],
    ) -> Result<(), i32> {
        let actor = game.actor();
        let table = game.legal(actor);
        let viewer = if let Match::Standard(g) = &game {
            g.turn_owner()
                .unwrap_or(if g.winner != 0 { 0 } else { actor })
        } else if dispatch!(&game,m=>m.winner) != 0 {
            0
        } else {
            actor
        };
        let obs = game.view(viewer, training, self.rich, &table);
        let token = NEXT.fetch_add(1, Ordering::Relaxed);
        Self::write_point(out, &obs, &table, token)?;
        if let (Some(log), Match::Standard(g)) = (&mut self.history, &mut game) {
            if reset {
                **log = Default::default();
                log.renew();
            }
            log.publish(g);
        }
        self.game = Some(game);
        self.table = table;
        self.token = token;
        Ok(())
    }
    fn command(
        &mut self,
        [op, x, y, z]: [i64; 4],
        out: &mut [i64],
        training: bool,
        lineups: &[std::sync::Arc<crate::standard::Lineup>],
    ) -> Result<(), i32> {
        if let Some(i) = self.perspective() {
            if op == 4 || op == 6 || (op == 3 && x != i as i64 + 1) {
                return Err(8);
            }
        }
        let mut viewer = self.perspective();
        match op {
            0 => {
                out[0] = 0;
                return Ok(());
            }
            1 => {
                let scene = x.try_into().map_err(|_| 1)?;
                let seed = y.try_into().map_err(|_| 1)?;
                let first = z.try_into().map_err(|_| 1)?;
                if scene < 4 && (self.rich || self.history.is_some()) {
                    return Err(1);
                }
                let next = if scene < 4 {
                    Match::Small(Box::new(Game::new(scene, seed, first)?))
                } else if scene >= 6 {
                    Match::Standard(Box::new(
                        lineups
                            .get((scene - 6) as usize)
                            .ok_or(1)?
                            .start_with_pool(seed, first, self.historical_pool)?,
                    ))
                } else {
                    Match::Standard(Box::new(crate::standard::Duel::new_with_pool(
                        scene,
                        seed,
                        first,
                        self.historical_pool,
                    )?))
                };
                return self.commit(next, training, true, out);
            }
            2 => {
                let g = self.game.as_ref().ok_or(1)?;
                if x != self.token || y != g.actor() as i64 + 1 {
                    return Err(2);
                }
                let a = *self.table.get(z as usize).ok_or(3)?;
                let next = match g {
                    Match::Small(g) => {
                        let mut next = g.clone();
                        next.apply(a, 64)?;
                        Match::Small(next)
                    }
                    Match::Standard(g) => Match::Standard(Box::new(g.successor(a)?)),
                };
                return self.commit(next, training, false, out);
            }
            3 if (1..=2).contains(&x) => viewer = Some(x as usize - 1),
            4 => {
                let g = self.game.as_ref().ok_or(1)?;
                let mut data: Vec<i64> = dispatch!(g,m=>m.audit())
                    .into_iter()
                    .map(i64::from)
                    .collect();
                dispatch!(g, m=> {
                    data.push(m.events.len() as i64);
                    data.extend(m.events.iter().flatten().copied().map(i64::from));
                });
                if data.len() >= out.len() {
                    return Err(6);
                }
                out[0] = data.len() as i64;
                out[1..=data.len()].copy_from_slice(&data);
                return Ok(());
            }
            5 => {}
            // Trusted differential tooling requests each player's event
            // stream independently of command 4's omniscient audit.
            6 if (1..=2).contains(&x) => {
                let Some(Match::Standard(g)) = self.game.as_ref() else {
                    return Err(1);
                };
                let mut n = 0;
                for row in g.visible_events(x as usize - 1) {
                    out[n + 2..n + 5].copy_from_slice(row);
                    n += 3;
                }
                out[0] = n as i64 + 1;
                out[1] = (n / 3) as i64;
                return Ok(());
            }
            _ => return Err(1),
        }
        let g = self.game.as_ref().ok_or(1)?;
        let i = viewer.unwrap_or(if dispatch!(g,m=>m.winner) != 0 {
            0
        } else {
            g.actor()
        });
        let other;
        let actions = if i == g.actor() {
            &self.table
        } else {
            other = g.legal(i);
            &other
        };
        let obs = g.view(i, training, self.rich, actions);
        Self::write_point(out, &obs, actions, self.token)
    }
    fn write_point(
        out: &mut [i64],
        obs: &[i64],
        actions: &[Action],
        token: i64,
    ) -> Result<(), i32> {
        let n = 4 + obs.len() + 4 * actions.len();
        if n >= out.len() {
            return Err(6);
        }
        out[..5].copy_from_slice(&[
            n as i64,
            token & 0xffffffff,
            token >> 32,
            obs.len() as i64,
            actions.len() as i64,
        ]);
        out[5..5 + obs.len()].copy_from_slice(obs);
        for (dst, a) in out[5 + obs.len()..=n].chunks_exact_mut(4).zip(actions) {
            dst.copy_from_slice(&a.map(i64::from))
        }
        Ok(())
    }
}
pub struct Batch {
    lanes: Vec<Lane>,
    lineups: Lineups,
    training: bool,
    workers: Option<Arc<rayon::ThreadPool>>,
}
#[no_mangle]
pub extern "C" fn duel_training(batch: &mut Batch, enabled: bool) {
    batch.training = enabled;
}

#[no_mangle]
pub unsafe extern "C" fn duel_lineup(batch: &mut Batch, data: *const u8, n: usize) -> i64 {
    if data.is_null() || n == 0 || n > 65536 {
        return -1;
    }
    let Ok(text) = std::str::from_utf8(slice::from_raw_parts(data, n)) else {
        return -1;
    };
    match crate::standard::Lineup::parse(text) {
        Ok(lineup) => {
            batch.lineups.push(std::sync::Arc::new(lineup));
            batch.lineups.len() as i64 + 5
        }
        Err(code) => -i64::from(code),
    }
}
#[no_mangle]
pub extern "C" fn duel_new(n: usize) -> *mut Batch {
    if !(1..=4096).contains(&n) {
        return ptr::null_mut();
    }
    Box::into_raw(Box::new(Batch {
        lanes: vec![Lane::default(); n],
        lineups: Vec::new(),
        training: false,
        workers: None,
    }))
}
#[no_mangle]
pub unsafe extern "C" fn duel_free(b: *mut Batch) {
    drop(Box::from_raw(b))
}
#[no_mangle]
pub unsafe extern "C" fn duel_fork(b: &Batch) -> *mut Batch {
    fork_lanes(b, &b.lanes)
}
#[no_mangle]
pub extern "C" fn duel_fork_lane(b: &Batch, lane: usize) -> *mut Batch {
    let Some(lane) = b.lanes.get(lane) else {
        return ptr::null_mut();
    };
    fork_lanes(b, std::slice::from_ref(lane))
}
fn fork_lanes(b: &Batch, lanes: &[Lane]) -> *mut Batch {
    catch_unwind(AssertUnwindSafe(|| {
        let mut v = lanes.to_vec();
        for lane in &mut v {
            if let Some(log) = &mut lane.history {
                log.renew();
            }
            if lane.game.is_some() {
                lane.token = NEXT.fetch_add(1, Ordering::Relaxed)
            }
        }
        Box::into_raw(Box::new(Batch {
            lanes: v,
            lineups: b.lineups.clone(),
            training: b.training,
            workers: b.workers.clone(),
        }))
    }))
    .unwrap_or(ptr::null_mut())
}
#[cfg(test)]
#[test]
fn short_output_does_not_commit() {
    let mut lane = Lane::default();
    let mut out = vec![0; STRIDE];
    lane.command([1, 0, 1010, 1], &mut out, false, &[]).unwrap();
    let previous = lane.token;
    let actor = lane.game.as_ref().unwrap().actor();
    let cmd = [2, previous, actor as i64 + 1, 0];
    assert_eq!(lane.command(cmd, &mut [0; 4], false, &[]), Err(6));
    assert_eq!(lane.token, previous);
    lane.command(cmd, &mut out, false, &[]).unwrap();
    assert_ne!(lane.token, previous);
}
fn run(
    training: bool,
    lineups: &[std::sync::Arc<crate::standard::Lineup>],
    lanes: &mut [Lane],
    input: &[[i64; 4]],
    output: &mut [i64],
) {
    for ((lane, cmd), out) in lanes
        .iter_mut()
        .zip(input)
        .zip(output.chunks_exact_mut(STRIDE))
    {
        if let Err(code) = lane.command(*cmd, out, training, lineups) {
            out[0] = -i64::from(code)
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn duel_run64(
    b: &mut Batch,
    n: usize,
    threads: usize,
    input: *const [i64; 4],
    output: *mut i64,
) -> i32 {
    if n != b.lanes.len() || !(1..=4).contains(&threads) {
        return -1;
    }
    let input = slice::from_raw_parts(input, n);
    let output = slice::from_raw_parts_mut(output, n * STRIDE);
    catch_unwind(AssertUnwindSafe(|| {
        let threads = threads.min(n);
        if threads == 1 {
            run(b.training, &b.lineups, &mut b.lanes, input, output);
            return 0;
        }
        if b.workers
            .as_ref()
            .is_none_or(|w| w.current_num_threads() != threads)
        {
            let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(threads).build() else {
                return -3;
            };
            b.workers = Some(Arc::new(pool));
        }
        // A fork can share the executor. Lanes and mutable game state never overlap.
        let size = n.div_ceil(threads);
        b.workers.as_ref().unwrap().install(|| {
            b.lanes
                .par_chunks_mut(size)
                .zip(input.par_chunks(size))
                .zip(output.par_chunks_mut(size * STRIDE))
                .for_each(|((lanes, cmd), out)| run(b.training, &b.lineups, lanes, cmd, out));
        });
        0
    }))
    .unwrap_or(-2)
}

/// Set before the first reset. Forks retain the same pool for future games.
#[no_mangle]
pub extern "C" fn duel_historical_pool(b: &mut Batch, playable: bool) -> i32 {
    if b.lanes.iter().any(|l| l.game.is_some()) {
        return -1;
    }
    for lane in &mut b.lanes {
        lane.historical_pool = if playable {
            crate::HistoricalPool::Playable
        } else {
            crate::HistoricalPool::Full
        };
    }
    0
}

#[no_mangle]
pub extern "C" fn duel_observation_version(b: &mut Batch, version: i32, history: bool) -> i32 {
    if !b.training || !matches!(version, 5 | 6) || b.lanes.iter().any(|l| l.game.is_some()) {
        return -1;
    }
    for lane in &mut b.lanes {
        lane.rich = version == 6;
        lane.history = history.then(Box::default);
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn duel_events(
    b: &Batch,
    n: usize,
    cap: usize,
    input: *const [i64; 3],
    output: *mut i64,
) -> i32 {
    if n != b.lanes.len() || !(1..=4096).contains(&cap) || input.is_null() || output.is_null() {
        return -1;
    }
    let stride = 5 + crate::standard::training::WIDTH * cap;
    let requests = slice::from_raw_parts(input, n);
    let rows = slice::from_raw_parts_mut(output, n * stride);
    rows.fill(0);
    for ((lane, &request), out) in b
        .lanes
        .iter()
        .zip(requests)
        .zip(rows.chunks_exact_mut(stride))
    {
        if request[0] == 0 {
            continue;
        }
        if lane
            .perspective()
            .is_some_and(|i| request[0] != i as i64 + 1)
        {
            out[0] = -8;
        } else if let Some(log) = &lane.history {
            log.page(request, out);
        } else {
            out[0] = -1;
        }
    }
    0
}

// The host owns all buffers and the batch exclusively. Decode and project
// off-lane so even a rejected observation leaves the old epoch intact.
#[no_mangle]
pub unsafe extern "C" fn duel_load_turn_v1(
    b: &mut Batch,
    lane: usize,
    data: *const u8,
    n: usize,
    seed: u32,
    out: *mut i64,
    cap: usize,
) -> i32 {
    catch_unwind(AssertUnwindSafe(|| -> Result<(), i32> {
        let dst = b.lanes.get_mut(lane).ok_or(1)?;
        if !b.training
            || !dst.rich
            || dst.history.is_none()
            || data.is_null()
            || out.is_null()
            || cap < STRIDE
        {
            return Err(1);
        }
        let (g, history) =
            crate::standard::turn::load(slice::from_raw_parts(data, n), seed, dst.historical_pool)?;
        let mut next = Lane {
            rich: true,
            history: Some(Box::new(history)),
            historical_pool: dst.historical_pool,
            ..Lane::default()
        };
        next.commit(
            Match::Standard(Box::new(g)),
            true,
            false,
            slice::from_raw_parts_mut(out, STRIDE),
        )?;
        *dst = next;
        Ok(())
    }))
    .unwrap_or(Err(11))
    .err()
    .unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn duel_turn_status(b: &Batch, lane: usize) -> i32 {
    match b.lanes.get(lane).and_then(|l| l.game.as_ref()) {
        Some(Match::Standard(g)) if g.turn_owner().is_some() => {
            if g.winner != 0 {
                2
            } else {
                i32::from(g.turn_stopped())
            }
        }
        _ => -1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn duel_index(out: *mut u8, cap: usize) -> i64 {
    use std::sync::OnceLock;
    static INDEX: OnceLock<Result<String, i32>> = OnceLock::new();
    catch_unwind(
        || match INDEX.get_or_init(crate::standard::training::index) {
            Ok(s) => {
                if !out.is_null() && cap >= s.len() {
                    ptr::copy_nonoverlapping(s.as_ptr(), out, s.len());
                }
                s.len() as i64
            }
            Err(e) => -i64::from(*e),
        },
    )
    .unwrap_or(-1)
}

#[test]
fn historical_pool_is_per_batch_and_fixed_before_reset() {
    use crate::HistoricalPool;
    let mut out = vec![0; STRIDE];
    let mut b = unsafe { Box::from_raw(duel_new(2)) };
    assert_eq!(duel_historical_pool(&mut b, true), 0);
    b.lanes[0]
        .command([1, 4, 1010, 1], &mut out, true, &[])
        .unwrap();
    assert_eq!(duel_historical_pool(&mut b, false), -1);
    let child = unsafe { Box::from_raw(duel_fork_lane(&b, 0)) };
    assert_eq!(child.lanes[0].historical_pool, HistoricalPool::Playable);
    assert_eq!(b.lanes[1].historical_pool, HistoricalPool::Playable);
    assert_eq!(Lane::default().historical_pool, HistoricalPool::Full);
}
