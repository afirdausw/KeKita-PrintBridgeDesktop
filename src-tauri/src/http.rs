//! Klien HTTP keluar (Mode Antrean, aktivasi, pembaruan Android): satu tempat untuk membuat agent `ureq`.

use std::time::Duration;

/// Agent `ureq` dengan batas waktu total per request.
pub fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(timeout)).build().into()
}
