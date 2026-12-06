//! A persisted update cursor, for catching up after downtime.
//!
//! The multiplexed runtime already delivers live updates; a cursor lets a caller
//! ask `updates.getDifference` for what was missed while offline.

use std::path::Path;

use rtd_tg::{Object, UpdatesDifference};
use serde::{Deserialize, Serialize};

/// The account's update cursor.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct Cursor {
    /// The `pts` stream position.
    pub pts: i32,
    /// The `qts` stream position.
    pub qts: i32,
    /// The `date` stream position.
    pub date: i32,
    /// The `seq` stream position.
    pub seq: i32,
}

impl Cursor {
    /// Loads a cursor from `path`, or the default when it is absent or invalid.
    #[must_use]
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    /// Saves the cursor to `path`.
    ///
    /// # Errors
    ///
    /// Returns an I/O or serialization error.
    pub fn save(&self, path: &Path) -> crate::Result<()> {
        std::fs::write(path, serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }
}

/// Extracts the next cursor from a `updates.getDifference` result.
#[must_use]
pub fn from_difference(object: &Object) -> Option<Cursor> {
    let Object::UpdatesDifference(difference) = object else {
        return None;
    };
    let state = match difference.as_ref() {
        UpdatesDifference::Difference { state, .. } => state.as_ref(),
        UpdatesDifference::DifferenceSlice {
            intermediate_state, ..
        } => intermediate_state.as_ref(),
        UpdatesDifference::DifferenceEmpty { date, seq } => {
            return Some(Cursor {
                date: *date,
                seq: *seq,
                ..Cursor::default()
            });
        }
        UpdatesDifference::DifferenceTooLong { .. } => return None,
    };
    Some(Cursor {
        pts: state.pts,
        qts: state.qts,
        date: state.date,
        seq: state.seq,
    })
}

#[cfg(test)]
mod tests {
    use rtd_tg::{Object, UpdatesDifference, UpdatesState};

    #[test]
    fn difference_yields_a_cursor() {
        let difference = UpdatesDifference::Difference {
            flags: 0,
            topics: None,
            new_messages: Vec::new(),
            new_encrypted_messages: Vec::new(),
            other_updates: Vec::new(),
            chats: Vec::new(),
            users: Vec::new(),
            state: Box::new(UpdatesState {
                pts: 10,
                qts: 2,
                date: 100,
                seq: 1,
                unread_count: 0,
            }),
        };
        let object = Object::UpdatesDifference(Box::new(difference));
        let cursor = super::from_difference(&object).expect("cursor");
        assert_eq!(cursor.pts, 10);
        assert_eq!(cursor.date, 100);
    }

    #[test]
    fn unrelated_object_has_no_cursor() {
        let object = Object::Bool(Box::new(rtd_tg::Bool::BoolTrue));
        assert!(super::from_difference(&object).is_none());
    }
}
