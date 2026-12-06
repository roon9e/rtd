//! Extracting a downloadable file location from a message.
//!
//! Only document media is extracted for now; photo thumbnails and other media
//! kinds are deferred.

use rtd_tg::{Document, InputFileLocation, Message, MessageMedia};

/// A downloadable media reference from a message.
#[derive(Debug, Clone)]
pub struct MediaLocation {
    /// The file location to download.
    pub location: InputFileLocation,
    /// The file size in bytes.
    pub size: usize,
    /// The datacenter that stores the file.
    pub dc: i32,
}

/// Returns the downloadable location of `message`'s document media, if any.
#[must_use]
pub fn document_location(message: &Message) -> Option<MediaLocation> {
    let Message::Message { media, .. } = message else {
        return None;
    };
    let MessageMedia::MessageMediaDocument {
        document: Some(document),
        ..
    } = media.as_deref()?
    else {
        return None;
    };
    let Document::Document {
        id,
        access_hash,
        file_reference,
        size,
        dc_id,
        ..
    } = document.as_ref()
    else {
        return None;
    };
    Some(MediaLocation {
        location: InputFileLocation::InputDocumentFileLocation {
            id: *id,
            access_hash: *access_hash,
            file_reference: file_reference.clone(),
            thumb_size: String::new(),
        },
        size: usize::try_from(*size).ok()?,
        dc: *dc_id,
    })
}

#[cfg(test)]
mod tests {
    use rtd_tg::{Document, Message, MessageMedia};

    #[test]
    fn message_without_media_has_no_location() {
        let message = Message::MessageEmpty {
            flags: 0,
            id: 1,
            peer_id: None,
        };
        assert!(super::document_location(&message).is_none());
    }

    #[test]
    fn document_media_yields_a_location() {
        let document = Document::Document {
            flags: 0,
            id: 9,
            access_hash: 11,
            file_reference: vec![1, 2, 3],
            date: 0,
            mime_type: "application/pdf".to_owned(),
            size: 2048,
            thumbs: None,
            video_thumbs: None,
            dc_id: 4,
            attributes: Vec::new(),
        };
        let message = Message::Message {
            flags: 0,
            out: false,
            mentioned: false,
            media_unread: false,
            silent: false,
            post: false,
            from_scheduled: false,
            legacy: false,
            edit_hide: false,
            pinned: false,
            noforwards: false,
            invert_media: false,
            flags2: 0,
            offline: false,
            video_processing_pending: false,
            paid_suggested_post_stars: false,
            paid_suggested_post_ton: false,
            id: 1,
            from_id: None,
            from_boosts_applied: None,
            from_rank: None,
            peer_id: Box::new(rtd_tg::Peer::PeerUser { user_id: 5 }),
            saved_peer_id: None,
            fwd_from: None,
            via_bot_id: None,
            via_business_bot_id: None,
            guestchat_via_from: None,
            reply_to: None,
            date: 0,
            message: String::new(),
            media: Some(Box::new(MessageMedia::MessageMediaDocument {
                flags: 0,
                nopremium: false,
                spoiler: false,
                video: false,
                round: false,
                voice: false,
                document: Some(Box::new(document)),
                alt_documents: None,
                video_cover: None,
                video_timestamp: None,
                ttl_seconds: None,
            })),
            reply_markup: None,
            entities: None,
            views: None,
            forwards: None,
            replies: None,
            edit_date: None,
            post_author: None,
            grouped_id: None,
            reactions: None,
            restriction_reason: None,
            ttl_period: None,
            quick_reply_shortcut_id: None,
            effect: None,
            factcheck: None,
            report_delivery_until_date: None,
            paid_message_stars: None,
            suggested_post: None,
            schedule_repeat_period: None,
            summary_from_language: None,
            rich_message: None,
        };
        let location = super::document_location(&message).expect("location");
        assert_eq!(location.size, 2048);
        assert_eq!(location.dc, 4);
    }
}
