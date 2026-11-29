//! Reading the `capability` command's arguments.
//!
//! The command takes `rename <old> <new> --change <id>` or
//! `split <old> --map <file> --change <id>`, with each option given once,
//! anywhere after the subcommand. Anything else is one usage refusal.
//!
//! Implements: rust-capability/capability-feature

use osq_core::FeatureError;

/// The expected usage the command refuses with.
pub(crate) const EXPECTED: &str =
    "expected rename <old> <new> --change <id> | split <old> --map <file> --change <id>";

/// What one accepted argument list asks the feature to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CommandArgs {
    /// Move every requirement of one capability to another.
    Rename {
        /// The capability the move takes requirements from.
        old: String,
        /// The capability that receives them.
        new: String,
        /// The change folder to write into.
        change: String,
    },
    /// Move the requirements a map file assigns out of one capability.
    Split {
        /// The capability the move takes requirements from.
        old: String,
        /// The map file, read relative to the project root.
        map: String,
        /// The change folder to write into.
        change: String,
    },
}

/// The usage error the feature gives for any other argument list.
fn usage() -> FeatureError {
    FeatureError::usage("capability", EXPECTED)
}

/// Stores an option's value, refusing a repeated or missing option.
fn store(slot: &mut Option<String>, value: Option<&String>) -> Result<(), FeatureError> {
    if slot.is_some() {
        return Err(usage());
    }
    let Some(value) = value else {
        return Err(usage());
    };
    *slot = Some(value.clone());
    Ok(())
}

/// Reads the subcommand's arguments into the move and the change id.
///
/// # Errors
///
/// Returns the feature's one usage error for any other argument list.
///
/// Implements: rust-capability/capability-feature
pub(crate) fn parse(args: &[String]) -> Result<CommandArgs, FeatureError> {
    let Some((subcommand, rest)) = args.split_first() else {
        return Err(usage());
    };
    let mut positionals: Vec<String> = Vec::new();
    let mut change: Option<String> = None;
    let mut map: Option<String> = None;
    let mut iter = rest.iter();
    while let Some(argument) = iter.next() {
        match argument.as_str() {
            "--change" => store(&mut change, iter.next())?,
            "--map" if subcommand == "split" => store(&mut map, iter.next())?,
            other if other.starts_with("--") => return Err(usage()),
            _ => positionals.push(argument.clone()),
        }
    }
    let Some(change) = change else {
        return Err(usage());
    };
    match subcommand.as_str() {
        "rename" => {
            let [old, new] = positionals.as_slice() else {
                return Err(usage());
            };
            Ok(CommandArgs::Rename {
                old: old.clone(),
                new: new.clone(),
                change,
            })
        }
        "split" => {
            let [old] = positionals.as_slice() else {
                return Err(usage());
            };
            let Some(map) = map else {
                return Err(usage());
            };
            Ok(CommandArgs::Split {
                old: old.clone(),
                map,
                change,
            })
        }
        _ => Err(usage()),
    }
}
