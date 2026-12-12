//! The tree of threads (THR-066 to THR-072, THR-110, THR-200, THR-201): the parent links, the
//! reach of a child, the envelope of a message between threads, its delivery at most once, the
//! rate of a tree, the tools that a thread gets for its own tree and the frame of their socket.
//!
//! Pure: time and the random token of a fence are parameters. The runner of the daemon does the
//! I/O (the socket, the record, the program).

mod done;
mod envelope;
mod frame;
mod mail;
mod rate;
mod reach;
mod report;
mod shape;
mod tools;

pub use done::{DoneCheck, Found, MOST_CHECKS, branch_ok, path_ok, verdict};
pub use envelope::{Envelope, Fence, LetterKind, MOST_TEXT, clean};
pub use frame::{
    FrameError, MOST_CALL_BYTES, MOST_REPLY_BYTES, TOKEN_BYTES, Token, call_frame, length,
    read_call,
};
pub use mail::{
    Delivery, Full, Letter, MOST_LETTERS, MOST_TREE_LETTERS, Mailbox, Route, Target, route,
};
pub use rate::{Over, RATE, Rate, Rates};
pub use reach::{Wider, within};
pub use report::{FORM, Report};
pub use shape::Forest;
pub use tools::{BadCall, MOST_BRIEF, Place, TOOL_PREFIX, TreeCall, list as tool_list};
