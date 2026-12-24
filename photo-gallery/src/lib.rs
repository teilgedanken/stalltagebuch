//! # Photo Gallery
//!
//! A reusable photo gallery management library with thumbnail generation and storage.
//!
//! This crate provides cross-platform photo management functionality, including:
//! - Photo storage and retrieval
//! - Automatic thumbnail generation (WebP format)
//! - Support for multiple photo sizes (small, medium, original)
//!
//! ## Platform Separation
//!
//! This crate focuses primarily on cross-platform photo logic (storage, thumbnails,
//! and UI components). Platform-specific image selection lives in the [`picker`]
//! module: Android uses the app's JNI bridge, while Linux uses the desktop file
//! chooser. Camera capture remains Android-only.
//!
//! Database operations and sync are handled by the parent application.
//!
//! ## Example Usage
//!
//! ```rust,ignore
//! use photo_gallery::{PhotoGalleryService, PhotoGalleryConfig};
//!
//! let config = PhotoGalleryConfig {
//!     storage_path: "/path/to/photos".to_string(),
//!     enable_thumbnails: true,
//!     thumbnail_small_size: 128,
//!     thumbnail_medium_size: 512,
//! };
//!
//! let service = PhotoGalleryService::new(config);
//! // Process photos and thumbnails
//! let (new_path, small_thumb, medium_thumb) =
//!     service.process_photo("/tmp/photo.jpg".to_string()).await?;
//! ```

pub mod models;
pub mod service;
pub mod thumbnail;

#[cfg(feature = "components")]
pub mod components;

pub mod picker;

pub use models::{Photo, PhotoCollection, PhotoGalleryConfig, PhotoResult, PhotoSize};
pub use service::{PhotoGalleryError, PhotoGalleryService};
pub use thumbnail::{ThumbnailError, create_thumbnails, rename_photo_with_uuid};

#[cfg(feature = "components")]
pub use components::{
    CollectionFullscreen, FullscreenImage, PhotoGalleryContext, PreviewCollection, PreviewImage,
    ThumbnailCollection, ThumbnailImage,
};

#[cfg(target_os = "android")]
pub use picker::AndroidPickerConfig;
pub use picker::{PickerError, capture_photo, has_camera_permission, pick_image, pick_images};
