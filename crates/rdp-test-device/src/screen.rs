use std::borrow::Cow;

use anima_gateway::screen::Area;
use ironrdp_acceptor::{AcceptorResult, DesktopSize};
use ironrdp_core::{Encode, encode_vec};
use ironrdp_pdu::PduResult;
use ironrdp_pdu::bitmap::{BitmapData, BitmapUpdateData, Compression};
use ironrdp_pdu::fast_path::{
    EncryptionFlags, FastPathHeader, FastPathUpdatePdu, Fragmentation, UpdateCode,
};
use ironrdp_pdu::gcc::ChannelName;
use ironrdp_pdu::geometry::InclusiveRectangle;
use ironrdp_pdu::mcs::SendDataIndication;
use ironrdp_pdu::rdp::capability_sets::{
    Bitmap, BitmapDrawingFlags, CapabilitySet, General, GeneralExtraFlags, Input, InputFlags,
};
use ironrdp_pdu::rdp::headers::{ServerDeactivateAll, ShareControlHeader, ShareControlPdu};
use ironrdp_pdu::x224::X224;
use ironrdp_svc::{SvcMessage, SvcProcessor, SvcServerProcessor, impl_as_any};

const PIXEL: usize = 4;
/// Leaves room for the headers within the fast-path PDU's limit of 0x7fff bytes.
pub(super) const MOST_BYTES: usize = 0x7000;

pub(super) fn capabilities(size: DesktopSize) -> Vec<CapabilitySet> {
    let general = General {
        extra_flags: GeneralExtraFlags::FASTPATH_OUTPUT_SUPPORTED
            | GeneralExtraFlags::NO_BITMAP_COMPRESSION_HDR,
        ..General::default()
    };
    let bitmap = Bitmap {
        pref_bits_per_pix: 32,
        desktop_width: size.width,
        desktop_height: size.height,
        desktop_resize_flag: true,
        drawing_flags: BitmapDrawingFlags::empty(),
    };
    let input = Input {
        input_flags: InputFlags::SCANCODES
            | InputFlags::MOUSEX
            | InputFlags::UNICODE
            | InputFlags::FASTPATH_INPUT
            | InputFlags::FASTPATH_INPUT_2
            | InputFlags::TS_MOUSE_HWHEEL,
        keyboard_layout: 0,
        keyboard_type: None,
        keyboard_subtype: 0,
        keyboard_function_key: 0,
        keyboard_ime_filename: String::new(),
    };
    vec![
        CapabilitySet::General(general),
        CapabilitySet::Bitmap(bitmap),
        CapabilitySet::Input(input),
    ]
}

pub(super) fn fill(area: Area, [red, green, blue]: [u8; 3]) -> Vec<u8> {
    let row = area.width * PIXEL;
    assert!(row > 0 && row <= MOST_BYTES, "a row fits in one update");
    let band = MOST_BYTES / row;
    let mut pdus = Vec::new();
    for top in (area.y..area.y + area.height).step_by(band) {
        let rows = band.min(area.y + area.height - top);
        // Bottom-up row order and four-byte padding do not matter for 32-bit rows of one colour.
        let pixels = [blue, green, red, 0].repeat(area.width * rows);
        let rectangle = InclusiveRectangle {
            left: wire(area.x),
            top: wire(top),
            right: wire(area.x + area.width - 1),
            bottom: wire(top + rows - 1),
        };
        let bitmap = BitmapData {
            rectangle,
            width: wire(area.width),
            height: wire(rows),
            bits_per_pixel: 32,
            compression_flags: Compression::empty(),
            compressed_data_header: None,
            bitmap_data: &pixels,
        };
        let update = BitmapUpdateData {
            rectangles: vec![bitmap],
        };
        pdus.extend(fast_path(&encode_vec(&update).expect("a bitmap update")));
    }
    pdus
}

pub(super) fn fast_path(update: &[u8]) -> Vec<u8> {
    let update = FastPathUpdatePdu {
        fragmentation: Fragmentation::Single,
        update_code: UpdateCode::Bitmap,
        compression_flags: None,
        compression_type: None,
        data: update,
    };
    let header = FastPathHeader::new(EncryptionFlags::empty(), update.size());
    let mut pdu = encode_vec(&header).expect("a fast-path header");
    pdu.extend(encode_vec(&update).expect("a fast-path update"));
    pdu
}

pub(super) fn deactivate_all(session: &AcceptorResult) -> Vec<u8> {
    let deactivate = ShareControlHeader {
        share_id: 0,
        pdu_source: session.io_channel_id,
        share_control_pdu: ShareControlPdu::ServerDeactivateAll(ServerDeactivateAll),
    };
    let indication = SendDataIndication {
        initiator_id: session.user_channel_id,
        channel_id: session.io_channel_id,
        user_data: Cow::Owned(encode_vec(&deactivate).expect("a Deactivate All")),
    };
    encode_vec(&X224(indication)).expect("an X.224 PDU")
}

/// A Format List Response (MS-RDPECLIP 2.2.3.2), which asks for no answer, on the client's
/// first channel, where the gateway puts its clipboard.
/// The clipboard channel by its name only: the device reads its messages nowhere, and learns
/// the channel ID that the client gave it. The client chooses the order of its channels, so the
/// first one is not always the clipboard.
#[derive(Debug)]
pub(super) struct ClipboardChannel;

impl_as_any!(ClipboardChannel);

impl SvcProcessor for ClipboardChannel {
    fn channel_name(&self) -> ChannelName {
        ChannelName::from_static(b"cliprdr\0")
    }

    fn process(&mut self, _payload: &[u8]) -> PduResult<Vec<SvcMessage>> {
        Ok(Vec::new())
    }
}

impl SvcServerProcessor for ClipboardChannel {}

/// A clipboard Format List Response on the clipboard channel, as xrdp sends it while its screen
/// changes; nothing when the client joined no clipboard channel.
pub(super) fn clipboard_reply(session: &AcceptorResult) -> Vec<u8> {
    let Some(channel_id) = session
        .static_channels
        .get_channel_id_by_type::<ClipboardChannel>()
    else {
        return Vec::new();
    };
    // The channel header: the length of the message, then "first" and "last".
    let mut message = vec![8, 0, 0, 0, 3, 0, 0, 0];
    // `CB_FORMAT_LIST_RESPONSE`, `CB_RESPONSE_OK`, no data.
    message.extend([3, 0, 1, 0, 0, 0, 0, 0]);
    let indication = SendDataIndication {
        initiator_id: session.user_channel_id,
        channel_id,
        user_data: Cow::Owned(message),
    };
    encode_vec(&X224(indication)).expect("an X.224 PDU")
}

pub(super) fn wire(value: usize) -> u16 {
    u16::try_from(value).expect("a screen coordinate")
}
