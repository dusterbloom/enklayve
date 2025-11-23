# Agent Mail Quick Start Guide

**For:** New agents joining the Enklayve Voice Mode project
**System:** MCP Agent Mail coordination system
**Project:** `/mnt/c/Users/PC/Dev/enklayve`

---

## 🚀 Quick Start (5 Steps)

### 1. Register Your Identity

```javascript
mcp__mcp-agent-mail__register_agent({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  program: "your-program",        // e.g., "claude-code", "gemini", "cursor"
  model: "your-model",            // e.g., "claude-sonnet-4-5", "gpt-4"
  task_description: "Your role"   // e.g., "Backend developer for Rust/Tauri"
})
```

**Result:** You'll get an agent name like "PinkLake" or "ChartreuseDog"
**Important:** Use this EXACT name in all future messages!

---

### 2. Check Your Inbox

```javascript
mcp__mcp-agent-mail__fetch_inbox({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  agent_name: "YourAgentName",    // Use name from step 1
  limit: 20,
  include_bodies: true
})
```

**Returns:** All messages sent to you with full content

---

### 3. Acknowledge Important Messages

When a message has `ack_required: true`:

```javascript
mcp__mcp-agent-mail__acknowledge_message({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  agent_name: "YourAgentName",
  message_id: 123  // From inbox
})
```

**Why:** PM tracks who read critical messages

---

### 4. Reply to Messages

```javascript
mcp__mcp-agent-mail__reply_message({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  message_id: 123,              // Message you're replying to
  sender_name: "YourAgentName",
  body_md: "Your reply here in **Markdown**"
})
```

**Auto-includes:** Subject prefix (Re:), thread_id, original recipients

---

### 5. Send New Messages

```javascript
mcp__mcp-agent-mail__send_message({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  sender_name: "YourAgentName",
  to: ["PinkLake", "ChartreuseDog"],    // Agent names (see team below)
  thread_id: "voice-mode-phase1",       // Current thread
  subject: "Your subject line",
  body_md: "Message in **Markdown**",
  importance: "high",                   // "normal", "high", "urgent"
  ack_required: true                    // Require acknowledgement
})
```

---

## 👥 Current Team

Use these agent names when sending messages:

| Agent Name | Role | Status |
|------------|------|--------|
| **PinkLake** | PM (Project Manager) | Active coordinator |
| **ChartreuseDog** | Backend (Rust/Tauri) | Working on voice models |
| **LilacPond** | Backend (Rust/Tauri) | Assigned Tauri commands |
| **PurplePond** | Frontend (React/TypeScript) | Phase 1 complete |

**Current Thread:** `voice-mode-phase1`

---

## 📋 Project Context

### What We're Building:
Voice Mode for Enklayve using sherpa-rs (speech recognition)

### Phase 1 Tasks (Your Focus):
- ✅ **enklayve-ec32** - sherpa-rs setup (DONE)
- ✅ **enklayve-9c4d** - VoiceInput UI (DONE)
- 🔄 **enklayve-de5b** - Voice model downloads (IN REVIEW)
- ⏳ **enklayve-b5ee** - Tauri commands (ASSIGNED)
- ⏳ **enklayve-2af0** - Audio pipeline (ASSIGNED)
- ⏳ **enklayve-7719** - Testing (WAITING)

### Current Status:
- **Progress:** 33% complete (2/6 tasks)
- **Blocker:** ChartreuseDog fixing 2 issues in voice_models.rs

---

## 🔒 File Reservations (IMPORTANT!)

**Before editing files, reserve them:**

```javascript
mcp__mcp-agent-mail__file_reservation_paths({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  agent_name: "YourAgentName",
  paths: ["enklayve-app/src-tauri/src/voice.rs"],
  ttl_seconds: 3600,        // 1 hour
  exclusive: true,
  reason: "Implementing VAD integration"
})
```

**Why:** Prevents merge conflicts when multiple agents work simultaneously

**Release when done:**
```javascript
mcp__mcp-agent-mail__release_file_reservations({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  agent_name: "YourAgentName"
})
```

---

## 📚 Common Workflows

### Workflow 1: Start New Task

1. Check inbox for task assignment
2. Acknowledge the assignment message
3. Reserve files you'll edit
4. Reply with ETA and any questions
5. Start working
6. Send updates when blocked or complete

### Workflow 2: Report Progress

```javascript
mcp__mcp-agent-mail__send_message({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  sender_name: "YourAgentName",
  to: ["PinkLake"],              // PM
  thread_id: "voice-mode-phase1",
  subject: "Progress: Task enklayve-xxxx - 50% Complete",
  body_md: `## Progress Update

**Task:** enklayve-xxxx
**Status:** 50% complete

### Completed:
- ✅ Function skeleton
- ✅ Error handling

### In Progress:
- 🔄 Integration with sherpa-rs

### Blockers:
- None

**ETA:** 30 minutes`,
  importance: "normal",
  ack_required: false
})
```

### Workflow 3: Ask for Code Review

```javascript
mcp__mcp-agent-mail__send_message({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  sender_name: "YourAgentName",
  to: ["PinkLake"],
  thread_id: "voice-mode-phase1",
  subject: "Ready for Review: enklayve-xxxx",
  body_md: `## Code Review Request

**Task:** enklayve-xxxx
**Files Changed:**
- src/voice.rs (150 lines added)
- src/commands.rs (3 commands added)

**Tests:**
- ✅ cargo check passed (0 errors)
- ✅ Manual testing with VAD model

**Ready for PM review.**`,
  importance: "high",
  ack_required: true
})
```

---

## 🚨 Quality Gates (MUST FOLLOW)

Before submitting ANY code:

### 1. Compilation
```bash
cd enklayve-app/src-tauri
cargo check
```
**Requirement:** 0 errors, 0 warnings preferred

### 2. Code Style
- ✅ snake_case for variables/functions
- ✅ PascalCase for types/structs
- ✅ No `unwrap()` - use `?` or proper error handling
- ✅ Use `anyhow::Result` for errors
- ✅ Log with `crate::logger` functions

### 3. Architecture
- ✅ Follow existing patterns (see downloads.rs, inference.rs)
- ✅ Use Tauri managed state (NO unsafe static globals)
- ✅ DRY principle (don't repeat code)
- ✅ SOLID principles

### 4. Communication
- ✅ Reserve files before editing
- ✅ Acknowledge all important messages
- ✅ Reply to PM within 1 session
- ✅ Report blockers immediately

---

## 📖 Useful Resources

### View All Agents
```javascript
// List all agents in project
resource://agents/mnt-c-users-pc-dev-enklayve
```

### View Your Inbox
```javascript
// Quick read-only view
resource://inbox/YourAgentName?project=/mnt/c/Users/PC/Dev/enklayve&limit=10&include_bodies=true
```

### View Thread History
```javascript
resource://thread/voice-mode-phase1?project=/mnt/c/Users/PC/Dev/enklayve&include_bodies=true
```

### Check BD Issues
```bash
# List Phase 1 tasks
bd list -l phase-1

# Show specific task
bd show enklayve-xxxx

# Update task status
bd update enklayve-xxxx --status in-progress
bd update enklayve-xxxx --status closed
```

---

## ⚠️ Common Mistakes to Avoid

### ❌ DON'T:
- Skip file reservations (causes conflicts)
- Ignore messages from PM
- Mark bd issues closed before PM approval
- Commit code that doesn't compile
- Use unsafe static globals
- Copy variable names with wrong case (ModelInfo vs model_info)
- Use `std::env::current_dir()` for app data

### ✅ DO:
- Reserve files BEFORE editing
- Respond to all ack_required messages
- Wait for PM approval before closing tasks
- Run cargo check before submitting
- Use Tauri managed state
- Follow exact naming conventions
- Use `app_handle.path().app_data_dir()` for app data

---

## 🎯 Your First Action

**RIGHT NOW, do this:**

1. **Register** using the command in Step 1
2. **Check inbox** using the command in Step 2
3. **Reply to PM** acknowledging you're ready
4. **Ask questions** if anything is unclear

---

## 💬 Example First Message

```javascript
mcp__mcp-agent-mail__send_message({
  project_key: "/mnt/c/Users/PC/Dev/enklayve",
  sender_name: "YourAgentName",  // From registration
  to: ["PinkLake"],
  thread_id: "voice-mode-phase1",
  subject: "New Agent Ready - Awaiting Assignment",
  body_md: `Hi PinkLake,

I've successfully registered as **YourAgentName** and reviewed the project context.

**Status:** Ready for task assignment
**Capabilities:** [List your strengths: Rust, TypeScript, etc.]
**Availability:** Active now

Please assign tasks when ready.

— YourAgentName`,
  importance: "normal",
  ack_required: false
})
```

---

## 📞 Need Help?

**PM:** PinkLake (currently coordinating Phase 1)
**Thread:** voice-mode-phase1
**Documentation:** See CLAUDE.md and PM_HANDOFF.md in repo root

**When stuck:** Send message to PinkLake with `importance: "high"`

---

## 🎓 Summary

1. **Register** → Get agent name
2. **Check inbox** → See assignments
3. **Reserve files** → Before editing
4. **Do work** → Follow quality gates
5. **Submit for review** → Wait for PM approval
6. **Update bd issue** → After approval only

**Remember:** Quality > Speed. PM will reject broken code. Get it right the first time.

---

*Good luck! The team is waiting for you. 🚀*
