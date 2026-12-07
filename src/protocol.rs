use serde::{Deserialize, Serialize};

/// Messages sent from a client to the Connect Four server
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum ClientMessage {
    /// Registers the player's display name when joining a match
    Join { name: String },
    /// Requests to drop a piece into a 1-indexed column (1..=7)
    DropPiece { column: usize },
    /// Signals a clean disconnect from the match
    Quit,
}

/// Messages sent from the Connect Four server to clients
#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type")]
pub enum ServerMessage {
    /// Confirms connection and assigns Player 1 (1) or Player 2 (2)
    Welcome { player_id: u8, message: String },
    /// Broadcasts the authoritative 6x7 board state and whose turn it is
    GameState {
        board: [[u8; 7]; 6],
        current_turn: u8,
        last_move: Option<usize>,
    },
    /// Notifies a client of an invalid move or protocol error
    Error { message: String },
    /// Announces the end of the match (win, draw, or opponent disconnect)
    GameOver { winner: Option<u8>, reason: String },
}

/// Serializes any message into a newline-delimited JSON string for TCP framing
pub fn encode_message<T: Serialize>(msg: &T) -> Result<String, serde_json::Error> {
    let mut json = serde_json::to_string(msg)?;
    json.push('\n');
    Ok(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_message_roundtrip() {
        let msg = ClientMessage::DropPiece { column: 4 };
        let encoded = encode_message(&msg).unwrap();
        assert!(encoded.ends_with('\n'));

        let decoded: ClientMessage = serde_json::from_str(encoded.trim()).unwrap();
        assert_eq!(msg, decoded);
    }

    #[test]
    fn test_server_message_roundtrip() {
        let msg = ServerMessage::Welcome {
            player_id: 1,
            message: "Waiting for opponent...".to_string(),
        };
        let encoded = encode_message(&msg).unwrap();
        let decoded: ServerMessage = serde_json::from_str(encoded.trim()).unwrap();
        assert_eq!(msg, decoded);
    }
}