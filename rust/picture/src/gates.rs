//! What shows and hides a thing: the twin of cfg_text.GateRun with its ShareRun and ColorRun and
//! of state_clock.state_at, which say where the rules come from. How far the day shows something
//! runs on the wall's clock; Python tells it for each picture (figure_steps.Figures).

/// The bits a sequence raises (state_clock.record).
pub enum Clock {
    Layers(Vec<Clock>),
    Script { length: f64, lead: f64, runs: Vec<Run>, clocks: Vec<Clock> },
    Plain { length: f64, looped: bool, speed: f64, windows: Vec<Window> },
}

/// One stretch of a script: what plays from *begin* until *end*, begun at *since*.
pub struct Run {
    pub begin: f64,
    pub end: f64,
    pub since: f64,
    pub clock: usize,
}

pub struct Window {
    pub bits: u64,
    pub start: f64,
    pub end: f64,
}

impl Clock {
    pub fn raised(&self, seconds: f64) -> u64 {
        match self {
            Clock::Layers(layers) => {
                layers.iter().fold(0, |bits, layer| bits | layer.raised(seconds))
            }
            Clock::Script { length, lead, runs, clocks } => {
                let at = crate::timeline::clock(seconds.max(0.0), *length, *lead);
                runs.iter()
                    .find(|run| run.begin <= at && at < run.end)
                    .and_then(|run| Some(clocks.get(run.clock)?.raised(at - run.since)))
                    .unwrap_or(0)
            }
            Clock::Plain { length, looped, speed, windows } => {
                let mut at = seconds * speed;
                if *length > 0.0 && *looped {
                    at = at.rem_euclid(*length);
                }
                windows
                    .iter()
                    .filter(|own| at >= own.start && (at < own.end || own.end >= *length))
                    .fold(0, |bits, own| bits | own.bits)
            }
        }
    }
}

/// A COLOR_TRANSFORM (cfg_text.ColorStates); of its colours only the alpha counts here.
pub struct Colors {
    pub listens: u64,
    pub start_invisible: bool,
    pub states: Vec<(f64, f64, u64)>, // alpha, seconds of blending, condition
}

impl Colors {
    fn pick(&self, raised: u64) -> Option<usize> {
        let bits = if raised & self.listens == 0 { 0 } else { raised };
        self.states.iter().position(|state| bits & state.2 != 0 || (bits == 0 && state.2 == 0))
    }

    fn target(&self, state: Option<usize>) -> (f64, f64) {
        match state.and_then(|at| self.states.get(at)) {
            Some(&(alpha, seconds, _)) => (alpha, seconds),
            None if self.start_invisible => (0.0, 0.0),
            None => (1.0, 1.0),
        }
    }
}

pub struct Gate {
    pub day: Option<usize>, // whose share World::days tells
    pub clock: Option<Clock>,
    pub need: u64,
    pub fade: Option<(bool, f64)>, // whether it fades the alpha, and how long
    pub colors: Option<Colors>,
}

/// What a gate keeps from picture to picture.
#[derive(Clone, Copy, Default)]
pub struct Kept {
    share: Option<(f64, f64)>, // of the fade, and when that was
    color: Option<Blend>,
}

#[derive(Clone, Copy)]
struct Blend {
    state: Option<usize>,
    alpha: f64,
    elapsed: f64,
    last: f64,
}

impl Gate {
    /// Whether it depends on nothing but one moment and how far it has faded (pose_steps.steady).
    pub fn is_steady(&self) -> bool {
        self.day.is_none() && self.colors.is_none()
    }

    /// How far it shows its thing now, 0 to 1.
    pub fn alpha(&self, seconds: f64, days: &[f64], kept: &mut Kept) -> Option<f64> {
        let day = match self.day {
            Some(number) => *days.get(number)?,
            None => 1.0,
        };
        let Some(clock) = self.clock.as_ref().filter(|_| day > 0.0) else { return Some(day) };
        let raised = clock.raised(seconds);
        let is_up = raised & self.need != 0;
        let mut share = day;
        if let Some((fades_alpha, time)) = self.fade {
            let now = match kept.share {
                Some((share, last)) if seconds >= last => {
                    let step = (seconds - last) / time;
                    if is_up { (share + step).min(1.0) } else { (share - step).max(0.0) }
                }
                _ => f64::from(is_up),
            };
            kept.share = Some((now, seconds));
            share *= if fades_alpha { now } else { f64::from(now > 0.0) };
        } else if self.need != 0 && !is_up {
            share = 0.0;
        }
        match &self.colors {
            Some(colors) if share > 0.0 => {
                Some(blended(colors, raised, seconds, &mut kept.color) * share)
            }
            _ => Some(share),
        }
    }
}

fn blended(colors: &Colors, raised: u64, seconds: f64, kept: &mut Option<Blend>) -> f64 {
    let state = colors.pick(raised);
    let mut now = kept.filter(|blend| seconds >= blend.last).unwrap_or_else(|| Blend {
        state,
        alpha: if colors.start_invisible { 0.0 } else { colors.target(state).0 },
        elapsed: 0.0,
        last: seconds,
    });
    let passed = seconds - now.last;
    if state != now.state {
        (now.state, now.elapsed) = (state, 0.0);
    }
    let (target, whole) = colors.target(state);
    if whole <= now.elapsed + passed {
        now.alpha = target;
        now.elapsed = now.elapsed.max(whole);
    } else {
        now.alpha += (target - now.alpha) * (passed / (whole - now.elapsed));
        now.elapsed += passed;
    }
    now.last = seconds;
    *kept = Some(now);
    now.alpha
}
