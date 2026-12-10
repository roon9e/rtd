//! Extracting a downloadable file location from a message.
//!
//! Documents and photos are extracted; other media kinds are deferred.

use rtd_tg::{Document, InputFileLocation, Message, MessageMedia, Photo, PhotoSize};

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

/// Returns the downloadable location of `message`'s document or photo media.
#[must_use]
pub fn media_location(message: &Message) -> Option<MediaLocation> {
    let Message::Message { media, .. } = message else {
        return None;
    };
    match media.as_deref()? {
        MessageMedia::MessageMediaDocument {
            document: Some(document),
            ..
        } => document_location(document),
        MessageMedia::MessageMediaPhoto {
            photo: Some(photo), ..
        } => photo_location(photo),
        _ => None,
    }
}

/// Returns the document location of `document`.
fn document_location(document: &Document) -> Option<MediaLocation> {
    let Document::Document {
        id,
        access_hash,
        file_reference,
        size,
        dc_id,
        ..
    } = document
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

/// Returns the location of the largest size of `photo`.
fn photo_location(photo: &Photo) -> Option<MediaLocation> {
    let Photo::Photo {
        id,
        access_hash,
        file_reference,
        sizes,
        dc_id,
        ..
    } = photo
    else {
        return None;
    };
    let largest = sizes
        .iter()
        .filter_map(photo_size)
        .max_by_key(|size| size.pixels)?;
    Some(MediaLocation {
        location: InputFileLocation::InputPhotoFileLocation {
            id: *id,
            access_hash: *access_hash,
            file_reference: file_reference.clone(),
            thumb_size: largest.thumb_size,
        },
        size: largest.bytes,
        dc: *dc_id,
    })
}

/// The dimensions, byte size and thumbnail type of a downloadable photo size.
struct PhotoExtract {
    /// The size type string used as `thumb_size`.
    thumb_size: String,
    /// The pixel area, used to pick the largest size.
    pixels: i64,
    /// The byte size.
    bytes: usize,
}

/// Extracts a downloadable size from a `PhotoSize`, ignoring empty/stripped
/// placeholders.
fn photo_size(size: &PhotoSize) -> Option<PhotoExtract> {
    let (type_, w, h, bytes) = match size {
        PhotoSize::PhotoSize { type_, w, h, size } => (type_, *w, *h, usize::try_from(*size).ok()?),
        PhotoSize::PhotoCachedSize { type_, w, h, bytes } => (type_, *w, *h, bytes.len()),
        PhotoSize::PhotoSizeProgressive { type_, w, h, sizes } => {
            (type_, *w, *h, usize::try_from(*sizes.last()?).ok()?)
        }
        PhotoSize::PhotoSizeEmpty { .. }
        | PhotoSize::PhotoStrippedSize { .. }
        | PhotoSize::PhotoPathSize { .. } => return None,
    };
    Some(PhotoExtract {
        thumb_size: type_.clone(),
        pixels: i64::from(w) * i64::from(h),
        bytes,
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
        assert!(super::media_location(&message).is_none());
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
        let message = message_with(MessageMedia::MessageMediaDocument {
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
        });
        let location = super::media_location(&message).expect("location");
        assert_eq!(location.size, 2048);
        assert_eq!(location.dc, 4);
    }

    #[test]
    fn photo_media_picks_the_largest_size() {
        let photo = rtd_tg::Photo::Photo {
            flags: 0,
            has_stickers: false,
            id: 7,
            access_hash: 8,
            file_reference: vec![4, 5, 6],
            date: 0,
            sizes: vec![
                rtd_tg::PhotoSize::PhotoSize {
                    type_: "s".to_owned(),
                    w: 100,
                    h: 100,
                    size: 1000,
                },
                rtd_tg::PhotoSize::PhotoSize {
                    type_: "y".to_owned(),
                    w: 800,
                    h: 600,
                    size: 50_000,
                },
            ],
            video_sizes: None,
            dc_id: 5,
        };
        let message = message_with(MessageMedia::MessageMediaPhoto {
            flags: 0,
            spoiler: false,
            live_photo: false,
            photo: Some(Box::new(photo)),
            ttl_seconds: None,
            video: None,
        });
        let location = super::media_location(&message).expect("location");
        assert_eq!(location.size, 50_000);
        assert_eq!(location.dc, 5);
        assert!(matches!(
            location.location,
            rtd_tg::InputFileLocation::InputPhotoFileLocation { ref thumb_size, .. }
                if thumb_size == "y"
        ));
    }

    /// Wraps `media` in a minimal `message` envelope.
    fn message_with(media: MessageMedia) -> Message {
        Message::Message {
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
            media: Some(Box::new(media)),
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
        }
    }
}
