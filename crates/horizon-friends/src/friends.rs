/// Friends list and player management for POC404
use crate::{Code, PathMode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;

/// A friend entry from the Tox DHT
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Friend {
    /// The friend's Tox nickname/name
    pub nickname: String,
    /// The friend's Tox ID (public key)
    pub tox_id: String,
    /// The friend's Minecraft username (if known)
    pub minecraft_username: Option<String>,
    /// The friend's current status
    pub status: FriendStatus,
    /// Last seen timestamp
    pub last_seen: u64,
    /// Whether they have accepted a friend request
    pub friend_request_accepted: bool,
}

/// Friend status states
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FriendStatus {
    /// Online and available
    Online,
    /// Offline
    Offline,
    /// Away
    Away,
    /// Busy
    Busy,
    /// Request sent, waiting for acceptance
    RequestSent,
    /// Request received, waiting for response
    RequestReceived,
}

/// The friends list manager
pub struct FriendsList {
    /// Map of friend ID to friend data
    friends: HashMap<String, Friend>,
    /// Pending friend requests
    pending_requests: Vec<PendingFriendRequest>,
}

/// A pending friend request
#[derive(Debug, Clone)]
pub struct PendingFriendRequest {
    /// The friend's Tox ID
    pub tox_id: String,
    /// The friend's requested nickname
    pub nickname: String,
    /// When the request was sent
    pub timestamp: u64,
}

/// Message types for friend communication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FriendMessage {
    /// A simple text message
    Text { message: String, timestamp: u64 },
    /// A request to join a world
    JoinWorld { code: Code, timestamp: u64 },
    /// Sharing an image reference
    ShareImage { image_id: String, timestamp: u64 },
    /// System notification
    System { text: String, timestamp: u64 },
}

/// Send a message to a friend
pub fn send_friend_message(tox_id: &str, message: &FriendMessage) -> Result<(), String> {
    // In a real implementation, this would send via the Tox DHT
    // For now, just log the message
    let ser = serde_json::to_string(message).map_err(|e| format!("Serialization error: {}", e))?;
    println!("Sending message to {}: {}", tox_id, ser);
    Ok(())
}

/// Parse a friend message
pub fn parse_friend_message(raw: &str) -> Option<FriendMessage> {
    let msg: FriendMessage = serde_json::from_str(raw).ok()?;
    Some(msg)
}

/// Render a friend entry in the UI
pub fn render_friend_entry(friend: &Friend) -> DioxusNode {
    let color = match friend.status {
        FriendStatus::Online => "#00ff00",
        FriendStatus::Away => "#ffaa00",
        FriendStatus::Busy => "#ff0000",
        FriendStatus::Offline => "#666666",
        _ => "#888888",
    };

    DioxusNode::Element {
        tag: "div".into(),
        attrs: vec![
            ("class", "friend-entry".into()),
            ("style", format!("color: {}; border-bottom: 1px solid #333; padding: 0.5rem 0;", color).into()),
        ],
        children: vec![
            DioxusNode::Element {
                tag: "span".into(),
                attrs: vec![
                    ("class", "friend-nickname".into()),
                    ("style", format!("color: {}; font-weight: bold;", color).into()),
                ],
                children: vec![DioxusNode::Text {
                    value: friend.nickname.clone().into(),
                }],
            },
            // Minecraft username if available
            if let Some(ref mc_name) = friend.minecraft_username {
                DioxusNode::Element {
                    tag: "span".into(),
                    attrs: vec![
                        ("class", "minecraft-username".into()),
                        ("style", "margin-left: 1rem; color: #34c38f; font-size: 0.8rem;".into()),
                    ],
                    children: vec![DioxusNode::Text {
                        value: format!("(@{})", mc_name).into(),
                    }],
                }
            } else {
                // Button to look up Minecraft username
                DioxusNode::Element {
                    tag: "button".into(),
                    attrs: vec![
                        ("class", "lookup-btn".into()),
                        ("onclick", "lookup:minecraft".into()),
                        ("style", "margin-left: 1rem; padding: 0.2rem 0.5rem; background: #333; color: #fff; border: 1px solid #666; border-radius: 3px; font-size: 0.7rem;".into()),
                    ],
                    children: vec![DioxusNode::Text {
                        value: "MC".into(),
                    }],
                }
            },
            // Status indicator
            DioxusNode::Element {
                tag: "span".into(),
                attrs: vec![
                    ("class", "status-dot".into()),
                    ("style", format!("background: {}; width: 8px; height: 8px; border-radius: 50%;", color).into()),
                ],
                children: vec![],
            },
        ],
    }
}

/// Render the friends list header
pub fn render_friends_header() -> DioxusNode {
    DioxusNode::Element {
        tag: "div".into(),
        attrs: vec![
            ("class", "friends-header".into()),
            ("style", "display: flex; justify-content: space-between; align-items: center; padding: 0.5rem 0; border-bottom: 1px solid #333;".into()),
        ],
        children: vec![
            DioxusNode::Text {
                value: "Friends".into(),
            },
            DioxusNode::Text {
                value: "Add Friend".into(),
            },
        ],
    }
}

/// Add a friend from Tox ID
pub fn add_friend(tox_id: String, nickname: String) -> Result<(), String> {
    // Validate Tox ID format (should be 32 bytes hex)
    if tox_id.len() != 32 {
        return Err(format("Invalid Tox ID length: {}", tox_id.len()));
    }

    // In a real implementation, this would add to the Tox DHT
    println!("Adding friend: {} ({})", nickname, tox_id);
    Ok(())
}

/// Accept a friend request
pub fn accept_friend_request(tox_id: &str) -> Result<(), String> {
    // In a real implementation, this would accept the Tox friend request
    println!("Accepting friend request from {}", tox_id);
    Ok(())
}

/// Decline a friend request
pub fn decline_friend_request(tox_id: &str) -> Result<(), String> {
    // In a real implementation, this would decline the Tox friend request
    println!("Declining friend request from {}", tox_id);
    Ok(())
}