//! SigmaOS Wayland Portal
//!
//! Sandboxed desktop portal implementing SigmaOS-native interfaces for
//! file chooser, notifications, and screen capture. Applications running
//! inside a SigmaOS jail or capability sandbox communicate with the portal
//! broker instead of accessing system resources directly.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// A request from a sandboxed application to the portal broker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortalRequest {
    /// Ask the user to pick one or more files.
    FileChooser {
        title: String,
        multiple: bool,
        filters: Vec<String>,
    },
    /// Show a system notification.
    Notification {
        summary: String,
        body: String,
        urgency: Urgency,
    },
    /// Request a screen capture session.
    ScreenCapture {
        source_type: CaptureSource,
    },
    /// Request clipboard read access.
    ClipboardRead,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Urgency {
    Low,
    Normal,
    Critical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptureSource {
    Monitor,
    Window,
    Region,
}

/// A response from the portal broker to the requesting application.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PortalResponse {
    /// User selected files.
    FilesSelected(Vec<PathBuf>),
    /// Notification was posted.
    NotificationPosted { id: u32 },
    /// Screen capture session token.
    CaptureSession { token: String },
    /// Clipboard content.
    ClipboardContent(String),
    /// User cancelled or portal denied the request.
    Cancelled,
}

#[derive(Debug, Error, PartialEq)]
pub enum PortalError {
    #[error("request type is not supported by this portal instance")]
    Unsupported,
    #[error("notification summary must not be empty")]
    EmptySummary,
    #[error("file chooser title must not be empty")]
    EmptyTitle,
    #[error("capture source is restricted by the current capability pledge")]
    CapabilityDenied,
}

/// Validates a portal request before dispatching.
pub fn validate_request(req: &PortalRequest) -> Result<(), PortalError> {
    match req {
        PortalRequest::Notification { summary, .. } if summary.is_empty() => {
            Err(PortalError::EmptySummary)
        }
        PortalRequest::FileChooser { title, .. } if title.is_empty() => {
            Err(PortalError::EmptyTitle)
        }
        _ => Ok(()),
    }
}

/// A simple synchronous portal broker for testing and embedded use.
pub struct PortalBroker {
    next_notification_id: u32,
}

impl PortalBroker {
    pub fn new() -> Self {
        Self {
            next_notification_id: 1,
        }
    }

    /// Process a validated portal request.
    pub fn handle(&mut self, req: PortalRequest) -> Result<PortalResponse, PortalError> {
        validate_request(&req)?;
        match req {
            PortalRequest::FileChooser { .. } => {
                // In production: show file chooser UI; here return cancelled for headless.
                Ok(PortalResponse::Cancelled)
            }
            PortalRequest::Notification { .. } => {
                let id = self.next_notification_id;
                self.next_notification_id += 1;
                Ok(PortalResponse::NotificationPosted { id })
            }
            PortalRequest::ScreenCapture { .. } => {
                Ok(PortalResponse::CaptureSession {
                    token: format!("sigma-capture-{}", self.next_notification_id),
                })
            }
            PortalRequest::ClipboardRead => {
                Ok(PortalResponse::ClipboardContent(String::new()))
            }
        }
    }
}

impl Default for PortalBroker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Arrange: valid notification request
    // Act: broker.handle()
    // Assert: NotificationPosted with incrementing ID
    #[test]
    fn test_notification_returns_posted_id_aaa() {
        let mut broker = PortalBroker::new();
        let req = PortalRequest::Notification {
            summary: "SigmaOS Update".to_string(),
            body: "A new generation is available.".to_string(),
            urgency: Urgency::Normal,
        };
        let resp = broker.handle(req).unwrap();
        assert_eq!(resp, PortalResponse::NotificationPosted { id: 1 });
    }

    // Arrange: notification with empty summary
    // Act: validate_request
    // Assert: EmptySummary error
    #[test]
    fn test_empty_summary_notification_rejected_aaa() {
        let req = PortalRequest::Notification {
            summary: "".to_string(),
            body: "body".to_string(),
            urgency: Urgency::Low,
        };
        assert_eq!(validate_request(&req), Err(PortalError::EmptySummary));
    }

    // Arrange: file chooser with empty title
    // Act: validate_request
    // Assert: EmptyTitle error
    #[test]
    fn test_empty_title_file_chooser_rejected_aaa() {
        let req = PortalRequest::FileChooser {
            title: "".to_string(),
            multiple: false,
            filters: vec![],
        };
        assert_eq!(validate_request(&req), Err(PortalError::EmptyTitle));
    }

    // Arrange: screen capture request
    // Act: broker.handle()
    // Assert: CaptureSession token returned
    #[test]
    fn test_screen_capture_returns_session_token_aaa() {
        let mut broker = PortalBroker::new();
        let req = PortalRequest::ScreenCapture {
            source_type: CaptureSource::Monitor,
        };
        let resp = broker.handle(req).unwrap();
        assert!(matches!(resp, PortalResponse::CaptureSession { .. }));
    }

    // Arrange: file chooser (headless)
    // Act: broker.handle()
    // Assert: Cancelled (no UI)
    #[test]
    fn test_file_chooser_headless_returns_cancelled_aaa() {
        let mut broker = PortalBroker::new();
        let req = PortalRequest::FileChooser {
            title: "Open File".to_string(),
            multiple: false,
            filters: vec!["*.rs".to_string()],
        };
        let resp = broker.handle(req).unwrap();
        assert_eq!(resp, PortalResponse::Cancelled);
    }

    // Arrange: multiple notifications
    // Act: handle twice
    // Assert: IDs increment
    #[test]
    fn test_notification_ids_increment_aaa() {
        let mut broker = PortalBroker::new();
        let make = || PortalRequest::Notification {
            summary: "Title".to_string(),
            body: "body".to_string(),
            urgency: Urgency::Normal,
        };
        let r1 = broker.handle(make()).unwrap();
        let r2 = broker.handle(make()).unwrap();
        assert_eq!(r1, PortalResponse::NotificationPosted { id: 1 });
        assert_eq!(r2, PortalResponse::NotificationPosted { id: 2 });
    }

    // Arrange: broker, send Critical-urgency notification
    // Act: handle returns NotificationPosted
    // Assert: response is NotificationPosted (critical urgency is accepted)
    #[test]
    fn test_critical_urgency_notification_accepted_aaa() {
        let mut broker = PortalBroker::new();
        let req = PortalRequest::Notification {
            summary: "Security alert".to_string(),
            body: "Boot integrity failed".to_string(),
            urgency: Urgency::Critical,
        };
        let resp = broker.handle(req).unwrap();
        assert!(matches!(resp, PortalResponse::NotificationPosted { .. }));
    }

    // Arrange: broker, send ScreenCapture for Window source
    // Act: handle returns CaptureSession token
    // Assert: token is non-empty
    #[test]
    fn test_screen_capture_window_returns_token_aaa() {
        let mut broker = PortalBroker::new();
        let req = PortalRequest::ScreenCapture { source_type: CaptureSource::Window };
        let resp = broker.handle(req).unwrap();
        if let PortalResponse::CaptureSession { token } = resp {
            assert!(!token.is_empty());
        } else {
            panic!("expected CaptureSession");
        }
    }
}
