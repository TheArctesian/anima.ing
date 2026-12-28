//! What the test SSH server answers to a command.

use russh::{ChannelId, server};

#[derive(Clone, Debug)]
pub(crate) enum Answer {
    Exit {
        stdout: Vec<u8>,
        stderr: Vec<u8>,
        status: u32,
    },
    Echo,
    /// Fails each `docker` command and succeeds for each other one.
    RestrictedDocker,
    Hang,
    /// Closes the channel with no exit status, as a command ended by a signal does.
    NoStatus,
    Refuse,
}

pub(super) async fn reply(
    handle: server::Handle,
    channel: ChannelId,
    answer: Answer,
    line: Vec<u8>,
) {
    let (stdout, stderr, status) = match answer {
        Answer::Exit {
            stdout,
            stderr,
            status,
        } => (stdout, stderr, status),
        Answer::Echo => ([line, b"\n".to_vec()].concat(), Vec::new(), 0),
        Answer::RestrictedDocker => {
            let docker = line.windows(9).any(|part| part == b"docker ps");
            (Vec::new(), Vec::new(), u32::from(docker))
        }
        Answer::NoStatus => {
            let _ = async {
                handle.eof(channel).await?;
                handle.close(channel).await
            }
            .await;
            return;
        }
        Answer::Hang | Answer::Refuse => return,
    };
    let sent = async {
        handle
            .extended_data(channel, 1, stderr)
            .await
            .map_err(drop)?;
        handle.data(channel, stdout).await.map_err(drop)?;
        handle.exit_status_request(channel, status).await?;
        handle.eof(channel).await?;
        handle.close(channel).await
    };
    // The hub may have closed the channel first, which ends the reply.
    let _ = sent.await;
}
