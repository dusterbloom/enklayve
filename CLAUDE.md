# CLAUDE.md

**Note**: This project uses [bd (beads)](https://github.com/steveyegge/beads)
   for issue tracking. Use `bd` commands instead of markdown TODOs.
   See AGENTS.md for workflow details.

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## MCP Agent Mail: coordination for multi-agent workflows

What it is
- A mail-like layer that lets coding agents coordinate asynchronously via MCP tools and resources.
- Provides identities, inbox/outbox, searchable threads, and advisory file reservations, with human-auditable artifacts in Git.

Why it's useful
- Prevents agents from stepping on each other with explicit file reservations (leases) for files/globs.
- Keeps communication out of your token budget by storing messages in a per-project archive.
- Offers quick reads (`resource://inbox/...`, `resource://thread/...`) and macros that bundle common flows.

How to use effectively
1) Same repository
   - Register an identity: call `ensure_project`, then `register_agent` using this repo's absolute path as `project_key`.
   - Reserve files before you edit: `file_reservation_paths(project_key, agent_name, ["src/**"], ttl_seconds=3600, exclusive=true)` to signal intent and avoid conflict.
   - Communicate with threads: use `send_message(..., thread_id="FEAT-123")`; check inbox with `fetch_inbox` and acknowledge with `acknowledge_message`.
   - Read fast: `resource://inbox/{Agent}?project=<abs-path>&limit=20` or `resource://thread/{id}?project=<abs-path>&include_bodies=true`.
   - Tip: set `AGENT_NAME` in your environment so the pre-commit guard can block commits that conflict with others' active exclusive file reservations.

2) Across different repos in one project (e.g., Next.js frontend + FastAPI backend)
   - Option A (single project bus): register both sides under the same `project_key` (shared key/path). Keep reservation patterns specific (e.g., `frontend/**` vs `backend/**`).
   - Option B (separate projects): each repo has its own `project_key`; use `macro_contact_handshake` or `request_contact`/`respond_contact` to link agents, then message directly. Keep a shared `thread_id` (e.g., ticket key) across repos for clean summaries/audits.

Macros vs granular tools
- Prefer macros when you want speed or are on a smaller model: `macro_start_session`, `macro_prepare_thread`, `macro_file_reservation_cycle`, `macro_contact_handshake`.
- Use granular tools when you need control: `register_agent`, `file_reservation_paths`, `send_message`, `fetch_inbox`, `acknowledge_message`.

Common pitfalls
- "from_agent not registered": always `register_agent` in the correct `project_key` first.
- "FILE_RESERVATION_CONFLICT": adjust patterns, wait for expiry, or use a non-exclusive reservation when appropriate.
- Auth errors: if JWT+JWKS is enabled, include a bearer token with a `kid` that matches server JWKS; static bearer is used only when JWT is disabled.

## Project Overview

Enklayve is a privacy-first desktop application for analyzing documents using local LLMs. It's built with:
- **Frontend**: React 18 + TypeScript + Vite
- **Backend**: Rust + Tauri 2.0
- **LLM Engine**: llama.cpp (via llama-cpp-2 with platform-specific GPU acceleration)
- **Embeddings**: BGE-Small-EN-v1.5 (384-dimensional) via fastembed
- **Database**: SQLite (rusqlite) with optional AES-256-GCM encryption
- **Document Processing**: PDF (pdf-extract, lopdf), DOCX (docx-rs), OCR (ocrs with pure Rust)

## Build Commands

### Development
```bash
cd enklayve-app
npm install                 # Install frontend dependencies
npm run tauri dev          # Run development server with hot reload
```

### Production Build
```bash
cd enklayve-app

# macOS (Metal GPU support is default)
npm run tauri build

# Windows/Linux with CUDA support
npm run tauri build -- --features cuda

# Build outputs:
# - macOS: src-tauri/target/release/bundle/dmg/
# - Windows: src-tauri/target/release/bundle/msi/
# - Linux: src-tauri/target/release/bundle/deb/ or appimage/
```

### Rust-only builds
```bash
cd enklayve-app/src-tauri

# Standard build
cargo build --release

# With CUDA support (Windows/Linux)
cargo build --release --features cuda
```

## Architecture Overview

### Core Backend Modules (src-tauri/src/)
- **lib.rs**: Main entry point, registers all Tauri commands and initializes model cache
- **commands.rs**: Tauri command handlers exposing Rust functions to frontend
- **inference.rs**: LLM inference engine using llama-cpp-2
- **model_cache.rs**: Thread-safe model caching system to avoid reloading models
- **hardware.rs**: GPU detection, platform detection, and optimal GPU layer calculation
- **documents.rs**: Document upload and processing (PDF, DOCX, TXT, MD)
- **embeddings.rs**: Vector embedding generation using fastembed
- **vector_search.rs**: Semantic search using cosine similarity
- **encryption.rs**: AES-256-GCM encryption with Argon2id key derivation
- **encrypted_database.rs**: Encrypted storage for document chunks and embeddings
- **biometric.rs**: Platform-specific biometric auth (Touch ID on macOS, Windows Hello on Windows)
- **conversations.rs**: Multi-turn conversation management with history
- **settings.rs**: Application settings persistence
- **downloads.rs**: Model download and management with progress tracking
- **ocr.rs**: Pure Rust OCR for scanned PDFs
- **database.rs**: SQLite database initialization
- **logger.rs**: Application logging system

### GPU Acceleration Architecture
- **macOS**: Metal support is enabled by default via llama-cpp-2 features
- **Windows/Linux**: Optional CUDA support via `--features cuda` flag
- **Hardware Detection**: `hardware.rs` auto-detects GPU and calculates optimal layer offloading based on available RAM
- **Model Cache**: Models are loaded once and reused to avoid expensive reloading

### Platform-Specific Dependencies
- **macOS**: security-framework (biometric auth), llama-cpp-2 with Metal
- **Windows**: windows crate (Windows Hello + DXGI GPU detection), llama-cpp-2
- **Linux**: llama-cpp-2 with optional CUDA

### Encryption Architecture
- **Zero-knowledge design**: All sensitive data encrypted at rest
- **Key derivation**: Argon2id (memory-hard password hashing)
- **Encryption**: AES-256-GCM (authenticated encryption)
- **Database encryption**: Optional encrypted chunks and embeddings in SQLite
- **Biometric integration**: Platform keychain for secure key storage

### Document Processing Flow
1. Upload via `upload_document` command
2. Extract text (PDF/DOCX/TXT/MD or OCR for scanned PDFs)
3. Chunk text using unicode-segmentation
4. Generate embeddings via fastembed
5. Store chunks + embeddings in SQLite (optionally encrypted)
6. Enable vector search via cosine similarity

### RAG (Retrieval-Augmented Generation) Flow
1. User query → generate query embedding
2. Vector search finds relevant chunks (cosine similarity)
3. Top chunks provided as context to LLM
4. LLM generates context-aware response
5. Streaming response back to frontend

## Important Implementation Notes

### GPU Layer Calculation
The `hardware.rs` module calculates optimal GPU layers based on:
- Platform detection (Apple Silicon gets Metal, NVIDIA GPUs get CUDA)
- Available RAM (8GB=15 layers, 16GB=25 layers, 32GB+=35 layers)
- Model size estimation from filename patterns

### Model Cache System
- Thread-safe Arc<Mutex<>> wrapper around loaded models
- Prevents expensive model reloading between queries
- Managed in `model_cache.rs` as Tauri state

### Streaming Inference
- `query_documents_streaming` uses channels to stream tokens
- Frontend receives real-time updates via Tauri events
- Allows responsive UI during long inference runs

### Biometric Authentication
- Platform-specific implementations in `biometric.rs`
- macOS uses security-framework for Touch ID
- Windows uses Windows Hello via Win32 APIs
- Linux currently falls back to password-only

### Release Profile Optimization
Currently disabled due to llama-cpp-2 rebuild issues with macOS 10.15 u8path compatibility. Custom release profiles cause C++ build failures. Use default release profile until llama-cpp-2 is updated.

## Testing

Currently no automated test suite. Manual testing workflow:
1. Run `npm run tauri dev` to test changes
2. Upload sample documents to test document processing
3. Download a small model (e.g., Llama 3.2 1B) to test inference
4. Test encryption/biometric features on target platform
5. Build production bundles and test on clean systems

## Common Gotchas

### CUDA Build Requirements
- Windows: Requires Visual Studio Build Tools + CUDA Toolkit
- Linux: Requires GCC + CUDA Toolkit
- Must use `--features cuda` flag explicitly

### macOS Code Signing
- Uses ad-hoc signing by default
- Check `.github/workflows/` for release signing configuration
- Touch ID requires proper entitlements in Info.plist

### Model Path Handling
- Models stored in platform-specific directories via `dirs` crate
- Always use `PathBuf` and proper path joining to avoid Windows/Unix issues

### Database Initialization
- Database is initialized asynchronously on app startup (see lib.rs setup)
- Commands may fail if called before database is ready
- Frontend should wait for initialization signal
