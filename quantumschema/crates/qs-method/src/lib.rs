//! pqtrace served stage by stage (`docs/method-server.md`).
//!
//! The method is held as data: its ten stages, what each records and
//! what must hold before a stage is left. Nothing here adds to the
//! method; every row names the section it was taken from.

mod method;
pub use method::*;

mod args;
pub use args::{today, Answer};

mod state;
pub use state::*;

mod record;
pub use record::{record, withdraw};

mod gate;
pub use gate::*;

mod urgency;
pub use urgency::{urgency, Urgency};

mod asking;
pub use asking::{ask_the_user, open_questions, AT_A_TIME};

mod limits;
pub use limits::{broken, Broken};

mod sizes;
pub use sizes::sizes;

mod sign;
pub use sign::{sign, Signing};

mod artefacts;
pub use artefacts::*;

mod guide;
pub use guide::stage_guide;

mod served;
pub use served::INSTRUCTIONS;

/// Reading the system for an assessment: lines, searches and the check
/// of a citation, as tools.
pub mod reading;
