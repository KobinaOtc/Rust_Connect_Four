use clap::Parser;
use rust_connect_four::game::{Game, MoveOutcome};
use rust_connect_four::protocol::{encode_message, ClientMessage, ServerMessage};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::{TcpListener, TcpStream};

/// Authoritative TCP server for Networked Connect Four
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// IP address to bind to (0.0.0.0 allows connections from other computers on the LAN)
    #[arg(long, default_value = "0.0.0.0")]
    host: String,

    /// Port to listen on
    #[arg(short, long, default_value_t = 8080)]
    port: u16,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let addr = format!("{}:{}", args.host, args.port);
    let listener = TcpListener::bind(&addr).await?;

    println!("🎮 Connect Four server listening on {}", addr);

    loop {
        println!("⏳ Waiting for Player 1...");
        let (mut p1_stream, p1_addr) = listener.accept().await?;
        println!("✅ Player 1 connected from {}", p1_addr);

        let welcome_p1 = ServerMessage::Welcome {
            player_id: 1,
            message: "Connected as Player 1 (X). Waiting for Player 2...".to_string(),
        };
        if send_raw(&mut p1_stream, &welcome_p1).await.is_err() {
            println!("⚠️ Player 1 disconnected before match started.");
            continue;
        }

        println!("⏳ Waiting for Player 2...");
        let (mut p2_stream, p2_addr) = listener.accept().await?;
        println!("✅ Player 2 connected from {}", p2_addr);

        let welcome_p2 = ServerMessage::Welcome {
            player_id: 2,
            message: "Connected as Player 2 (O). Match starting!".to_string(),
        };
        if send_raw(&mut p2_stream, &welcome_p2).await.is_err() {
            println!("⚠️ Player 2 disconnected before match started.");
            continue;
        }

        // Spawn an independent async task for this match
        tokio::spawn(async move {
            println!("🚀 Starting match between {} and {}", p1_addr, p2_addr);
            handle_match(p1_stream, p2_stream).await;
            println!("🏁 Match ended between {} and {}", p1_addr, p2_addr);
        });
    }
}

/// Manages a full Connect Four match between two connected TCP clients
async fn handle_match(p1_stream: TcpStream, p2_stream: TcpStream) {
    let (p1_read, mut p1_write) = p1_stream.into_split();
    let (p2_read, mut p2_write) = p2_stream.into_split();

    let mut p1_lines = BufReader::new(p1_read).lines();
    let mut p2_lines = BufReader::new(p2_read).lines();

    let mut game = Game::new();

    // Send the initial empty board to both players
    let initial_state = ServerMessage::GameState {
        board: game.board,
        current_turn: game.current_turn,
        last_move: game.last_move,
    };
    let _ = broadcast(&mut p1_write, &mut p2_write, &initial_state).await;

    loop {
        // Listen to both players concurrently; next_line() is cancel-safe in Tokio
        let (sender_id, line_result) = tokio::select! {
            res = p1_lines.next_line() => (1u8, res),
            res = p2_lines.next_line() => (2u8, res),
        };

        let line = match line_result {
            Ok(Some(text)) => text,
            // EOF (Ok(None)) or network error means the player disconnected
            _ => {
                let winner = if sender_id == 1 { 2 } else { 1 };
                let disconnect_msg = ServerMessage::GameOver {
                    winner: Some(winner),
                    reason: format!("Player {} disconnected. You win by forfeit!", sender_id),
                };
                if sender_id == 1 {
                    let _ = send_msg(&mut p2_write, &disconnect_msg).await;
                } else {
                    let _ = send_msg(&mut p1_write, &disconnect_msg).await;
                }
                break;
            }
        };

        // Parse the incoming JSON message
        let client_msg: ClientMessage = match serde_json::from_str(&line) {
            Ok(msg) => msg,
            Err(_) => {
                let err_msg = ServerMessage::Error {
                    message: "Invalid message format.".to_string(),
                };
                if sender_id == 1 {
                    let _ = send_msg(&mut p1_write, &err_msg).await;
                } else {
                    let _ = send_msg(&mut p2_write, &err_msg).await;
                }
                continue;
            }
        };

        match client_msg {
            ClientMessage::Join { name } => {
                println!("👤 Player {} registered as '{}'", sender_id, name);
            }
            ClientMessage::Quit => {
                let winner = if sender_id == 1 { 2 } else { 1 };
                let quit_msg = ServerMessage::GameOver {
                    winner: Some(winner),
                    reason: format!("Player {} quit the match.", sender_id),
                };
                let _ = broadcast(&mut p1_write, &mut p2_write, &quit_msg).await;
                break;
            }
            ClientMessage::DropPiece { column } => {
                match game.drop_piece(sender_id, column) {
                    Ok(outcome) => {
                        // Always broadcast the updated board first
                        let state_msg = ServerMessage::GameState {
                            board: game.board,
                            current_turn: game.current_turn,
                            last_move: game.last_move,
                        };
                        let _ = broadcast(&mut p1_write, &mut p2_write, &state_msg).await;

                        // Check if the match is over
                        match outcome {
                            MoveOutcome::Continue => {}
                            MoveOutcome::Win(winner) => {
                                let win_msg = ServerMessage::GameOver {
                                    winner: Some(winner),
                                    reason: format!("Player {} connected four and won!", winner),
                                };
                                let _ = broadcast(&mut p1_write, &mut p2_write, &win_msg).await;
                                break;
                            }
                            MoveOutcome::Draw => {
                                let draw_msg = ServerMessage::GameOver {
                                    winner: None,
                                    reason: "The board is full. It's a draw!".to_string(),
                                };
                                let _ = broadcast(&mut p1_write, &mut p2_write, &draw_msg).await;
                                break;
                            }
                        }
                    }
                    Err(reason) => {
                        let err_msg = ServerMessage::Error { message: reason };
                        if sender_id == 1 {
                            let _ = send_msg(&mut p1_write, &err_msg).await;
                        } else {
                            let _ = send_msg(&mut p2_write, &err_msg).await;
                        }
                    }
                }
            }
        }
    }
}

/// Sends a serialized ServerMessage over a split TCP write half
async fn send_msg(writer: &mut OwnedWriteHalf, msg: &ServerMessage) -> std::io::Result<()> {
    let encoded = encode_message(msg).expect("Failed to serialize ServerMessage");
    writer.write_all(encoded.as_bytes()).await?;
    writer.flush().await
}

/// Sends a serialized ServerMessage over a full TcpStream (used before splitting)
async fn send_raw(stream: &mut TcpStream, msg: &ServerMessage) -> std::io::Result<()> {
    let encoded = encode_message(msg).expect("Failed to serialize ServerMessage");
    stream.write_all(encoded.as_bytes()).await?;
    stream.flush().await
}

/// Broadcasts the same ServerMessage to both connected players
async fn broadcast(
    p1: &mut OwnedWriteHalf,
    p2: &mut OwnedWriteHalf,
    msg: &ServerMessage,
) -> std::io::Result<()> {
    let _ = send_msg(p1, msg).await;
    let _ = send_msg(p2, msg).await;
    Ok(())
}