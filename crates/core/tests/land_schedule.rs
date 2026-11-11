//! Proves `land_next` picks the first auto change that may land.

use osq_core::{LandCandidate, LandMode, land_next};

/// Builds a candidate from its id, mode and what else holds.
fn candidate(
    id: &str,
    mode: LandMode,
    stopped: bool,
    waiting_on: &[&str],
    tried: bool,
) -> LandCandidate {
    LandCandidate {
        id: id.to_owned(),
        mode,
        stopped,
        waiting_on: waiting_on.iter().map(|id| (*id).to_owned()).collect(),
        tried,
    }
}

/// Builds an auto candidate that is neither stopped, waiting nor tried.
fn auto(id: &str) -> LandCandidate {
    candidate(id, LandMode::Auto, false, &[], false)
}

/// Proves every row of "Next change to land".
///
/// Covers: rust-core/next-change-to-land
#[test]
fn next_change_to_land() {
    let cases: Vec<(Vec<LandCandidate>, bool, Option<&str>)> = vec![
        (vec![], false, None),
        (vec![auto("002")], false, Some("002")),
        (vec![auto("002")], true, None),
        (
            vec![candidate("002", LandMode::Manual, false, &[], false)],
            false,
            None,
        ),
        (
            vec![candidate("002", LandMode::Auto, true, &[], false)],
            false,
            None,
        ),
        (
            vec![candidate("002", LandMode::Auto, false, &["001"], false)],
            false,
            None,
        ),
        (
            vec![candidate("002", LandMode::Auto, false, &[], true)],
            false,
            None,
        ),
        (
            vec![
                candidate("002", LandMode::Manual, false, &[], false),
                candidate("003", LandMode::Auto, true, &[], false),
                candidate("004", LandMode::Auto, false, &["002"], false),
                candidate("005", LandMode::Auto, false, &[], true),
                auto("006"),
                auto("007"),
            ],
            false,
            Some("006"),
        ),
        (vec![auto("007"), auto("006")], false, Some("007")),
    ];
    for (index, (candidates, landing, next)) in cases.iter().enumerate() {
        assert_eq!(
            land_next(candidates, *landing),
            *next,
            "row {index} with landing {landing}"
        );
    }
}
