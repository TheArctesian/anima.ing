//! `anima code stream piece`: the pieces of work of a workstream (WKS-004 to WKS-008).

use super::documents::{
    WorkstreamPieceAdd, WorkstreamPieceDecide, WorkstreamPieceLink, WorkstreamPieceOrder,
    workstream_piece_add, workstream_piece_decide, workstream_piece_link, workstream_piece_order,
};
use super::read::find;
use super::render;
use crate::failure::Failure;
use crate::invocation::Invocation;

use workstream_piece_decide::WorkstreamPieceDecision as Decision;

#[derive(Debug, clap::Subcommand)]
pub enum PieceCommand {
    /// Add a piece at the end. It is accepted, because you wrote it.
    Add(AddArgs),
    /// Accept a proposed, dropped or finished piece.
    Accept(PieceArgs),
    /// Drop a piece.
    Drop(PieceArgs),
    /// Say that a piece is done.
    Done(PieceArgs),
    /// Give the pieces a new order: name each piece one time.
    Order(OrderArgs),
    /// Link a thread, an issue or a pull request to a piece.
    Link(LinkArgs),
}

impl PieceCommand {
    /// Runs the command.
    ///
    /// # Errors
    /// [`Failure`] for an unknown workstream or piece, a refusal or a missing token.
    pub async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        match self {
            Self::Add(args) => args.run(invocation).await,
            Self::Accept(args) => args.decide(invocation, Decision::ACCEPT).await,
            Self::Drop(args) => args.decide(invocation, Decision::DROP).await,
            Self::Done(args) => args.decide(invocation, Decision::DONE).await,
            Self::Order(args) => args.run(invocation).await,
            Self::Link(args) => args.run(invocation).await,
        }
    }
}

#[derive(Debug, clap::Args)]
pub struct AddArgs {
    /// The workstream's ID or name.
    stream: String,
    /// 1 to 120 characters on one line.
    #[arg(long)]
    title: String,
    /// What to do, in at most 8,000 characters: not a secret.
    #[arg(long, default_value = "")]
    description: String,
    /// How you know that it is finished, in at most 2,000 characters.
    #[arg(long, default_value = "")]
    finish_line: String,
    /// The ID of a repository of a project of the workstream.
    #[arg(long)]
    repository: Option<String>,
    /// The IDs of pieces that end before this one starts, comma separated.
    #[arg(long, value_delimiter = ',')]
    waits_for: Vec<String>,
    /// The UUID of an earlier `add` whose answer did not come: the hub gives the same piece
    /// again and adds no second one.
    #[arg(long)]
    request: Option<uuid::Uuid>,
}

impl AddArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let variables = workstream_piece_add::Variables {
            workstream: find(&hub, &self.stream).await?.id,
            request: (self.request.unwrap_or_else(uuid::Uuid::now_v7)).to_string(),
            input: workstream_piece_add::WorkstreamPieceInput {
                title: self.title,
                description: self.description,
                finish_line: self.finish_line,
                repository_id: self.repository,
                waits_for: self.waits_for,
            },
        };
        let answer = hub.run::<WorkstreamPieceAdd>(variables).await?;
        (invocation.output).data(&answer.add_workstream_piece, render::piece)
    }
}

#[derive(Debug, clap::Args)]
pub struct PieceArgs {
    /// The piece's ID (see `anima code stream get`).
    piece: String,
}

impl PieceArgs {
    async fn decide(self, invocation: &Invocation, decision: Decision) -> Result<(), Failure> {
        let variables = workstream_piece_decide::Variables {
            id: self.piece,
            decision,
        };
        let hub = invocation.hub()?;
        let answer = hub.run::<WorkstreamPieceDecide>(variables).await?;
        (invocation.output).data(&answer.decide_workstream_piece, render::piece)
    }
}

#[derive(Debug, clap::Args)]
pub struct OrderArgs {
    /// The workstream's ID or name.
    stream: String,
    /// The IDs of all the pieces, the first piece first.
    #[arg(required = true)]
    pieces: Vec<String>,
}

impl OrderArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let hub = invocation.hub()?;
        let stream = find(&hub, &self.stream).await?;
        let variables = workstream_piece_order::Variables {
            workstream: stream.id,
            revision: stream.revision,
            pieces: self.pieces,
        };
        let answer = hub.run::<WorkstreamPieceOrder>(variables).await?;
        (invocation.output).data(&answer.order_workstream_pieces, render::pieces)
    }
}

#[derive(Debug, clap::Args)]
pub struct LinkArgs {
    /// The piece's ID.
    piece: String,
    #[command(flatten)]
    link: LinkTarget,
}

/// The one thing to link.
#[derive(Debug, clap::Args)]
#[group(required = true, multiple = false)]
struct LinkTarget {
    /// The ID of a thread that the hub knows.
    #[arg(long)]
    thread: Option<String>,
    /// The number of a pull request in the repository of the piece.
    #[arg(long)]
    pull_request: Option<i64>,
    /// The number of an issue in the repository of the piece.
    #[arg(long)]
    issue: Option<i64>,
}

impl LinkArgs {
    async fn run(self, invocation: &Invocation) -> Result<(), Failure> {
        let variables = workstream_piece_link::Variables {
            id: self.piece,
            link: workstream_piece_link::WorkstreamLinkInput {
                thread_id: self.link.thread,
                pull_request_number: self.link.pull_request,
                issue_number: self.link.issue,
            },
        };
        let hub = invocation.hub()?;
        let answer = hub.run::<WorkstreamPieceLink>(variables).await?;
        (invocation.output).data(&answer.link_workstream_piece, render::piece)
    }
}
