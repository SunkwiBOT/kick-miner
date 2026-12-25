use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

// ! Below this many unanswered calls in a row, a silence is a passing hiccup.
const SILENT_CALLS: u32 = 2;

// ! Whether the network lets the platform's data address through, told by the calls the app
// makes anyway: the data address stays silent while another of the platform's addresses (its
// sign-in, its live updates) answers since that silence began. With every address silent, the
// connection itself is down: an answer from before the silence says nothing of it. One per HTTP
// client, so per way out an account uses.
#[derive(Debug, Default)]
pub struct Reach(Mutex<Calls>);

#[derive(Debug, Default)]
struct Calls {
    silent: u32,
    // ! Each other address's last call since the data one went silent.
    elsewhere: BTreeMap<&'static str, bool>,
}

impl Reach {
    pub fn data(&self, answered: bool) {
        let mut calls = self.calls();

        if answered {
            *calls = Calls::default();
        } else {
            if calls.silent == 0 {
                calls.elsewhere.clear();
            }

            calls.silent = calls.silent.saturating_add(1);
        }
    }

    pub fn elsewhere(&self, address: &'static str, answered: bool) {
        self.calls().elsewhere.insert(address, answered);
    }

    pub fn data_blocked(&self) -> bool {
        let calls = self.calls();

        calls.silent >= SILENT_CALLS && calls.elsewhere.values().any(|answered| *answered)
    }

    fn calls(&self) -> MutexGuard<'_, Calls> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
