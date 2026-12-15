use serde::{Deserialize, Serialize};

use crate::games::normal_form::profile::ActionProfile;
use crate::math::Payoff;

/// Stores the payoff vector associated with one action profile.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PayoffEntry {
    profile: ActionProfile,
    payoffs: Vec<Payoff>,
}

impl PayoffEntry {
    /// Creates a payoff entry.
    pub fn new(
        profile: ActionProfile,
        payoffs: Vec<Payoff>,
    ) -> Self {
        Self {
            profile,
            payoffs,
        }
    }

    /// Returns the action profile.
    pub fn profile(&self) -> &ActionProfile {
        &self.profile
    }

    /// Returns the payoff vector.
    pub fn payoffs(&self) -> &[Payoff] {
        &self.payoffs
    }
}
