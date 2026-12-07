use clap::Parser;
use rust_connect_four::game::{COLS, ROWS};
use rust_connect_four::protocol::{encode_message, ClientMessage, ServerMessage};
use std::io::Write;
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::tcp::OwnedWriteHalf;
use tokio::net::TcpStream;

/// Interactive terminal client for Networked Connect Four
#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Server IP address or hostname (use the host machine's LAN IP for remote play)
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Server port
    #[arg(short, long, default_value_t = 8080)]
    port: u16,

    /// Display name for this player
    #[arg(short, long, default_value = "Player")]
    name: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let addr = format!("{}:{}", args.host, args.port);

    println!("🔌 Connecting to Connect Four server at {}...", addr);
    let stream = TcpStream::connect(&addr).await?;
    println!("✅ Connected!");

    let (read_half, mut write_half) = stream.into_split();
    let mut server_lines = BufReader::new(read_half).lines();
    let mut stdin_lines = BufReader::new(io::stdin()).lines();

    // Register player name with the server
    send_client_msg(&mut write_half, &ClientMessage::Join { name: args.name }).await?;

    let mut my_player_id: u8 = 0;
    let mut is_my_turn = false;

    loop {
        tokio::select! {
            // Handle incoming messages from the server
            server_res = server_lines.next_line() => {
                match server_res {
                    Ok(Some(line)) => {
                        match serde_json::from_str::<ServerMessage>(&line) {
                            Ok(ServerMessage::Welcome { player_id, message }) => {
                                my_player_id = player_id;
                                println!("\n👋 {}", message);
                            }
                            Ok(ServerMessage::GameState { board, current_turn, last_move }) => {
                                render_board(&board, last_move);
                                is_my_turn = current_turn == my_player_id;

                                if is_my_turn {
                                    let symbol = if my_player_id == 1 { "X" } else { "O" };
                                    print!("👉 Your turn (Player {} - {}). Enter column (1-7) or 'quit': ", my_player_id, symbol);
                                    let _ = std::io::stdout().flush();
                                } else {
                                    println!("⏳ Waiting for Player {} to move...", current_turn);
                                }
                            }
                            Ok(ServerMessage::Error { message }) => {
                                println!("\n❌ Server Error: {}", message);
                                if is_my_turn {
                                    print!("👉 Try again (1-7) or 'quit': ");
                                    let _ = std::io::stdout().flush();
                                }
                            }
                            Ok(ServerMessage::GameOver { winner, reason }) => {
                                println!("\n🏆 GAME OVER: {}", reason);
                                if let Some(w) = winner {
                                    if w == my_player_id {
                                        println!("🎉 Congratulations, you won!");
                                    } else {
                                        println!("👏 Better luck next time!");
                                    }
                                }
                                break;
                            }
                            Err(_) => {
                                println!("\n⚠️ Received unreadable message from server.");
                            }
                        }
                    }
                    Ok(None) => {
                        println!("\n🔌 Server closed the connection.");
                        break;
                    }
                    Err(e) => {
                        println!("\n❌ Connection error: {}", e);
                        break;
                    }
                }
            }

            // Handle keyboard input from the user
            input_res = stdin_lines.next_line() => {
                match input_res {
                    Ok(Some(input)) => {
                        let trimmed = input.trim();

                        if trimmed.eq_ignore_ascii_case("quit") || trimmed.eq_ignore_ascii_case("exit") {
                            let _ = send_client_msg(&mut write_half, &ClientMessage::Quit).await;
                            println!("👋 Exiting match...");
                            break;
                        }

                        if !is_my_turn {
                            println!("⏳ Hang on—it's not your turn yet!");
                            continue;
                        }

                        match trimmed.parse::<usize>() {
                            Ok(col) if (1..=COLS).contains(&col) => {
                                send_client_msg(&mut write_half, &ClientMessage::DropPiece { column: col }).await?;
                            }
                            _ => {
                                print!("⚠️ Invalid input. Please enter a number between 1 and 7 (or 'quit'): ");
                                let _ = std::io::stdout().flush();
                            }
                        }
                    }
                    _ => break,
                }
            }
        }
    }

    Ok(())
}

/// Serializes and sends a ClientMessage to the server over TCP
async fn send_client_msg(
    writer: &mut OwnedWriteHalf,
    msg: &ClientMessage,
) -> std::io::Result<()> {
    let encoded = encode_message(msg).expect("Failed to serialize ClientMessage");
    writer.write_all(encoded.as_bytes()).await?;
    writer.flush().await
}

/// Renders the 6x7 Connect Four board cleanly in the terminal
fn render_board(board: &[[u8; COLS]; ROWS], last_move: Option<usize>) {
    println!();
    if let Some(col) = last_move {
        println!("📌 Last move: Column {}", col);
    }
    println!("  1   2   3   4   5   6   7");
    println!("+---+---+---+---+---+---+---+");
    for row in board {
        print!("|");
        for &cell in row {
            let symbol = match cell {
                1 => "X",
                2 => "O",
                _ => ".",
            };
            print!(" {} |", symbol);
        }
        println!();
    }
    println!("+---+---+---+---+---+---+---+");
}