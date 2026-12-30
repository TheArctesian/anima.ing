//! A device that speaks the clipboard channel, for text. It takes each text that the client offers, as a device that
//! pastes at once, and it can offer the last one back.

use anima_gateway::rdp::{ClipboardNotes, Said};
use ironrdp_acceptor::AcceptorResult;
use ironrdp_cliprdr::CliprdrServer;
use ironrdp_cliprdr::pdu::{ClipboardFormat, ClipboardFormatId, FormatDataResponse};
use ironrdp_core::{IntoOwned as _, decode};
use ironrdp_pdu::mcs::McsMessage;
use ironrdp_pdu::x224::X224;
use ironrdp_svc::{SvcMessage, server_encode_svc_messages};

use super::Seen;
use super::connection::Ended;
use super::input::heard;

const TEXT: ClipboardFormatId = ClipboardFormatId::CF_UNICODETEXT;

pub(super) fn channel() -> CliprdrServer {
    CliprdrServer::new(Box::new(ClipboardNotes::default()))
}

#[derive(Default)]
pub(super) struct Clipboard {
    /// The last text of the client.
    text: Option<String>,
}

/// What one message of the client leads to.
#[derive(Default)]
pub(super) struct Heard {
    pub(super) answer: Vec<u8>,
    pub(super) seen: Vec<Seen>,
}

impl Heard {
    /// Keys and the pointer, which the device does not answer.
    pub(super) fn input(frame: &[u8]) -> Self {
        Self {
            answer: Vec::new(),
            seen: heard(frame),
        }
    }
}

impl Clipboard {
    /// The device's first messages on the channel; nothing when the session has no such channel.
    pub(super) fn open(session: &mut AcceptorResult) -> Result<Vec<u8>, Ended> {
        let messages = match session.static_channels.get_by_type_mut::<CliprdrServer>() {
            Some(channel) => channel.start()?,
            None => Vec::new(),
        };
        encoded(messages, session)
    }

    /// Offers the last text of the client, as if it was copied on the device.
    pub(super) fn offer(session: &mut AcceptorResult) -> Result<Vec<u8>, Ended> {
        let messages = match clipboard(session) {
            Some(clipboard) => clipboard
                .initiate_copy(&[ClipboardFormat::new(TEXT)])?
                .into(),
            None => Vec::new(),
        };
        encoded(messages, session)
    }

    pub(super) fn hear(
        &mut self,
        frame: &[u8],
        session: &mut AcceptorResult,
    ) -> Result<Heard, Ended> {
        let channels = &mut session.static_channels;
        let Some(ours) = channels.get_channel_id_by_type::<CliprdrServer>() else {
            return Ok(Heard::default());
        };
        let Ok(X224(McsMessage::SendDataRequest(part))) = decode::<X224<McsMessage<'_>>>(frame)
        else {
            return Ok(Heard::default());
        };
        let Some(channel) = channels
            .get_by_type_mut::<CliprdrServer>()
            .filter(|_| part.channel_id == ours)
        else {
            return Ok(Heard::default());
        };
        let mut messages = channel.process(&part.user_data)?;
        let mut seen = Vec::new();
        let Some(clipboard) = clipboard(session) else {
            return Ok(Heard::default());
        };
        let said = clipboard
            .downcast_backend_mut::<ClipboardNotes>()
            .map(ClipboardNotes::take);
        for said in said.unwrap_or_default() {
            let more: Vec<SvcMessage> = match said {
                Said::CopiedText => clipboard.initiate_paste(TEXT)?.into(),
                Said::WantsText => {
                    let response = self.text.as_deref().map_or_else(
                        FormatDataResponse::new_error,
                        FormatDataResponse::new_unicode_string,
                    );
                    clipboard.submit_format_data(response.into_owned())?.into()
                }
                Said::Text(text) => {
                    self.text = Some(text.clone());
                    seen.push(Seen::Copied(text));
                    Vec::new()
                }
                Said::WhatIsThere => Vec::new(),
            };
            messages.extend(more);
        }
        Ok(Heard {
            answer: encoded(messages, session)?,
            seen,
        })
    }
}

fn clipboard(session: &mut AcceptorResult) -> Option<&mut CliprdrServer> {
    session
        .static_channels
        .get_by_type_mut::<CliprdrServer>()?
        .channel_processor_downcast_mut()
}

fn encoded(messages: Vec<SvcMessage>, session: &AcceptorResult) -> Result<Vec<u8>, Ended> {
    let channel = session
        .static_channels
        .get_channel_id_by_type::<CliprdrServer>();
    let Some(channel) = channel.filter(|_| !messages.is_empty()) else {
        return Ok(Vec::new());
    };
    Ok(server_encode_svc_messages(
        messages,
        channel,
        session.user_channel_id,
    )?)
}
