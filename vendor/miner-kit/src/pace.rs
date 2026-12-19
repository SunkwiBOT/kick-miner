// ! Several accounts run in one process, often on one address: each one's periodic pass keeps
// its own phase, set at random when it starts, and drifts a little at every pass, so their
// requests never leave in step.

use std::time::Duration;

use tokio::time::Instant;

// ! How far one pass's wait strays from its period, either way.
const DRIFT_PERCENT: u32 = 10;
// ! How far a retry's wait strays from its backoff, either way: what failed together (every
// socket of every account, after a network loss) comes back apart.
const RETRY_SPREAD_PERCENT: u32 = 25;

pub fn spread_retry(backoff: Duration) -> Duration {
    let spread = f64::from(RETRY_SPREAD_PERCENT) / 100.0;

    backoff.mul_f64(rand::random_range(1.0 - spread..1.0 + spread))
}

pub struct Pace {
    period: Duration,
    next: Instant,
}

impl Pace {
    // ! The first pass comes anywhere within one period from now.
    pub fn new(period: Duration) -> Self {
        Self {
            period,
            next: Instant::now() + period.mul_f64(rand::random_range(0.0..1.0)),
        }
    }

    // ! Cancel-safe: the next deadline only moves once this one is reached.
    pub async fn tick(&mut self) {
        tokio::time::sleep_until(self.next).await;

        let drift = f64::from(DRIFT_PERCENT) / 100.0;

        self.next = Instant::now()
            + self
                .period
                .mul_f64(rand::random_range(1.0 - drift..1.0 + drift));
    }
}
