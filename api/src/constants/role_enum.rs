//! Role model (ADR-0002).
//!
//! * Global roles come from the legacy `role` table: `ADMIN` is the platform administrator,
//!   `FARMER` and `WORKER` are ordinary accounts.
//! * Farm roles live in `farm_memberships` and decide what a user may do on one farm.
//!   Every farm-data query is filtered by `farm_id` after [`FarmAction::allowed`] passes.

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlobalRole {
    Admin,
    Farmer,
    Worker,
}

impl GlobalRole {
    pub fn from_name(name: Option<&str>) -> Self {
        match name.map(|n| n.to_ascii_uppercase()) {
            Some(n) if n == "ADMIN" => Self::Admin,
            Some(n) if n == "WORKER" => Self::Worker,
            _ => Self::Farmer,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Farmer => "FARMER",
            Self::Worker => "WORKER",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum FarmRole {
    FarmOwner,
    FarmManager,
    FieldWorker,
    Agronomist,
}

impl FarmRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::FarmOwner => "farm_owner",
            Self::FarmManager => "farm_manager",
            Self::FieldWorker => "field_worker",
            Self::Agronomist => "agronomist",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "farm_owner" => Some(Self::FarmOwner),
            "farm_manager" => Some(Self::FarmManager),
            "field_worker" => Some(Self::FieldWorker),
            "agronomist" => Some(Self::Agronomist),
            _ => None,
        }
    }
}

/// Everything a caller can do on a farm. The match in [`FarmAction::allowed`] is the
/// single source of truth for the permission matrix (documented in ADR-0002).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FarmAction {
    /// See farm details, inventory, soil tests, predictions, jobs, dashboard.
    View,
    /// Create/update/delete inventory.
    ManageInventory,
    /// Submit AI jobs and soil tests.
    RunAnalysis,
    /// Create/update/delete schedules.
    ManageSchedules,
    /// Rename the farm, change location/area.
    EditFarm,
    /// Add/remove members, delete the farm.
    ManageMembers,
}

impl FarmAction {
    pub fn allowed(self, role: FarmRole) -> bool {
        use FarmAction::*;
        use FarmRole::*;
        match self {
            View => true,
            ManageInventory => matches!(role, FarmOwner | FarmManager),
            RunAnalysis => matches!(role, FarmOwner | FarmManager | Agronomist),
            ManageSchedules => matches!(role, FarmOwner | FarmManager),
            EditFarm => matches!(role, FarmOwner | FarmManager),
            ManageMembers => matches!(role, FarmOwner),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permission_matrix() {
        use FarmAction::*;
        use FarmRole::*;
        let cases = [
            (FarmOwner, [true, true, true, true, true, true]),
            (FarmManager, [true, true, true, true, true, false]),
            (Agronomist, [true, false, true, false, false, false]),
            (FieldWorker, [true, false, false, false, false, false]),
        ];
        let actions = [
            View,
            ManageInventory,
            RunAnalysis,
            ManageSchedules,
            EditFarm,
            ManageMembers,
        ];
        for (role, expected) in cases {
            for (action, want) in actions.iter().zip(expected) {
                assert_eq!(action.allowed(role), want, "{role:?} {action:?}");
            }
        }
    }

    #[test]
    fn global_role_parsing_is_case_insensitive_and_defaults_to_farmer() {
        assert_eq!(GlobalRole::from_name(Some("admin")), GlobalRole::Admin);
        assert_eq!(GlobalRole::from_name(Some("WORKER")), GlobalRole::Worker);
        assert_eq!(GlobalRole::from_name(None), GlobalRole::Farmer);
    }

    #[test]
    fn farm_role_round_trip() {
        for r in [
            FarmRole::FarmOwner,
            FarmRole::FarmManager,
            FarmRole::FieldWorker,
            FarmRole::Agronomist,
        ] {
            assert_eq!(FarmRole::parse(r.as_str()), Some(r));
        }
        assert_eq!(FarmRole::parse("owner"), None);
    }
}
