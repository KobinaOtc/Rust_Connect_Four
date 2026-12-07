# Overview

As a software engineer looking to strengthen my understanding of network programming, concurrency, and systems architecture, I built this project to gain hands-on experience designing a real-time client-server application over raw TCP sockets in Rust.

**Networked Multiplayer Connect Four** is a command-line multiplayer game built with a client-server architecture. The central TCP server binds to a configurable host and port (defaulting to `0.0.0.0:8080` to support both local and LAN play), pairs two incoming players into a match, maintains the authoritative 6x7 game board, validates turns and piece gravity, and detects horizontal, vertical, and diagonal wins or draws. Interactive terminal clients connect over TCP, exchange newline-delimited JSON messages with the server, render the live ASCII game board, and handle out-of-turn inputs, invalid moves, and unexpected opponent disconnects gracefully.

My purpose in creating this software was to move beyond basic HTTP requests and build a stateful, bidirectional network protocol from scratch. Through this project, I practiced TCP socket binding and streaming, newline-delimited JSON message framing, concurrent socket handling with `tokio::select!`, and clean modular separation between game logic, protocol definitions, and networking code.

[Software Demo Video](https://youtu.be/RDjVMUvMlbA)

# Development Environment

* **Editor & OS:** Visual Studio Code on macOS
* **Build System & Package Manager:** Cargo and Rustup
* **Version Control:** Git and GitHub

The software is written in **Rust** (Edition 2021) and uses the following crates:
* **Tokio:** Asynchronous runtime providing `TcpListener`, `TcpStream`, `BufReader`, task spawning (`tokio::spawn`), and concurrent stream multiplexing (`tokio::select!`).
* **Serde & Serde JSON:** Serialization and deserialization of strongly typed `ClientMessage` and `ServerMessage` enums into newline-delimited JSON payloads.
* **Clap:** Derive-based command-line argument parser for configuring `--host`, `--port`, and `--name` flags on the server and client binaries.

# Useful Websites

* [The Rust Programming Language Book](https://doc.rust-lang.org/book/)
* [Tokio Asynchronous Rust Tutorial](https://tokio.rs/tokio/tutorial)
* [Tokio Net Module Documentation](https://docs.rs/tokio/latest/tokio/net/index.html)
* [Serde Serialization Framework](https://serde.rs/)
* [Clap Crate Documentation](https://docs.rs/clap/latest/clap/)