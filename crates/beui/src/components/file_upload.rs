//! Choosing files to upload, by dropping them or from the system's dialog.
//!
//! [`FileUpload`] is a queue with progress, and [`AttachmentUpload`] a list of files, links, images
//! and recordings. The app does the uploading and tells them how it goes.

mod attachments;
mod files;
mod near;
mod parts;
mod preview;
mod queue;
mod row;
mod turn;

use crate::shared::rows;
pub use attachments::{
    AttachmentKind, AttachmentLabels, AttachmentStatus, AttachmentUpload, AttachmentUploadItem,
};
pub use files::FileRejection;
pub use queue::{
    FileUpload, FileUploadItem, FileUploadLabels, FileUploadStatus, FileUploadVariant,
};

#[cfg(test)]
mod tests;
